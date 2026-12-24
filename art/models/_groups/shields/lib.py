"""Shared geometry for the shields group. Shapes use concept pixels:
x right, z down, y back (small y is the front), scaled to metres on export."""
import bpy, bmesh, math, pathlib
from mathutils import Vector

ROOT = pathlib.Path(__file__).resolve().parents[2]
srgb = lambda c: tuple(((v/255 + .055)/1.055)**2.4 for v in c) + (1,)
lerp = lambda a, b, t: tuple(p + (q - p) * t for p, q in zip(a, b))


class Item:
    def __init__(self, tag, unit, origin):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        self.tag, self.u, self.o = tag, unit, origin
        self.mats, self.parts = {}, {}

    def mat(self, name, col, rough=.8):
        m = bpy.data.materials.new(name); m.use_nodes = True; m.diffuse_color = srgb(col)
        s = m.node_tree.nodes['Principled BSDF'].inputs
        s['Base Color'].default_value = srgb(col); s['Roughness'].default_value = rough
        s['Metallic'].default_value = 0; s['Specular IOR Level'].default_value = .25
        self.mats[name] = m
        return name

    def world(self, p):
        return Vector(((p[0]-self.o[0])*self.u, (p[1]-self.o[1])*self.u, (self.o[2]-p[2])*self.u))

    def part(self, name, parent=None, pivot=None):
        p = Part(self, name, parent, pivot); self.parts[name] = p
        return p

    def save(self, root_name):
        col = bpy.context.scene.collection
        root = bpy.data.objects.new(root_name, None); col.objects.link(root); root.empty_display_size = .05
        for p in self.parts.values(): p.finish(col)
        for p in self.parts.values():
            p.ob.parent = self.parts[p.parent].ob if p.parent else root
            if p.parent: p.ob.location = p.pivot - self.parts[p.parent].pivot
        out = ROOT / self.tag; out.mkdir(exist_ok=True)
        bpy.ops.wm.save_as_mainfile(filepath=str(out / f'{self.tag}.blend'))
        bpy.ops.export_scene.gltf(filepath=str(out / f'{self.tag}.glb'), export_apply=True, export_format='GLB')
        print('EXPORTED', self.tag)


class Part:
    def __init__(self, item, name, parent, pivot):
        self.item, self.name, self.parent = item, name, parent
        self.pivot = item.world(pivot) if pivot else Vector((0, 0, 0))
        self.bm, self.slots, self.ridges, self.creases = bmesh.new(), [], [], []

    def slot(self, m):
        if m not in self.slots: self.slots.append(m)
        return self.slots.index(m)

    def v(self, p): return self.bm.verts.new(self.item.world(p) - self.pivot)

    def f(self, vs, m, smooth=False):
        u = [v for i, v in enumerate(vs) if v is not vs[i-1]]
        if len(set(u)) < 3: return None
        f = self.bm.faces.new(u); f.material_index = self.slot(m); f.smooth = smooth
        return f

    def loft(self, rings, mats, caps=(None, None), torus=False, smooth=(), colmat=None):
        """Bridge rings of equal length. mats[i] covers band i; caps are materials for the first and last ring."""
        R = [[self.v(p) for p in r] for r in rings]; n = len(rings[0]); k = len(R)
        for i in range(k if torus else k - 1):
            a, b = R[i], R[(i+1) % k]
            for j in range(n):
                m = colmat[j] if colmat and colmat[j] else (mats if isinstance(mats, str) else mats[i])
                self.f([a[j], a[(j+1) % n], b[(j+1) % n], b[j]], m, i in smooth)
        if caps[0]: self.f(R[0][::-1], caps[0])
        if caps[1]: self.f(R[-1], caps[1])
        return R

    def sweep(self, poly, profile, mats):
        """Closed ring: profile (inset, y) carried round a polygon with true mitres."""
        return self.loft([[(x, y, z) for x, z in inset(poly, d)] for d, y in profile], mats, torus=True)

    def lathe(self, c, prof, n, mats, phase=0, smooth=()):
        """prof is (radius, y) from the back to the front; both ends are capped."""
        rings = [[(c[0] + r*math.cos(phase + t*math.tau/n), y, c[1] + r*math.sin(phase + t*math.tau/n)) for t in range(n)] for r, y in prof]
        first, last = (mats, mats) if isinstance(mats, str) else (mats[0], mats[-1])
        return self.loft(rings, mats, (first, last), smooth=smooth)

    def rivet(self, c, y, r, m, n=6, h=None, sink=4, top=None):
        h = h or r*.75
        self.lathe(c, [(r, y+sink), (r, y-h*.3), (r*.72, y-h*.8), (r*.3, y-h)], n, [m, m, top or m], math.pi/n, smooth=(1, 2))

    def finish(self, col):
        bm = self.bm
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        for e, w, m in self.ridges:
            bmesh.ops.bevel(bm, geom=[x for x in e if x.is_valid], offset=w*self.item.u, segments=1, affect='EDGES',
                            material=self.slot(m), clamp_overlap=True, offset_type='WIDTH')
        bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 4])
        for e in bm.edges:
            fs = e.link_faces
            if len(fs) == 2 and (not all(f.smooth for f in fs) or fs[0].material_index != fs[1].material_index
                                 or e.calc_face_angle(0) > math.radians(28)): e.smooth = False
        for e in self.creases: e.smooth = False
        if bm.calc_volume(signed=True) < 0: bmesh.ops.reverse_faces(bm, faces=bm.faces)
        me = bpy.data.meshes.new(self.name); bm.to_mesh(me); bm.free()
        for m in self.slots: me.materials.append(self.item.mats[m])
        self.ob = bpy.data.objects.new(self.name, me); col.objects.link(self.ob); self.ob.location = self.pivot


def area(P): return sum(P[i-1][0]*P[i][1] - P[i][0]*P[i-1][1] for i in range(len(P))) / 2

def inset(P, d, limit=6):
    """Move every polygon side inwards by d and rejoin at the mitres."""
    s = 1 if area(P) > 0 else -1; out = []
    for i, p in enumerate(P):
        a, b = P[i-1], P[(i+1) % len(P)]
        def nrm(u, v):
            dx, dz = v[0]-u[0], v[1]-u[1]; l = math.hypot(dx, dz); return (-dz/l*s, dx/l*s)
        n, m = nrm(a, p), nrm(p, b)
        k = d / max(1 + n[0]*m[0] + n[1]*m[1], 2/limit**2)
        out.append((p[0] + (n[0]+m[0])*k, p[1] + (n[1]+m[1])*k))
    return out

def interp(table, x):
    for (a, p), (b, q) in zip(table, table[1:]):
        if x <= b: return p + (q-p)*max(0, (x-a)/(b-a))
    return table[-1][1]


def straps(item, back, leather, mount, zs, hx, w, grip_y, arm_y, edge=None, bw=46, bh=100, gh=54, gt=30, sag=6):
    """Upper forearm strap and lower hand grip on a hollow back.
    back(x, z) gives the inner surface; grip_y and arm_y are the inner faces of the leather at its middle."""
    M, S = item.part('Strap mounts'), item.part('Forearm strap')
    G = item.part('Hand grip')
    for z, y_mid, p, h, t, bow in ((zs[0], arm_y, S, w, 13, True), (zs[1], grip_y, G, gh, gt, False)):
        ye = min(y_mid - 4, max(back(hx, z), back(-hx, z)) + 22) if bow else y_mid
        for s in (-1, 1):
            c = s*hx
            yb = ye + t + 7
            def ring(d, y=None): return [(c+a*(bw/2-d), (back(c+a*(bw/2-d), z+b*(bh/2-d)) - 4) if y is None else y, z+b*(bh/2-d))
                                       for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
            M.loft([ring(0), ring(0, yb-7), ring(7, yb)], mount, (mount, mount))
        rings, n = [], 6 if bow else 4
        for i in range(n+1):
            u = -1 + 2*i/n; x = u*(hx - bw/2 + 8)
            y = ye + (y_mid - ye)*(1 - abs(u)**2.4); zz = z + sag*(1-u*u); k = 5 if bow else 10
            a, b, q, r = y, y+t, zz-h/2, zz+h/2; c = min(k, t*.32)
            rings.append([(x, a, q+k), (x, a+c, q), (x, b-c, q), (x, b, q+k), (x, b, r-k), (x, b-c, r), (x, a+c, r), (x, a, r-k)])
        p.loft(rings, leather, (leather, leather), colmat=[None, edge, None, None, None, None, None, None] if edge else None)

def back_of(part):
    """Return back(x, z): rear surface depth of a part, found by casting from behind."""
    from mathutils.bvhtree import BVHTree
    I = part.item; tree = BVHTree.FromBMesh(part.bm)
    def back(x, z):
        h = tree.ray_cast(I.world((x, 5000, z)) - part.pivot, Vector((0, -1, 0)))[0]
        return h.y/I.u + I.o[1]
    return back
