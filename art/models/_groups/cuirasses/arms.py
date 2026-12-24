"""Armored sleeves for K01-K05: padded sleeve, upper arm plate, elbow guard, forearm and wrist plates, skirt plate, skinning and export.
Limb millimetres: x outward, y back, z DOWN the bone from its joint. Skirt plate: same axes from the Chest head."""
import bpy, bmesh, json, math, pathlib
from mathutils import Matrix, Vector
from cuir import *
HERE = pathlib.Path(__file__).parent; RIG = json.loads((HERE / 'rig.json').read_text())['bones']
C0 = Vector(r[3] for r in RIG['Chest']['matrix'][:3]); J = {n: Vector(r[3] for r in b['matrix'][:3]) - C0 for n, b in RIG.items()}
def frame(a, b):
    z = (a - b).normalized(); y = (Vector((0, 1, 0)) - z * z.y).normalized(); return Matrix.Translation(a) @ Matrix((y.cross(z), y, z)).transposed().to_4x4()
FR = {('U', k): frame(J['UpperArm.' + k], J['Forearm.' + k]) for k in 'LR'} | {('F', k): frame(J['Forearm.' + k], J['Hand.' + k]) for k in 'LR'}
def lin(*k):
    def f(z):
        z = min(max(z, k[0][0]), k[-1][0])
        for a, b in zip(k, k[1:]):
            if z <= b[0]: u = (z - a[0]) / (b[0] - a[0]); return tuple(p + (q - p) * u for p, q in zip(a[1:], b[1:]))
    return f
# cloth outline over the fitted sleeve and bare forearm: z -> centre x, centre y, half width, half depth
UP = lin((0,-7,0,48,59), (100,-8,0,47,55), (200,-10,0,48,54), (260,-10,0,55,59), (299,-8,0,58,61))
FO = lin((0,-8,0,58,61), (35,-8,0,52,57), (62,-7,-2,43,47), (100,-3,-4,38,42), (130,0,-5,35,39), (170,3,-7,31,34), (225,3,-8,31,30))
WAIST = lin((70,0,-35,164,141), (100,0,-34,168,145), (158,0,-33,177,151), (186,0,-39,187,162), (212,0,-42,197,170))   # clears the leg armor belts: more room in front, where a walking chest leans back over them
def at(prof, a, z, out=0, e=2.2):
    cx, cy, rx, ry = prof(z); s, c = math.sin(math.radians(a)), math.cos(math.radians(a)); f = lambda v: math.copysign(abs(v) ** (2/e), v) if abs(v) > 1e-9 else 0
    return (cx + (rx + out) * f(s), cy - (ry + out) * f(c), z)
def each(v, n): return list(v) if hasattr(v, '__len__') else [v] * n
class Arms:
    def __init__(self, S, main, side, rim, shade, lining, edge, cloth, dark, shift=(0, 0, 0)):
        self.S, self.main, self.side, self.rim, self.shade, self.lining, self.edge = S, main, side, rim, shade, lining, edge
        self.cloth = [S.mat('Sleeve cloth', cloth, .92), S.mat('Sleeve cloth inside', dark, .94)]; self.torso = list(S.obs); self.shift = Vector(shift); self.limb = []
        S.U, S.y0, S.z0, S.sx, S.sz = .001, 0, 0, 1, 1
    def wrap(self, name, bone, prof, angs, rows, mats=None, t=5, gap=1.5, e=2.2, hard=(), keel=(), ring=False, width=1.0, dull=(), litends=True, follow=False):
        """Curved plate with thickness. rows: (z, outset, z shift); outset and shift are one number or one per angle.
        hard rows and keel columns are crisp and lit, dull ones crisp without a lit edge. follow: the lining moves out with the face."""
        P = self.S.part(name, mirror=False); n, m = len(rows), len(angs); mats = mats or [self.main] * (n - 1); O, I = [], []
        for z, o, d in rows:
            o, d = each(o, m), each(d, m)
            O.append([at(prof, a, z + q, gap + t + w, e) for a, q, w in zip(angs, d, o)]); I.append([at(prof, a, z + q, gap + (w if follow else min(w, 0)), e) for a, q, w in zip(angs, d, o)])
        keep = [0]
        for r in range(1, n - 1):
            if rows[r][0] - rows[keep[-1]][0] > 14 and rows[-1][0] - rows[r][0] > 14: keep.append(r)
        keep.append(n - 1); K = m if ring else m - 1
        for k in range(K):
            l = (k + 1) % m
            for j in range(n - 1):
                s, pl = set(), set()
                for q, r in ((3, j), (1, j + 1)):
                    if 0 < r < n - 1:
                        if r in dull: pl.add(q)
                        elif r not in hard: s.add(q)
                    elif not litends: pl.add(q)
                for q, c in ((0, k), (2, l)):
                    if not ring and c in (0, m - 1): continue
                    if c not in keel: pl.add(q)
                P.face([O[j][k], O[j+1][k], O[j+1][l], O[j][l]], mats[j], s, pl)
            for a, b in zip(keep, keep[1:]): P.face([I[a][k], I[a][l], I[b][l], I[b][k]], self.lining, {0, 1, 2, 3})
            for r in (0, -1): P.face([O[r][k], O[r][l], I[r][l], I[r][k]], self.shade, {1, 3})
        if not ring:
            for k in (0, -1):
                a, b = [r[k] for r in O], [I[j][k] for j in keep]; i = j = 0
                while i < len(a) - 1 or j < len(b) - 1:
                    if j == len(b) - 1 or (i < len(a) - 1 and a[i+1][2] <= b[j+1][2]): P.face([a[i], a[i+1], b[j]], self.side, {1, 2}); i += 1
                    else: P.face([a[i], b[j+1], b[j]], self.side, {0, 2}, {1}); j += 1
        ob = P.done(self.edge if width else None, width, dull=(self.shade, self.lining)); self.S.obs.remove(ob); self.limb.append((ob, bone)); return ob
    def band(self, front, side, rear, zf, zs, zr):
        """Cloth ring just inside a belt plate, so the tunic cannot show behind it."""
        keep = self.main, self.side, self.shade, self.lining; self.main = self.side = self.cloth[0]; self.shade = self.lining = self.cloth[1]
        z = [(zf if c > 0 else zr) * c * c + zs * (1 - c * c) for c in (math.cos(math.radians(a)) for a in SK)]
        self.wrap('Waist cloth', 'C', lambda _: (0, (rear - front) / 2, side, (rear + front) / 2), SK, [(0, 0, z), (45, 0, z)], ring=True, e=2, t=4, gap=-4, litends=False, width=0); self.main, self.side, self.shade, self.lining = keep
    def boss(self, name, bone, prof, a, z, seat, outline, depth, mat=None, apex=None, rise=0, inset=.8):
        """Raised badge on a limb: outline (along the limb's girth, down) in the tangent plane at angle a and height z."""
        P = self.S.part(name, mirror=False); o = Vector(at(prof, a, z, seat)); q = Vector(at(prof, a + 2, z, seat)) - Vector(at(prof, a - 2, z, seat)); u = q.normalized(); v = Vector((0, 0, 1)); w = u.cross(v)
        if w.dot(o - Vector((*prof(z)[:2], z))) < 0: w = -w
        n = len(outline); r = lambda k, d: [tuple(o + u * x * k + v * y * k + w * d) for x, y in outline]; A = [r(1, -7), r(1, depth), r(inset, depth + rise)]; round_ = n > 6
        for j in (0, 1):
            for i in range(n): l = (i + 1) % n; P.face([A[j][i], A[j][l], A[j+1][l], A[j+1][i]], self.rim if j else self.side, {1, 3} if round_ else ())
        P.face(A[0][::-1], self.shade, (), range(n))
        if apex is None: P.face(A[2], mat or self.main)
        else:
            c = tuple(o + w * apex)
            for i in range(n): P.face([A[2][i], A[2][(i+1) % n], c], mat or self.main, {1, 2} if round_ else ())
        ob = P.done(self.edge, .9, dull=(self.shade,)); self.S.obs.remove(ob); self.limb.append((ob, bone))
    def sleeve(self, k):
        """Padded sleeve in item space. It starts inside the breastplate on the chest and ends inside the wrist plate; both ends are closed."""
        sg = 1 if k == 'L' else -1; A = [0, 45, 90, 135, 180, 225, 270, 315]; U, F, C = 'UpperArm.' + k, 'Forearm.' + k, 'Chest'; jx, jy = abs(J[U].x), J[U].y
        def arm(fr, prof, z, w, dz=0, out=0):
            d = each(dz, 8); ws = w if isinstance(w, list) else [w] * 8; return [(FR[fr, k] @ Vector((sg * x / 1000, y / 1000, -q / 1000)), u) for (x, y, q), u in zip((at(prof, a, z + h, o) for a, h, o in zip(A, d, each(out, 8))), ws)]
        def hole(xo, xi, cy, ry, zo, zi, w):
            r = []
            for a in A:
                s, c = math.sin(math.radians(a)), math.cos(math.radians(a)); q = (s + 1) / 2; r.append((Vector((sg * (xi + (xo - xi) * q), cy - ry * c, zi + (zo - zi) * q)), w))
            return r
        def BACK(front, back): return [{U: 1 - f, F: f} if f < 1 else {F: 1} for f in (front + (back - front) * (1 - math.cos(math.radians(a))) / 2 for a in A)]   # the back of a bent elbow follows the upper arm, as real cloth does
        SW = [0, 0, 0, 2, 4, 3, 0, 0]
        R = [hole(.122, .100, -.004, .070, .296, .100, {C: 1}), hole(.176, .128, -.002, .076, .300, .086, {C: .62, U: .38}),
             arm('U', UP, 22, [{C: c, U: 1 - c} for c in (.3, .08, .04, .08, .3, .5, .55, .5)], [40, 2, -18, 2, 40, 84, 124, 84], [0, 0, 0, 4, 10, 9, 0, 0]), arm('U', UP, 74, [{C: c, U: 1 - c} if c else {U: 1} for c in (.06, 0, 0, 0, .02, .12, .24, .2)], [16, -4, -14, -4, 16, 48, 82, 48], [0, 0, 0, 5, 12, 11, 0, 0]), arm('U', UP, 150, {U: 1}, [6, 0, 0, 0, 6, 20, 36, 20]), arm('U', UP, 244, {U: 1}), arm('U', UP, 280, BACK(.2, .04), 0, SW),
             arm('F', FO, 8, BACK(.7, .34), 0, SW), arm('F', FO, 40, BACK(1, .8), 0, SW), arm('F', FO, 122, {F: 1})]
        bm = bmesh.new(); W = {}
        def V(p, w): v = bm.verts.new(p); W[v] = w; return v
        L = [[V(*q) for q in r] for r in R]
        for a, b in zip(L, L[1:]):
            for i in range(8): l = (i + 1) % 8; bm.faces.new((a[i], a[l], b[l], b[i]))
        for loop, w in ((L[0], {C: 1}), (L[-1], {F: 1})): f = bm.faces.new(loop); f.material_index = 1
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces); bmesh.ops.triangulate(bm, faces=bm.faces, quad_method='BEAUTY'); bm.normal_update()
        if bm.calc_volume(signed=True) < 0: bmesh.ops.reverse_faces(bm, faces=bm.faces)
        bm.verts.index_update(); me = bpy.data.meshes.new('Sleeve ' + k); wt = [W[v] for v in bm.verts]
        for f in bm.faces: f.smooth = False
        bm.to_mesh(me); bm.free(); ob = bpy.data.objects.new('Sleeve ' + k, me); bpy.context.scene.collection.objects.link(ob)
        for m in self.cloth: me.materials.append(bpy.data.materials[m])
        return ob, wt
    def finish(self):
        """Bake every part into item space (origin: Chest head), one bone per plate, skin the sleeves and export."""
        S = self.S; parts = []; plan = {}
        def bake(o, M, name, bone):
            src = o.data; o.name = o.name + ' src'; src.name = src.name + ' src'; flip = M.determinant() < 0; N3 = M.to_3x3().inverted().transposed(); N = [(N3 @ c.vector).normalized() for c in src.corner_normals]
            me = bpy.data.meshes.new(name); fs, nr, mi = [], [], []
            for f in src.polygons:
                q = list(f.loop_indices); q = q[::-1] if flip else q; fs.append([src.loops[i].vertex_index for i in q]); nr += [tuple(N[i]) for i in q]; mi.append(f.material_index)
            me.from_pydata([M @ v.co for v in src.vertices], [], fs)
            for m in src.materials: me.materials.append(m)
            me.polygons.foreach_set('material_index', mi); me.update(); me.polygons.foreach_set('use_smooth', [True] * len(fs)); me.normals_split_custom_set(nr)
            q = bpy.data.objects.new(name, me); bpy.context.scene.collection.objects.link(q); parts.append((q, bone)); plan[name] = bone
        for o in self.torso:
            nm = o.name.replace('.L', ' L').replace('.R', ' R'); b = 'UpperArm.' + nm[-1] if nm.startswith('Pauldron') else 'Chest'
            bake(o, Matrix.Translation(self.shift) @ Matrix.Translation(o.location), nm, b); bpy.data.objects.remove(o)
        for o, b in self.limb:
            nm = o.name
            if b == 'C': bake(o, Matrix(), nm, 'Chest')
            else:
                for k in 'LR': bake(o, FR[b, k] @ (Matrix() if k == 'L' else Matrix.Diagonal((-1, 1, 1, 1))), f'{nm} {k}', ('UpperArm.' if b == 'U' else 'Forearm.') + k)
            bpy.data.objects.remove(o)
        for k in 'LR': parts.append(self.sleeve(k))
        arm = bpy.data.armatures.new('Arm bones'); rig = bpy.data.objects.new('Cuirass rig', arm); bpy.context.scene.collection.objects.link(rig); bpy.context.view_layer.objects.active = rig; bpy.ops.object.mode_set(mode='EDIT')
        for n in ('Chest', 'UpperArm.L', 'Forearm.L', 'UpperArm.R', 'Forearm.R'):
            d = RIG[n]; e = arm.edit_bones.new(n); e.head = (0, 0, 0); e.tail = (0, d['length'], 0); e.matrix = Matrix.Translation(-C0) @ Matrix(d['matrix'])
            if n != 'Chest': e.parent = arm.edit_bones[d['parent']]
        bpy.ops.object.mode_set(mode='OBJECT')
        for o, w in parts:
            for n in (sorted({x for d in w for x in d}) if isinstance(w, list) else [w]): o.vertex_groups.new(name=n)
            if isinstance(w, list):
                for i, d in enumerate(w):
                    for n, q in d.items(): o.vertex_groups[n].add([i], q, 'REPLACE')
            else: o.vertex_groups[w].add(range(len(o.data.vertices)), 1, 'REPLACE')
            o.parent = rig; o.modifiers.new('Rig', 'ARMATURE').object = rig
        bpy.ops.object.select_all(action='SELECT'); f = S.out / f'{S.tag}.glb'
        bpy.ops.wm.save_as_mainfile(filepath=str(S.out / f'{S.tag}.blend'), compress=True)
        bpy.ops.export_scene.gltf(filepath=str(f), use_selection=True, export_apply=False, export_format='GLB', export_skins=True, export_animations=False, export_yup=True)
        for p in S.out.glob('*.blend1'): p.unlink()
        gloves(f); (S.out / 'bones.json').write_text(json.dumps(plan, indent=1)); print('TOTAL', sum(sum(len(p.vertices) - 2 for p in o.data.polygons) for o, _ in parts))
def gloves(f):
    """Mark every wrist plate primitive with `under_gloves` = [first index, index count], to skip while gloves are worn."""
    import struct
    d = f.read_bytes(); n = struct.unpack('<I', d[12:16])[0]; g = json.loads(d[20:20+n]); rest = d[20+n:]
    for x in g['nodes']:
        if 'mesh' in x and x['name'].startswith('Wrist'):
            for p in g['meshes'][x['mesh']]['primitives']: p.setdefault('extras', {})['under_gloves'] = [0, g['accessors'][p['indices']]['count']]
    b = json.dumps(g, separators=(',', ':')).encode(); b += b' ' * (-len(b) % 4); f.write_bytes(struct.pack('<4sII', b'glTF', 2, 20 + len(b) + len(rest)) + struct.pack('<I4s', len(b), b'JSON') + b + rest)
WR = [i * 36 for i in range(10)]          # closed forearm rings
WU = [-52, -20, 12, 45, 80, 112, 145, 178, 212, 238]   # upper arm: open only at the armpit
WE = [28, 62, 96, 130, 164, 198, 232]     # elbow guard: open at the inner elbow
SK = [i * 30 for i in range(12)]
TOP = [0, 0, -5, -16, -26, -26, -16, -5, 0, 0]   # upper arm plate rises under the shoulder cap
def tilt(d): return [d - 7 * math.cos(math.radians(a)) for a in SK]   # skirt plate hem: shorter in front, longer behind
def fore(o, d=9): return [o + d * max(0, math.cos(math.radians(a))) ** 2 for a in SK]   # room for a belt badge
def dip(d): return [-d * (1 - math.cos(math.radians(2 * a))) / 2 for a in SK]   # skirt plate top: d higher at the sides
