"""H06 shell shield: the back shell of one great crab, front edge up, with leather straps behind. Frame as H05."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/shields'))
from lib import *
from mathutils.bvhtree import BVHTree
from mathutils.geometry import delaunay_2d_cdt

I = Item('H06', .64/910, (0, 562, 588))
top, mid, rimc, deep = I.mat('Shell', (132, 72, 55), .85), I.mat('Shell light', (150, 90, 68), .85), I.mat('Shell edge', (172, 122, 92), .87), I.mat('Shell groove', (98, 55, 45), .9)
pale, paled = I.mat('Shell inside', (190, 170, 138), .9), I.mat('Shell inside shade', (160, 138, 108), .92)
lime, hole = I.mat('Barnacle', (186, 176, 156), .92), I.mat('Barnacle hole', (88, 76, 66), .95)
leather, mount = I.mat('Strap leather', (112, 74, 58), .85), I.mat('Strap mount', (78, 54, 45), .85)
CZ = 440
# right half, front to rear: brow, eye notch, five blunt teeth, then one smooth line to the narrow rear edge
RIM = [(0, 146), (52, 140), (92, 158), (104, 204), (142, 206), (190, 144), (222, 154), (240, 184), (300, 180), (318, 218), (376, 222), (390, 264), (442, 278), (448, 322), (494, 346), (478, 408), (430, 500), (356, 602), (262, 692), (160, 744), (0, 752)]
# the smooth line under the teeth
EVEN = [(0, 200), (100, 206), (190, 212), (270, 230), (345, 266), (408, 314), (446, 366), (452, 418), (420, 500), (350, 596), (258, 684), (158, 736), (0, 744)]

tall = lambda z: CZ + (z - CZ)*(1.30 if z > CZ else 1.10)
RIM, EVEN = ([(x, tall(z)) for x, z in L] for L in (RIM, EVEN))

def reach(x, z):
    """Share of the way from the centre to the smooth line."""
    x = abs(x); dz = z - CZ
    for (a, b), (c, d) in zip(EVEN, EVEN[1:]):
        b, d = b - CZ, d - CZ; k = a*d - c*b
        s, t = (x*d - c*dz)/k, (a*dz - x*b)/k
        if s >= -1e-9 and t >= -1e-9: return s + t
dome = lambda t: 436 + 120*t**2.5
def on(p, t):
    """Point of the ring t that lies on the ray through p."""
    k = t/reach(*p); return p[0]*k, CZ + (p[1] - CZ)*k
def mirror(L): return L + [(-x, *r) for x, *r in L[-2:0:-1]]
RIDGE = .93
def ring(t, dy=0): return mirror([(x, dome(t) + dy, z) for x, z in (on(p, t) for p in RIM)])
def rim(k=1, dy=0):
    """Outer edge on the slope of the shell, so teeth and notches stay flat."""
    r = []
    for x, z in RIM:
        a = on((x, z), RIDGE); r.append((x*k, dome(RIDGE) + .62*math.dist(a, (x, z)) + dy, CZ + (z - CZ)*k))
    return mirror(r)

P = I.part('Shell'); INNER = .80
B = [ring(t, 22) for t in (.06, .42, .74, .90)] + [rim(.972, 13)]; F = [rim(), ring(RIDGE), ring(INNER)]; N = len(F[0]); H = len(RIM)
V = [[P.v(p) for p in r] for r in B + F]
for i in range(len(V) - 1):
    for j in range(N):
        k = (j + 1) % N; a = min(j, N - 1 - j)
        m = paled if i in (0, 3) else pale if i < 4 else rimc if i < 6 else mid
        if i == 5 and a in (2, 3, 4): m = deep
        P.f([V[i][j], V[i][k], V[i + 1][k], V[i + 1][j]], m, i > 5 or i < 4)
P.f(V[0][::-1], paled)

# plates of the right half and the grooves between them; lift is height over the dome, floor points lie in a groove
FLOOR = -9
PTS = dict(c5=(276, 296, 0), c4=(226, 332, FLOOR), c3=(172, 374, FLOOR), c2=(128, 428, FLOOR), g1=(110, 496, FLOOR), g2=(116, 580, FLOOR), g3=(146, 672, 0),
           u4=(212, 310, 8), u3=(152, 354, 14), u2=(104, 414, 16), a1=(84, 494, 15), a2=(92, 584, 11),
           d4=(240, 352, 7), d3=(194, 392, 11), d2=(152, 440, 12), b1=(136, 500, 12), b2=(139, 576, 9),
           s1=(0, 296, 30), s2=(88, 290, 26), m1=(0, 430, 32), k1=(0, 600, 24), n1=(262, 440, 24), n2=(226, 590, 18))
LINES = ['c5 c4 c3 c2 g1 g2 g3', 'c5 u4 u3 u2 a1 a2 g3', 'c5 d4 d3 d2 b1 b2 g3']
names = list(PTS); edge = V[7][:H]; R7 = F[2][:H]
xz = [(p[0], p[2]) for p in R7] + [PTS[n][:2] for n in names]; ix = {n: H + i for i, n in enumerate(names)}
axis = [ix[n] for n in ('k1', 'm1', 's1')]   # from rear to front along the middle
E = [(ix[a], ix[b]) for L in LINES for a, b in zip(L.split(), L.split()[1:])]
q = delaunay_2d_cdt([Vector(p) for p in xz], E, [list(range(H)) + axis], 1, 1e-6); org = [o[0] for o in q[3]]; assert len(q[0]) == len(xz), 'lines cross'
low = {ix[n] for n in names if PTS[n][2] == FLOOR}
right = list(edge); left = [V[7][-i % N] for i in range(H)]
for n in names:
    x, z, l = PTS[n]; y = dome(reach(x, z)) - l; v = P.v((x, y, z)); right.append(v); left.append(v if x == 0 else P.v((-x, y, z)))
for f in q[2]:
    f = [org[i] for i in f]; groove = bool(low & set(f)); m = deep if groove else top
    P.f([right[i] for i in f], m, not groove); P.f([left[i] for i in f][::-1], m, not groove)

back = back_of(P); tree = BVHTree.FromBMesh(P.bm)
def face(x, z): return tree.ray_cast(I.world((x, -3000, z)), Vector((0, 1, 0)))[0].y / I.u + I.o[1]
Q = I.part('Barnacles')
for x, z, r, a in ((-296, 520, 25, .3), (-252, 566, 18, 1.1), (-318, 474, 15, .7), (322, 366, 17, .2)):
    y = face(x, z); Q.lathe((x, z), [(r * 1.3, y + 7), (r, y - r * .35), (r * .55, y - r * .75)], 6, [lime, lime, hole], a)
# old claw marks across one side plate
K = I.part('Scratches')
for L in ([(206, 440), (252, 486), (286, 546)], [(246, 426), (292, 470), (322, 520)]):
    R = []
    for i, (x, z) in enumerate(L):
        w = (2, 5.5, 2)[i]; a, b = L[max(i - 1, 0)], L[min(i + 1, 2)]; l = math.dist(a, b); nx, nz = -(b[1] - a[1])/l*w, (b[0] - a[0])/l*w
        R.append([(x + nx, face(x + nx, z + nz) - 2.5, z + nz), (x - nx, face(x - nx, z - nz) - 2.5, z - nz), (x - nx, face(x, z) + 8, z - nz), (x + nx, face(x, z) + 8, z + nz)])
    K.loft(R, mid, (mid, mid))
straps(I, back, leather, mount, (330, 588), 190, 68, grip_y=549, arm_y=604)
I.save('H06 Shell Shield')
