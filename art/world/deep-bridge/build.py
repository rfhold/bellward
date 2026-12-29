"""The bridge of Deepgate: two arches over a gorge 2.8 m deep. Its deck lies at 0."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

t = Thing('deep-bridge', colors)
LOW, SPAN, RISE = -2.8, 2.95, 1.9
MIDS = (-3.55, 3.55)
def solid(x, z): return all(((x-m)/SPAN)**2+((z-LOW)/RISE)**2 > 1.12 for m in MIDS)
face = []
for side in (-1, 1):
    for r in range(6):
        z, off = LOW+.45*r, .4*(r % 2)
        for i in range(-10, 11):
            x = i*.8+off
            if abs(x) < 8.1 and solid(x, z+.2): face.append(stone(x, side*2.02, z, .78, .44, .435))
    face += [s for m in MIDS for s in arch(m, side*2.08, LOW, SPAN, .36, RISE, .5, 13)]
    face += [Solid.box((.5, .1, .5), 'Gold', (m, side*2.36, -.86)) for m in MIDS]
t.add('full/face', face)
def barrel(m):
    P = [[(m+(SPAN+q)*math.cos(math.pi*i/12), LOW+(RISE+q)*math.sin(math.pi*i/12)) for i in range(13)] for q in (.02, .12)]
    return [Solid.loft([[vec(x, y, z) for x, z in (P[0][i], P[0][i+1], P[1][i+1], P[1][i])] for y in (-1.75, 1.75)], 'Shade') for i in range(12)]
t.add('full/barrel', barrel(MIDS[0])+barrel(MIDS[1]))
t.add('full/pier', [stone(0, 0, LOW, 1.5, 4.9, .42, 'Flint')]+[stone(0, s*2.32, LOW+.42, .9, .34, 1.9, 'Ash') for s in (-1, 1)]+[Solid.box((.12, .06, 1.3), 'Gold', (0, s*2.51, LOW+.72)) for s in (-1, 1)])
t.add('full/deck', [stone(-7.88+1.05*i+(.26 if j % 2 else 0), -1.65+1.1*j, -.13, 1.03, 1.08, .145, R.choice(['Lime', 'Ash', 'Mist', 'Lime'])) for i in range(16) for j in range(4)])
rail, lamps = [], []
for s in (-1, 1):
    y = s*2.1
    for i in range(9):
        x = max(-8.1, min(8.1, -8.4+2.1*i)); tall = i in (0, 3, 5, 8)
        rail += [stone(x, y, -.1, .5, .52, 1.05 if tall else .82, 'Ash'), stone(x, y, .95 if tall else .72, .6, .62, .13, 'Lime')]
        if tall: lamps += lantern(x, y, 1.08, .62)
    rail += [stone(-7.3+2.08*i, y, -.05, 1.72, .36, .24, 'Flint') for i in range(8)]+[stone(-7.3+2.08*i, y, .46, 1.72, .34, .17, 'Lime') for i in range(8)]+[stone(-7.3+2.08*i+q, y, .15, .2, .26, .34, 'Mist') for i in range(8) for q in (-.5, 0, .5)]
t.add('full/rail', rail)
t.add('full/lamps', lamps)
t.save()
