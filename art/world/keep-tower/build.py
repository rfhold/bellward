"""A watchtower of Frost Keep: a stone foot, braced legs and a gable roof under snow."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'keep-parts'))
from keep import *

t = Thing('keep-tower', colors)
foot = []
for s in (-1, 1):
    foot += courses(-1.5, 1.5, lambda x: 1.5, s*1.2, .56, white=False)
    foot += [b.turned(Matrix.Rotation(rad(90), 4, 'Z')) for b in courses(-.92, .92, lambda x: 1.5, s*1.2, .56, white=False)]
t.add('full/foot', foot+[Solid.box((2.9, 2.9, .12), 'Lit', (0, 0, 1.24)), snow(.9, -1.2, 1.36, 1., .6, .16), snow(-1.1, .9, 1.36, .7, 1., .16)])
P = lambda a, b, z: (a*(1.22-.045*z), b*(1.22-.045*z), z)
t.add('full/legs', [beam(P(a, b, 1.2), P(a, b, 6.1), .24, .24, 'Bark') for a in (-1, 1) for b in (-1, 1)])
brace = []
for s in (-1, 1):
    brace += [beam(P(-1, s, 1.6), P(1, s, 3.8), .13, .13, 'Knot'), beam(P(1, s, 1.6), P(-1, s, 3.8), .13, .13, 'Knot'), beam(P(s, -1, 1.6), P(s, 1, 3.8), .13, .13, 'Knot'), beam(P(s, 1, 1.6), P(s, -1, 3.8), .13, .13, 'Knot')]
t.add('full/braces', brace)
t.add('full/floor', [Solid.box((.44, 3., .14), ('Plank', 'Board')[i % 2], (-1.32+.44*i, 0, 3.95)) for i in range(7)]+[beam((-1.5, s*1.4, 4.82), (1.5, s*1.4, 4.82), .12, .12, 'Bark') for s in (-1, 1)]+[beam((s*1.4, -1.5, 4.82), (s*1.4, 1.5, 4.82), .12, .12, 'Bark') for s in (-1, 1)]+[Solid.box((.4, .08, .72), ('Board', 'Plank')[i % 2], (-1.2+.48*i, -1.4, 4.08)) for i in range(6)])
roof = []
for s in (-1, 1):
    roof += [beam((0, 0, 7.12), (s*1.85, 0, 5.85), 3.5, .14, 'Board'), beam((s*.12, .04, 7.24), (s*1.72, .04, 6.12), 3.3, .2, 'Powder'), beam((0, s*1.72, 7.22), (0, s*1.72, 7.22+.01), .2, .2, 'Bark')]
    roof += [beam((-1.95, s*1.72, 5.72), (.3, s*1.72, 7.42), .15, .2, 'Bark'), beam((1.95, s*1.72, 5.72), (-.3, s*1.72, 7.42), .15, .2, 'Bark')]
t.add('full/roof', roof)
t.add('full/lamps', lamp(-1.55, -1.72, 5.9)+lamp(1.55, -1.72, 5.9))
t.add('full/ladder', [rail((s*.24, 2.3, -.1), (s*.24, 1.55, 4.1), .05) for s in (-1, 1)]+[rail((-.24, 2.3-.75*(z+.1)/4.2, z), (.24, 2.3-.75*(z+.1)/4.2, z), .035) for z in (.4, .85, 1.3, 1.75, 2.2, 2.65, 3.1, 3.55)])
t.add('full/cloth', cloth(0, -1.62, 4.1, 1., 1.9, 'Red', False)+antlers(0, -1.68, 3.75, .7))
t.save()
