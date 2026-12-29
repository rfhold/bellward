"""A goblin hut dug into the ground: log walls below a roof of turf."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "wild-parts"))
from wild import *

t = Thing('den-dugout', colors)
walls = []
for s in (-1, 1):
    for i in range(5):
        z = .12 + i*.4
        walls.append(tube([(s*(1.92+R.uniform(-.04, .04)), -1.9-R.uniform(0, .25), z), (s*1.94, 2.15, z)], [.215, .2],
                          'Moss' if i == 4 else ('Bark', 'Knot')[i % 2], 7, turn=R.uniform(0, .5), cap='Sap'))
for i in range(6):
    x = -1.6+i*.64
    walls.append(tube([(x, 2.15, -.1), (x, 2.12, 2.9+.45*(1-abs(x)/1.6))], [.3, .27], ('Knot', 'Bark')[i % 2], 7, cap='Sap'))
frame = []
for s in (-1, 1):
    frame.append(limb((s*1.62, -1.95, -.2), (s*1.5, -1.92, 2.45), .17))
    # The gable poles cross high above the door.
    frame.append(limb((s*2.75, -2.1, 1.35), (-s*.6, -2.4+.12*s, 4.75), .13))
frame.append(limb((-1.95, -1.95, 2.38), (1.95, -1.9, 2.42), .16))
turf = []
for s in (-1, 1):
    for j in range(4):
        y0, y1 = -2.3+j*1.2, -2.3+(j+1)*1.2-.03
        k = R.uniform(-.08, .08)
        P = [vec(s*2.85, y0, 1.5+k), vec(s*2.85, y1, 1.5+k), vec(s*.02, y1, 3.75+k), vec(s*.02, y0, 3.75+k)]
        n = vec(s*.24, 0, .3)
        V = P + [p + n for p in P]
        F = [((0, 1, 2, 3), 'Soil'), ((7, 6, 5, 4), ('Moss', 'Fern')[(j+(s > 0)) % 2]), ((1, 0, 4, 5), 'Clod'), ((2, 1, 5, 6), 'Soil'), ((3, 2, 6, 7), 'Clod'), ((0, 3, 7, 4), 'Clod')]
        if s < 0: F = [(tuple(reversed(f)), m) for f, m in F]
        turf.append(Solid.mesh(V, F))
turf.append(tube([(0, -2.55, 3.98), (.04, 0, 3.9), (0, 2.6, 3.98)], [.25, .23, .24], 'Bark', 7, cap='Sap'))
trim = skull((0, -2.32, 2.62), 1.5, 0, .3)
for i in range(7):
    x = -1.25+i*.42
    trim.append(tube([(x, -2.12, 2.3), (x+.03, -2.16, 2.3-R.uniform(.28, .5))], [.085, 0], ('Rust', 'Bone', 'Ochre')[i % 3], 4))
for s in (-1, 1):
    for i in range(3):
        a, b = s*(2.35+i*.42), -2.35-.28*i
        trim.append(tube([(a, b, -.2), (a+s*.12, b-.1, 1.1-.16*i), (a+s*.2, b-.18, 1.55-.2*i)], [.12, .1, 0], 'Sap' if i == 1 else 'Bark', 5))
floor = [Solid.box((3.5, 4., .05), 'Deep', (0, .1, -.02)), Solid.box((3.1, .12, 2.7), 'Deep', (0, 1.72, 0))]
t.add('full/walls', walls); t.add('full/frame', frame); t.add('full/turf', turf); t.add('full/trim', trim); t.add('full/floor', floor)
t.save()
