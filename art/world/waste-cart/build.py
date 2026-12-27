"""A coal wagon with a missing front wheel and split boards."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'waste-parts'))
from cinder import *

t = Thing('waste-cart', colors)
R = random.Random(56)
bed = [Solid.box((1.87, .96, .15), 'Char', (0, 0, .33))]
for s in (-1, 1):
    for i in range(3):
        w = 1.89 if i != 2 or s == 1 else 1.26
        bed.append(Solid.box((w, .11, .2), ('Wood', 'Heart', 'Wood')[i],
                             ((w-1.89)/2, s*(.49+.04*i), .48+.21*i)))
    bed.append(Solid.box((.1, .96, .63), 'Wood', (s*.88, 0, .48)))
    for j in (-1, 1):
        bed.append(Solid.box((.13, .14, .77), 'Iron', (s*.75, j*.56, .34)))
    bed.append(Solid.box((.15, 1.58, .15), 'Steel', (s*.64, 0, .21)))
    for j in (-1, 1):
        if j == -1 and s == 1:
            continue
        for d, r, mat in [(.79, .377, 'Iron'), (.82, .293, 'Rust'), (.88, .114, 'Steel')]:
            bed.append(tube([(.64*s, .6*j, .29), (.64*s, d*j, .29)], [r, r], mat, 8))
bed.extend(spoil(R, x, y, d, .47) for x, y, d in [(-.45, 0, .86), (.19, .04, .82), (-.1, -.21, .53)])
t.add('full/wagon', bed)
t.save()
