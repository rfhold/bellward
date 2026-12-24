"""Cloth construction for the Bellward cloth group. Points are concept pixels:
x = signed distance from the centre line (viewer right positive), y = side-view column (front small), z = row (down large).
Scene maps them to metres around the attachment bone. Every part is a closed, flat-shaded solid."""
import bpy, bmesh, math, pathlib
from mathutils import Vector
from mathutils.bvhtree import BVHTree
MODELS = pathlib.Path(__file__).resolve().parents[2]

def srgb(c): return tuple(((v / 255 + .055) / 1.055) ** 2.4 if v > 10 else v / 255 / 12.92 for v in c) + (1,)
def lerp(a, b, t): return tuple(p + (q - p) * t for p, q in zip(a, b))
def add(p, x=0, y=0, z=0): return (p[0] + x, p[1] + y, p[2] + z)
def flip(p): return (-p[0],) + tuple(p[1:])
def full(half): return list(half) + [flip(p) for p in half[-2:0:-1]]
def table(rows):
    """Piecewise linear lookup from (key, value) pairs; values may be tuples."""
    def f(k):
        for (a, u), (b, v) in zip(rows, rows[1:]):
            if k <= b or (b, v) == rows[-1]:
                t = min(max((k - a) / (b - a), 0), 1)
                return lerp(u, v, t) if isinstance(u, tuple) else u + (v - u) * t
    return f
def curve(P, n):
    """n Catmull-Rom samples through P, ends included."""
    r = []
    for k in range(n):
        t = k * (len(P) - 1) / (n - 1); i = min(int(t), len(P) - 2); u = t - i
        a, b, c, d = P[max(i - 1, 0)], P[i], P[i + 1], P[min(i + 2, len(P) - 1)]
        r.append(tuple(.5 * (2*q + (s-p)*u + (2*p-5*q+4*s-w)*u*u + (3*q-p-3*s+w)*u**3) for p, q, s, w in zip(a, b, c, d)))
    return r

class Scene:
    def __init__(self, tag, scale, y0, z0, mats):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        self.tag, self.k, self.y0, self.z0, self.mats, self.obs = tag, scale, y0, z0, {}, []
        for name, rgb, rough in mats:
            m = bpy.data.materials.new(name); m.use_nodes = True; m.diffuse_color = srgb(rgb)
            s = m.node_tree.nodes['Principled BSDF'].inputs
            s['Base Color'].default_value = srgb(rgb); s['Roughness'].default_value = rough; s['Metallic'].default_value = 0
            self.mats[name] = m
    def m(self, p): return Vector((p[0] * self.k[0], (p[1] - self.y0) * self.k[1], (self.z0 - p[2]) * self.k[2]))
    def px(self, v): return (v.x / self.k[0], v.y / self.k[1] + self.y0, self.z0 - v.z / self.k[2])
    def part(self, name, mirror=False): return Part(self, name, mirror)
    def hit(self, tree, x, z, off=0, rear=False, miss=None):
        """Point on a finished part seen from the front (or rear), lifted off pixels toward the viewer."""
        o = self.m((x, -900 if not rear else 2000, z)); r = tree.ray_cast(o, Vector((0, -1 if rear else 1, 0)))
        if r[0] is None: return None if miss is None else (x, miss, z)
        return (x, self.px(r[0])[1] + (off if rear else -off), z)
    def finish(self):
        out = MODELS / self.tag; bpy.ops.object.select_all(action='SELECT')
        bpy.ops.wm.save_as_mainfile(filepath=str(out / f'{self.tag}.blend'), compress=True)
        bpy.ops.export_scene.gltf(filepath=str(out / f'{self.tag}.glb'), use_selection=True, export_apply=True, export_format='GLB')
        for p in out.glob('*.blend1'): p.unlink()
        T = 0
        for o in self.obs:
            b = bmesh.new(); b.from_mesh(o.data); bmesh.ops.triangulate(b, faces=b.faces); b.faces.ensure_lookup_table(); T += len(b.faces)
            t = BVHTree.FromBMesh(b); hit = [(i, j) for i, j in t.overlap(t) if i < j and not set(b.faces[i].verts) & set(b.faces[j].verts)]
            bad = sum(not e.is_manifold for e in b.edges)
            print('PART', o.name, 'tris', len(b.faces), 'open', bad, 'hits', len(hit))
            for i, j in hit[:6]: print('   hit near', [round(v) for v in self.px((b.faces[i].calc_center_median() + b.faces[j].calc_center_median()) / 2)], *([tuple(round(c) for c in self.px(v.co)) for v in b.faces[k].verts] for k in (i, j)))
            b.free()
        print('TOTAL', T)

class Part:
    def __init__(self, S, name, mirror):
        self.S, self.name, self.sides = S, name, (1, -1) if mirror else (1,)
        self.bm = bmesh.new(); self.made, self.slots, self.n, self.runs = {}, [], 0, {}; self.grp = self.bm.faces.layers.int.new('panel')
    def v(self, p, s=1):
        p = (p[0] * s, p[1], p[2]); k = tuple(round(c, 1) + 0. for c in p)
        if k not in self.made: self.made[k] = self.bm.verts.new(self.S.m(p))
        return self.made[k]
    def slot(self, mat):
        if mat not in self.slots: self.slots.append(mat)
        return self.slots.index(mat)
    def f(self, pts, mat, run=None):
        for s in self.sides:
            vs = []
            for p in pts:
                q = self.v(p, s)
                if q not in vs: vs.append(q)
            if len(vs) > 2: self.panel(vs if s == 1 else vs[::-1], self.slot(mat), run and (run, s))
        return self
    def panel(self, vs, mi, run=None):
        """Add one panel. Bent panels are split on the shorter diagonal, but keep one shading normal."""
        self.n += 1; g = self.runs.setdefault(run, self.n) if run else self.n; bm = self.bm; c = [v.co for v in vs]; T = [vs]
        if len(vs) == 4:
            n = (c[2] - c[0]).cross(c[3] - c[1])
            if n.length and abs((c[1] - c[0]).dot(n.normalized())) > 2e-4:
                T = [(vs[0], vs[1], vs[2]), (vs[0], vs[2], vs[3])] if (c[2] - c[0]).length < (c[3] - c[1]).length - 1e-6 else [(vs[1], vs[2], vs[3]), (vs[1], vs[3], vs[0])]
        for t in T:
            f = bm.faces.new(t); f.material_index = mi; f[self.grp] = g
    def grid(self, rows, mat, closed=False, run=None):
        """Quads between point rows; mat is a name or mat(row gap, column).
        run(row gap, column) names a long plane: its panels share one shading normal."""
        for j, (a, b) in enumerate(zip(rows, rows[1:])):
            n = len(a)
            for i in range(n if closed else n - 1):
                k = (i + 1) % n; self.f([a[i], a[k], b[k], b[i]], mat if isinstance(mat, str) else mat(j, i), run and run(j, i))
        return self
    def bridge(self, a, b, mat):
        """Join two open polylines that share end alignment but not point count."""
        i = j = 0
        while i < len(a) - 1 or j < len(b) - 1:
            u, w = (i + 1) / (len(a) - 1), (j + 1) / (len(b) - 1)
            if abs(u - w) < 1e-6: self.f([a[i], a[i+1], b[j+1], b[j]], mat); i += 1; j += 1
            elif j == len(b) - 1 or (i < len(a) - 1 and u < w): self.f([a[i], a[i+1], b[j]], mat); i += 1
            else: self.f([a[i], b[j+1], b[j]], mat); j += 1
        return self
    def loft(self, rings, mat, caps=None):
        """Closed cross-sections along a path, capped at both ends (or looped when caps is None)."""
        self.grid(rings if caps else list(rings) + [rings[0]], mat, True)
        if caps: self.f(rings[0], caps); self.f(rings[-1][::-1], caps)
        return self
    def shell(self, t, inner, rim, thick=None, rims=None, over=None):
        """Give the open panels real thickness: offset inward by t metres and close every free edge.
        over maps outer points to exact inner points; thick(px) and rims(px) may override thickness and edge material per vertex."""
        bm, S = self.bm, self.S; bmesh.ops.recalc_face_normals(bm, faces=bm.faces); bm.normal_update()
        outer = list(bm.faces); side = getattr(self, 'out', None)
        c = S.m(side) if side else sum((v.co for v in bm.verts), Vector()) / len(bm.verts)
        if sum(f.normal.dot(f.calc_center_median() - c) * f.calc_area() for f in outer) < 0: bmesh.ops.reverse_faces(bm, faces=outer)
        bm.normal_update()
        free = [(e.link_loops[0].vert, e.link_loops[0].link_loop_next.vert) for e in bm.edges if len(e.link_faces) == 1]
        twin = {v: v.co - v.normal * (thick(S.px(v.co)) if thick else t) * min(v.calc_shell_factor(), 1.35) for v in bm.verts}
        for p, q in (over or {}).items():
            for s in self.sides: twin[self.v(p, s)] = S.m((q[0] * s, q[1], q[2]))
        twin = {v: bm.verts.new(q) for v, q in twin.items()}
        for f in outer:
            g = bm.faces.new([twin[v] for v in reversed(f.verts)]); g[self.grp] = -f[self.grp]
            g.material_index = self.slot(inner if isinstance(inner, str) else inner(S.px(f.calc_center_median())))
        for a, b in free: self.panel((b, a, twin[a], twin[b]), self.slot(rims(S.px((a.co + b.co) / 2)) if rims else rim))
        return self
    def done(self, bevel=None, width=.003, angle=.6):
        """Orient, optionally cut a small lit bevel along strong edges, flat shade and link."""
        bm, S = self.bm, self.S; bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        if bm.calc_volume(signed=True) < 0: bmesh.ops.reverse_faces(bm, faces=bm.faces)
        if bevel:
            es = [e for e in bm.edges if e.is_manifold and e.calc_face_angle(0) > angle]
            bmesh.ops.bevel(bm, geom=es, offset=width, segments=1, affect='EDGES', profile=.5, clamp_overlap=True, material=self.slot(bevel))
            bmesh.ops.dissolve_degenerate(bm, edges=bm.edges, dist=1e-5)
        bm.normal_update(); N = {}; bev = self.slot(bevel) if bevel else -1
        key = lambda f: (0, f.index) if f.material_index == bev else (1, f[self.grp])
        bm.faces.index_update()
        for f in bm.faces: N[key(f)] = N.get(key(f), Vector()) + f.normal * f.calc_area(); f.smooth = True
        for e in bm.edges: e.smooth = False
        lo = []
        long = {s * g for r, g in self.runs.items() if r[0][0] == 'fold' for s in (1, -1)}; W = {}
        for f in bm.faces:
            if f[self.grp] in long:
                for v in f.verts: W[f[self.grp], v] = W.get((f[self.grp], v), Vector()) + f.normal * f.calc_area()
        for f in bm.faces:
            if f[self.grp] in long: lo += [tuple(W[f[self.grp], l.vert].normalized()) for l in f.loops]; continue  # soft along a fold, crisp between folds
            n = N[key(f)].normalized(); lo += [tuple(n if n.dot(f.normal) > .9 else f.normal)] * len(f.verts)
        me = bpy.data.meshes.new(self.name); bm.to_mesh(me); me.normals_split_custom_set(lo)
        ob = bpy.data.objects.new(self.name, me); bpy.context.scene.collection.objects.link(ob); S.obs.append(ob)
        for m in self.slots: me.materials.append(S.mats[m])
        bm.free(); return ob
def tree(ob):
    b = bmesh.new(); b.from_mesh(ob.data); t = BVHTree.FromBMesh(b); b.free(); return t
