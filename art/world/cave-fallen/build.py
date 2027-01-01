"""A great cap that broke off and lies on its edge, its shining gills to the front. The stem still stands beside it."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, Cap0=(66, 38, 100), Cap1=(96, 56, 134), Cap2=(128, 78, 160), Cap3=(160, 108, 184), Spot=(222, 196, 220), Stem0=(140, 146, 158), Stem1=(184, 190, 194), Stem2=(222, 224, 220), **{'glow gill': (58, 214, 184), 'glow gill deep': (30, 142, 132), 'glow thread': (150, 246, 222)})

t = Thing('cave-fallen', colors); cap = lit('Cap0', 'Cap1', 'Cap2', 'Cap3', rough=.14); stem = lit('Stem0', 'Stem1', 'Stem2', rough=.3)
# The disc stands on its rim and leans back. Local z is the way the gills look.
m = Matrix.Translation((.2, .25, 1.72)) @ Matrix.Rotation(rad(64), 4, 'X'); N = 18; r = 2.45
P = lambda z, q, notch=0.: [vec(math.cos(a)*r*q*(1+.05*math.sin(3*a)-(notch if i in (4, 5) else 0)), math.sin(a)*r*q*(1+.04*math.sin(5*a)-(notch if i in (4, 5) else 0)), z) for i, a in enumerate([i*math.tau/N for i in range(N)])]
t.add('full/cap', [s.turned(m) for s in ([Solid.loft([P(-1.15, .15), P(-1.0, .50), P(-.68, .80), P(-.25, .98, .2), P(.02, 1.0, .25), P(.10, .93, .25)], 'rock', cap0='rock', cap1='rock').painted(cap), Solid.loft([P(.08, .92, .25), P(.16, .55), P(.13, .2)], 'glow gill', cap1='glow gill'), Solid.loft([ring(0, 0, .1, .55, 10), ring(.04, 0, .5, .48, 10), ring(.1, .02, .62, .3, 10)], 'rock', cap1='rock').painted(stem)]
      +[beam((math.cos(a)*r*.28, math.sin(a)*r*.28, .17), (math.cos(a)*r*.88, math.sin(a)*r*.88, .13), .07, .12, 'glow gill deep') for a in [(i+.5)*math.tau/N for i in range(N)]]
      +[lump(R, (w, w, .22), 8).painted(lit('Cap3', 'Spot')).moved(math.cos(a)*d, math.sin(a)*d, z) for a, d, z, w in ((.5, 1.3, -.98, .6), (1.7, 1.7, -.8, .5), (2.9, 1.0, -1.12, .6), (4.4, 1.5, -.9, .55), (5.4, 1.9, -.68, .5))])])
# The torn stem.
t.add('full/stem', [Solid.loft([[vec(-2.6+math.cos(a)*q, .3+math.sin(a)*q, z+(j if i % 2 else 0)) for i, a in enumerate([i*math.tau/11 for i in range(11)])] for z, q, j in ((-.1, 1.0, 0), (.25, .75, 0), (.9, .62, 0), (1.5, .66, .5), (1.2, .42, .0))], 'rock', cap0='rock', cap1='Stem0').painted(stem)])
t.add('full/young', mushroom(-1.6, -1.2, .5, .7, 9)+mushroom(2.7, -.3, .6, .9, 9)+mushroom(-3.3, -.6, .4, .5, 8))
t.save()
