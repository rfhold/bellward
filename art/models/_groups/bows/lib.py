"""Shared geometry for bows and arrows. Shapes use icon pixels: x right, z down, y back; scaled to metres on export."""
import bpy, bmesh, math, pathlib
from mathutils import Vector

ROOT = pathlib.Path(__file__).resolve().parents[2]
srgb = lambda c: tuple(((v/255 + .055)/1.055)**2.4 for v in c) + (1,)
lerp = lambda a, b, t: tuple(p + (q - p)*t for p, q in zip(a, b))
OCT = [(-.45, -1), (-1, -.42), (-1, .42), (-.45, 1), (.45, 1), (1, .42), (1, -.42), (.45, -1)]


class Item:
    def __init__(self, tag, unit, origin):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        self.tag, self.u, self.o, self.mats, self.parts = tag, unit, origin, {}, {}

    def mat(self, name, col, rough=.85):
        m = bpy.data.materials.new(name); m.use_nodes = True; m.diffuse_color = srgb(col)
        s = m.node_tree.nodes['Principled BSDF'].inputs
        s['Base Color'].default_value = srgb(col); s['Roughness'].default_value = rough
        s['Metallic'].default_value = 0; s['Specular IOR Level'].default_value = .2
        self.mats[name] = m
        return name

    def world(self, p):
        return Vector(((p[0]-self.o[0])*self.u, (p[1]-self.o[1])*self.u, (self.o[2]-p[2])*self.u))

    def part(self, name, pivot=None, parent=None):
        p = self.parts[name] = Part(self, name, pivot or (parent and self.parts[parent].at), parent)
        return p

    def save(self, title):
        col = bpy.context.scene.collection
        root = bpy.data.objects.new(title, None); col.objects.link(root); root.empty_display_size = .05
        for p in self.parts.values(): p.finish(col)
        for p in self.parts.values():
            p.ob.parent = self.parts[p.parent].ob if p.parent else root
            if p.parent: p.ob.location = p.pivot - self.parts[p.parent].pivot
        out = ROOT/self.tag; out.mkdir(exist_ok=True)
        bpy.context.preferences.filepaths.save_version = 0
        bpy.ops.wm.save_as_mainfile(filepath=str(out/f'{self.tag}.blend'))
        bpy.ops.export_scene.gltf(filepath=str(out/f'{self.tag}.glb'), export_apply=True, export_format='GLB')


class Part:
    def __init__(self, item, name, pivot, parent):
        self.item, self.name, self.at, self.parent = item, name, pivot, parent
        self.pivot = item.world(pivot) if pivot else Vector()
        self.bm, self.slots = bmesh.new(), []

    def v(self, p): return self.bm.verts.new(self.item.world(p) - self.pivot)

    def f(self, vs, m, smooth=False):
        if m not in self.slots: self.slots.append(m)
        f = self.bm.faces.new(vs); f.material_index = self.slots.index(m); f.smooth = smooth
        return f

    def loft(self, rings, mats, caps=True, smooth=False, tip=None, skip=(), colmat=None):
        """Bridge rings of equal length. mats is one name or one per band; tip closes the end in a point."""
        R = [[self.v(p) for p in r] for r in rings]; n = len(R[0])
        pick = lambda i, j: (colmat or {}).get(j) or (mats if isinstance(mats, str) else mats[min(i, len(mats)-1)])
        for i in range(len(R)-1):
            for j in range(n):
                if (i, j) not in skip:
                    k = (j+1) % n; self.f([R[i][j], R[i][k], R[i+1][k], R[i+1][j]], pick(i, j), smooth)
        if caps: self.f(R[0][::-1], pick(0, -1))
        if tip:
            t = self.v(tip)
            for j in range(n): self.f([R[-1][j], R[-1][(j+1) % n], t], pick(len(R)-1, j), smooth)
        elif caps: self.f(R[-1], pick(len(R)-1, -1))
        return R

    def finish(self, col):
        bm = self.bm; bm.normal_update()
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 4])
        for e in bm.edges:
            a, b = e.link_faces
            if not (a.smooth and b.smooth) or a.material_index != b.material_index or e.calc_face_angle(0) > math.radians(30): e.smooth = False
        if bm.calc_volume(signed=True) < 0: bmesh.ops.reverse_faces(bm, faces=bm.faces)
        me = bpy.data.meshes.new(self.name); bm.to_mesh(me); bm.free()
        for m in self.slots: me.materials.append(self.item.mats[m])
        self.ob = bpy.data.objects.new(self.name, me); col.objects.link(self.ob); self.ob.location = self.pivot


def section(s, prof=OCT, grow=0, dgrow=None):
    """s = (outer x, z, inner x, z, half depth[, y shift]); returns the ring across those two edges."""
    ax, az, bx, bz, d = s[:5]; y0 = s[5] if len(s) > 5 else 0
    cx, cz, nx, nz = (ax+bx)/2, (az+bz)/2, (bx-ax)/2, (bz-az)/2
    k = 1 + grow/math.hypot(nx, nz); d += grow if dgrow is None else dgrow
    return [(cx+nx*k*p, y0+d*q, cz+nz*k*p) for p, q in prof]

def smooth_path(S, k=2):
    """Catmull-Rom between stations."""
    out = []
    for i in range(len(S)-1):
        a, b, c, d = S[max(i-1, 0)], S[i], S[i+1], S[min(i+2, len(S)-1)]
        for t in (j/k for j in range(k)):
            out.append(tuple(.5*(2*q + (r-p)*t + (2*p-5*q+4*r-s)*t*t + (3*q-p-3*r+s)*t**3) for p, q, r, s in zip(a, b, c, d)))
    return out + [tuple(S[-1])]

def at(S, t):
    t *= len(S)-1; i = min(int(t), len(S)-2)
    return lerp(S[i], S[i+1], t-i)

def coils(S, n, m, dark, depth=.75, slant=.35):
    """Cord wrap over stations S: flat-topped turns with shadowed grooves. Returns rings and band materials."""
    R, M = [], []
    L = math.hypot((S[0][0]+S[0][2]-S[-1][0]-S[-1][2])/2, (S[0][1]+S[0][3]-S[-1][1]-S[-1][3])/2)
    for i in range(n):
        for t, g, w in ((0, -depth, dark), (.24, 0, m), (.76, 0, dark)):
            s = list(at(S, (i+t)/n))
            e = slant*(1 if i % 2 else -.6)/L if t or i else 0
            p, q = at(S, min(1, max(0, (i+t)/n-e))), at(S, min(1, max(0, (i+t)/n+e)))
            s[0:2], s[2:4] = p[0:2], q[2:4]
            R.append(section(s, grow=g + .12*math.sin(i*2.4))); M.append(w)
    R.append(section(S[-1], grow=-depth))
    return R, M

def cord(part, x, z0, zm, z1, r, m):
    """Six-sided string with a ring at the nocking point so it can be drawn later."""
    part.loft([[(x+r*math.cos(a), r*math.sin(a), z) for a in (math.tau*(i+.5)/6 for i in range(6))] for z in (z0, zm, z1)], m)
