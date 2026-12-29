"""Shared pieces of Sandgate: clay walls, flat roofs and warm windows."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'ring-parts'))
from ring import *

colors = dict(colors, Clay=(206, 156, 112), Clay2=(192, 140, 100), Shade=(150, 102, 80), Roof=(222, 180, 136), Ochre=(218, 154, 62), Teal=(62, 122, 122),
              Palm=(94, 122, 66), **{'glow window': (255, 186, 96)})


def blocks(x0, x1, y, z0, z1, deep, high=.55, m=('Stone', 'Stone', 'Lit', 'Dark')):
    """Coursed sandstone from x0 to x1."""
    out, n = [], max(1, round((z1-z0)/high))
    h = (z1-z0)/n
    for i in range(n):
        x, first = x0, True
        while x < x1-.01:
            w = R.uniform(.95, 1.45)*(.55 if first and i % 2 else 1.)
            if x1-x-w < .5: w = x1-x
            out.append(Solid.box((w-.03, deep+R.uniform(-.05, .05), h-.025), R.choice(m), (x+w/2, y, z0+i*h)))
            x += w; first = False
    return out


def crown(x0, x1, y, z, deep, n):
    """Stepped battlements."""
    step, out = (x1-x0)/n, []
    for i in range(n):
        x = x0+(i+.5)*step
        out += [Solid.box((step*.66, deep, .34), 'Lit', (x, y, z)), Solid.box((step*.34, deep*.9, .26), 'Stone', (x, y, z+.34))]
    return out


def wall(t, w):
    h = w/2
    t.add('full/rows', blocks(-h, h, 0, -.2, 2.3, .9))
    t.add('full/ledge', [Solid.box((w-.03, 1.1, .16), 'Lit', (0, 0, 2.3))])
    t.add('full/crown', crown(-h, h, -.2, 2.46, .55, max(2, round(w/1.2))))


def house(w, d, z, h, m='Clay'):
    """A clay block with a rim round its flat roof. Front at y -d/2."""
    def ring4(k, zz): return [vec(a*w/2*k, b*d/2*k, zz) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    out = [Solid.loft([ring4(1., z), ring4(.965, z+h)], m, cap0='Shade', cap1='Roof')]
    out += [Solid.box((w*.99, .26, .32), 'Clay2', (0, s*(d/2*.965-.1), z+h-.02)) for s in (-1, 1)]
    out += [Solid.box((.26, d*.93, .32), 'Clay2', (s*(w/2*.965-.1), 0, z+h-.02)) for s in (-1, 1)]
    return out


def window(x, y, z, w=.5, h=.7):
    return [Solid.box((w+.2, .1, h+.2), 'Shade', (x, y, z-.1)), Solid.box((w, .08, h), 'glow window', (x, y-.045, z)), Solid.box((.05, .06, h), 'Beam', (x, y-.08, z)), Solid.box((w+.3, .2, .08), 'Lit', (x, y-.03, z-.18))]


def door(x, y, z, m='Teal'):
    return [Solid.box((1.24, .16, 2.), 'Shade', (x, y, z)), Solid.box((.92, .12, 1.8), m, (x, y-.06, z)), Solid.box((.92, .05, .07), 'Beam', (x, y-.13, z+.5)), Solid.box((.92, .05, .07), 'Beam', (x, y-.13, z+1.3)), Solid.box((.08, .06, .08), 'Brass', (x+.3, y-.14, z+.9))]


def poles(w, y, z, n=5):
    """Ends of roof beams that stick out of the clay."""
    return [tube([(-w/2+w*(i+.5)/n, y+.3, z), (-w/2+w*(i+.5)/n, y-.28, z)], [.075, .07], 'Beam', 6, cap='End') for i in range(n)]


def terrace(t, w, d, front):
    """Two steps of 0.44 m up to the floor of a house. `front` is the y of its edge."""
    y = front+d/2
    t.add('full/terrace', [Solid.box((w, d, 1.08), 'Stone', (0, y, -.2)), Solid.box((w+.1, .3, .12), 'Lit', (0, front+.12, .78))])
    t.add('full/stairs', [Solid.box((2.2, .55, .64), 'Lit', (0, front-.27, -.2))])


def jar(x, y, z, k=1., m='Clay2'):
    rows = ((.17, 0), (.29, .22), (.3, .42), (.18, .62), (.12, .7), (.17, .8))
    return [Solid.loft([[vec(x+math.cos(i*math.tau/9)*r*k, y+math.sin(i*math.tau/9)*r*k, z+h*k) for i in range(9)] for r, h in rows], m, cap0=m, cap1='Deep')]
