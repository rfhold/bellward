"""The gate of a wooden fort. The way through is 4.4 m wide, and the doors stand open to the inside."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'fort-parts'))
from fort import *

t = Thing('fort-gate', colors)
def pier(s): return [stake(s*(2.42+.42*i), y, h, .23) for i, h in enumerate((4.7, 4.3, 3.9)) for y in (-.32, .32)]
t.add('full/piers', pier(-1)+pier(1))
def band(s, z, up):   # Rope round all six logs.
    P = [(-.7, -.36), (-.5, -.58), (.5, -.58), (.7, -.36), (.7, .36), (.5, .58), (-.5, .58), (-.7, .36)]
    f = lambda k, h: [vec(s*2.84+a*k, b*k, z+h) for a, b in P]
    return Solid.loft([f(.97, up), f(1.03, up+.035), f(1.03, up+.075), f(.97, up+.11)], lambda i, k: tone('Binding', (.8, 1, 1.15)[i]*(1, .9)[k % 2]))
t.add('full/ties', [band(s, z, .1*i) for s in (-1, 1) for z in (1.05, 2.7) for i in range(3)])
t.add('full/beam', [tube([(-3.5, -.02, 3.52), (3.5, .02, 3.62)], [.25, .22], bark, 8, cap='Sap'), tube([(-2.9, .1, 4.12), (3., .1, 4.06)], [.17, .15], bark, 7, cap='Sap')]+[stake(x, .05, h, .11, (.08, 0), z=3.55) for x, h in ((-1.75, 4.7), (-1.2, 5.0), (-.66, 4.75), (.62, 4.9), (1.15, 5.1), (1.72, 4.72))]+[w for x in (-1.45, 1.42) for w in wound((x-.1, 0, 3.56), (x+.1, 0, 3.57), .245, turns=2, thin=.09)])
def door(s):
    hinge = vec(s*2.24, .42, 0)
    parts = [stake(.2+.4*i, 0, R.uniform(2.5, 2.8), .18, z=.08) for i in range(5)]+[Solid.box((2.05, .1, .2), 'Board', (1.02, -.2, z)) for z in (.55, 1.75)]
    return [p.turned(Matrix.Rotation(rad(82 if s > 0 else 98), 4, 'Z')).moved(hinge) for p in parts]
t.add('full/doors', door(-1)+door(1))
t.add('full/cloth', cloth(-2.86, -.62, 3.35, 1., 1.9)+cloth(2.86, -.62, 3.35, 1., 1.9))
t.add('full/skull', skull(0, -.36, 3.62, 1.55))
t.add('full/torches', torch(-2.1, -.78, 2.6)+torch(2.1, -.78, 2.6))
t.add('full/bank', [bank(-3.6, -2.3, 0., .85), bank(2.3, 3.6, 0., .85)]); t.add('full/foot', foot(-3.5, -2.4, 0., .85)+foot(2.4, 3.5, 0., .85))
t.save()
