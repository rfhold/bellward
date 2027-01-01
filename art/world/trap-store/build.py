"""A storehouse on four legs, so that no bear gets at the furs. Hides hang below its floor."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'trap-parts'))
from trap import *

t = Thing('trap-store', colors)
Z, W, D = 1.75, 1.45, 1.3
t.add('full/legs', [tube([(s*1.25, y*1.1, -.2), (s*1.12, y*.98, Z)], [.24, .16], bark, 7) for s in (-1, 1) for y in (-1, 1)]+[tube([(s*1.12, y*.98, Z-.34), (s*1.12, y*.98, Z-.24)], [.36, .36], 'Lit', 8) for s in (-1, 1) for y in (-1, 1)])
walls = [Solid.box((2*W-.1, 2*D-.1, 1.9), 'Depth', (0, 0, Z+.05))]
for i in range(8):
    z = Z+.12+i*.25
    walls += [tube([(-W-.25, s*D, z), (W+.25, s*D, z)], [.14, .135], bark, 7, cap='Sap') for s in (-1, 1)]
    walls += [tube([(s*W, -D-.25, z+.12), (s*W, D+.25, z+.12)], [.14, .135], bark, 7, cap='Sap') for s in (-1, 1)]
for i in range(4):
    z, w = Z+2.12+i*.25, W+.1-i*.38
    walls += [tube([(-w, s*D, z), (w, s*D, z)], [.14, .13], bark, 7, cap='Sap') for s in (-1, 1)]
t.add('full/walls', walls)
top = Z+3.15
roof, white = [], []
for s in (-1, 1):
    C = ((s*2.05, -1.75, Z+1.6), (s*2.05, 1.75, Z+1.6), (0, -1.75, top), (0, 1.75, top))
    roof += shingles(R, C, 'Board', 5, .46, .09)
    white += [mantle(R, C, .14, 1., 0, .7, .3), mantle(R, C, .4, 1., .6, 1., .3)]+icicles(R, (s*2.06, -1.5, Z+1.64), (s*2.06, 1.5, Z+1.64), 8, .34)
    roof += [beam((s*.32, y, top+.36), (s*-2.12, y, Z+1.46), .12, .22, 'Knot') for y in (-1.74, 1.74)]
t.add('full/roof', roof); t.add('full/white', white+[ridge(R, (0, -1.7, top+.24), (0, 1.7, top+.24), .22, wide=.5)])
t.add('full/door', [Solid.box((.24, .1, 1.35), ('Plank', 'Board')[i % 2], (-.36+.24*i, -D-.17, Z+.22)) for i in range(4)]+[Solid.box((.98, .07, .1), 'Iron', (0, -D-.24, Z+.5+k)) for k in (0, .7)]+[Solid.box((1.5, .7, .1), 'Plank', (0, -D-.45, Z+.04))])
t.add('full/ladder', [rail((x, -2.75, -.05), (x, -D-.62, Z+.12), .06) for x in (-.28, .28)]+[rail((-.3, -2.75+.2*i+.1, .16+.31*i), (.3, -2.75+.2*i+.1, .16+.31*i), .045) for i in range(5)])
t.add('full/hides', moved(pelt(.8, 1.05, 'Fox', 'Fox'), -.86, -1.24, Z-.62)+moved(pelt(.8, 1., 'Hare', 'Hare'), .9, -1.24, Z-.6)+moved(pelt(1.1, 1.1, 'Bear', 'Bear'), 0, .4, Z-.62))
t.add('full/antlers', antlers(0, -D-.32, Z+2.05, .8))
t.add('full/lamp', lamp(1.02, -D-.42, Z+1.7))
t.add('full/drift', [drift(-1.4, 1.5, 1.15, .7, .3)])
t.save()
