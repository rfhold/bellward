"""Full-leg greaves: belt, faulds, tassets and cuisses over skinned padding, added to the accepted knee and shin pieces.
Upper plates use millimetres: x outward, y forward negative, z DOWN from the hip joint (belt and faulds: from the Hips head)."""
import bpy, bmesh, json, math, pathlib
from mathutils import Matrix, Vector
from plate import *
RIG = json.loads((pathlib.Path(__file__).parent / 'rig.json').read_text())
J = {n: Vector([r[3] for r in b['matrix'][:3]]) for n, b in RIG['bones'].items()}
def frame(a, b):
    z = (a - b).normalized(); y = (Vector((0, 1, 0)) - z * z.y).normalized(); return Matrix.Translation(a) @ Matrix((y.cross(z), y, z)).transposed().to_4x4()
TF = {k: frame(J['Thigh.' + k], J['Shin.' + k]) for k in 'LR'}; SF = {k: frame(J['Shin.' + k], J['Foot.' + k]) @ Matrix.Translation((.004 if k == 'L' else -.004, .002, 0)) for k in 'LR'}
THIGH = -(J['Shin.L'] - J['Thigh.L']).length * 1000
def lin(*k):
    def f(z):
        z = min(max(z, k[0][0]), k[-1][0])
        for a, b in zip(k, k[1:]):
            if z <= b[0]: u = (z - a[0]) / (b[0] - a[0]); return tuple(p + (q - p) * u for p, q in zip(a[1:], b[1:]))
    return f
# limb outline of the padding: z down -> centre y, half width, half depth
LEG = lin((0,-1,91,126), (60,-2,92,122), (120,2,89,107), (170,6,84,98), (250,6,79,89), (330,7,71,77), (390,9,66,69), (432,11,66,65))
SHIN = lin((0,11,66,65), (40,14,68,68), (85,16,64,66), (130,18,56,63))
HIP = lin((-98,-18,154,116), (-60,-18,162,124), (-10,-15,172,132), (30,-10,178,137), (90,-3,168,121))
RING = [0, 24, 56, 90, 124, 156, 180, 204, 236, 270, 304, 336]
def at(prof, a, z, out=0, cx=0, e=2.0):
    cy, rx, ry = prof(z); s, c = math.sin(math.radians(a)), math.cos(math.radians(a)); f = lambda v: math.copysign(abs(v) ** (2/e), v) if abs(v) > 1e-9 else 0
    return (cx + (rx + out) * f(s), cy - (ry + out) * f(c), z)
def mm(S): S.U, S.y0, S.z0, S.sx, S.sz = .001, 0, 0, 1, 1
def wrap(S, name, prof, angs, rows, mats, IN, DK, ED, t=7, gap=4, e=2.0, hard=(), keel=(), ring=False, mirror=False, cx=0, width=1.1, dull=()):
    """Curved plate with real thickness. rows: (z, outset, [z shift per angle] or 0). hard rows and keel angle numbers are crisp and lit; the rest are soft or unlit facets."""
    P = S.part(name, mirror=mirror); n, m = len(rows), len(angs); O, I = [], []; R0, rows = rows, [(z, max(o) if isinstance(o, list) else o, d) for z, o, d in rows]
    for z, o, dz in R0:
        d = dz if dz else [0] * m; o = o if isinstance(o, list) else [o] * m
        O.append([at(prof, a, z + q, gap + t + p, cx, e) for a, q, p in zip(angs, d, o)]); I.append([at(prof, a, z + q, gap + min(p, 0), cx, e) for a, q, p in zip(angs, d, o)])
    keep = [0]
    for r in range(1, n-1):
        if rows[r][0] - rows[keep[-1]][0] > 10 and (n-1 - r < 2 or rows[-1][0] - rows[r][0] > 10): keep.append(r)
    keep.append(n-1); K = m if ring else m - 1
    if ring: keep = [0, n-1]  # nobody sees the lining of a closed ring
    def ccv(j): return 0 < j < n-1 and rows[j][1] < rows[j-1][1] + (rows[j+1][1] - rows[j-1][1]) * (rows[j][0] - rows[j-1][0]) / ((rows[j+1][0] - rows[j-1][0]) or 1) - .3
    for k in range(K):
        l = (k + 1) % m
        for j in range(n - 1):
            s = {q for q, r in ((3, j), (1, j+1)) if 0 < r < n-1 and r not in hard}; pl = {q for q, r in ((3, j), (1, j+1)) if ccv(r) or r in dull}
            for q, c in ((0, k), (2, l)):
                if c in keel or (not ring and c in (0, m-1)): continue
                pl.add(q)
            P.face([O[j][k], O[j+1][k], O[j+1][l], O[j][l]], mats[j], s, pl)
        for a, b in zip(keep, keep[1:]): P.face([I[a][k], I[a][l], I[b][l], I[b][k]], IN, {0,1,2,3})
        for r in (0, -1): P.face([O[r][k], O[r][l], I[r][l], I[r][k]], DK, {1,3})
    if not ring:
        for k in (0, -1): bridge(P, [r[k] for r in O], [I[j][k] for j in keep], mats[0])
    return P.done(ED, width, dull=(DK, IN))
# A cuisse closes round the thigh. Angles run from the inner front, round the outside, to the inner rear.
SLEEVE = [-60, -30, 0, 34, 72, 110, 150, 190, 228, 264]
TOP = [34, 12, 0, 0, 0, 0, 0, 2, 16, 42]  # upper edge drops on the inner side, clear of the crotch
def slim(o): return [o * f for f in (.6, 1, 1, 1, 1, 1, 1, .9, .5, .2)]  # bands thin out where the legs pass each other
def flare(o): return [o + f for f in (0, 0, 2, 7, 14, 8, 0, 8, 14, 7, 2, 0)]  # the fauld stands off over the tasset tops
def boss(S, name, o, u, v, outline, depth, inset, rise, side, face, ED, mirror=False, seat=6, apex=None):
    """Raised badge on a plate: outline in the plane of u and v, outward = u x v. apex adds a faceted point."""
    P = S.part(name, mirror=mirror); o, u, v = Vector(o), Vector(u).normalized(), Vector(v).normalized(); w = u.cross(v); n = len(outline)
    r = lambda k, d: [tuple(o + u*a*k + v*b*k + w*d) for a, b in outline]
    A = [r(1, -seat), r(1, depth), r(inset, depth + rise)]
    for j, m in ((0, side), (1, side if apex is None else face)):
        for i in range(n): l = (i+1) % n; P.face([A[j][i], A[j][l], A[j+1][l], A[j+1][i]], m, {1, 3} if n > 7 else ())
    P.face(A[0][::-1], side, (), range(n))
    if apex is None: P.face(A[2], face)
    else:
        q = tuple(o + w * apex)
        for i in range(n): P.face([A[2][i], A[2][(i+1) % n], q], face, {1, 2} if n > 7 else ())
    return P.done(ED, .9)
def padding(rgb, dark, seam):
    """Trousers in garment space with weights on Hips, Thigh and Shin. Openings are recessed 3 cm and closed, so no hidden lining is needed."""
    bm = bmesh.new(); W = {}; made = {}
    def V(p, w):
        k = tuple(round(c, 6) for c in p)
        if k not in made: made[k] = bm.verts.new(p); W[made[k]] = w
        return made[k]
    HA = RING[:7]; LA = [-90, -35, 8, 50, 90, 130, 172, 217]; e = 2.35; ends = []
    def f(*v, m=0):
        v = [x for i, x in enumerate(v) if x not in v[:i]]
        if len(v) > 2: bm.faces.new(v).material_index = m
    top = {}
    for k, sg in (('L', 1), ('R', -1)):
        rows = []
        for z in (-98, -55, 20, 88):
            r = []
            for a in HA:
                x, y, d = at(HIP, a, z, 0, 0, e); t = .42 * min(1, x / 90) if z > 60 else .08 * min(1, x / 90) if z > 0 else 0
                r.append(V((sg * x / 1000 if a % 180 else 0, y / 1000, -d / 1000), {'Hips': 1 - t, 'Thigh.' + k: t}))
            rows.append(r)
        for a, b in zip(rows, rows[1:]):
            for i in range(6): f(a[i], a[i+1], b[i+1], b[i])
        top[k] = rows[0]
        h = rows[-1]; H = {'Hips': 1.0}; Cf, X, Cr = V((0, -.112, -.128), H), V((0, .004, -.158), H), V((0, .110, -.128), H); L = []
        for fr, prof, z, w in ((TF, LEG, 172, (.12, .88, 0)), (TF, LEG, 250, (0, 1, 0)), (TF, LEG, 330, (0, 1, 0)), (TF, LEG, 392, (0, .86, .14)), (SF, SHIN, 0, (0, .5, .5)), (SF, SHIN, 42, (0, .1, .9)), (SF, SHIN, 98, (0, 0, 1))):
            r = []
            for a in LA:
                puff = (-7 if prof is SHIN and z == 0 else 1 if z in (392, 42) else 0) if 90 < a < 200 else 0  # a quilted roll behind the knee
                x, y, d = at(prof, a, z, puff, -2); r.append(V(tuple(fr[k] @ Vector((sg * x / 1000, y / 1000, -d / 1000))), {n: q for n, q in zip(('Hips', 'Thigh.' + k, 'Shin.' + k), w) if q}))
            L.append(r)
        a = L[0]; f(Cf, h[0], a[1]); f(h[6], Cr, a[7]); f(X, Cf, a[1], a[0]); f(Cr, X, a[0], a[7])
        for i in range(6): f(h[i], h[i+1], a[i+2], a[i+1])
        for p, q in zip(L, L[1:]):
            for i in range(8): j = (i+1) % 8; f(p[i], p[j], q[j], q[i], m=2 * (i % 2))
        ends.append((L[-1], .030))
    ends.append((top['L'] + top['R'][-2:0:-1], -.030)); outer = len(bm.faces)
    for loop, dz in ends:
        c = sum((v.co for v in loop), Vector()) / len(loop); w = W[loop[0]] if dz > 0 else {'Hips': 1.0}
        a = [bm.verts.new(c + (v.co - c) * .94) for v in loop]; b = [bm.verts.new(c + (v.co - c) * .90 + Vector((0, 0, dz))) for v in loop]
        for v in a + b: W[v] = w
        for i in range(len(loop)):
            j = (i+1) % len(loop)
            for p, q in ((loop, a), (a, b)): bm.faces.new((p[i], p[j], q[j], q[i])).material_index = 1
        bm.faces.new(b).material_index = 1
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bmesh.ops.triangulate(bm, faces=bm.faces, quad_method='BEAUTY'); bm.normal_update()
    if bm.calc_volume(signed=True) < 0: bmesh.ops.reverse_faces(bm, faces=bm.faces)
    bm.verts.index_update(); me = bpy.data.meshes.new('Padding'); wt = [W[v] for v in bm.verts]
    for q in bm.faces: q.smooth = False
    bm.to_mesh(me); bm.free(); ob = bpy.data.objects.new('Padding', me); bpy.context.scene.collection.objects.link(ob)
    for m in (rgb, dark, seam): me.materials.append(bpy.data.materials[m])
    return ob, wt
BONE = {'Belt': 'Hips', 'Fauld': 'Hips', 'Belt badge': 'Hips', 'Tasset': 'Thigh', 'Tasset boss': 'Thigh', 'Cuisse': 'Thigh', 'Thigh plate': 'Thigh', 'Rear cuisse': 'Thigh'}
def finish(S, pad):
    """Bake every part into garment space (origin: Hips bone head), skin it and export with the five leg bones."""
    ob, wt = padding(*pad); parts = [(ob, wt)]; plan = {}
    for o in S.obs:
        b = BONE.get(o.name, 'Shin'); name = o.name
        if b == 'Hips': parts.append((o, b)); plan[name] = b; continue
        r = o.copy(); r.data = flip(o.data); bpy.context.scene.collection.objects.link(r)
        for q, k in ((o, 'L'), (r, 'R')):
            q.name = q.data.name = f'{name} {k}'; fr = (TF if b == 'Thigh' else SF)[k]; me = q.data; N = [fr.to_3x3() @ c.vector for c in me.corner_normals]
            me.transform(fr); me.normals_split_custom_set([tuple(c) for c in N]); parts.append((q, f'{b}.{k}')); plan[q.name] = f'{b}.{k}'
    arm = bpy.data.armatures.new('Leg bones'); rig = bpy.data.objects.new('Greaves rig', arm); bpy.context.scene.collection.objects.link(rig); bpy.context.view_layer.objects.active = rig; bpy.ops.object.mode_set(mode='EDIT')
    for n in ('Hips', 'Thigh.L', 'Thigh.R', 'Shin.L', 'Shin.R'):
        d = RIG['bones'][n]; e = arm.edit_bones.new(n); e.head = (0, 0, 0); e.tail = (0, d['length'], 0); e.matrix = Matrix(d['matrix'])
        if n != 'Hips': e.parent = arm.edit_bones[d['parent']]
    bpy.ops.object.mode_set(mode='OBJECT')
    for o, w in parts:
        for n in (sorted({x for d in w for x in d}) if isinstance(w, list) else [w]): o.vertex_groups.new(name=n)
        if isinstance(w, list):
            for i, d in enumerate(w):
                for n, q in d.items():
                    if q > 0: o.vertex_groups[n].add([i], q, 'REPLACE')
        else: o.vertex_groups[w].add(range(len(o.data.vertices)), 1, 'REPLACE')
        o.parent = rig; o.modifiers.new('Rig', 'ARMATURE').object = rig
    bpy.ops.object.select_all(action='SELECT'); bpy.ops.wm.save_as_mainfile(filepath=str(S.out / f'{S.tag}.blend'), compress=True)
    bpy.ops.export_scene.gltf(filepath=str(S.out / f'{S.tag}.glb'), use_selection=True, export_apply=False, export_format='GLB', export_skins=True, export_animations=False, export_yup=True)
    for p in S.out.glob('*.blend1'): p.unlink()
    (S.out / 'bones.json').write_text(json.dumps(plan, indent=1))
