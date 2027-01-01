"""The great forge: a wide furnace with two stacks, bellows and a tap that never goes cold."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'ember-parts'))
from ember import *

t = Thing('ember-forge', colors)
B = ('Brick', 'Brick', 'Mortar', 'Fireclay', 'Scoria')
body = []
for i in range(5):
    in_ = .1*i
    for a, b in ((-2.7+in_, -.85), (.85, 2.7-in_)): body += tier(a, b, -1.45+in_, 1.5-in_*.6, -.1+.5*i, .5, B, i % 2)
    body += tier(-.85, .85, -.4 if i < 3 else -1.45+in_, 1.5-in_*.6, -.1+.5*i, .5, B, i % 2)
t.add('full/body', body)
t.add('full/arch', [Solid.loft([[vec(math.cos(a)*r, y, .72+math.sin(a)*r) for r, y in ((.8, -1.62), (1.18, -1.62), (1.18, -1.2), (.8, -1.2))] for a in (math.pi*k/8, math.pi*(k+1)/8)], 'Fireclay' if k % 2 else 'Oxide') for k in range(8)]+[Solid.box((.36, .42, .82), 'Fireclay', (s*.99, -1.41, -.1)) for s in (-1, 1)])
t.add('full/fire', [Solid.box((1.6, .1, 1.35), 'glow ember', (0, -.48, .1)), Solid.box((1.05, .1, .75), 'glow gold', (0, -.56, .12)), *H.flame(-.35, -.8, .15, 1.4, 'glow ember', 'glow gold'), *H.flame(.32, -.78, .15, 1.6, 'glow ember', 'glow gold'), *H.flame(0, -.95, .12, 1.1, 'glow gold', 'glow gold')])
t.add('full/shoulder', tier(-2.2, 2.2, -1.0, 1.15, 2.4, .42, B, 0, .62, True)+[Solid.box((4.7, 2.35, .12), 'Iron', (0, .05, 2.36))])
for s, h in ((-1, 6.3), (1, 5.3)):
    n = int((h-2.8)/.5)
    t.add(f'full/stack{s}', [q for i in range(n+1) for q in H.drum(R, .34, .75-.035*i, 2.75+.5*i, 3.24+.5*i, 7, ('Brick', 'Mortar', 'Oxide', 'Brick'), (s*1.25, .15), .45*(i % 2))]+[band(s*1.25, .15, 3.2+1.0*i, .8-.07*i, .13, 'Iron', 10) for i in range(3)])
    z = 2.75+.5*n+.48
    t.add(f'full/mouth{s}', H.drum(R, .42, .64, z, z+.22, 8, 'Iron', (s*1.25, .15))+[band(s*1.25, .15, z+.05, .43, .05, 'glow ember', 8)])
    t.add(f'full/bellows{s}', bellows(s, 2.72, 0, .36)+[beam((s*3.75, 0, 1.3), (s*4.15, 0, 1.75), .09, .09, 'Wood')]+[beam((s*x, y, -.1), (s*x, y, .4), .13, .13, 'Char') for x in (3.05, 3.7) for y in (-.35, .35)])
t.add('full/slits', [Solid.box((.16, .06, .55), 'glow ember', (s*1.85, -1.4+.16, .75)) for s in (-1, 1)])
t.add('full/tap', [Solid.box((.7, .9, .22), 'Soot', (0, -1.95, -.1)), Solid.box((.3, .92, .04), 'glow gold', (0, -1.95, .11))])
t.add('full/coal', [spoil(R, s*x, y, R.uniform(.4, .75)) for s, x, y in ((1, 3.6, .9), (1, 3.1, 1.2), (-1, 3.4, 1.1))])
t.save()
