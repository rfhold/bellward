"""The longhouse of Frost Keep, 9.6 by 5.2 m. The porch looks toward -Y."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'keep-parts'))
from keep import *

t = Thing('keep-hall', colors)
W, D, H = 4.5, 2.3, 2.1
walls = courses(-W-.2, W+.2, lambda x: .62, -D, .5, .4, white=False)+courses(-W-.2, W+.2, lambda x: .62, D, .5, .4, white=False)
walls += [Solid.box((2*W, 2*D, H+.1), 'Gloom', (0, 0, -.1))]
for s in (-1, 1):
    walls += [tube([(-W-.15, s*D, .82+.33*i), (W+.15, s*D, .82+.33*i)], [.18, .17], bark, 7, cap='Sap') for i in range(4)]
    walls += [tube([(s*W, -D-.2, .16+.33*i), (s*W, D+.2, .16+.33*i)], [.18, .17], bark, 7, cap='Sap') for i in range(6)]
    walls += [beam((x, s*(D+.12), 0), (x, s*(D+.12), 2.2), .26, .26, 'Knot') for x in (-W, -2.2, 2.2, W)]
t.add('full/walls', walls)
RIDGE, EAVE, OUT = 4.75, 1.75, 3.05
def on(y, up=0.): return RIDGE-(RIDGE-EAVE)*abs(y)/OUT+up
t.add('full/gables', [Solid.mesh([vec(s*W+x, y, z) for x in (-.1, .1) for y, z in ((-D, H), (D, H), (0, on(0)-.12))], [(0, 2, 1), (3, 4, 5), (0, 1, 4, 3), (1, 2, 5, 4), (2, 0, 3, 5)], 'Board') for s in (-1, 1)])
roof, white = [], []
for s in (-1, 1):
    for row in range(4):
        a, b = OUT*(1-row/4), max(0, OUT*(1-(row+1)/4)-.1)
        for i in range(8):
            x0, x1 = -W-.6+(2*W+1.2)*i/8, -W-.6+(2*W+1.2)*(i+1)/8-.02
            V = [vec(x0, s*a, on(a)), vec(x1, s*a, on(a)), vec(x1, s*b, on(b)), vec(x0, s*b, on(b))]
            V += [p+vec(0, 0, .2) for p in V]
            roof.append(Solid.mesh(V, [(0, 1, 2, 3), (7, 6, 5, 4), (1, 0, 4, 5), (2, 1, 5, 6), (3, 2, 6, 7), (0, 3, 7, 4)], R.choice(('Board', 'Hide', 'Board', 'Pelt'))))
            if R.random() < (.92 if row in (0, 3) else .72):
                lift, k = R.uniform(.3, .4), R.uniform(.02, .12)
                V = [vec(x0-.03, s*(a+k), on(a, .16)), vec(x1+.05, s*(a+k), on(a, .16)), vec(x1+.05, s*b, on(b, .16)), vec(x0-.03, s*b, on(b, .16))]
                V += [p+vec(0, 0, lift-.16) for p in V]
                white.append(Solid.mesh(V, [(0, 1, 2, 3), (7, 6, 5, 4), (1, 0, 4, 5), (2, 1, 5, 6), (3, 2, 6, 7), (0, 3, 7, 4)], R.choice(('Powder', 'Powder', 'Drift'))))
t.add('full/roof', roof); t.add('full/white', white)
ends = []
for s in (-1, 1):
    x = s*(W+.62)
    for q in (-1, 1): ends.append(beam((x, q*(OUT+.1), EAVE), (x, -q*.55, on(0)+.75), .2, .3, 'Bark'))
ends.append(tube([(-W-.8, 0, on(0)+.2), (W+.8, 0, on(0)+.2)], [.2, .2], bark, 7, cap='Sap'))
t.add('full/ends', ends)
t.add('full/chimney', courses(1.9, 2.9, lambda x: 6., .9, .9, .5, .6))
porch = [beam((x, -D-1.5, -.1), (x, -D-1.5, 2.3), .24, .24, 'Bark') for x in (-1.25, 1.25)]
for s in (-1, 1):
    porch += [beam((0, -D-.75, 3.35), (s*1.75, -D-.75, 2.1), 1.9, .14, 'Board'), beam((s*.1, -D-.75, 3.5), (s*1.65, -D-.75, 2.36), 1.8, .18, 'Powder'), beam((s*1.85, -D-1.72, 1.98), (-s*.35, -D-1.72, 3.65), .16, .2, 'Bark')]
t.add('full/porch', porch)
t.add('full/door', [Solid.box((1.7, .2, 1.95), 'Knot', (0, -D-.16, 0)), Solid.box((1.3, .14, 1.78), 'Plank', (0, -D-.24, 0)), Solid.box((.05, .16, 1.78), 'Gloom', (0, -D-.25, 0))]+[Solid.box((1.3, .07, .1), 'Iron', (0, -D-.33, z)) for z in (.45, 1.3)]+[Solid.box((2.2, .9, .14), 'Lit', (0, -D-.7, -.04))])
windows = []
for x in (-3.3, 3.3):
    windows += [Solid.box((1., .16, .74), 'Knot', (x, -D-.18, .98)), Solid.box((.78, .12, .52), 'glow window', (x, -D-.24, 1.09)), Solid.box((.07, .1, .52), 'Knot', (x, -D-.3, 1.09))]
t.add('full/windows', windows)
def shield(x, z, m):
    ring = lambda r, y: [vec(x+math.cos(q*math.tau/10)*r, y, z+math.sin(q*math.tau/10)*r) for q in range(10)]
    return [Solid.loft([ring(.4, -D-.24), ring(.4, -D-.34)], 'Iron', cap0='Iron', cap1='Iron'), Solid.loft([ring(.33, -D-.33), ring(.3, -D-.39)], m, cap0=m, cap1=m), Solid.loft([ring(.1, -D-.38), ring(.05, -D-.48)], 'Brass', cap0='Brass', cap1='Brass')]
t.add('full/shields', shield(-1.75, 1.3, 'Red')+shield(1.75, 1.3, 'Board')+shield(-4.05, 1.3, 'Board')+shield(4.05, 1.3, 'Wine'))
t.add('full/signs', antlers(0, -D-1.86, 2.85, .95)+cloth(0, -D-1.8, 2.45, .7, .8, 'Red', False))
t.add('full/drift', [drift(-W, -1.6, -D-.3, .7, .34), drift(1.6, W, -D-.3, .7, .3)])
t.save()
