"""A king of the desert on his throne, in gold and blue stone, with crook and flail."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, L1=(38, 82, 134), L2=(62, 122, 172), G0=(150, 100, 38), G1=(204, 150, 58), G2=(244, 204, 104), S0=(112, 82, 54), S1=(144, 110, 74), S2=(172, 138, 96), S3=(200, 168, 124), Red=(168, 64, 48), Dark=(52, 38, 36))
t = Thing('tomb-king', colors); sand = lit('S0', 'S1', 'S2', 'S3', rough=.14); gold = lit('G0', 'G1', 'G2')
B = lambda w, d, h, x, y, z, m=None: Solid.box((w, d, h), 'rock', (x, y, z)).painted(m or sand)
def slab(rows, m, n=8): return Solid.loft([[vec(x+math.copysign(abs(math.cos(a))**.6, math.cos(a))*w, y+math.copysign(abs(math.sin(a))**.6, math.sin(a))*d, z) for a in [(q+.5)*math.tau/n for q in range(n)]] for x, y, z, w, d in rows], 'rock', cap0='rock', cap1='rock').painted(m)
t.add('full/throne', [B(2.7, 2.6, .4, 0, 0, -.05), B(2.3, 1.5, 1.35, 0, .35, .34), B(2.3, .42, 2.0, 0, .95, 1.6), B(2.46, .5, .2, 0, .95, 3.5, gold)]+[Solid.box((.05, .24, .9), ('L1', 'Red', 'G1')[k % 3], (s*1.16, -.2+.3*k, .55)) for s in (-1, 1) for k in range(4)]+[Solid.box((.26, .06, 1.3), ('L1', 'G1', 'Red', 'G1', 'L1')[k], (-.8+.4*k, 1.17, 1.9)) for k in range(5)])
# He sits with his feet together.
for s in (-1, 1):
    t.add('full/legs', [slab([(s*.36, -.95, .3, .28, .34), (s*.36, -.72, .9, .27, .28), (s*.36, -.62, 1.55, .32, .34), (s*.36, -.60, 1.98, .34, .36)], sand), slab([(s*.36, -1.1, .3, .26, .52), (s*.36, -1.05, .5, .24, .42)], sand), beam((s*.36, -.62, 1.82), (s*.36, .45, 1.86), .62, .50, 'S2')])
t.add('full/kilt', [Solid.box((.44, .10, 1.1), 'G1', (0, -.99, .95)), Solid.box((1.36, 1.1, .16), 'L1', (0, -.35, 2.02))]+[Solid.box((.44, .03, .12), ('Red', 'L1')[k % 2], (0, -1.05, 1.05+.22*k)) for k in range(4)])
t.add('full/body', [slab([(0, .35, 2.0, .62, .42), (0, .35, 2.6, .66, .40), (0, .35, 3.25, .98, .46), (0, .35, 3.5, .92, .40), (0, .35, 3.62, .4, .3)], sand)])
# A broad collar in rows of color.
t.add('full/collar', [slab([(0, .33, 3.62-.17*k, .50+.17*k, .44+.045*k), (0, .33, 3.48-.17*k, .66+.17*k, .47+.045*k)], (lambda c: lambda P, m: c)(('G1', 'L1', 'Red', 'G2')[k])) for k in range(4)])
for s in (-1, 1):
    t.add('full/arms', [beam((s*1.04, .35, 3.42), (s*1.08, .1, 2.65), .36, .38, 'S2'), beam((s*1.08, .1, 2.70), (s*-.16, -.32, 3.02), .30, .30, 'S3'), Solid.box((.34, .36, .16), 'G1', (s*.32, -.26, 2.78)), Solid.box((.40, .44, .18), 'L1', (s*1.06, .22, 3.0))])
t.add('full/crook', [tube([(.24, -.50, 2.75), (-.62, -.42, 4.05), (-.85, -.42, 4.3), (-1.08, -.42, 4.2), (-1.08, -.42, 3.98)], [.055]*5, 'G2', 6), tube([(-.24, -.50, 2.75), (.68, -.42, 4.1)], [.055, .055], 'G2', 6)]+[tube([(.68, -.42, 4.1), (.9+.13*k, -.42, 3.75), (.95+.14*k, -.42, 3.3)], [.04, .05, .03], ('L1', 'Red', 'L1')[k], 5) for k in range(3)])
# The striped cloth falls from the brow to the breast, and a gold serpent rises over it.
t.add('full/face', [slab([(0, .16, 3.66, .30, .32), (0, .08, 3.95, .42, .42), (0, .10, 4.4, .44, .44)], lit('S2', 'S3')), beam((0, -.33, 4.2), (0, -.45, 4.0), .11, .11, 'S3'), Solid.box((.24, .06, .05), 'Red', (0, -.36, 3.83)), slab([(0, -.30, 3.70, .11, .10), (0, -.40, 3.30, .14, .12)], gold, 6)]+[Solid.box((.20, .08, .09), 'Dark', (s*.19, -.34, 4.14)) for s in (-1, 1)]+[Solid.box((.24, .08, .04), 'L1', (s*.20, -.345, 4.28)) for s in (-1, 1)])
def stripes(P, m):
    z = sum(p.z for p in P)/len(P); return ('G1', 'L1')[int(z/.16) % 2]
C = [(0, .30, 4.34+.0*k, .56, .52) for k in (0,)]
t.add('full/cloth', [Solid.loft([ring(0, .22, z, r, 12) for z, r in [(4.30+.155*k, q) for k, q in enumerate((.60, .62, .58, .46, .24))]], 'rock', cap0='G1', cap1='G1').painted(stripes)]+[beam((s*.60, .15, 4.42-.16*k), (s*(.66+.035*k), .15-.02*k, 4.26-.16*k), .34+.02*k, .62-.02*k, ('G1', 'L1')[k % 2], up=(0, 1, 0)) for s in (-1, 1) for k in range(5)]+[beam((0, .72, 4.5-.16*k), (0, .74, 4.34-.16*k), .8, .22, ('G1', 'L1')[k % 2], up=(0, 1, 0)) for k in range(6)]+[beam((-.52, -.30, 4.42), (.52, -.30, 4.42), .12, .16, 'G2'), tube([(0, -.42, 4.45), (0, -.55, 4.65), (0, -.42, 4.85), (0, -.55, 4.98)], [.07, .08, .07, .05], 'G2', 6)])
t.save()
