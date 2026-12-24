"""Cuirass construction: open panels in concept pixels become closed plates with real thickness.
Pixels: x = distance from the centre line, y = side-view column, z = row. Item origin = Chest bone head."""
import bpy, bmesh, math, pathlib
from mathutils import Vector
from mathutils.bvhtree import BVHTree
import forge
from forge import lerp, spline, even, add, oval, ring

JOINT = (.175, .011, .22)   # shoulder joint from the Chest bone head

class Scene(forge.Scene):
    def part(self, name, mirror=True, side=1, joint=None): return Plate(self, name, mirror, side, joint)
    def finish(self):
        bpy.ops.object.select_all(action='SELECT')
        bpy.ops.wm.save_as_mainfile(filepath=str(self.out / f'{self.tag}.blend'), compress=True)
        bpy.ops.export_scene.gltf(filepath=str(self.out / f'{self.tag}.glb'), use_selection=True, export_apply=True, export_format='GLB')
        for p in self.out.glob('*.blend1'): p.unlink()
        T = 0
        for o in self.obs:
            b = bmesh.new(); b.from_mesh(o.data); bmesh.ops.triangulate(b, faces=b.faces); b.faces.ensure_lookup_table()
            t = BVHTree.FromBMesh(b); T += len(b.faces)
            hit = [(i, j) for i, j in t.overlap(t) if i < j and not set(b.faces[i].verts) & set(b.faces[j].verts)]
            print('PART', o.name, 'tris', len(b.faces), 'open', sum(not e.is_manifold for e in b.edges), 'hits', len(hit))
            for i, j in hit[:4]:
                c = (b.faces[i].calc_center_median() + b.faces[j].calc_center_median()) / 2 + o.location
                print('   hit near px', [round(v) for v in (c.x / self.U, c.y / self.U + self.y0, self.z0 - c.z / self.U)])
            b.free()
        print('TOTAL', T)

class Plate(forge.Part):
    def __init__(self, S, name, mirror=True, side=1, joint=None):
        super().__init__(S, name, mirror); self.joint = joint
        if not mirror: self.sides = (side,)
        self.side = side
    def key(self, p, s=1): return self.vert(p, s)
    def shell(self, t, inner, rim, over=None, thick=None, axis=None, lit=True, rims=None):
        """Offset the panels inward by t pixels, add walls along every free edge.
        over: outer point -> inner point; thick: outer point -> thickness; rims: outer point -> wall material."""
        bm, S = self.bm, self.S; mir = len(self.sides) == 2
        ends = [(p, q, s) for p, q in (over or {}).items() for s in self.sides]
        O = {self.vert(p, s): (q[0] * s, q[1], q[2]) for p, q, s in ends}
        H = {self.vert(p, s): h for p, h in (thick or {}).items() for s in self.sides}
        RM = {self.vert(p, s): m for p, m in (rims or {}).items() for s in self.sides}
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces); bm.normal_update()
        C = Vector(((axis[0] * self.side) * S.U, (axis[1] - S.y0) * S.U, (S.z0 - axis[2]) * S.U)) if axis else sum((v.co for v in bm.verts), Vector()) / len(bm.verts)
        if sum(f.normal.dot(f.calc_center_median() - C) * f.calc_area() for f in bm.faces) < 0: bmesh.ops.reverse_faces(bm, faces=bm.faces)
        bm.normal_update()
        outer = list(bm.faces); free = [tuple(l.vert for l in (e.link_loops[0], e.link_loops[0].link_loop_next)) for e in bm.edges if len(e.link_faces) == 1]
        made, twin = {}, {}
        for v in list(bm.verts):
            if v in O:
                x, y, z = O[v]; q = Vector((x * S.U, (y - S.y0) * S.U, (S.z0 - z) * S.U))
            else: q = v.co - v.normal * H.get(v, t) * S.U * min(v.calc_shell_factor(), 1.5)
            k = tuple(round(c / S.U, 1) for c in q)
            if k not in made: made[k] = bm.verts.new(q)
            twin[v] = made[k]
        def add_face(vs, mat):
            u = []
            for v in vs:
                if v not in u: u.append(v)
            if len(u) < 3: return None
            if mat not in self.slots: self.slots.append(mat)
            f = bm.faces.new(u); f.material_index = self.slots.index(mat); return f
        for f in outer: add_face([twin[l.vert] for l in reversed(f.loops)], inner)
        for a, b in free:
            m = RM[a] if a in RM and b in RM else rim
            add_face([b, a, twin[a], twin[b]], m)
            for k in ((a, b), (twin[a], twin[b])): self.hard.add(frozenset(k))
            if lit: self.edge.add(frozenset((a, b)))
        return self
    def done(self, *a, **k):
        ob = super().done(*a, **k)
        if self.joint:
            j = Vector((self.joint[0] * self.side, self.joint[1], self.joint[2]))
            ob.data.transform(__import__('mathutils').Matrix.Translation(-j)); ob.location = j
        return ob
