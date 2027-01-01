"""Shared pieces of Sandgate: clay walls, flat roofs and warm windows."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'ring-parts'))
from ring import *

colors = dict(colors, Clay=(206, 156, 112), Clay2=(192, 140, 100), Shade=(150, 102, 80), Roof=(222, 180, 136), Ochre=(218, 154, 62), Teal=(62, 122, 122),
              Palm=(94, 122, 66), Night=(40, 44, 62), **{'glow window': (255, 186, 96)})


def blocks(x0, x1, y, z0, z1, deep, high=.55, m=('Stone', 'Stone', 'Lit', 'Dark')):
    """Coursed sandstone from x0 to x1."""
    out, n = [], max(1, round((z1-z0)/high))
    h = (z1-z0)/n
    for i in range(n):
        x, first = x0, True
        while x < x1-.01:
            w = R.uniform(.95, 1.45)*(.55 if first and i % 2 else 1.)
            if x1-x-w < .5: w = x1-x
            out.append(Solid.box((w-.03, deep+R.uniform(-.05, .05), h-.025), tone(R.choice(m), R.uniform(.92, 1.08)), (x+w/2, y, z0+i*h)))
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
    n = max(3, round(w/1.05)); t.add('full/ledge', [Solid.box(((w-.03)/n-.02, 1.1, .16), tone('Lit', R.uniform(.92, 1.06)), (-w/2+w*(i+.5)/n, 0, 2.3)) for i in range(n)])
    t.add('full/turf', tufts(R, [(R.uniform(-h, h), s*R.uniform(.5, .62)) for s in (-1, 1) for _ in range(round(w*.6))], tall=.34))
    t.add('full/crown', crown(-h, h, -.2, 2.46, .55, max(2, round(w/1.2))))


def rounded(w, d, r, n=3):
    """The outline of a block with worn corners, against the clock."""
    out = []
    for q, (a, b) in enumerate(((1, 1), (-1, 1), (-1, -1), (1, -1))):
        out += [(a*(w/2-r)+math.cos((q+k/n)*math.pi/2)*r, b*(d/2-r)+math.sin((q+k/n)*math.pi/2)*r) for k in range(n+1)]
    return out


def house(w, d, z, h, m='Clay'):
    """A clay block, thicker at its foot and smoothed by hand, with a round rim about its flat roof. Front at y -d/2."""
    line = rounded(w, d, .34); n = len(line); out = []
    def row(k, zz, wave=0.): return [vec(x*k+R.uniform(-wave, wave), y*k+R.uniform(-wave, wave), zz) for x, y in line]
    foot = tone('Shade', 1.12)
    out.append(Solid.loft([row(1.012, z), row(1.006, z+.32, .015), row(.985, z+h*.5, .025), row(.965, z+h)], lambda i, k: foot if i == 0 else tone(m, (1., 1.05)[i-1]), 'Shade', 'Roof'))
    prof = ((.985, -.16), (.995, .06), (.985, .24), (.955, .33), (.925, .28), (.915, -.05))   # The rim, a roll of clay.
    V = [vec(x*k, y*k, z+h+q+(.03*math.sin(i*2.7) if q > 0 else 0)) for k, q in prof for i, (x, y) in enumerate(line)]; e = len(prof)
    out.append(Solid.mesh(V, [((j*n+i, j*n+(i+1) % n, (j+1) % e*n+(i+1) % n, (j+1) % e*n+i), tone('Clay2', (.9, 1.02, 1.14, 1.16, .84, .8)[j])) for j in range(e) for i in range(n)]))
    return out


def bare(x, y, z, w=.7, rows=3):
    """Where the clay fell off, the bricks show."""
    out = []
    for r in range(rows):
        q = w*(1-.45*abs(r-(rows-1)/2)/max(rows/2, 1)); a = x-q/2+R.uniform(-.08, .08); b = a+q
        while a < b-.08:
            k = min(R.uniform(.2, .3), b-a); out.append(Solid.box((k-.02, .07, .12), tone(R.choice(('Shade', 'Clay2', 'Stone')), R.uniform(.82, 1.02)), (a+k/2, y, z+r*.135))); a += k
    return out


def arched(x, y, z, w, h, deep, m, n=6):
    """A plate with a pointed arch on top, seen from -Y. h is the height of its tip."""
    r = w*.62; P = [(-w/2, 0), (w/2, 0), (w/2, h-r)]+[(w/2*math.cos(k*math.pi/n)*(1 if k < n/2 else 1), h-r+r*math.sin(k*math.pi/n)**.8) for k in range(1, n)]+[(-w/2, h-r)]
    return Solid.loft([[vec(x+a, y+s, z+b) for a, b in P] for s in (deep/2, -deep/2)], m)


def window(x, y, z, w=.5, h=.7, light=True):
    """A pointed window behind a wooden lattice: lit, or dark with the night in it."""
    out = [arched(x, y, z-.08, w+.24, h+.24, .1, 'Shade'), arched(x, y-.04, z, w, h, .08, 'glow window' if light else 'Night')]
    out += [Solid.cube((.035, .05, h*.86), 'Beam', (x+(i-1)*w*.27, y-.09, z)) for i in range(3)]+[Solid.cube((w*.96, .05, .035), 'Beam', (x, y-.1, z+h*k)) for k in (.24, .5)]
    return out+[Solid.box((w+.3, .22, .09), 'Lit', (x, y-.05, z-.14))]


def shutters(x, y, z, w=.5, h=.6, m='Teal'):
    """Painted leaves that stand open beside a window."""
    return [p for s in (-1, 1) for p in (Solid.box((w*.52, .06, h), m, (x+s*(w*.5+.26), y-.05, z)), Solid.cube((w*.44, .03, .05), tone(m, .7), (x+s*(w*.5+.26), y-.09, z+h*.3)), Solid.cube((w*.44, .03, .05), tone(m, .7), (x+s*(w*.5+.26), y-.09, z+h*.65)))]


def door(x, y, z, m='Teal'):
    """A pointed door of painted boards in a stone frame, with brass nails."""
    out = [arched(x, y, z, 1.3, 2.16, .16, 'Lit'), arched(x, y-.05, z, .98, 1.92, .14, tone(m, .72))]
    out += [Solid.cube((.21, .05, 1.4+.2*(1-abs(i-1.5)/1.5)), tone(m, R.uniform(.92, 1.1)), (x+(i-1.5)*.225, y-.13, z+.04)) for i in range(4)]
    out += [Solid.cube((.88, .05, .08), 'Iron', (x, y-.17, z+k)) for k in (.4, 1.16)]+[Solid.box((.07, .05, .07), 'Brass', (x+(i-1.5)*.225, y-.2, z+k)) for i in range(4) for k in (.405, 1.165)]
    return out+[lump(R, (.13, .1, .13), 8, 'Shine').moved(x+.33, y-.2, z+.86)]


def poles(w, y, z, n=5):
    """Ends of roof beams that stick out of the clay."""
    return [tube([(-w/2+w*(i+.5)/n, y+.3, z), (-w/2+w*(i+.5)/n, y-.28, z)], [.075, .07], 'Beam', 6, cap='End') for i in range(n)]


def terrace(t, w, d, front):
    """Two steps of 0.44 m up to the floor of a house. `front` is the y of its edge."""
    y = front+d/2
    t.add('full/terrace', tower(R, (0, y), (w/2, d/2), -.2, 2, .49, .95, ('Stone', 'Stone', 'Dark', 'Lit'), 0., .4, .03))
    n = 7
    t.add('full/flags', [Solid.box((w/n-.02, .52, .12), tone('Lit', R.uniform(.92, 1.06)), (-w/2+w*(i+.5)/n, front+.22, .77)) for i in range(n)]+[Solid.cube((w-.04, d-.5, .1), 'Stone', (0, y+.24, .77))])
    t.add('full/stairs', [Solid.box((.72, .55, .64), tone('Lit', R.uniform(.92, 1.06)), ((i-1)*.735, front-.27, -.2)) for i in range(3)])
    t.add('full/palms', tufts(R, [(s*(w/2+.05), front+R.uniform(.2, d-.3)) for s in (-1, 1) for _ in range(3)]+[(R.uniform(1.3, w/2)*s, front-.08) for s in (-1, 1) for _ in range(2)], tall=.36))


def jar(x, y, z, k=1., m='Clay2'):
    """A jar with a painted band round its shoulder."""
    rows = ((.17, 0), (.27, .16), (.3, .34), (.27, .5), (.18, .64), (.12, .7), (.18, .8)); band = 'Cream' if m not in ('Cream', 'Lit') else 'Teal'
    return [Solid.loft([[vec(x+math.cos(i*math.tau/9)*r*k, y+math.sin(i*math.tau/9)*r*k, z+h*k) for i in range(9)] for r, h in rows], lambda i, q: tone(band if i == 2 else m, (1.12 if i == 5 else 1.)*(1.06 if q % 2 else .96)), cap0=m, cap1='Deep')]


def carpet(x, y, z, w, d, m, n='Cream', o='Ochre'):
    """A woven carpet with a border, a diamond and fringes, lying flat."""
    out = [Solid.cube((w, d, .035), m, (x, y, z)), Solid.cube((w*.84, d*.76, .04), n, (x, y, z)), Solid.cube((w*.76, d*.62, .045), m, (x, y, z))]
    out.append(Solid.loft([[vec(x+a*w*.24, y+b*d*.24, z+h) for a, b in ((-1, 0), (0, -1), (1, 0), (0, 1))] for h in (0, .055)], o))
    return out+[Solid.cube((.05, d*.94/9, .02), 'Cream', (x+s*(w/2+.02), y-d*.47+d*.94*(i+.5)/9, z)) for s in (-1, 1) for i in range(0, 9, 2)]
