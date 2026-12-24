"""H01 oak buckler. Frame: pixels from the shield centre (radius 460); front layout from the icon, depth from the side view."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/shields"))
from lib import *

I = Item('H01', .55/920, (0, 584, 132))
iron, hi, dark = I.mat('Iron', (106, 103, 100), .7), I.mat('Iron edge', (150, 145, 144), .6), I.mat('Iron dark', (78, 72, 70), .75)
stud, lip = I.mat('Iron stud', (152, 147, 143), .55), I.mat('Iron shadow', (58, 53, 53), .85)
oak = [I.mat('Oak', (144, 97, 62), .85), I.mat('Oak light', (154, 106, 69), .85), I.mat('Oak deep', (133, 88, 56), .85)]
groove = I.mat('Oak groove', (74, 47, 32), .9)
leather, mount = I.mat('Strap leather', (120, 76, 60), .85), I.mat('Strap mount', (92, 64, 58), .8)
K = 460/240

N = 28
OUT = [(460*math.cos(t*math.tau/N), 460*math.sin(t*math.tau/N)) for t in range(N)]
R = I.part('Rim')
R.sweep(OUT, [(92, 622), (12, 610), (0, 598), (0, 536), (12, 520), (16, 518), (90, 508), (95, 509), (100, 522), (100, 612)],
        [iron, iron, iron, iron, hi, iron, hi, lip, lip, iron])

dome = lambda x, z: 474 + 46*(math.hypot(x, z)/365)**2
half = lambda z: math.sqrt(max(372**2 - z*z, 0))
T = 14
# plank joints: height at the left and right rim, slightly uneven as in the icon
cuts = [(-364, -364), (-283, -276), (-172, -169), (-62, -58), (77, 82), (215, 205), (308, 302), (364, 364)]
P = I.part('Oak planks')
for i, (a, b) in enumerate(zip(cuts, cuts[1:])):
    rings, c, lift = [], 5, (0, -2, 1, 0, -2, 1, 0)[i]
    for k in range(6):
        u = -1 + k/2.5
        def pt(s, d, back=False):
            e = b if s else a; sg = -1 if s else 1
            z = e[0] + (e[1]-e[0])*(u+1)/2 + sg*(d + .5); x = u*half(z)
            return (x, dome(x, z) + (T if back else lift), z)
        q = [pt(0, c), pt(0, 0), pt(0, 0, True), pt(1, 0, True), pt(1, 0), pt(1, c)]
        q[1] = (q[1][0], q[1][1]+c+1, q[1][2]); q[4] = (q[4][0], q[4][1]+c+1, q[4][2])
        rings.append(q)
    w = oak[(0, 2, 1, 0, 1, 2, 0)[i]]
    P.loft(rings, w, (w, w), colmat=[groove, groove, None, groove, groove, None])

B = I.part('Iron band')
rings = []
for k in range(9):
    z = -364 + 91*k; a, b = -77, 81; y = lambda x: dome(x, z) + (9 if k in (0, 8) else 0)
    rings.append([(a+7, y(0)-15, z), (b-7, y(0)-15, z), (b, y(b)-7, z), (b, dome(b, z)+5, z), (a, dome(a, z)+5, z), (a, y(a)-7, z)])
B.loft(rings, dark, (dark, dark), colmat=[None, hi, None, None, None, hi])

S = I.part('Boss')
S.lathe((2, -2), [(98, 484), (98, 456), (90, 446), (63, 437), (59, 426), (47, 408), (29, 394), (11, 387)], 12,
        [dark, hi, dark, stud, stud, stud, stud], smooth=(4, 5, 6))

V = I.part('Rim rivets')
for x, z, r in ((248, 28, 23), (112, 70, 22), (55, 137, 16), (27, 240, 22), (62, 350, 16), (112, 408, 22), (248, 452, 23),
                (376, 408, 17), (432, 345, 16), (460, 240, 21), (438, 140, 16), (379, 68, 23)):
    X, Z = (x-245)*K, (z-240)*K; d = math.hypot(X, Z)
    V.rivet((X*409/d, Z*409/d), 513, r, stud, 6, h=r*.85)
straps(I, back_of(P), leather, mount, (-130, 132), 206, 74, grip_y=569, arm_y=622, bw=60, bh=112, gh=60, gt=32)
I.save('H01 Oak Buckler')
