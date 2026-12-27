"""Pale lobed lichen with rust-coloured fruiting cups on a glacial cobble."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

R = random.Random(47)
t = Thing('lichen', {'Slate': (87, 94, 107), 'Blue': (107, 116, 126), 'Shadow': (67, 72, 83),
                     'Silver': (187, 196, 153), 'Sage': (151, 168, 127), 'Ochre': (219, 176, 89),
                     'Cup': (144, 74, 40)})
stone = lump(R, (.92, .73, .74), 15).moved(0, 0, .1).clip(-UP, .12, 'Shadow')
stone = stone.painted(shade(R, ('Shadow', 'Slate', 'Blue'))).clip(UP, .31, 'Blue')
for state in ('full', 'picked'):
    t.add(state+'/stone', [stone])
lobes, cups = [], []
for i in range(16):
    a = i*2.4
    p = ring(a, .053*math.sqrt(i), .306)
    color = 'Ochre' if i in (8, 13, 15) else R.choice(('Silver', 'Sage'))
    for j in range(4):
        lobes.append(blade(p-UP*.042, ring(a+j*1.57, 1, .81), UP, R.uniform(.13,.18), .107, color, .72))
    if i%3 == 0:
        cups.append(tube([p, p+UP*.085, p+UP*.118], [.014, .022, .045], color, 7, cap='Cup'))
t.add('full/lichen', lobes)
t.add('full/cups', cups)
t.save()
