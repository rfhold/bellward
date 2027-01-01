"""Shared pieces of what stands in towns and at their gates."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_kit'))
from hand import *

R = random.Random(4111)
colors = {
    'Oak': (122, 84, 54), 'Plank': (150, 106, 68), 'Beam': (84, 59, 43), 'End': (198, 152, 98),
    'Iron': (70, 74, 84), 'Bright': (138, 146, 156), 'Brass': (206, 154, 66), 'Shine': (240, 200, 104),
    'Stone': (124, 124, 126), 'Lit': (158, 157, 154), 'Dark': (84, 84, 92), 'Deep': (26, 22, 28),
    'Red': (164, 54, 44), 'Cream': (228, 210, 172), 'Blue': (54, 88, 128), 'Pale': (196, 208, 214),
    'Green': (74, 110, 66), 'Straw': (214, 178, 96), 'Purple': (104, 70, 126), 'Rope': (184, 152, 104),
    'Apple': (188, 56, 42), 'Leek': (120, 152, 76), 'Bread': (196, 132, 70), 'Cheese': (232, 192, 96), 'Fish': (138, 160, 170),
    'Moss': (94, 116, 66), 'Paper': (232, 218, 184), 'Ink': (70, 56, 52), 'glow rune': (112, 214, 232), 'glow lamp': (255, 190, 92), 'glow fire': (255, 164, 66), 'glow core': (255, 226, 140), 'leaf turf': (104, 122, 70)}


def post(x, y, h, r=.09, z=-.2, m='Beam'):
    if not WORN: return Solid.box((r*2, r*2, h-z), m, (x, y, z))
    return beam((x, y, z), (x, y, h), r*2, r*2, m, up=(0, 1, 0))


def awning(wide, front, back, low, high, names, n=7, drop=.26):
    """Striped cloth that sags between the high back and the low front, with a round scalloped edge."""
    out, w = [], wide/n
    def at(x, v):
        u = x/wide+.5; belly = math.sin(math.pi*v)
        return vec(x, front+(back-front)*v, low+(high-low)*v-belly*(.05+.13*math.sin(math.pi*u))-.03*abs(math.sin(math.pi*u*2)))
    for i in range(n):
        x0, m = -wide/2+i*w, names[i % len(names)]
        def camber(u): return .022*math.sin(math.pi*u)
        out.append(sheet(lambda u, v: at(x0+.002+u*(w-.004), v)+vec(0, 0, camber(u)), 2, 5, lambda a, b, m=m: tone(m, (1.04, .97)[a]*(.94, .98, 1., 1.03, 1.06)[b]), .045, (0, 0, 1)))
        q = R.uniform(.94, 1.06)
        def flap(u, v, x0=x0):
            p = at(x0+.004+u*(w-.008), 0)
            return p+vec(0, -.03*math.sin(math.pi*u)*v-.012, -.03-v*drop*(.5+.5*math.sin(math.pi*u)))
        out.append(sheet(lambda u, v: flap(u, (0, .74, 1.)[round(v*2)]), 4, 2, lambda a, b, m=m, q=q: tone(m, q*(.92 if b == 0 else .68)), .03))
    return out


def stall(t, names, wide=3.):
    """Counter, four posts and an awning. The seller stands behind it, toward +Y.
    The camera looks down from the front, so the counter juts out from under the cloth."""
    h = wide/2
    frame = [post(s*(h-.1), y, z) for s in (-1, 1) for y, z in ((-.18, 2.1), (1.25, 2.46))]
    frame += [beam((-h, -.18, 2.02), (h, -.18, 2.02), .12, .12, 'Beam', end='End'), beam((-h, 1.25, 2.36), (h, 1.25, 2.36), .12, .12, 'Beam', end='End')]
    frame += [beam((s*(h-.1), -.18, 1.5), (s*(h-.52), -.18, 2.), .07, .07, 'Oak') for s in (-1, 1)]
    t.add('full/rope', [p for s in (-1, 1) for y, z in ((-.18, 1.9), (1.25, 2.2)) for p in wound((s*(h-.1), y, z), (s*(h-.1), y, z+.2), .135, 'Rope', 3, .06)])
    top = [Solid.box((wide-.3+R.uniform(-.05, .05), .24, .07), ('Plank', 'Oak')[i % 2], (R.uniform(-.02, .02), -1.2+i*.25, .92)) for i in range(4)]
    front = [Solid.box((.3, .06, .84-R.uniform(0, .03)), tone(('Oak', 'Plank')[i % 2], R.uniform(.88, 1.06)), (-h+.36+i*(wide-.72)/8, -1.27, .06)) for i in range(9)] + [post(s*(h-.22), -1.2, .92, .06) for s in (-1, 1)]
    front += [beam((-h+.2, -1.34, z), (h-.2, -1.34, z), .05, .1, 'Beam') for z in (.24, .76)]
    t.add('full/frame', frame); t.add('full/top', top); t.add('full/front', front)
    t.add('full/cloth', awning(wide+.4, -.32, 1.5, 2.14, 2.72, names, drop=.24))


def crate(x, y, z, w=.5, d=.4, h=.24, m='Plank'):
    return [Solid.box((w, d, .04), 'Oak', (x, y, z)), Solid.box((w, .04, h), m, (x, y-d/2, z)), Solid.box((w, .04, h), m, (x, y+d/2, z)),
            Solid.box((.04, d, h), 'Oak', (x-w/2, y, z)), Solid.box((.04, d, h), 'Oak', (x+w/2, y, z))]


def heap(x, y, z, w, d, size, m, n=11):
    out = []
    for i in range(n):
        out.append(lump(R, (size, size, size*.92), 9, m).moved(x+R.uniform(-w, w)/2, y+R.uniform(-d, d)/2, z+size*.45+(.6*size if i > n*.65 else 0)))
    return out


def lantern(x, y, z, k=1.):
    """A flame behind glass in an iron cage, with a wide hat and a ring."""
    out = [Solid.box((.2*k, .2*k, .3*k), 'glow lamp', (x, y, z)), Solid.box((.32*k, .32*k, .06*k), 'Iron', (x, y, z-.06*k))]
    out += [Solid.cube((.035*k, .035*k, .3*k), 'Iron', (x+a*.12*k, y+b*.12*k, z)) for a in (-1, 1) for b in (-1, 1)]
    out.append(Solid.loft([[vec(x+a*r*k, y+b*r*k, z+h*k) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for r, h in ((.2, .29), (.2, .33), (.09, .45))]+[[vec(x, y, z+.55*k)]], lambda i, q: tone('Iron', 1.25 if i == 0 else 1.), cap0='Iron'))
    return out


def disc(at, r, thick, m, axis='Y', n=10, face=None):
    """A flat round plate that looks toward -Y (or up)."""
    x, y, z = at
    def p(a, d): return vec(x+math.cos(a)*r, y+d, z+math.sin(a)*r) if axis == 'Y' else vec(x+math.cos(a)*r, y+math.sin(a)*r, z+d)
    rows = [thick, 0] if axis == 'Y' else [0, thick]
    return Solid.loft([[p(k*math.tau/n, d) for k in range(n)] for d in rows], m, cap1=face or m)
