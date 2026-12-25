"""Ancient tree: twisted trunk on buttress roots with a hollow, few heavy limbs, crown in flat masses."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *
R = random.Random(71)
t = Thing('ancient-tree', {'Old bark': (104, 82, 68), 'Old bark light': (130, 104, 84), 'Old bark dark': (74, 58, 52), 'Hollow': (38, 30, 32), 'Dead wood': (158, 142, 124), 'Dead wood dark': (120, 106, 96), 'Heart wood': (188, 138, 92), 'Heart wood ring': (150, 102, 68),
                           'leaf crown': (46, 82, 80), 'leaf crown light': (66, 106, 94), 'leaf crown dark': (32, 60, 66)})
N = 15; CUT = .62
# height, radius, depth of the lobes, shift of the axis
ROWS = [(-.15, 1.30, .46, (0, 0)), (.12, 1.22, .44, (0, 0)), (.38, .99, .27, (0, 0)), (CUT, .88, .17, (.01, 0)), (1.05, .74, .19, (.03, .02)), (1.75, .67, .15, (.02, .06)), (2.5, .62, .15, (-.06, .10)), (3.2, .62, .17, (-.12, .06)), (3.75, .70, .22, (-.10, .0)), (4.10, .56, .20, (-.08, 0))]
rough = [[R.uniform(-.035, .035) for _ in range(N)] for _ in ROWS]
tall = [1.12, .74, 1.22, .86, 1.0]
warp = lambda a: a + .26 * math.sin(a + 1) + .13 * math.sin(2 * a)   # roots at unequal angles


def section(i):
    z, r, lobe, (x, y) = ROWS[i]; twist = max(z, 0) * .20; P = []
    for k in range(N):
        a = warp(k * math.tau / N) + twist; q = r * (1 + lobe * (tall[k // 3] if i < 4 else 1) * (1.15 if k % 3 == 0 else -.55) + rough[i][k])
        P.append(vec(x, y, z) + ring(a, q))
    return P


rings = [section(i) for i in range(len(ROWS))]
# The hollow: the wall between two roots pushed in toward the middle.
DOOR = 10
for i, deep in ((3, .72), (4, .42), (5, .46)):
    c = vec(*ROWS[i][3], ROWS[i][0])
    for k in (DOOR, DOOR + 1): rings[i][k] = c + (rings[i][k] - c) * deep


def bark(i, k):
    if k == DOOR and 2 <= i <= 5: return 'Hollow'
    if k in (DOOR - 1, DOOR + 1) and 2 <= i <= 5: return 'Old bark dark'
    return ('Old bark light', 'Old bark dark', 'Old bark')[(k + (i > 5)) % 3]


def cutface(P, m=('Heart wood', 'Heart wood ring')):
    """Sawn face with year rings: the faces from outline P to its middle."""
    c = sum(P, Vector()) / len(P); far = sum((p - c).length for p in P) / len(P)
    L = [[c + (p - c) * s * (1 + (far / (p - c).length - 1) * min(1, (1 - s) * 1.3)) for p in P] for s in (1, .90, .74, .68, .44, .38, .14)]; F = []
    for i, (a, b) in enumerate(zip(L, L[1:])): F += [([a[k], a[(k + 1) % len(P)], b[(k + 1) % len(P)], b[k]], 'Old bark dark' if i == 0 else m[i % 2 == 0]) for k in range(len(P))]
    return F + [(L[-1], m[1])]


stand = lambda a, b, off=0: [([rings[i][k], rings[i][(k + 1) % N], rings[i + 1][(k + 1) % N], rings[i + 1][k]], bark(i, k)) for i in range(a, b) for k in range(N)]
last = len(ROWS) - 1
t.add('full/trunk', [Solid(stand(0, last) + [(rings[0][::-1], 'Old bark dark'), (rings[last], 'Old bark dark')])])
t.add('stump/stump', [Solid(stand(0, 3) + [(rings[0][::-1], 'Old bark dark')] + cutface(rings[3]))])
trunk = [Solid(stand(3, last) + [(P[::-1], m) for P, m in cutface(rings[3])] + [(rings[last], 'Old bark dark')])]

roots = []
for k in range(5):   # surface roots run on from the buttresses
    a = warp(k * math.tau / 5); r = 1.25 * tall[k]; b = a + R.uniform(-.25, .25)
    roots.append(tube([ring(a, r * .45, .34), ring(a, r * 1.22, .14), ring(b, r * 1.6, .03), ring(b + R.uniform(-.15, .15), r * 2.0, -.10)], [.24, .19, .12, .05], lambda i, k: ('Old bark light', 'Old bark', 'Old bark dark', 'Old bark dark', 'Old bark')[k], 5, .6, 'Old bark dark'))
t.add('full/roots', roots); t.add('stump/roots', roots)

LIMBS = [([(-.15, -.05, 3.35), (-.95, -.35, 4.35), (-1.75, -.55, 4.95), (-2.35, -1.0, 5.75), (-2.9, -1.1, 6.0)], [.42, .34, .27, .19, .10]),
         ([(.0, .05, 3.4), (.75, .35, 4.55), (1.55, .30, 5.35), (1.95, .65, 6.25), (2.6, .7, 6.7)], [.42, .35, .28, .19, .10]),
         ([(-.10, .05, 3.7), (-.22, .30, 5.0), (.10, .45, 6.2), (-.20, .40, 7.3), (-.1, .3, 8.0)], [.46, .38, .29, .20, .10]),
         ([(-.05, -.15, 3.3), (.55, -.90, 4.25), (.95, -1.65, 4.75), (1.55, -2.05, 5.45), (1.8, -2.3, 5.7)], [.34, .27, .21, .15, .08]),
         ([(-.15, .2, 3.6), (-.75, 1.05, 4.7), (-1.05, 1.75, 5.5), (-1.5, 2.05, 6.2)], [.32, .25, .18, .08])]
wood = lambda i, k: ('Old bark light', 'Old bark', 'Old bark dark', 'Old bark', 'Old bark light', 'Old bark dark')[k % 6]
t.add('full/limbs', [tube(p, r, wood, 6, .4, 'Old bark dark') for p, r in LIMBS])
for p, r in LIMBS[:4]: trunk.append(tube([p[0], p[1], Vector(p[1]).lerp(Vector(p[2]), .55)], [r[0], r[1], r[1] * .9], wood, 6, .4, 'Heart wood'))
t.add('trunk/trunk', trunk)
dead = [tube([(.25, -.1, 3.0), (1.4, -.50, 3.5), (2.6, -.80, 3.55), (3.9, -1.2, 4.35)], [.24, .18, .13, 0], lambda i, k: 'Dead wood' if k % 2 else 'Dead wood dark', 5),
        tube([(2.5, -.78, 3.55), (3.1, -.45, 3.7), (3.6, -.40, 3.5)], [.10, .07, 0], 'Dead wood', 4),
        tube([(-1.65, -.52, 4.9), (-2.45, -.15, 5.0), (-3.0, .15, 5.45), (-3.5, .15, 5.5)], [.13, .09, .06, 0], 'Dead wood', 4)]
t.add('full/dead wood', dead)

CROWN = [((-2.75, -1.10, 6.05), (3.0, 2.3, .95)), ((-1.60, .05, 6.80), (2.4, 2.0, .85)), ((2.50, .75, 6.70), (3.0, 2.4, 1.0)), ((1.30, .0, 7.40), (2.2, 2.0, .80)), ((.10, .40, 8.10), (2.7, 2.2, 1.05)),
         ((1.75, -2.20, 5.75), (2.4, 2.0, .80)), ((-1.45, 2.05, 6.35), (2.6, 2.2, .90)), ((.55, 1.75, 7.0), (2.3, 1.9, .80))]
paint = shade(R, ('leaf crown dark', 'leaf crown', 'leaf crown light'), .55)
masses, hems = [], []
for i, (c, s) in enumerate(CROWN):
    turn = Matrix.Rotation(R.uniform(-.5, .5), 4, 'Z') @ Matrix.Rotation(R.uniform(-.14, .14), 4, 'X') @ Matrix.Rotation(R.uniform(-.14, .14), 4, 'Y')
    masses.append(lump(random.Random(120 + i), s, 16, 'rock', (.84, 1.02)).clip(-UP, s[2] * .30, 'leaf crown dark').painted(paint).turned(turn).moved(c))
    for k in range(2):   # smaller masses grow out of the rim, a little lower
        a = i * 1.9 + k * R.uniform(2.2, 3.6); q = R.uniform(.46, .60); p = turn @ vec(math.cos(a) * s[0] * .44, math.sin(a) * s[1] * .44, -s[2] * R.uniform(.12, .30))
        masses.append(lump(random.Random(150 + i * 2 + k), (s[0] * q, s[1] * q, s[2] * .68), 10, 'rock', (.84, 1.02)).clip(-UP, s[2] * .20, 'leaf crown dark').painted(paint).turned(turn).moved(Vector(c) + p))
    n = 9
    for k in range(n):   # broad sprays roughen the edge at unequal steps
        a = k * math.tau / n + R.uniform(-.30, .30); q = R.uniform(.36, .45); p = turn @ vec(math.cos(a) * s[0] * q, math.sin(a) * s[1] * q, R.uniform(-.16, .10)); d = turn @ vec(math.cos(a + R.uniform(-.5, .5)), math.sin(a), R.uniform(-.40, .02))
        hems.append(blade(Vector(c) + p - d * .30, d, UP, R.uniform(.60, 1.0), R.uniform(.65, .95), ('leaf crown', 'leaf crown light', 'leaf crown')[(k + i) % 3], .55, .16))
t.add('full/crown', masses); t.add('full/sprays', hems, .002)
t.save()
