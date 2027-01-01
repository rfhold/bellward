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
gable = []
for s in (-1, 1):
    y = -D
    while y < D-.05:
        w = min(R.uniform(.28, .46), D-y); q = R.uniform(.84, 1.14); d = R.uniform(.1, .15); hi = lambda v: on(v)-.1
        P = [(y+.01, H), (y+w-.01, H), (y+w-.01, hi(y+w-.01))]+([(0, hi(0))] if y < 0 < y+w-.01 else [])+[(y+.01, hi(y+.01))]
        gable.append(Solid.loft([[vec(s*W+e, a, b) for a, b in P] for e in ((-d, d) if s > 0 else (d, -d))], lambda i, k, q=q: tone('Board', q*.8), tone('Board', q))); y += w
    gable += [beam((s*(W+.16), -D-.1, H), (s*(W+.16), D+.1, H), .16, .22, 'Knot'), Solid.box((.12, .62, .5), 'glow window', (s*(W+.12), 0, 2.9))]+[beam((s*(W+.19), -.4, z), (s*(W+.19), .4, z), .12, .12, 'Knot') for z in (2.88, 3.42)]+[beam((s*(W+.19), v*.34, 2.85), (s*(W+.19), v*.34, 3.45), .1, .1, 'Knot') for v in (-1, 1)]
t.add('full/gables', gable)
E = W+.6
roof, white = [], []
for s in (-1, 1):
    C = ((-E, s*OUT, on(OUT)), (E, s*OUT, on(OUT)), (-E, 0, on(0)), (E, 0, on(0)))
    roof += shingles(R, C, 'Board', 6, .56, .1)
    white += [mantle(R, C, .30, 1., .0, .42 if s < 0 else .7, .34), mantle(R, C, .12, .62, .46, .78, .26), mantle(R, C, .55, 1., .40, 1., .36), mantle(R, C, .03, .2, .1, .36, .2)]
    white += icicles(R, (-E+.3, s*(OUT+.02), on(OUT)+.05), (E-.3, s*(OUT+.02), on(OUT)+.05), 16, .42)
t.add('full/roof', roof); t.add('full/white', white)
t.add('full/ridge', [ridge(R, (-E+.1, 0, on(0)+.34), (E-.1, 0, on(0)+.34), .24)])
ends = []
for s in (-1, 1):
    x = s*(W+.62)
    for q in (-1, 1): ends.append(beam((x, q*(OUT+.1), EAVE), (x, -q*.55, on(0)+.75), .2, .3, 'Bark'))
for s in (-1, 1): ends += beast(R, (s*(W+.62), 0, on(0)+.32), (s, 0, 0), 1.25)
t.add('full/ends', ends)
t.add('full/chimney', [c for i in range(12) for w in [.98-.03*(i % 2)-.02*(i//4)] for c in stones(R, 2.4-w/2, 2.4+w/2, .95, w*.94, 1.4+i*.38, 1, .52, .38, STONE[i % 4], .02)]+[Solid.box((1.16, 1.12, .16), 'Lit', (2.4, .95, 5.92)), Solid.box((.6, .56, .06), 'Gloom', (2.4, .95, 6.07)), snow(2.05, .7, 6.08, .5, .5, .16)])
porch = [beam((x, -D-1.5, -.1), (x, -D-1.5, 2.3), .24, .24, 'Bark') for x in (-1.25, 1.25)]
for s in (-1, 1):
    porch += [*shingles(R, ((s*1.75, -D-1.7, 2.1), (s*1.75, -D+.2, 2.1), (0, -D-1.7, 3.35), (0, -D+.2, 3.35)), 'Board', 4, .45, .08), mantle(R, ((s*1.75, -D-1.62, 2.12), (s*1.75, -D+.2, 2.12), (0, -D-1.62, 3.37), (0, -D+.2, 3.37)), .16, 1., 0, 1., .24), beam((s*1.85, -D-1.72, 1.98), (-s*.35, -D-1.72, 3.65), .16, .2, 'Bark')]
t.add('full/porch', porch+[ridge(R, (0, -D-1.62, 3.6), (0, -D+.4, 3.6), .15, wide=.45)]+beast(R, (0, -D-1.74, 3.5), (0, -1, 0), .7)+icicles(R, (-1.75, -D-1.6, 2.14), (-1.75, -D, 2.14), 5, .3)+icicles(R, (1.75, -D-1.6, 2.14), (1.75, -D, 2.14), 5, .3))
t.add('full/door', [Solid.box((1.7, .2, 1.95), 'Knot', (0, -D-.16, 0)), *planks(R, ((-.64, -D-.24, .04), (.64, -D-.24, .04), (-.64, -D-.24, 1.8), (.64, -D-.24, 1.8)), 'Plank', .21, .08), Solid.box((.035, .1, 1.76), 'Gloom', (0, -D-.29, .04))]+[Solid.box((1.24, .07, .1), 'Iron', (0, -D-.35, z)) for z in (.45, 1.4)]+[lump(R, (.12, .1, .2), 7, 'Brass').moved(s*.13, -D-.38, .95) for s in (-1, 1)]+[Solid.box((2.2, .9, .14), 'Lit', (0, -D-.7, -.04))])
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
