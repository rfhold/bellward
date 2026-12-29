"""A sand bed with moulds. Bars of rare metal cool in it."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'ember-parts'))
from ember import *

t = Thing('ember-casting', colors)
t.add('full/frame', [Solid.box((3.1, .2, .34), 'Dull', (0, s*.85, -.1)) for s in (-1, 1)]+[Solid.box((.2, 1.6, .34), 'Dull', (s*1.45, 0, -.1)) for s in (-1, 1)]+[Solid.box((2.75, 1.55, .24), 'Soot', (0, 0, -.1))])
t.add('full/feed', [Solid.box((2.5, .14, .03), 'glow gold', (0, .52, .14)), Solid.box((.24, .5, .03), 'glow gold', (0, .74, .14))])
M = ('glow gold', 'glow ember', 'glow ember', 'Crust', 'Steel', 'Edge')
t.add('full/bars', [Solid.box((.28, .78, .07), M[i], (-1.06+.425*i, -.1, .13)) for i in range(6)])
t.add('full/tongs', [beam((.9, -1.15, .3), (1.5, -.35, .34), .05, .05, 'Iron'), beam((1.02, -1.18, .3), (1.42, -.3, .34), .05, .05, 'Iron')])
t.save()
