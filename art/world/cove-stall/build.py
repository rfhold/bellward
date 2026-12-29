"""A shop made of half a boat that stands on its end, with a plank on two casks before it."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cove-parts'))
from cove import *

t = Thing('cove-stall', colors)
# Cut the boat in the middle and set it up: its open side looks forward.
half = [p.turned(Matrix.Rotation(-math.pi/2, 4, 'Y')).turned(Matrix.Rotation(-math.pi/2, 4, 'Z')) for p in hull(6.4, 2.5, .95)]
half = [p for p in half if min(v.z for v in p.points()) > -.3]
t.add('full/boat', [p.moved(0, 1.75, -.05) for p in half])
t.add('full/shelves', [Solid.box((w, .62, .07), 'Plank', (0, 1.25, z)) for w, z in ((1.9, .75), (1.7, 1.45), (1.2, 2.1))])
t.add('full/wares', cask(-.6, 1.25, .82, .6)+cask(.62, 1.25, .82, .55, 'Oak')+crate(0, 1.22, .82, .5, .4, .3)+heap(0, 1.22, .9, .4, .3, .16, 'Fish', 7)+[Solid.loft([ring(x, 1.2, 1.52+z, r, 7) for z, r in ((0, .08), (.2, .09), (.28, .03), (.36, .03))], m, cap1='Cream') for x, m in ((-.55, 'Green'), (-.32, 'Blue'), (-.08, 'Green'), (.2, 'Plum'), (.46, 'Red'))]+heap(.05, 1.2, 2.17, .6, .3, .17, 'Hull', 6))
t.add('full/counter', cask(-1.1, -.95, 0, 1.05)+cask(1.1, -.95, 0, 1.05)+[Solid.box((3., .24, .08), ('Plank', 'Grey', 'Oak')[i], (0, -1.2+i*.26, .84)) for i in range(3)])
t.add('full/food', crate(-.55, -.95, .92, .6, .5, .2)+heap(-.55, -.95, .98, .4, .3, .17, 'Fish', 8)+crate(.3, -.95, .92, .6, .5, .2)+heap(.3, -.95, .98, .4, .3, .2, 'Hull', 7))
t.add('full/lamp', shaded(1.15, -.95, .92, .8))
t.add('full/net', [tube([(-1.25, .9, 2.5), (-1.45, .4, 1.5), (-1.5, .5, .1)], [.03, .1, .16], 'Rope', 5), tube([(1.2, .9, 2.4), (1.5, .5, 1.4), (1.55, .55, .1)], [.03, .1, .16], 'Rope', 5)])
t.save()
