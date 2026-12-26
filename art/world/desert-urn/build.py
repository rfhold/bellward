"""Thrown amphorae, corded pannier and folded cloth."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

t = Thing('desert-urn', {
    'Clay': (174, 84, 52), 'Slip': (207, 125, 79), 'Sand': (226, 172, 107),
    'Neck': (110, 57, 41), 'Inside': (56, 35, 34), 'Reed': (167, 125, 78),
    'Cord': (104, 69, 49), 'Linen': (189, 151, 102), 'Indigo': (61, 101, 101)})


def amphora(x, y, scale, a, clay, stripe):
    profile = [(-.08, .14), (.08, .16), (.5, .298), (.66, .316), (.71, .311),
               (.79, .27), (.88, .13), (1, .117), (1.014, .154), (1.07, .16),
               (1.07, .111), (.9, .084), (.78, .174)]
    bands = ['Neck', clay, clay, stripe, clay, clay, clay, 'Neck', stripe, clay, 'Neck', 'Inside']
    pot = Solid.loft([[ring(k*math.tau/10 + a, r, z) for k in range(10)] for z, r in profile],
                     lambda i, k: bands[i], 'Neck', 'Inside')
    parts = [pot]
    for side in (-1, 1):
        path = [ring(a, side*r, z) for r, z in ((.108, .963), (.29, .974), (.357, .862), (.284, .683))]
        parts.append(tube(path, [.031, .035, .033, .042], clay, 5))
    return [p.turned(Matrix.Scale(scale, 4)).moved(x, y, 0) for p in parts]


t.add('full/amphora', amphora(-.26, .2, 1.09, -.22, 'Clay', 'Sand') +
      amphora(.34, .12, .76, .83, 'Slip', 'Neck') +
      amphora(-.48, -.35, .56, 1.1, 'Slip', 'Indigo'))

pack = []
outline = [(-.27, -.21), (.27, -.21), (.34, -.14), (.34, .14),
           (.27, .21), (-.27, .21), (-.34, .14), (-.34, -.14)]
for x, z, width, mat in [(0, -.065, 1, 'Reed'), (.02, .315, .94, 'Linen'), (-.03, .41, .91, 'Indigo')]:
    h = .395 if z < 0 else .107
    pack.append(Solid.loft([[vec(x + u*s*width, v*s, z + h*q) for u, v in outline]
                            for q, s in ((0, .92), (.63, 1), (1, .93))], mat))
for x in (-.202, .19):
    for y, z, dy, dz in [(-.21, -.04, .01, .57), (.21, -.04, -.01, .57), (-.21, .52, .42, 0)]:
        pack.append(tube([(x, y, z), (x, y+dy, z+dz)], [.019, .019], 'Cord', 5))
t.add('full/pack', [p.turned(Quaternion(UP, .12)).moved(.135, -.397, 0) for p in pack])
t.save()
