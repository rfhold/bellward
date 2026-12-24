"""J05 adamant helmet. Coordinates are concept pixels: x = half width from the
centre line, y = side-view column (front is small), z = row (down is large)."""
import bpy, bmesh, pathlib
from mathutils import Vector
from mathutils.bvhtree import BVHTree

OUT = pathlib.Path(__file__).resolve().parent
U = .000455                 # metres per concept pixel
Y0, Z0 = 540, 560           # helmet origin in concept pixels
RECESS = Vector((-14, 18, 0))
PLUM, EDGE, DARK, GEM_HI, GEM_LO, GEM_EDGE, HEM, GROOVE = range(8)

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
bm = bmesh.new()
sharp = bm.edges.layers.float.new('bevel_weight_edge')
made, creased = {}, set()

def planar(ob):
    """Triangulate without slivers while every panel keeps its own shading normal."""
    me = ob.data; N = [tuple(c.vector) for c in me.corner_normals]
    b = bmesh.new(); b.from_mesh(me); b.faces.ensure_lookup_table(); src = b.faces.layers.int.new('src'); keep = {}
    for f in b.faces:
        f[src] = f.index
        for l in f.loops: keep[f.index, l.vert.index] = N[l.index]
    bmesh.ops.triangulate(b, faces=[f for f in b.faces if len(f.verts) > 3], quad_method='BEAUTY', ngon_method='BEAUTY')
    b.verts.index_update(); b.faces.ensure_lookup_table()
    out = [keep[f[src], l.vert.index] for f in b.faces for l in f.loops]
    b.faces.layers.int.remove(src); b.to_mesh(me); b.free(); me.normals_split_custom_set(out)

def vert(p, side):
    x = p[0] * side
    k = (round(x, 3), round(p[1], 3), round(p[2], 3))
    if k not in made:
        made[k] = bm.verts.new((x * U, (p[1] - Y0) * U, (Z0 - p[2]) * U))
    return made[k]

def face(pts, mat=PLUM, smooth=()):
    """Add the panel and its mirror. `smooth` lists edge numbers left unbevelled."""
    for side in (1, -1):
        vs = []
        for p in pts:
            v = vert(p, side)
            if v not in vs: vs.append(v)
        if len(vs) < 3: continue
        f = bm.faces.new(vs); f.material_index = mat; f.smooth = True
        for i, p in enumerate(pts):
            a, c = vert(p, side), vert(pts[(i + 1) % len(pts)], side)
            if a is c or i in smooth: continue
            creased.add(frozenset((a, c)))

def grid(A, B, mat=PLUM, rows=True):
    """Bridge two matching columns; interior rungs stay smooth when rows is set."""
    n = len(A) - 1
    for i in range(n):
        s = set()
        if rows and i > 0: s.add(3)
        if rows and i < n - 1: s.add(1)
        face([A[i], A[i + 1], B[i + 1], B[i]], mat, s)

def lerp(a, c, t): return tuple(p + (q - p) * t for p, q in zip(a, c))
def spline(P, ts):
    """Catmull-Rom through P, sampled at fractional knot numbers."""
    r = []
    for t in ts:
        i = min(int(t), len(P) - 2); u = t - i
        a, b, c, d = P[max(i - 1, 0)], P[i], P[i + 1], P[min(i + 2, len(P) - 1)]
        r.append(tuple(.5 * (2*q + (s-p)*u + (2*p-5*q+4*s-w)*u*u + (3*q-p-3*s+w)*u**3)
                       for p, q, s, w in zip(a, b, c, d)))
    return r
def rec(p): return tuple(Vector(p) + RECESS)
def inn(p, dz=0):
    x, y, z = p
    return (x * .915, 560 + (y - 560) * (.895 if y < 560 else .92), z + max(0, 450 - z) * .13 + dz)
def inner(*P): return [inn(p) for p in P]

# --- crown -----------------------------------------------------------------
A = (0, 583, 43)
C = (92, 525, 151)
R = (206, 533, 219)
S = (287, 540, 299)
P = (247, 447, 327)
B = (180, 795, 363)
Q = lerp(S, B, .5)
Bc = [A, (0, 665, 140), (0, 765, 217), (0, 857, 322)]
Aq = [A, lerp(A, Q, .32), lerp(A, Q, .64), Q]
# --- gem -------------------------------------------------------------------
Gt, Gs, Gb, Gp = (0, 297, 187), (73, 230, 378), (0, 157, 530), (0, 140, 354)
D = lerp(Gt, Gs, .63)
# --- band and brow ---------------------------------------------------------
L0, L1, Lc = (54, 217, 511), (232, 413, 456), (0, 163, 562)
T = (277, 480, 471)
N = (290, 540, 431)
F = (317, 572, 493)
G = (185, 795, 519)
H = (0, 880, 527)
E0, E1, Ec = (37, 181, 573), (255, 424, 507), (0, 150, 595)
# --- skirt columns, nine rows each -----------------------------------------
K0, K1, K2, K3 = E1, (229, 390, 648), (187, 330, 690), (150, 268, 883)
K = [K0, lerp(K0, K1, .5), K1, lerp(K1, K2, .5), K2] + [lerp(K2, K3, t) for t in (.25, .5, .75)] + [K3]
ROW = [i / 2 for i in range(9)]
M = spline([F, (296, 520, 552), (291, 498, 645), (302, 507, 718), (318, 527, 769)], ROW)
Gc = spline([G, (184, 768, 590), (187, 748, 675), (205, 742, 755), (232, 750, 825)], ROW)
Hc = spline([H, (0, 860, 600), (0, 845, 690), (0, 852, 780), (0, 880, 876)], ROW)
# --- groove floor and mask edge --------------------------------------------
Kf = [rec(p) for p in K]
Kf[8] = (Kf[8][0], Kf[8][1], 868)
X2, Xm, Xn, X3 = (219, 388, 574), (211, 378, 637), (157, 296, 692), (107, 227, 903)
Xe = [X2, Xm, lerp(Xm, Xn, .5), Xn] + [lerp(Xn, X3, t) for t in (.25, .5, .75)] + [X3]
Xf = [(222, 426, 517)] + [rec(p) for p in Xe]
Xf[1] = (206, 407, 562)
Xf[8] = (Xf[8][0], Xf[8][1], 886)
X0, X1, CH = (0, 139, 670), (36, 171, 645), (0, 139, 981)
X0r, X1r = (0, 172, 654), (43, 206, 629)
E0r, Ecr = (31, 214, 570), (0, 182, 592)

# outer shell
face([Gt, D, Gp], GEM_HI, (1,)); face([D, Gs, Gp], GEM_HI, (2,)); face([Gs, Gb, Gp], GEM_LO)
face([A, C, D, Gt]); face([C, P, Gs, D]); face([C, R, S, P])
face([Gs, P, L1, L0]); face([Gs, L0, Lc, Gb])
face([S, N, T, L1, P])
face([Lc, L0, E0, Ec]); face([L0, L1, E1, E0]); face([L1, T, E1]); face([N, F, E1, T])
face([A, Aq[1], C], PLUM, {1}); face([C, Aq[1], Aq[2], R], PLUM, {0, 2}); face([R, Aq[2], Q, S], PLUM, {0})
for i in range(2): face([Aq[i], Bc[i], Bc[i+1], Aq[i+1]], PLUM, {0, 2} if i else {2})
face([Aq[2], Bc[2], Bc[3], B, Q], PLUM, {0})
face([S, Q, B, G, N], PLUM, {3}); face([N, G, F], PLUM, {0}); face([B, Bc[3], H, G])
grid(K, M); grid(M, Gc); grid(Gc, Hc)
face([X0, X1, X2] + Xe[1:] + [CH])
# lip underside, groove and mask bevel
face([Ec, E0, E0r, Ecr], DARK); face([E0, E1, Kf[0], Xf[0], E0r], DARK)
face([X0, X0r, X1r, X1]); face([X1, X1r, Xf[1], X2])
grid(K, Kf, DARK, False); grid(Kf, Xf, GROOVE, False); grid(Xf[1:], Xe, DARK, False)

# inner shell
Ki, Xi = [inn(p) for p in K], [inn(Xf[0])] + [inn(p) for p in Xe]
drop = lambda c, d: [inn(p, d * (i / 8) ** 2) for i, p in enumerate(c)]
Ki, Mi, Gi, Hi = drop(K, 6), drop(M, 18), drop(Gc, 16), drop(Hc, 6)
Ki[0] = inn(K0)
CHi, X0i, X1i = inn(CH, -40), (0, 187, 652), (43, 220, 627)
E0i, Eci = (31, 232, 566), (0, 200, 588)
Xi[1] = (190, 420, 561)
Xi[8] = (Xi[8][0], Xi[8][1], 900)
i_ = inner
face(i_(Gt, D, Gs, Gb), DARK)
for q in ([A, C, D, Gt], [C, P, Gs, D], [C, R, S, P], [Gs, P, L1, L0], [Gs, L0, Lc, Gb], [S, N, T, L1, P],
          [L1, T, E1], [N, F, E1, T], [A, Aq[1], C], [C, Aq[1], Aq[2], R], [R, Aq[2], Q, S],
          [Aq[0], Bc[1], Aq[1]], [Aq[1], Bc[1], Bc[2], Aq[2]], [Aq[2], Bc[2], Bc[3], B, Q],
          [S, Q, B, G, N], [N, G, F], [B, Bc[3], H, G]):
    face(i_(*q), DARK)
Lci, L0i, L1i = i_(Lc, L0, L1)
face([Lci, L0i, E0i, Eci], DARK); face([L0i, L1i, Ki[0], Xi[0], E0i], DARK)
grid(Ki, Mi, DARK); grid(Mi, Gi, DARK); grid(Gi, Hi, DARK); grid(Ki, Xi, DARK)
face([X0i, X1i] + Xi[1:] + [CHi], DARK)

# rims: eye opening and hem
face([Ecr, E0r, E0i, Eci], DARK); face([E0r, Xf[0], Xi[0], E0i], DARK)
face([Xf[0], Xf[1], Xi[1], Xi[0]], DARK)
face([Xf[1], X1r, X1i, Xi[1]], DARK); face([X1r, X0r, X0i, X1i], DARK)
face([X3, CH, CHi, Xi[8]])
face([K3, Kf[8], Xf[8], X3, Xi[8], Ki[8]], DARK)
for a, c, d, e in ((K, M, Mi, Ki), (M, Gc, Gi, Mi), (Gc, Hc, Hi, Gi)): face([a[8], c[8], d[8], e[8]], HEM)

bm.normal_update()
bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
if max(bm.faces, key=lambda f: f.calc_center_median().z).normal.z < 0:
    bmesh.ops.reverse_faces(bm, faces=bm.faces)
for e in bm.edges:
    if frozenset(e.verts) in creased:
        e.smooth = False
        if any(f.material_index not in (DARK, GROOVE) for f in e.link_faces) and e.calc_face_angle(0) > .06:
            e[sharp] = 1
print('BASE verts', len(bm.verts), 'faces', len(bm.faces), 'open', sum(not e.is_manifold for e in bm.edges))
me = bpy.data.meshes.new('J05 helmet'); bm.to_mesh(me); bm.free()
ob = bpy.data.objects.new('J05 Adamant Helmet', me); scene.collection.objects.link(ob)
def srgb(c): return tuple(((v/255 + .055)/1.055)**2.4 for v in c) + (1,)
for name, col, rough in (('Adamant plum', (112, 86, 118), .72), ('Adamant edge', (146, 115, 153), .6),
                         ('Adamant shadow', (40, 30, 45), .85), ('Gem light', (205, 172, 226), .42),
                         ('Gem deep', (166, 126, 194), .42), ('Gem edge', (226, 204, 240), .4),
                         ('Adamant hem', (74, 57, 77), .8),
                         ('Adamant groove', (62, 47, 66), .8)):
    m = bpy.data.materials.new(name); m.use_nodes = True; m.diffuse_color = srgb(col)
    s = m.node_tree.nodes['Principled BSDF']
    s.inputs['Base Color'].default_value = srgb(col); s.inputs['Roughness'].default_value = rough
    s.inputs['Metallic'].default_value = 0
    me.materials.append(m)
bv = ob.modifiers.new('Cut edges', 'BEVEL')
bv.limit_method = 'WEIGHT'; bv.width = 2.2 * U; bv.segments = 1; bv.material = EDGE
bv.mark_sharp = True; bv.use_clamp_overlap = True; bv.offset_type = 'OFFSET'

bpy.context.view_layer.objects.active = ob; ob.select_set(True)
bpy.ops.object.modifier_apply(modifier=bv.name)
gem = {GEM_HI, GEM_LO}
b2 = bmesh.new(); b2.from_mesh(ob.data)
for f in [f for f in b2.faces if f.material_index == EDGE]:
    near = [n.material_index for e in f.edges for n in e.link_faces if n is not f]
    if sum(m in gem for m in near) >= 2: f.material_index = GEM_EDGE
bmesh.ops.dissolve_degenerate(b2, edges=b2.edges, dist=2e-5)
flat = [f for f in b2.faces if all(not e.smooth for e in f.edges)]
for f in flat: f.smooth = False
b2.to_mesh(ob.data); b2.free(); planar(ob)
bpy.ops.wm.save_as_mainfile(filepath=str(OUT / 'J05.blend'))
(OUT / 'J05.blend1').unlink(missing_ok=True)
bpy.ops.export_scene.gltf(filepath=str(OUT / 'J05.glb'), use_selection=True, export_apply=True, export_format='GLB')
print('EXPORTED')
