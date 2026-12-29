"""Shared pieces of Ember Fort: basalt, scrap iron, fire bowls and hot metal. The front looks toward -Y."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'waste-parts'))
from cinder import *

R = random.Random(733)
colors = dict(colors, Plate=(104, 92, 88), Dull=(74, 68, 72), Hide=(124, 84, 58), Tan=(158, 112, 74), Cord=(176, 140, 92), Bone=(206, 192, 164), Edge=(168, 170, 178),
              Brass=(196, 140, 58), Moss=(92, 122, 58), **{'glow ember': (255, 112, 34), 'glow gold': (255, 190, 84), 'glow window': (255, 150, 60)})


def basalt(x0, x1, high, y=0., deep=.46, step=.6):
    """Columns of basalt side by side, of uneven height."""
    n = max(1, round((x1-x0)/step))
    out = []
    for i in range(n):
        x = x0+(i+.5)*(x1-x0)/n
        out.append(column(R, x, y+R.uniform(-.06, .06), deep, high(x)*R.uniform(.92, 1.08), 0.))
    return out


def plate(x, y, z, w, h, turn=0., m=None):
    """A sheet of scrap iron with four rivets. It looks toward -Y."""
    m = m or R.choice(('Plate', 'Dull', 'Rust'))
    out = [Solid.box((w, .07, h), m, (0, 0, -h/2))]
    out += [Solid.box((.08, .05, .08), 'Edge', (a*(w/2-.12), -.05, b*(h/2-.14)-.04)) for a in (-1, 1) for b in (-1, 1)]
    return [p.turned(Matrix.Rotation(turn, 4, 'Y')).moved(x, y, z) for p in out]


def spike(x, y, z, h=.6, lean=(0, 0), r=.07):
    return tube([(x, y, z), (x+lean[0], y+lean[1], z+h)], [r, .012], 'Edge', 5)


def flame(x, y, z, r, h, m='glow ember'):
    return Solid.loft([[vec(x+math.cos(q*math.tau/6+a)*r*s, y+math.sin(q*math.tau/6+a)*r*s, z+h*k) for q in range(6)] for s, k, a in ((.75, 0, 0), (1, .3, .3), (.55, .68, .7), (.06, 1, 1.))], m)


def bowl(x, y, z=0., k=1.):
    """A fire bowl on three legs."""
    out = [beam((x+math.cos(a)*.42*k, y+math.sin(a)*.42*k, z-.1), (x+math.cos(a)*.2*k, y+math.sin(a)*.2*k, z+.75*k), .07*k, .07*k, 'Iron') for a in (0.5, 2.6, 4.7)]
    out.append(Solid.loft([[vec(x+math.cos(q*math.tau/8)*r*k, y+math.sin(q*math.tau/8)*r*k, z+h*k) for q in range(8)] for r, h in ((.16, .6), (.4, .74), (.46, .94))], 'Iron', cap1='Soot'))
    return out+[flame(x, y, z+.9*k, .3*k, .75*k), flame(x+.05*k, y-.06*k, z+.92*k, .16*k, .5*k, 'glow gold')]


def chain(a, b, sag=.3, n=7, r=.05):
    P = [vec(a[0]+(b[0]-a[0])*i/n, a[1]+(b[1]-a[1])*i/n, a[2]+(b[2]-a[2])*i/n-math.sin(math.pi*i/n)*sag) for i in range(n+1)]
    return [tube([tuple(P[i]), tuple(P[i+1])], [r*(1.3 if i % 2 else .8)]*2, 'Iron', 4) for i in range(n)]


def anvil(x, y, z=0., turn=0.):
    out = [tube([(0, 0, z-.1), (0, 0, z+.5)], [.36, .32], 'Char', 9, cap='Heart'), band(0, 0, z+.12, .37, .09, 'Iron', 9),
           Solid.box((.5, .3, .12), 'Dull', (0, 0, z+.5)), Solid.box((.3, .2, .16), 'Dull', (0, 0, z+.62)), Solid.box((.72, .32, .18), 'Plate', (0, 0, z+.78)),
           tube([(-.36, 0, z+.88), (-.76, 0, z+.93)], [.13, .02], 'Plate', 6), Solid.box((.62, .26, .02), 'Edge', (.02, 0, z+.96))]
    return [p.turned(Matrix.Rotation(turn, 4, 'Z')).moved(x, y, 0) for p in out]


def hammer(x, y, z, turn=0., k=1.):
    out = [beam((0, 0, 0), (.5*k, 0, 0), .05*k, .05*k, 'Heart'), Solid.box((.13*k, .32*k, .14*k), 'Dull', (.5*k, 0, -.07*k))]
    return [p.turned(Matrix.Rotation(turn, 4, 'Z')).moved(x, y, z) for p in out]


def sign(x, y, z, k=1.):
    """A hammer over a flame: the mark of the smiths."""
    return [Solid.box((.16*k, .08, 1.*k), 'Brass', (x, y, z-.62*k)), Solid.box((.74*k, .12, .34*k), 'Brass', (x, y, z+.3*k)), Solid.box((.86*k, .06, .1*k), 'Edge', (x, y-.03, z+.42*k))]
