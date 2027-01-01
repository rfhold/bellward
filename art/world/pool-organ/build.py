"""Dripstone that grew into pillars beside the pool. Water runs over its basins into the lake."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, D0=(74, 104, 112), D1=(112, 146, 150), D2=(160, 188, 184), D3=(188, 204, 194), D4=(214, 220, 206), **{'glow pool': (28, 98, 122), 'glow pool pale': (62, 158, 176)})
t = Thing('pool-organ', colors); st = lit('D0', 'D1', 'D2', 'D3', 'D4', rough=.12)
def drip(x, y, h, r, n=10):
    """A pillar with a soft waist and rings."""
    k = max(4, int(h/.38)); R0 = R.uniform(0, 1)
    return Solid.loft([ring(x+.05*math.sin(i+R0*6), y, -.1+h*i/k, r*(1.25-.95*(i/k)**.8)*(1.10 if i % 2 else .95)+.03, n, R0) for i in range(k+1)], 'rock', cap0='rock', cap1='rock').painted(st)
t.add('full/pillars', [drip(*p) for p in ((0, 1.0, 5.2, 1.0), (-1.35, .75, 3.9, .78), (1.35, .8, 4.3, .82), (-2.45, .5, 2.6, .6), (2.45, .55, 2.9, .62), (-.65, .15, 2.7, .55), (.75, .1, 2.2, .5), (-3.2, .2, 1.5, .42), (3.15, .2, 1.7, .44), (-1.7, -.1, 1.4, .4), (1.8, -.15, 1.2, .38))])
# Basins with raised rims, each lower than the last, and the water in them shines.
for x, y, z, r in ((0, -.75, .95, .85), (-1.15, -1.35, .60, .85), (1.1, -1.45, .55, .9), (.0, -2.15, .25, 1.05)):
    P = lambda z, k: [vec(x+math.cos(a)*r*k*(1+.08*math.sin(3*a+x*5)), y+math.sin(a)*r*k*.82*(1+.06*math.cos(4*a+y)), z) for a in [q*math.tau/14 for q in range(14)]]
    t.add('full/basins', [Solid.loft([P(-.1, .80), P(z*.55, .92), P(z, 1.06), P(z+.07, 1.0), P(z+.02, .88), P(z-.01, .86)], 'rock', cap0='rock', cap1='glow pool').painted(lambda Q, m: m if m == 'glow pool' else st(Q, m)), Solid.loft([P(z-.02, .55), P(z+.012, .50)], 'glow pool pale', cap0='glow pool pale', cap1='glow pool pale')])
    for a in (-1.2, -1.7, -2.1):
        e = vec(x+math.cos(a)*r*1.05, y+math.sin(a)*r*.86, z); h = min(z*.7, R.uniform(.2, .5)); t.add('full/hangs', [Solid.loft([ring(e.x, e.y, z-.02, .09, 5), ring(e.x, e.y, z-h, .02, 5)], 'D3', cap0='D3')])
t.save()
