"""Leaning pillars of basalt round a vent that still glows."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, B0=(44, 34, 44), B1=(66, 50, 60), B2=(92, 70, 78), B3=(124, 96, 98), **{'glow slag': (255, 104, 36), 'glow heart': (255, 196, 92)})
t = Thing('ember-crown', colors); tone = lit('B0', 'B1', 'B2', 'B3')
for k in range(13):
    a = k*math.tau/13+R.uniform(-.1, .1); far = R.uniform(1.15, 1.75); r = R.uniform(.30, .44); h = (2.0, 3.9, 2.7, 4.6, 1.7, 3.2)[k % 6]*R.uniform(.92, 1.08)
    c, s = math.cos(a), math.sin(a); lean = .34 if k % 6 != 4 else .1
    base, top = vec(c*far, s*far*.8, -.1), vec(c*(far+lean*h*.55), s*(far*.8+lean*h*.5), h)
    n = [base+vec(math.cos(q)*r, math.sin(q)*r, 0) for q in [i*math.tau/6+a for i in range(6)]]
    u = [top+vec(math.cos(q)*r*.94, math.sin(q)*r*.94, R.uniform(-.10, .10)) for q in [i*math.tau/6+a for i in range(6)]]
    m = [p.lerp(q, .5) for p, q in zip(n, u)]
    t.add('full/pillars', [Solid.loft([n, [p+(q-p)*1.0 for p, q in zip(n, m)], u], 'rock', cap0='rock', cap1='rock').painted(tone)])
t.add('full/vent', [Solid.loft([ring(0, 0, z, r, 9, .3) for z, r in ((-.1, 1.05), (.45, .95), (.6, .75))], 'rock', cap0='rock', cap1='glow slag').painted(lambda P, m: 'glow slag' if min(p.z for p in P) > .55 else tone(P, m)), lump(R, (.8, .7, .3), 9).painted(shade(R, ('glow heart', 'glow slag', 'glow heart'))).moved(0, 0, .52)])
t.save()
