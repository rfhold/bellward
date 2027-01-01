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
t.add('full/floor', [Solid.box((.44, 3., .14), ('Plank', 'Board')[i % 2], (-1.32+.44*i, 0, 3.95)) for i in range(7)]+[beam((-1.5, s*1.4, 4.82), (1.5, s*1.4, 4.82), .12, .12, 'Bark') for s in (-1, 1)]+[beam((s*1.4, -1.5, 4.82), (s*1.4, 1.5, 4.82), .12, .12, 'Bark') for s in (-1, 1)]+planks(R, ((-1.45, -1.38, 4.08), (1.45, -1.38, 4.08), (-1.45, -1.38, 4.78), (1.45, -1.38, 4.78)), 'Board', .34, .08)+[snow(x, -1.42, 4.86, .9, .2, .1) for x in (-.8, .75)])
roof, white = [], []
for s in (-1, 1):
    C = ((s*1.95, -1.78, 5.72), (s*1.95, 1.78, 5.72), (0, -1.78, 7.2), (0, 1.78, 7.2))
    roof += shingles(R, C, 'Board', 5, .46, .09)
    white += [mantle(R, C, .22, 1., 0, .62 if s < 0 else 1., .26), mantle(R, C, .5, 1., .5, 1., .28)]+icicles(R, (s*1.96, -1.6, 5.74), (s*1.96, 1.6, 5.74), 8, .36)
    roof += [beam((-2.1, s*1.76, 5.56), (.32, s*1.76, 7.5), .13, .22, 'Bark'), beam((2.1, s*1.76, 5.56), (-.32, s*1.76, 7.5), .13, .22, 'Bark'), beam((-1.5, s*1.6, 5.98), (1.5, s*1.6, 5.98), .16, .18, 'Knot')]
t.add('full/roof', roof); t.add('full/white', white+[ridge(R, (0, -1.72, 7.44), (0, 1.72, 7.44), .19, wide=.5)])
t.add('full/bell', [Solid.loft([[vec(math.cos(q*math.tau/8)*r, math.sin(q*math.tau/8)*r, z) for q in range(8)] for r, z in ((.3, 5.2), (.25, 5.3), (.19, 5.55), (.09, 5.7))], lambda i, k: tone('Brass', (1.15, .95, .85)[i]), 'Gloom'), Solid.box((.05, .05, .3), 'Iron', (0, 0, 5.68)), rope([(.02, 0, 5.2), (.06, .02, 4.9), (.03, 0, 4.62)], .02)])
t.add('full/lamps', lamp(-1.55, -1.72, 5.9)+lamp(1.55, -1.72, 5.9))
t.add('full/ladder', [rail((s*.24, 2.3, -.1), (s*.24, 1.55, 4.1), .05) for s in (-1, 1)]+[rail((-.24, 2.3-.75*(z+.1)/4.2, z), (.24, 2.3-.75*(z+.1)/4.2, z), .035) for z in (.4, .85, 1.3, 1.75, 2.2, 2.65, 3.1, 3.55)])
t.add('full/cloth', cloth(0, -1.62, 4.1, 1., 1.9, 'Red', False)+antlers(0, -1.68, 3.75, .7))
t.save()
