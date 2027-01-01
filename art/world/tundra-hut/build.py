"""Notched pine logs, turf roof under snow, a stone flue and stacked kindling."""
import pathlib, sys
root = pathlib.Path(__file__).resolve().parents[1]
sys.path[:0] = [str(root / d) for d in ('_kit', 'tundra-parts')]
from frost import *
import hand as H

t = Thing('tundra-hut', colors | {'glow lamp': (247, 171, 70), 'Shadow': (58, 43, 39)})
logs, roof, fittings = [], [], []
logs.append(Solid.box((4.53, 4, 2.52), 'Shadow', (0, 0, -.15)))
for s in (-1, 1):
    for i in range(15):
        z = .02+i*.251
        w = (2.68 if i < 10 else 2.37-(i-10)*.39) + R.uniform(-.054, .054)
        logs.append(tube([(-w, s*2, z), (w, s*2, z)], [.154, .15],
                         R.choice(('Leather', 'Dry', 'Bark')), 8, .27, 'Cut'))
        if i < 10:
            logs.append(tube([(s*2.25, -2.38, z+.118), (s*2.25, 2.39, z+.118)],
                             [.154, .148], R.choice(('Dry', 'Leather')), 8, .41, 'Pine'))
    for y in (-2.54, 2.54):
        roof.append(beam((0, y, 3.96), (s*2.94, y, 2.06), .22, .24, 'Pine'))
    roof.append(beam((0, 0, 3.99), (s*2.88, 0, 2.13), 5.06, .23, 'Bark'))
    e0, e1, r0, r1 = vec(s*2.96, -2.62, 2.2), vec(s*2.96, 2.62, 2.2), vec(0, -2.62, 4.12), vec(0, 2.62, 4.12)
    roof += H.shingles(R, (e0, e1, e0.lerp(r0, .48), e1.lerp(r1, .48)), ('Dry', 'Leather', 'Dry'), 3, .5, .07)
    a, b = ((.0, .44), (.62, 1.)) if s < 0 else ((.3, .72), (.86, 1.))
    roof += [H.mantle(R, (e0, e1, r0, r1), .3, 1., 0, 1, .27)]+[H.mantle(R, (e0, e1, r0, r1), .02, .42, u, v, .22, hang=.09) for u, v in (a, b)]
    roof += H.icicles(R, (s*2.96, -2.5, 2.2), (s*2.96, 2.5, 2.2), 11, .42)
    fittings.append(Solid.box((.15, .23, 2.08), 'Bark', (-.22+s*.55, -2.22, -.06)))
    fittings.append(Solid.box((.71, .064, .108), 'Iron', (-.36, -2.27, 1.04+s*.65)))
for i in range(4):
    fittings.append(Solid.box((.25, .11, 1.96), 'Dry' if i%2 else 'Pine',
                              (-.59+i*.25, -2.19, 0)))
roof.append(H.ridge(R, (0, -2.74, 4.26), (0, 2.74, 4.26), .25, 'Powder'))
roof += H.tower(R, (1.34, .94), (.36, .41), 3, 6, .3, .4, ('Slate', 'Gneiss', 'Shade'), 0, .2, .02, 'Coal')
roof += H.flags(R, 1.34, .94, 4.79, .87, .99, 2, 2, .15, 'Feldspar')+[lump(R, (.5, .36, .2), 10, 'Powder').moved(1.16, .66, 5.)]
roof.append(Solid.box((.48, .58, .08), 'Depth', (1.34, .94, 4.9)))
fittings += [Solid.box((1.39, .28, .17), 'Pine', (-.22, -2.21, 1.96)),
             Solid.box((1.37, .64, .24), 'Slate', (-.22, -2.38, -.09)),
             Solid.box((.99, .17, .98), 'Shadow', (1.28, -2.18, .94)),
             Solid.box((1.09, .27, .12), 'Cut', (1.28, -2.27, .91))]
for i in (-1, 1):
    for j in (-1, 1):
        fittings.append(Solid.box((.36, .06, .35), 'glow lamp', (1.28+i*.21, -2.28, 1.25+j*.21)))
for j in range(5):
    for i in range(5-j):
        x = -2.07+i*.196+j*.098
        fittings.append(tube([(x, -2.64+R.uniform(-.06, .06), .09+j*.165),
                              (x, -2.11, .09+j*.165)], [.1, .099], 'Bark', 6, cap='Cut'))
t.add('full/walls', logs)
t.add('full/roof', roof)
t.add('full/fittings', fittings)
t.save()
