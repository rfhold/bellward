"""The stone king above Deepgate, with his hands on a sword and a banner on each side."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

t = Thing('deep-king', colors)
t.add('full/base', rows(-2.3, 2.3, -.12, .5, 0, 2.5, .3)+[stone(0, -1.35, -.12, 3.2, .7, .3, 'Lime')])
t.add('full/back', [stone(x, .85, .45, 1.25, .8, h, m) for x, h, m in ((-1.3, 3.3, 'Flint'), (0, 4.1, 'Ash'), (1.3, 3.5, 'Flint'))])
body = [Solid.loft([[vec(x*w, .55+y*d, z) for x, y in ((-1, .6), (-1, -.5), (-.5, -1), (.5, -1), (1, -.5), (1, .6))] for z, w, d in ((.45, 1.35, 1.15), (1.35, 1.3, 1.), (1.7, .95, .7), (2.75, 1.25, .75), (3.02, .8, .55))], 'Mist', cap1='Mist')]
body += [stone(s*.68, -.62, .45, .62, .75, 1.05, 'Ash') for s in (-1, 1)]
for s in (-1, 1):
    body += [beam((s*1.25, .3, 2.7), (s*1.3, -.25, 1.8), .44, .44, 'Ash'), beam((s*1.3, -.25, 1.85), (s*.18, -.92, 1.85), .36, .36, 'Mist')]
t.add('full/body', body)
head = [Solid.loft([ring(0, .3, z, r, 8, .5) for z, r in ((2.85, .4), (3.2, .5), (3.55, .48))], 'Mist'), Solid.loft([ring(0, .3, z, r, 8, .5) for z, r in ((3.5, .58), (3.72, .56), (4.05, .36), (4.24, .06))], 'Ash', cap0='Ash', cap1='Ash'),
        stone(0, -.24, 3.12, .16, .24, .44, 'Lime'), beam((0, -.28, 3.5), (0, .3, 4.3), .14, .12, 'Gold')]
head += [Solid.box((.17, .08, .07), 'Shade', (s*.22, -.17, 3.32)) for s in (-1, 1)]
head += [Solid.loft([[vec(x*w+q*.2, -.18-dy, z) for x, dy in ((-1, 0), (0, .16), (1, 0), (0, -.1))] for z, w in ((3.2, .13), (2.7, .15), (2.15-.12*(2-abs(q)), .03))], ('Lime', 'Mist')[q % 2], cap1='Lime') for q in range(-2, 3)]
t.add('full/head', head)
t.add('full/sword', [beam((0, -1.05, .3), (0, -1.05, 1.72), .2, .07, 'Rail'), Solid.box((.86, .16, .13), 'Gold', (0, -1.05, 1.68)), Solid.box((.12, .12, .36), 'Bronze', (0, -1.05, 1.8)), lump(R, (.13, .13, .13), 8, 'Gold').moved(0, -1.05, 2.24)])
def banner(x):
    P = [vec(x-.42, -.3, 3.6), vec(x-.42, -.3, 1.35), vec(x, -.3, .95), vec(x+.42, -.3, 1.35), vec(x+.42, -.3, 3.6)]; k = 5
    V = P+[p+vec(0, .05, 0) for p in P]
    return [Solid.mesh(V, [tuple(range(k)), tuple(range(2*k-1, k-1, -1))]+[(j, i, k+i, k+j) for i in range(k) for j in ((i+1) % k,)], 'Red'), beam((x-.6, -.28, 3.66), (x+.6, -.28, 3.66), .1, .1, 'Oak'), beam((x, .02, 0), (x, .02, 3.8), .14, .14, 'Oak'),
            Solid.box((.3, .04, .3), 'Gold', (x, -.35, 2.3)), Solid.box((.12, .04, .7), 'Gold', (x, -.35, 1.5)), Solid.box((.6, .04, .06), 'Gold', (x, -.35, 3.2))]
t.add('full/banners', banner(-2.95)+banner(2.95))
t.add('full/lights', lantern(-1.85, -.95, .5, .6)+lantern(1.85, -.95, .5, .6))
t.save()
