"""Shared geometry for the jewelry group. Millimetres, Z up, front toward -Y."""
import bpy, bmesh, json, math, pathlib
from mathutils import Vector, Matrix
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
srgb = lambda c: tuple(v/255/12.92 if v < 11 else ((v/255+.055)/1.055)**2.4 for v in c) + (1,)
rad = math.radians


class Item:
    def __init__(self, tag, name):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        self.tag, self.name, self.mats, self.parts = tag, name, {}, {}

    def mat(self, name, col, rough=.75):
        m = bpy.data.materials.new(name); m.use_nodes = True; m.diffuse_color = srgb(col)
        s = m.node_tree.nodes['Principled BSDF'].inputs
        s['Base Color'].default_value = srgb(col); s['Roughness'].default_value = rough
        s['Metallic'].default_value = 0; s['Specular IOR Level'].default_value = .25
        self.mats[name] = m
        return name

    def part(self, name, parent=None, pivot=(0, 0, 0), tilt=0):
        p = self.parts[name] = Part(self, name, parent, Vector(pivot), tilt)
        return p

    def save(self):
        col = bpy.context.scene.collection
        root = bpy.data.objects.new(self.name, None); col.objects.link(root); root.empty_display_size = .01
        for p in self.parts.values(): p.finish(col)
        for p in self.parts.values():
            q = self.parts.get(p.parent)
            p.ob.parent = q.ob if q else root
            p.ob.location = (p.pivot - (q.pivot if q else Vector()))/1000
            p.ob.rotation_euler.x = -rad(p.tilt)
        bpy.context.view_layer.update()
        out = ROOT/self.tag; out.mkdir(exist_ok=True)
        T = []
        for p in self.parts.values():
            me = p.ob.data; me.calc_loop_triangles(); M = p.ob.matrix_world
            T += [[[round(c*1000, 4) for c in M @ me.vertices[i].co] for i in t.vertices] for t in me.loop_triangles]
        (HERE/'tmp').mkdir(exist_ok=True); (HERE/'tmp'/f'{self.tag}.tris.json').write_text(json.dumps(T))
        bpy.context.preferences.filepaths.save_version = 0
        bpy.ops.wm.save_as_mainfile(filepath=str(out/f'{self.tag}.blend'))
        bpy.ops.export_scene.gltf(filepath=str(out/f'{self.tag}.glb'), export_apply=True, export_format='GLB')
        print('EXPORTED', self.tag, len(T))


class Part:
    """Points are given relative to the pivot."""
    def __init__(self, item, name, parent, pivot, tilt):
        self.item, self.name, self.parent, self.pivot, self.tilt = item, name, parent, pivot, tilt
        self.bm, self.slots, self.M, self.sharp = bmesh.new(), [], Matrix(), 35

    def slot(self, m):
        if m not in self.slots: self.slots.append(m)
        return self.slots.index(m)

    def v(self, p): return self.bm.verts.new(self.M @ Vector(p)/1000)

    def f(self, vs, m, smooth=False):
        u = [v for i, v in enumerate(vs) if v is not vs[i-1]]
        if len(set(u)) < 3: return
        f = self.bm.faces.new(u); f.material_index = self.slot(m); f.smooth = smooth

    def loft(self, rings, mats, caps=(None, None), torus=False, smooth=(), rows=None):
        """Bridge rings of equal length. mats is one name, one per point in the ring, or a function (ring, point).
        A ring of one point is a pole."""
        R = [[self.v(p) for p in r] for r in rings]; k = len(R); n = max(map(len, R))
        g = mats if callable(mats) else (lambda i, j: mats if isinstance(mats, str) else mats[j])
        at = lambda r, j: r[j % n] if len(r) > 1 else r[0]
        for i in range(k if torus else k-1):
            a, b = R[i], R[(i+1) % k]
            for j in range(n): self.f([at(a, j), at(a, j+1), at(b, j+1), at(b, j)], g(i, j), j in smooth)
        if caps[0]: self.f(R[0][::-1], caps[0])
        if caps[1]: self.f(R[-1], caps[1])
        return R

    def finish(self, col):
        bm = self.bm; bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 3], quad_method='BEAUTY')
        for e in bm.edges:
            if len(e.link_faces) == 2 and (not all(f.smooth for f in e.link_faces) or e.calc_face_angle(0) > rad(self.sharp)): e.smooth = False
        if bm.calc_volume(signed=True) < 0: bmesh.ops.reverse_faces(bm, faces=bm.faces)
        me = bpy.data.meshes.new(self.name); bm.to_mesh(me); bm.free()
        for m in self.slots: me.materials.append(self.item.mats[m])
        self.ob = bpy.data.objects.new(self.name, me); col.objects.link(self.ob)


def interp(table, x):
    if x <= table[0][0]: return table[0][1]
    for (a, p), (b, q) in zip(table, table[1:]):
        if x <= b: return p + (q-p)*(x-a)/(b-a)
    return table[-1][1]

ellipse = lambda a, b, z, n, ph=0, cx=0, cy=0: [(cx+a*math.cos(ph+i*math.tau/n), cy+b*math.sin(ph+i*math.tau/n), z) for i in range(n)]
