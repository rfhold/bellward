"""H02 ironbound shield. Frame: pixels, 920 tall. Side planks lean back, as the bends in the icon band and the fit crop show."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/shields"))
from lib import *

I = Item('H02', .78/920, (0, 626, 604))
wood = [I.mat('Plank', (118, 76, 59), .85), I.mat('Plank warm', (122, 79, 61), .85), I.mat('Plank deep', (116, 74, 58), .85)]
edge, side, gap = I.mat('Plank edge', (152, 102, 76), .8), I.mat('Plank side', (110, 70, 53), .85), I.mat('Plank gap', (58, 38, 31), .9)
iron, hi, stud = I.mat('Iron', (98, 97, 97), .7), I.mat('Iron edge', (138, 137, 136), .6), I.mat('Iron stud', (142, 140, 139), .55)
leather, mount = I.mat('Strap leather', (128, 82, 70), .85), I.mat('Strap mount', (80, 62, 62), .8)
K = 920/478
J = (-126, 135)
T = 62
def front(x): return 500 + .2*max(0, J[0]-x, x-J[1])
fx = lambda p: ((p[0]-709.5)*K, (p[1]-8)*K)
PL = [[(517, 45), (521, 35), (535, 24), (624, 9), (631, 13), (639, 26), (639, 468), (633, 480), (626, 484), (545, 478), (528, 467), (517, 447)],
      [(650, 24), (658, 12), (664, 8), (764, 8), (768, 12), (775, 24), (775, 466), (768, 480), (762, 485), (664, 486), (657, 481), (650, 468)],
      [(786, 26), (793, 12), (800, 10), (882, 19), (896, 28), (903, 42), (903, 450), (895, 468), (880, 479), (802, 484), (794, 480), (786, 466)]]
P = I.part('Planks')
for i, pl in enumerate(PL):
    o = [fx(p) for p in pl]
    ring = lambda d, dy: [(x, front(x)+dy, z) for x, z in inset(o, d)]
    inner = [None]*12
    for e in ((5,), (5, 11), (11,))[i]: inner[e] = gap
    P.loft([ring(16, T), ring(0, T-13), ring(0, 17), ring(17, 0)], [side, side, edge], (side, wood[i]), colmat=None)
    for f in P.bm.faces:
        if f.material_index != P.slot(side) or len(f.verts) != 4: continue
        n = f.calc_center_median(); xs = [v.co.x for v in f.verts]
        if max(xs)-min(xs) < 1e-5 and any(abs(n.x/I.u - j) < 14 for j in J): f.material_index = P.slot(gap)

D = I.part('Joint strips')
for j in J:
    box = [[(j+a, y, z) for a, z in ((-18, 34), (18, 34), (18, 892), (-18, 892))] for y in (front(j)+24, front(j)+42)]
    D.loft(box, gap, (gap, gap))

B = I.part('Iron band')
z0, z1 = 321, 437
f = front
plan = [((-393, f(-393)+44), (-362, f(-393)+44)), ((-393, f(-393)-6), (-362, f(-362)+5)), ((-383, f(-383)-16), (-358, f(-358)+5)),
        ((J[0], 484), (J[0], 505)), ((J[1], 484), (J[1], 505)),
        ((383, f(383)-16), (358, f(358)+5)), ((393, f(393)-6), (362, f(362)+5)), ((393, f(393)+44), (362, f(393)+44))]
rings = []
for o, n in plan:
    d = math.dist(o, n); m = lerp(o, n, 7/d)
    rings.append([(*n, z1), (*n, z0), (*m, z0), (*o, z0+7), (*o, z1-7), (*m, z1)])
B.loft(rings, iron, (iron, iron), colmat=[None, None, hi, None, None, None])
V = I.part('Band rivets')
for x in (572, 711, 848):
    X = (x-709.5)*K; V.rivet((X, 377), front(X)-15, 24, stud, 8, h=20)
straps(I, back_of(P), leather, mount, (310, 604), 232, 84, grip_y=616, arm_y=646, bw=70, bh=140, gh=58, gt=30, sag=2)
I.save('H02 Ironbound Shield')
