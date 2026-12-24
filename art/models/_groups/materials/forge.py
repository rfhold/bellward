"""Shared mesh tools for the materials group. Shapes are built in Blender axes: x right, y back, z up."""
import bpy, bmesh, math, pathlib
import numpy as np
from mathutils import Vector
from mathutils.geometry import delaunay_2d_cdt

ROOT = pathlib.Path(__file__).resolve().parents[2]
srgb = lambda c: tuple(((v/255 + .055)/1.055)**2.4 if v > 10 else v/255/12.92 for v in c) + (1,)


class Item:
    def __init__(self, tag):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        self.tag, self.mats, self.parts = tag, {}, []

    def mat(self, name, col, rough=.85):
        m = bpy.data.materials.new(name); m.use_nodes = True; m.diffuse_color = srgb(col)
        s = m.node_tree.nodes['Principled BSDF'].inputs
        s['Base Color'].default_value = srgb(col); s['Roughness'].default_value = rough
        s['Metallic'].default_value = 0; s['Specular IOR Level'].default_value = .2
        self.mats[name] = m
        return name

    def part(self, name):
        self.parts.append(Part(self, name)); return self.parts[-1]

    def save(self, name, size, axis):
        """Scale so the given axis measures size metres; put the origin at bottom centre."""
        col = bpy.context.scene.collection
        root = bpy.data.objects.new(f'{self.tag} {name}', None); col.objects.link(root); root.empty_display_size = .05
        for p in self.parts: p.finish(col)
        P = np.array([v.co for p in self.parts for v in p.ob.data.vertices]); lo, hi = P.min(0), P.max(0)
        k = size/(hi-lo)[axis]; o = Vector(((lo[0]+hi[0])/2, (lo[1]+hi[1])/2, lo[2]))
        for p in self.parts:
            for v in p.ob.data.vertices: v.co = (v.co - o)*k
            p.ob.parent = root
        out = ROOT/self.tag; out.mkdir(exist_ok=True)
        bpy.context.preferences.filepaths.save_version = 0
        bpy.ops.wm.save_as_mainfile(filepath=str(out/f'{self.tag}.blend'))
        bpy.ops.export_scene.gltf(filepath=str(out/f'{self.tag}.glb'), export_apply=True, export_format='GLB')
        print('EXPORTED', self.tag)


class Part:
    def __init__(self, item, name):
        self.item, self.name, self.bm, self.slots, self.bevels = item, name, bmesh.new(), [], []
        self.recolor = None; self.round = 0   # round: shade smoothly across edges flatter than this many degrees

    def slot(self, m):
        if m not in self.slots: self.slots.append(m)
        return self.slots.index(m)

    def v(self, p): return self.bm.verts.new(p)

    def f(self, vs, m, smooth=False):
        u = [v for i, v in enumerate(vs) if v is not vs[i-1]]
        if len(set(u)) < 3: return None
        f = self.bm.faces.new(u); f.material_index = self.slot(m); f.smooth = smooth
        return f

    def loft(self, rings, mat, caps=(None, None), closed=False, smooth=None):
        """rings of equal length; mat(i, j) or a name gives the material of each quad."""
        R = [[p if isinstance(p, bmesh.types.BMVert) else self.v(p) for p in r] for r in rings]
        n, k = len(R[0]), len(R)
        for i in range(k if closed else k-1):
            for j in range(n):
                a, b = R[i], R[(i+1) % k]
                self.f([a[j], a[(j+1) % n], b[(j+1) % n], b[j]], mat(i, j) if callable(mat) else mat, bool(smooth and smooth(i, j)))
        if caps[0]: self.f(R[0][::-1], caps[0])
        if caps[1]: self.f(R[-1], caps[1])
        return R

    def fill(self, loop, inner, z, m, flip=False):
        """Fill a planar-ish vertex loop (x, z axes) with extra interior points; z(x, zz) gives their y."""
        P = [Vector((v.co.x, v.co.z)) for v in loop] + [Vector(p) for p in inner]
        n = len(loop)
        _, _, F, vi, _, _ = delaunay_2d_cdt(P, [(i, (i+1) % n) for i in range(n)], [], 1, 1e-6)
        V = list(loop) + [self.v((p[0], z(*p), p[1])) for p in inner]
        for f in F: self.f([V[vi[i][0]] for i in f], m)

    def finish(self, col):
        bm = self.bm; bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        for edges, w, m in self.bevels:
            bmesh.ops.bevel(bm, geom=[e for e in edges if e.is_valid], offset=w, segments=1, affect='EDGES',
                            material=self.slot(m), clamp_overlap=True, offset_type='OFFSET')
        if self.recolor:   # edge strips that touch the brightest facet take a brighter edge colour
            a, b, c = map(self.slot, self.recolor)
            for f in [f for f in bm.faces if f.material_index == a and len(f.verts) == 4 and any(g.material_index == b for e in f.edges for g in e.link_faces)]: f.material_index = c
        keep = bm.faces.layers.int.new('facet')
        for i, f in enumerate(bm.faces): f[keep] = i
        bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 3])
        for f in bm.faces: f.smooth = True
        for e in bm.edges:
            a = e.link_faces
            soft = len(a) == 2 and a[0].material_index == a[1].material_index and a[0][keep] == a[1][keep]
            e.smooth = soft or bool(self.round) and len(a) == 2 and e.calc_face_angle(0) < math.radians(self.round)
        if bm.calc_volume(signed=True) < 0: bmesh.ops.reverse_faces(bm, faces=bm.faces)
        me = bpy.data.meshes.new(self.name); bm.to_mesh(me); bm.free()
        me.attributes.remove(me.attributes['facet'])
        for m in self.slots: me.materials.append(self.item.mats[m])
        self.ob = bpy.data.objects.new(self.name, me); col.objects.link(self.ob)


def lift(pts, faces, want, stiff=30):
    """Solve one depth per 2D point so that every named face is as planar as possible.
    pts: name -> (x, z). want: name -> (depth, weight). Returns name -> depth and the worst planarity error."""
    N = list(pts); ix = {n: i for i, n in enumerate(N)}; nf = len(faces)
    C = np.array([pts[n] for n in N], float); mid, sc = C.mean(0), np.ptp(C)
    A, b = [], []
    for k, f in enumerate(faces):
        for n in f:
            r = np.zeros(len(N) + 3*nf); x, z = (np.array(pts[n]) - mid)/sc
            r[ix[n]] = -stiff; r[len(N)+3*k:len(N)+3*k+3] = np.array((x, z, 1))*stiff; A.append(r); b.append(0)
    for n, (d, w) in want.items():
        r = np.zeros(len(N) + 3*nf); r[ix[n]] = w; A.append(r); b.append(w*d)
    s = np.linalg.lstsq(np.array(A), np.array(b), rcond=None)[0]
    err = max(abs(np.dot(((np.array(pts[n]) - mid)/sc).tolist() + [1], s[len(N)+3*k:len(N)+3*k+3]) - s[ix[n]]) for k, f in enumerate(faces) for n in f)
    return {n: float(s[ix[n]]) for n in N}, float(err)


def settle(pts, faces, hold, rounds=4000):
    """Nudge 3D points until each face is flat. hold: per-axis pull back to the start position."""
    N = list(pts); ix = {n: i for i, n in enumerate(N)}; X0 = np.array([pts[n] for n in N], float); X = X0.copy()
    F = [[ix[n] for n in f] for f in faces]; H = np.diag(np.array(hold, float))
    for r in range(rounds):
        A = np.repeat(H[None], len(N), 0); b = X0 @ H
        for f in F:
            c = X[f].mean(0); n = np.linalg.svd(X[f]-c)[2][2]
            for i in f: A[i] += np.outer(n, n); b[i] += n*(n @ c)
        X = np.linalg.solve(A, b[..., None])[..., 0]
    err = max(np.abs((X[f]-X[f].mean(0)) @ np.linalg.svd(X[f]-X[f].mean(0))[2][2]).max() for f in F)
    return {n: X[ix[n]] for n in N}, float(err), float(np.abs(X-X0).max())
