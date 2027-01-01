"""The beacon of the watch. Its keepers are gone, and a cold blue fire still burns in the basket."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, Oak0=(66, 54, 56), Oak1=(92, 76, 74), Oak2=(122, 102, 94), S0=(112, 128, 148), S1=(160, 176, 190), S2=(206, 216, 224), Iron0=(58, 62, 76), Iron1=(94, 100, 116), I1=(112, 160, 190), I2=(170, 210, 228), Red=(140, 54, 58), **{'glow cold': (96, 176, 255), 'glow cold pale': (196, 232, 255)})
t = Thing('frost-beacon', colors); snow = lit('S0', 'S1', 'S2', 'S2'); st = lit('Flint', 'Rock', 'Ledge')
bar = lambda a, b, w=.24, m='Oak1': beam(a, b, w, w, m)
t.add('full/base', [rock(1.3, 1.1, .7, ('Flint', 'Rock', 'Ledge'), 10).moved(math.cos(a)*1.15, math.sin(a)*1.05, -.1) for a in (.3, 1.4, 2.5, 3.6, 4.7, 5.7)]+[lump(R, (1.5, 1.2, .4), 10).painted(snow).moved(math.cos(a)*1.0, math.sin(a)*.95, .42) for a in (.8, 2.2, 3.5, 5.0)])
# Four leaning posts carry a platform.
t.add('full/posts', [bar((x*1.05, y*1.0, .2), (x*.62, y*.58, 3.3), .28) for x in (-1, 1) for y in (-1, 1)]+[bar((-x*.95, y*.92, .9), (x*.68, y*.66, 2.8), .15, 'Oak2') for x, y in ((1, -1), (-1, 1))]+[bar((x*.92, -.9*x, .9), (x*.68, .66*x, 2.8), .15, 'Oak2') for x in (-1, 1)])
t.add('full/floor', [Solid.box((.48, 2.1, .16), ('Oak1', 'Oak2')[i % 2], (-.8+.4*i*1.0, 0, 3.28)) for i in range(5)]+[bar((x*1.02, -1.05, 3.4), (x*1.02, 1.05, 3.4), .16, 'Oak0') for x in (-1, 1)])
t.add('full/snow', [lump(R, (.6, .5, .2), 8).painted(snow).moved(x, y, 3.42) for x, y in ((-.8, -.8), (.8, .8), (-.8, .85))])
# The basket.
t.add('full/basket', [Solid.loft([ring(0, 0, z, r, 9) for z, r in ((3.45, .22), (3.65, .30), (3.75, .64))], 'Iron0', cap0='Iron0', cap1='Iron0')]+[beam(p, q, .10, .08, 'Iron1') for p, q in zip(ring(0, 0, 3.72, .60, 9), ring(0, 0, 4.55, 1.0, 9))]+[beam(p, q, .09, .12, 'Iron1') for z, r in ((4.05, .76), (4.52, 1.0)) for P in (ring(0, 0, z, r, 9),) for p, q in zip(P, P[1:]+P[:1])])
def flame(x, y, r, h, m, lean=(0, 0)): return Solid.loft([ring(x+lean[0]*k*k, y+lean[1]*k*k, 3.95+h*k, r*q, 7, k) for k, q in ((0, .7), (.16, 1.1), (.4, .92), (.68, .5), (1., .04))], m, cap0=m)
t.add('full/fire', [flame(0, 0, .46, 3.0, 'glow cold pale', (.2, 0)), flame(.42, .1, .34, 1.9, 'glow cold', (.25, .1)), flame(-.40, .18, .34, 2.2, 'glow cold', (-.2, .1)), flame(.04, -.44, .34, 1.7, 'glow cold', (0, -.2)), flame(-.1, .46, .30, 1.6, 'glow cold', (0, .2))])
t.add('full/ice', [Solid.loft([ring(x, y, 3.3, .07, 5), ring(x, y, 3.3-h, .01, 5)], 'I2', cap0='I2') for x, y, h in ((-1.0, -1.0, .7), (-.5, -1.05, .45), (.1, -1.05, .9), (.6, -1.05, .5), (1.0, -.9, .8), (1.05, .2, .6), (-1.05, .1, .75), (0, 1.05, .6), (.7, 1.05, .45), (-1.0, 1.0, .5))])
# A shield and spears of the keepers lean on it.
t.add('full/arms', [bar((1.7, -1.1, -.05), (.95, -.72, 2.5), .07, 'Oak2'), bar((1.35, -1.45, -.05), (.8, -.8, 2.35), .07, 'Oak2'), Solid.loft([[vec(-1.15+math.cos(q)*.52*k, -1.52-.10*(1-k)+.30*math.sin(q)*.52*k+j, .75+math.sin(q)*.52*k) for q in [i*math.tau/10 for i in range(10)]] for k, j in ((1., .06), (1., 0), (.55, -.03), (.12, -.06))], 'Red', cap0='Oak0', cap1='Iron1')])
t.save()
