"""The gate of Frost Keep. The way through is 4.2 m wide, and one door lies broken beside it."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'keep-parts'))
from keep import *

t = Thing('keep-gate', colors)
t.add('full/piers', courses(-3., -2.12, lambda x: 3.2, 0, 1.1)+courses(2.12, 3., lambda x: 2.75, 0, 1.1))
t.add('full/posts', [beam((s*2.2, y, -.1), (s*2.2, y, 4.1), .3, .3, 'Bark') for s in (-1, 1) for y in (-.5, .5)])
t.add('full/beams', [beam((-3.1, y, 3.95), (3.1, y, 4.05), .28, .34, 'Bark') for y in (-.5, .5)]+[beam((x, -.95, 4.28), (x, .95, 4.28), .2, .16, 'Knot') for x in (-2.4, -1.2, 0, 1.2, 2.4)]+[beam((s*2.2, -.5, 3.1), (s*1.3, -.5, 3.9), .18, .18, 'Knot') for s in (-1, 1)])
t.add('full/snow', [snow(-1.7, 0, 4.36, 2.3, 1.7, .22), snow(1.1, .1, 4.36, 3., 1.5, .26)]+icicles(R, (-2.9, -.66, 3.84), (2.9, -.66, 3.9), 22, .5)); t.add('full/bind', [w for s in (-1, 1) for y in (-.5, .5) for w in wound((s*2.2, y, 3.5), (s*2.2, y, 3.72), .235)]); t.add('full/drift', [drift(-3.3, -2.2, -.55, .7, .36), drift(2.2, 3.3, -.55, .7, .34)])
door = [Solid.box((.36, .12, 2.5+.2*(i % 2)), tone(('Board', 'Plank')[i % 2], R.uniform(.86, 1.1)), (.2+.38*i, 0, .05)) for i in range(5)]+[Solid.box((1.9, .1, .18), 'Iron', (.95, -.1, z)) for z in (.6, 1.9)]
t.add('full/door', [p.turned(Matrix.Rotation(rad(98), 4, 'Z')).moved(-2.05, .6, 0) for p in door])
t.add('full/wreck', [beam((2.3, 1.2, .1), (2.75, 2.6, .5), .34, .1, 'Board'), beam((2.6, 1., .5), (2.3, 2.5, .15), .3, .1, 'Plank'), beam((2.9, 1.3, .1), (2.45, 2.2, .9), .3, .1, 'Board')])
t.add('full/fires', brazier(-2.6, -1.25)+brazier(2.6, -1.25))
t.add('full/skull', antlers(0, -.78, 4.1, 1.35))
t.save()
