"""The gate of a wooden fort. The way through is 4.4 m wide, and the doors stand open to the inside."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'fort-parts'))
from fort import *

t = Thing('fort-gate', colors)
def pier(s): return [stake(s*(2.42+.42*i), y, h, .23) for i, h in enumerate((4.7, 4.3, 3.9)) for y in (-.32, .32)]
t.add('full/piers', pier(-1)+pier(1))
t.add('full/ties', [Solid.box((1.38, 1.2, .16), 'Binding', (s*2.84, 0, z)) for s in (-1, 1) for z in (1.15, 2.75)])
t.add('full/beam', [tube([(-3.5, -.02, 3.52), (3.5, .02, 3.62)], [.25, .22], bark, 8, cap='Sap'), tube([(-2.9, .1, 4.12), (3., .1, 4.06)], [.17, .15], bark, 7, cap='Sap')]+[rail((x, .05, 3.55), (x+.1, .06, 4.78+.2*(i % 2)), .1) for i, x in enumerate((-1.7, -1., -.35, .35, 1., 1.7))])
def door(s):
    hinge = vec(s*2.24, .42, 0)
    parts = [stake(.2+.4*i, 0, R.uniform(2.5, 2.8), .18, z=.08) for i in range(5)]+[Solid.box((2.05, .1, .2), 'Board', (1.02, -.2, z)) for z in (.55, 1.75)]
    return [p.turned(Matrix.Rotation(rad(82 if s > 0 else 98), 4, 'Z')).moved(hinge) for p in parts]
t.add('full/doors', door(-1)+door(1))
t.add('full/cloth', cloth(-2.86, -.62, 3.35, 1., 1.9)+cloth(2.86, -.62, 3.35, 1., 1.9))
t.add('full/skull', skull(0, -.36, 3.62, 1.55))
t.add('full/torches', torch(-2.1, -.78, 2.6)+torch(2.1, -.78, 2.6))
t.add('full/bank', [bank(-3.6, -2.3, 0., .85), bank(2.3, 3.6, 0., .85)])
t.save()
