"""Mesh helpers for the paired boots and gloves. Coordinates are concept pixels:
x = offset from the centre line, y = side-view column (front small), z = row (down large)."""
import bpy, bmesh, math, pathlib
from mathutils import Vector
MODELS = pathlib.Path(__file__).resolve().parents[2]
def srgb(c): return tuple(((v/255 + .055)/1.055)**2.4 for v in c) + (1,)
def lerp(a, b, t): return tuple(p + (q-p)*t for p, q in zip(a, b))
def toward(p, c, d):
    """Move p by d toward c."""
    v = Vector(c) - Vector(p); return tuple(Vector(p) + v*min(.9, d/max(v.length, 1e-6)))

class Item:
    def __init__(self, tag, unit, y0, z0, sx=1, x0=0):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        self.tag, self.U, self.x0, self.y0, self.z0, self.sx = tag, unit, x0, y0, z0, sx; self.mats, self.obs = {}, []
    def mat(self, name, rgb, rough=.78):
        m = bpy.data.materials.new(name); m.use_nodes = True; m.diffuse_color = srgb(rgb); s = m.node_tree.nodes['Principled BSDF']
        s.inputs['Base Color'].default_value = srgb(rgb); s.inputs['Roughness'].default_value = rough; s.inputs['Metallic'].default_value = 0
        self.mats[name] = m; return name
    def finish(self, sep):
        """The built side is L (+X); a mirrored copy is R. Object origins stay at the attachment joint."""
        for ob in self.obs:
            me = ob.data.copy(); b = bmesh.new(); b.from_mesh(me)
            for v in b.verts: v.co.x = -v.co.x
            bmesh.ops.reverse_faces(b, faces=b.faces); b.to_mesh(me); b.free()
            r = bpy.data.objects.new('r', me); bpy.context.scene.collection.objects.link(r); n = ob.name
            ob.name = ob.data.name = n + ' L'; r.name = me.name = n + ' R'; ob.location.x, r.location.x = sep, -sep
        bpy.ops.object.select_all(action='SELECT'); out = MODELS / self.tag
        bpy.ops.wm.save_as_mainfile(filepath=str(out / f'{self.tag}.blend'), compress=True)
        bpy.ops.export_scene.gltf(filepath=str(out / f'{self.tag}.glb'), use_selection=True, export_apply=True, export_format='GLB')
        for p in out.glob('*.blend1'): p.unlink()

class Part:
    def __init__(self, item, name): self.S, self.name, self.bm, self.made, self.slots = item, name, bmesh.new(), {}, []
    def vert(self, p):
        k = tuple(round(v, 2) for v in p); S = self.S
        if k not in self.made: self.made[k] = self.bm.verts.new(((p[0]-S.x0)*S.U*S.sx, (p[1]-S.y0)*S.U, (S.z0-p[2])*S.U))
        return self.made[k]
    def face(self, pts, mat):
        vs = []
        for p in pts:
            v = self.vert(p)
            if v not in vs: vs.append(v)
        if len(vs) < 3: return
        if mat not in self.slots: self.slots.append(mat)
        f = self.bm.faces.new(vs); f.material_index = self.slots.index(mat)
    def loft(self, rings, mats, caps=(None, None)):
        """Skin closed rings; mats per gap, or a function (gap, segment) -> material. caps name end materials."""
        n = len(rings[0])
        for j in range(len(rings)-1):
            for i in range(n):
                k = (i+1) % n; self.face([rings[j][i], rings[j][k], rings[j+1][k], rings[j+1][i]], mats(j, i) if callable(mats) else mats[j])
        for r, m in ((rings[0], caps[0]), (rings[-1], caps[1])):
            if m: self.face(r, m)
    def done(self, soft=0, above=None):
        """Close, orient, triangulate; edges flatter than `soft` degrees shade smooth. Upright folds above row `above` stay crisp."""
        top = 9 if above is None else (self.S.z0-above)*self.S.U
        bm = self.bm; bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        if bm.calc_volume(signed=True) < 0: bmesh.ops.reverse_faces(bm, faces=bm.faces)
        bmesh.ops.dissolve_degenerate(bm, edges=bm.edges, dist=self.S.U*.3)
        bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 3], quad_method='BEAUTY', ngon_method='BEAUTY')
        if soft:
            for f in bm.faces: f.smooth = True
            for e in bm.edges: e.smooth = e.is_manifold and e.calc_face_angle(0) < math.radians(soft) and e.link_faces[0].material_index == e.link_faces[1].material_index
            for e in bm.edges:
                a, b = (v.co for v in e.verts)
                if (a.z+b.z)/2 > top and abs(a.z-b.z) > .8*(a-b).length and e.calc_face_angle(0) > .14: e.smooth = False
        print('BASE', self.name, 'tris', len(bm.faces), 'open', sum(not e.is_manifold for e in bm.edges))
        me = bpy.data.meshes.new(self.name); bm.to_mesh(me); bm.free()
        ob = bpy.data.objects.new(self.name, me); bpy.context.scene.collection.objects.link(ob)
        for m in self.slots: me.materials.append(self.S.mats[m])
        self.S.obs.append(ob); return ob
