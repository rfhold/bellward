"""The furrier's counter: rolled furs in front, capes on a rail behind, a roof of hide under snow."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'trap-parts'))
from trap import *

t = Thing('trap-stall', colors)
t.add('full/posts', [tube([(s*1.6, y, -.15), (s*1.6, y, h)], [.11, .09], bark, 6, cap='Sap') for s in (-1, 1) for y, h in ((.75, 2.75), (-.35, 2.3))]+[rail((-1.75, .75, 2.66), (1.75, .75, 2.7), .08), rail((-1.75, -.35, 2.22), (1.75, -.35, 2.26), .08), rail((-1.6, .62, 1.95), (1.6, .62, 1.95), .05)])
t.add('full/roof', [beam((0, -.42, 2.32), (0, .95, 2.86), 3.7, .08, 'Hide'), beam((-.4, .1, 2.6), (-.4, .98, 2.96), 2.7, .14, 'Drift'), beam((-.45, .3, 2.72), (-.45, .96, 2.99), 2.3, .16, 'Powder')]+[beam((x, -.45, 2.31), (x, -.5, 2.04-.1*(i % 2)), .42, .05, ('Bear', 'Hide')[i % 2]) for i, x in enumerate((-1.6, -1.17, -.74, -.31, .12, .55, .98, 1.41))])
t.add('full/counter', [Solid.box((3.1, .72, .1), 'Plank', (0, -.92, .86))]+[Solid.box((.3, .06, .84+.03*(i % 2)), ('Board', 'Plank')[i % 2], (-1.38+.306*i, -1.18, .0)) for i in range(10)]+[Solid.box((.1, .6, .86), 'Board', (s*1.46, -.9, 0)) for s in (-1, 1)])
t.add('full/rolls', roll(-1.1, -.95, .96, 'Fox', turn=84)+roll(-.8, -.95, .96, 'Wolf', turn=95)+roll(-.95, -.95, 1.2, 'Hare', turn=88)+roll(-.42, -.95, .96, 'Bear', .72, .16, 90))
t.add('full/furs', [Solid.box((.62, .5, .07), m, (.42+R.uniform(-.03, .03), -.93, .96+.07*i)) for i, m in enumerate(('Bear', 'Hide', 'Wolf', 'Fox'))]+[Solid.box((.3, .24, .16), m, (1.18, -1.05+.27*i, .96)) for i, m in enumerate(('Hide', 'Bear'))])
t.add('full/capes', [q for x, m in ((-1.15, 'Wolf'), (-.4, 'Bear'), (.4, 'Blue'), (1.15, 'Fox')) for q in ([Solid.loft([[vec(x+a*w, .6+b*.09, z) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for w, z in ((.3, .8), (.24, 1.5), (.1, 1.95))], m), Solid.box((.36, .22, .14), 'Hare', (x, .58, 1.76))])])
t.add('full/lamp', lamp(1.25, -.52, 2.2))
t.save()
