"""The great cap in the grove, a roof as wide as a house. Its gills shine on whoever walks below."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, Cap0=(66, 38, 100), Cap1=(96, 56, 134), Cap2=(128, 78, 160), Cap3=(160, 108, 184), Spot=(222, 196, 220), Stem0=(140, 146, 158), Stem1=(184, 190, 194), Stem2=(222, 224, 220), **{'glow gill': (58, 214, 184), 'glow gill deep': (30, 142, 132), 'glow thread': (150, 246, 222)})

t = Thing('cave-cap', colors); cap = lit('Cap0', 'Cap1', 'Cap2', 'Cap2', 'Cap3', rough=.12); stem = lit('Stem0', 'Stem1', 'Stem2', rough=.3)
def great(x, y, r, h, n=18, lean=(0, 0), thick=.22):
    at = lambda k: vec(x+lean[0]*k*k, y+lean[1]*k*k, 0)
    wave = lambda a: 1+.05*math.sin(3*a+x)+.035*math.sin(5*a+1)
    P = lambda z, q, k=1., droop=0.: [vec(at(k).x+math.cos(a)*r*q*wave(a), at(k).y+math.sin(a)*r*q*wave(a), z-droop*r*(.5+.5*math.sin(3*a+x*2))) for a in [i*math.tau/n for i in range(n)]]
    out = [Solid.loft([[vec(at(k).x+math.cos(a)*r*thick*q*(1+.12*math.cos(4*a+k*3)), at(k).y+math.sin(a)*r*thick*q*(1+.12*math.cos(4*a+k*3)), h*k-.08) for a in [i*math.tau/11 for i in range(11)]] for k, q in ((0, 1.65), (.08, 1.25), (.3, .95), (.6, .86), (.85, .95), (1., 1.25))], 'rock', cap0='rock', cap1='rock').painted(stem)]
    out += [Solid.loft([P(h*.97, .20), P(h*.99, .55), P(h*.93, .94, 1., .05)], 'glow gill', cap0='glow gill')]
    out += [Solid.loft([P(h*.93, .93, 1., .05), P(h*.95, 1.0, 1., .06), P(h+r*.14, .97, 1., .02), P(h+r*.32, .78), P(h+r*.46, .50), P(h+r*.53, .20)], 'rock', cap1='rock').painted(cap)]
    # Ribs under the cap run out from the stem.
    for i in range(n):
        a = (i+.5)*math.tau/n; c, s = math.cos(a), math.sin(a); o = at(1.)
        out += [beam((o.x+c*r*.24, o.y+s*r*.24, h*.93), (o.x+c*r*.88, o.y+s*r*.88, h*.915), .05, .10, 'glow gill deep')]
    return out
t.add('full/cap', great(0, 0, 3.3, 3.75, 20, (.25, -.1)))
# A torn skirt round the stem, pale spots on the cap, and threads that hang from its edge.
t.add('full/skirt', [Solid.loft([ring(.16, -.06, 2.75, .72, 12), ring(.14, -.05, 2.62, 1.05, 12), ring(.12, -.05, 2.35, 1.22, 12, .5), ring(.12, -.05, 2.5, .8, 12)], 'Stem1', cap0='Stem1', cap1='Stem0')])
t.add('full/spots', [lump(R, (w, w*.9, .20), 8).painted(lit('Cap3', 'Spot')).moved(.25+math.cos(a)*d, -.1+math.sin(a)*d, 3.75+3.3*z) for a, d, z, w in ((.4, 1.7, .40, .7), (1.5, 2.3, .28, .55), (2.4, 1.3, .45, .8), (3.4, 2.4, .27, .6), (4.4, 1.5, .43, .65), (5.4, 2.5, .24, .7), (0, .4, .51, .6))])

T = [(.25+math.cos(a)*2.9, -.1+math.sin(a)*2.9, R.uniform(.5, 1.5)) for a in (.2, .8, 1.5, 2.1, 2.9, 3.5, 4.1, 4.9, 5.6)]
t.add('full/threads', [tube([(x, y, 3.5), (x+.05, y, 3.5-h)], [.02, .02], 'glow gill deep', 4) for x, y, h in T]+[lump(R, (.13, .13, .16), 6).painted(lambda P, m: 'glow thread').moved(x+.05, y, 3.45-h) for x, y, h in T])
t.add('full/young', great(2.6, 1.7, 1.05, 1.6, 12, (.12, .05), .2)+great(-2.4, -1.5, .85, 1.1, 11, (-.1, -.05), .2)+great(-2.9, -.7, .5, .7, 9, (0, 0), .2)+great(3.1, .8, .5, .75, 9, (0, 0), .2))
t.save()
