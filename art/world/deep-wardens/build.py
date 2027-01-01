"""Two stone wardens as tall as a house beside the fall of Deepgate. Each leans on a hammer and holds up a bowl of fire."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, W0=(74, 78, 94), W1=(100, 104, 120), W2=(130, 133, 144), W3=(160, 160, 164), W4=(192, 189, 184), Shade=(38, 38, 50))
t = Thing('deep-wardens', colors); st = lit('W0', 'W1', 'W2', 'W3'); pale = lit('W1', 'W2', 'W3', 'W4'); iron = lit('W0', 'W0', 'W1', 'W2')


def slab(rows, m, n=8):
    """Stacked eight-sided rows: (x, y, z, half width, half depth)."""
    return Solid.loft([[vec(x+math.copysign(abs(math.cos(a))**.6, math.cos(a))*w, y+math.copysign(abs(math.sin(a))**.6, math.sin(a))*d, z) for a in [(q+.5)*math.tau/n for q in range(n)]] for x, y, z, w, d in rows], 'rock', cap0='rock', cap1='rock').painted(m)


for s in (-1, 1):
    # The origin lies beside that of the fall, which stands between them.
    X = s*6.3+.8
    t.add('full/base', [slab([(X, .3, -.1, 1.75, 1.35), (X, .3, .45, 1.75, 1.35), (X, .3, .55, 1.6, 1.2)], st), slab([(X, .3, .5, 1.5, 1.1), (X, .3, .8, 1.45, 1.05)], pale)])
    t.add('full/robe', [slab([(X, .3, .75, 1.25, .85), (X, .35, 1.8, 1.05, .72), (X, .4, 2.6, .95, .68)], st)]+[beam((X+q*.42, -.60, .8), (X+q*.31, -.36, 2.5), .36, .26, ('W2', 'W1')[(q+4) % 2]) for q in (-2, -1, 0, 1, 2)])
    # A cloak in folds down the back, wider than the robe, with a pale hem.
    for q in (-2, -1, 0, 1, 2):
        t.add('full/cloak', [beam((X+q*.60, 1.12-.06*abs(q), .8), (X+q*.47, 1.02-.08*abs(q), 3.75), .56, .30, ('W2', 'W1')[(q+4) % 2]), beam((X+q*.60, 1.17-.06*abs(q), .8), (X+q*.594, 1.166-.06*abs(q), 1.02), .60, .34, 'W3')])
    t.add('full/belt', [slab([(X, .4, 2.45, 1.05, .78), (X, .4, 2.72, 1.05, .78)], iron), Solid.box((.5, .14, .4), 'W4', (X, -.44, 2.38))])
    t.add('full/chest', [slab([(X, .45, 2.68, .98, .72), (X, .45, 3.35, 1.3, .82), (X, .5, 3.75, 1.2, .72), (X, .5, 3.95, .62, .5)], pale)])
    # Plates in three layers make the shoulders, broad from every side.
    for q in (-1, 1):
        t.add('full/shoulders', [slab([(X+q*(1.42+.10*k), .45, 3.98-.30*k, .52-.02*k, .74-.03*k), (X+q*(1.50+.11*k), .45, 3.74-.30*k, .66-.02*k, .86-.03*k), (X+q*(1.50+.11*k), .45, 3.66-.30*k, .62-.02*k, .82-.03*k)][::-1], (pale, st, pale)[k]) for k in range(3)])
    # The face: pale, with a brow, a nose and dark eyes, in the opening of a dark helmet.
    t.add('full/face', [slab([(X, .12, 3.86, .40, .42), (X, .06, 4.25, .46, .48), (X, .10, 4.62, .46, .46)], lit('W3', 'W3', 'W4')), beam((X, -.50, 4.52), (X, -.62, 4.14), .17, .16, 'W4')]
          +[Solid.box((.24, .10, .13), 'Shade', (X+q*.21, -.46, 4.32)) for q in (-1, 1)]
          +[beam((X+q*.05, -.50, 4.50), (X+q*.42, -.46, 4.58), .12, .16, 'W4') for q in (-1, 1)])
    # A closed dome, dark at the brow and pale above, with a guard for the neck.
    t.add('full/helm', [slab([(X, .26, 4.46, .70, .72), (X, .26, 4.66, .72, .74)], iron),
          slab([(X, .30, 4.62, .66, .66), (X, .32, 4.92, .62, .62), (X, .34, 5.16, .44, .44), (X, .34, 5.30, .16, .16)], lit('W2', 'W3', 'W3', 'W4')),
          slab([(X, .92, 3.86, .66, .20), (X, .76, 4.52, .62, .22)], iron)]
          +[beam((X+q*.52, -.18, 4.52), (X+q*.40, -.38, 3.84), .30, .14, 'W1') for q in (-1, 1)]
          # A comb from the brow to the neck, high enough to tell the front from above.
          +[beam((X, .32+.74*math.cos(a), 4.66+.78*math.sin(a)), (X, .32+.74*math.cos(b), 4.66+.78*math.sin(b)), .15, .30, 'W0') for a, b in ((rad(k), rad(k+38)) for k in (18, 54, 90, 126))])
    # Two great horns: they give the head its shape from every side.
    t.add('full/horns', [tube([(X+q*a, y, z) for a, y, z in ((.52, .30, 4.72), (1.05, .22, 4.78), (1.45, .02, 5.08), (1.58, -.22, 5.55), (1.48, -.36, 5.98))], [.27, .26, .21, .13, .03], 'W4', 7) for q in (-1, 1)]
          +[tube([(X+q*a, y, z) for a, y, z in ((.60, .30, 4.72), (.76, .28, 4.74))], [.32, .32], 'W0', 7) for q in (-1, 1)])
    # A plaited beard down to the belt.
    t.add('full/beard', [slab([(X+q*.22, -.40, 4.05, .16, .14), (X+q*.23, -.58, 3.5, .19, .15), (X+q*.17, -.56, 2.98-.16*(2-abs(q)), .07, .07)], lit('W2', 'W3', 'W4'), 6) for q in (-2, -1, 0, 1, 2)])
    # The outer hand rests on a hammer, the inner one lifts the bowl over the water.
    o, i = X+s*1.55, X-s*1.75
    t.add('full/arms', [beam((X+s*1.4, .4, 3.4), (o+s*.1, -.1, 2.7), .56, .56, 'W2'), beam((o+s*.1, -.1, 2.75), (o-s*.05, -.75, 2.45), .46, .46, 'W3'), beam((X-s*1.4, .35, 3.4), (X-s*1.95, -.2, 3.0), .56, .56, 'W2'), beam((X-s*1.95, -.2, 3.0), (i, -.75, 3.65), .46, .46, 'W3')])
    t.add('full/hammer', [tube([(o, -.8, .3), (o, -.8, 2.5)], [.13, .13], 'W1', 7), Solid.box((1.25, .75, .75), 'W2', (o, -.8, .02)), Solid.box((.22, .8, .8), 'W0', (o-.62, -.8, .0)), Solid.box((.22, .8, .8), 'W0', (o+.62, -.8, .0))])
    t.add('full/bowl', [Solid.loft([ring(i, -.85, z, r, 9) for z, r in ((3.65, .22), (3.88, .60), (4.15, .84))], 'rock', cap0='rock', cap1='Shade').painted(iron), Solid.loft([ring(i, -.85, z, r, 9) for z, r in ((4.10, .90), (4.22, .90))], 'rock', cap0='rock', cap1='Shade').painted(iron)])
    t.add('full/fire', [Solid.loft([ring(i+dx*(1+.3*k), -.85+dy+lx*k*k, 4.12+h*k, r*q, 7, k) for k, q in ((0, .75), (.15, 1.1), (.42, .85), (.7, .42), (1., .03))], 'glow fire', cap0='glow fire') for dx, dy, r, h, lx in ((0, 0, .30, 1.7, .15), (.26, .1, .20, 1.0, .1), (-.26, .12, .20, 1.15, .1), (.04, -.26, .19, .85, -.1))])
t.save()
