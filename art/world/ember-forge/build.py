"""The great forge: a wide furnace with two stacks, bellows and a tap that never goes cold."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'ember-parts'))
from ember import *

t = Thing('ember-forge', colors)
def tier(x0, x1, y0, y1, z, h, m): return [Solid.box(((x1-x0)/n-.03, y1-y0, h-.02), R.choice(m), (x0+(i+.5)*(x1-x0)/n, (y0+y1)/2, z)) for n in (max(1, round((x1-x0)/.8)),) for i in range(n)]
B = ('Brick', 'Brick', 'Mortar', 'Fireclay', 'Scoria')
body = []
for i in range(5):
    in_ = .1*i
    for a, b in ((-2.7+in_, -.85), (.85, 2.7-in_)): body += tier(a, b, -1.45+in_, 1.5-in_*.6, -.1+.5*i, .5, B)
    body += tier(-.85, .85, -.4 if i < 3 else -1.45+in_, 1.5-in_*.6, -.1+.5*i, .5, B)
t.add('full/body', body)
t.add('full/arch', [Solid.loft([[vec(math.cos(a)*r, y, .72+math.sin(a)*r) for r, y in ((.8, -1.62), (1.18, -1.62), (1.18, -1.2), (.8, -1.2))] for a in (math.pi*k/8, math.pi*(k+1)/8)], 'Fireclay' if k % 2 else 'Oxide') for k in range(8)]+[Solid.box((.36, .42, .82), 'Fireclay', (s*.99, -1.41, -.1)) for s in (-1, 1)])
t.add('full/fire', [Solid.box((1.6, .1, 1.35), 'glow ember', (0, -.48, .1)), Solid.box((1.05, .1, .75), 'glow gold', (0, -.56, .12)), flame(-.35, -.8, .15, .26, .8), flame(.3, -.78, .15, .3, .95), flame(0, -.95, .12, .2, .6, 'glow gold')])
t.add('full/shoulder', tier(-2.2, 2.2, -1.0, 1.15, 2.4, .42, B)+[Solid.box((4.7, 2.35, .12), 'Iron', (0, .05, 2.36))])
for s, h in ((-1, 6.3), (1, 5.3)):
    n = int((h-2.8)/.5)
    t.add(f'full/stack{s}', [tube([(s*1.25, .15, 2.75+.5*i), (s*1.25, .15, 3.23+.5*i)], [.74-.035*i, .72-.035*i], R.choice(('Brick', 'Mortar', 'Oxide')), 8, turn=.2*(i % 2)) for i in range(n+1)]+[band(s*1.25, .15, 3.2+1.0*i, .8-.07*i, .13, 'Iron', 8) for i in range(3)])
    z = 2.75+.5*n+.48
    t.add(f'full/mouth{s}', [band(s*1.25, .15, z, .62, .2, 'Iron', 8), band(s*1.25, .15, z+.2, .42, .03, 'glow ember', 8)])
    t.add(f'full/bellows{s}', [Solid.loft([[vec(s*(2.75+x), y*w, z) for y, z in ((-.5, .35), (.5, .35), (.5, .35+u), (-.5, .35+u))] for x, w, u in ((0, .25, .25), (.35, .9, .75), (1.05, 1., .95))], lambda i, k: 'Hide' if k % 2 else 'Heart', cap1='Hide'), beam((s*3.75, 0, 1.3), (s*4.15, 0, 1.75), .09, .09, 'Wood')]+[beam((s*x, y, -.1), (s*x, y, .4), .13, .13, 'Char') for x in (3.05, 3.7) for y in (-.35, .35)])
t.add('full/slits', [Solid.box((.16, .06, .55), 'glow ember', (s*1.85, -1.4+.16, .75)) for s in (-1, 1)])
t.add('full/tap', [Solid.box((.7, .9, .22), 'Soot', (0, -1.95, -.1)), Solid.box((.3, .92, .04), 'glow gold', (0, -1.95, .11))])
t.add('full/coal', [spoil(R, s*x, y, R.uniform(.4, .75)) for s, x, y in ((1, 3.6, .9), (1, 3.1, 1.2), (-1, 3.4, 1.1))])
t.save()
