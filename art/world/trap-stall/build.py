"""The furrier's counter: rolled furs in front, capes on a rail behind, a roof of hide under snow."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'trap-parts'))
from trap import *

t = Thing('trap-stall', colors)
t.add('full/posts', [tube([(s*1.6, y, -.15), (s*1.6, y, h)], [.11, .09], bark, 6, cap='Sap') for s in (-1, 1) for y, h in ((.75, 2.75), (-.35, 2.3))]+[rail((-1.75, .75, 2.66), (1.75, .75, 2.7), .08), rail((-1.75, -.35, 2.22), (1.75, -.35, 2.26), .08), rail((-1.6, .62, 1.95), (1.6, .62, 1.95), .05)])
t.add('full/roof', [Solid.loft([[vec(-1.86+.465*i, y, z-.09*math.sin(math.pi*(i % 4)/4)-d) for y, z, d in ((-.5, 2.32, 0), (.2, 2.55, 0), (.98, 2.88, 0), (.98, 2.88, .05), (.2, 2.55, .05), (-.5, 2.32, .05))] for i in range(9)], lambda i, k: tone(('Hide', 'Bear')[i//2 % 2], (.92, 1.05, 1, .8, .8, 1)[k]*(1, .94)[i % 2]), 'Bear')]
      +[Solid.loft([[vec(-1.62+.465*i+a*k, -.52-d-.03*k, z-(.1 if a == 0 else 0)*(k < 1)) for a, k in ((-.21, 1), (.21, 1), (.21, .99), (0, .9), (-.21, .99))] for z, d in ((2.02, .02), (2.33, 0))], tone(('Bear', 'Hide')[i//2 % 2], (1.08, .94)[i % 2])) for i in range(0)]
      +[planks(R, ((-1.84+.41*i, -.5, 2.0+.06*(i % 2)), (-1.46+.41*i, -.5, 2.06-.06*(i % 2)), (-1.84+.41*i, -.5, 2.33), (-1.46+.41*i, -.5, 2.33)), ('Bear', 'Hide')[i % 2], .5, .05)[0] for i in range(9)]
      +[mantle(R, ((-1.8, .1, 2.54), (1.8, .1, 2.54), (-1.8, .96, 2.9), (1.8, .96, 2.9)), .1, 1., 0, .74, .2)])
t.add('full/counter', [Solid.box((3.1, .72, .1), 'Plank', (0, -.92, .86))]+[Solid.box((.3, .06, .84+.03*(i % 2)), ('Board', 'Plank')[i % 2], (-1.38+.306*i, -1.18, .0)) for i in range(10)]+[Solid.box((.1, .6, .86), 'Board', (s*1.46, -.9, 0)) for s in (-1, 1)])
t.add('full/rolls', roll(-1.1, -.95, .96, 'Fox', turn=84)+roll(-.8, -.95, .96, 'Wolf', turn=95)+roll(-.95, -.95, 1.2, 'Hare', turn=88)+roll(-.42, -.95, .96, 'Bear', .72, .16, 90))
t.add('full/furs', [Solid.box((.62, .5, .07), m, (.42+R.uniform(-.03, .03), -.93, .96+.07*i)) for i, m in enumerate(('Bear', 'Hide', 'Wolf', 'Fox'))]+[Solid.box((.3, .24, .16), m, (1.18, -1.05+.27*i, .96)) for i, m in enumerate(('Hide', 'Bear'))])
t.add('full/capes', [q for x, m in ((-1.15, 'Wolf'), (-.4, 'Bear'), (.4, 'Blue'), (1.15, 'Fox')) for q in ([Solid.loft([[vec(x+math.cos(q*math.tau/12)*w*(1.08 if q % 2 else .88), .6+math.sin(q*math.tau/12)*.11*(1.25 if q % 2 else .8), z) for q in range(12)] for w, z in ((.31, .8), (.26, 1.4), (.2, 1.75), (.08, 1.95))], lambda i, k, m=m: tone(m, 1.1 if k % 2 else .86)), Solid.box((.36, .22, .14), 'Hare', (x, .58, 1.76))])])
t.add('full/lamp', lamp(1.25, -.52, 2.2))
t.save()
