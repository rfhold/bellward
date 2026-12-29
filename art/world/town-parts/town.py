"""Shared pieces of what stands in towns and at their gates."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_kit'))
from shape import *

R = random.Random(4111)
colors = {
    'Oak': (122, 84, 54), 'Plank': (150, 106, 68), 'Beam': (84, 59, 43), 'End': (198, 152, 98),
    'Iron': (70, 74, 84), 'Bright': (138, 146, 156), 'Brass': (206, 154, 66), 'Shine': (240, 200, 104),
    'Stone': (124, 124, 126), 'Lit': (158, 157, 154), 'Dark': (84, 84, 92), 'Deep': (26, 22, 28),
    'Red': (164, 54, 44), 'Cream': (228, 210, 172), 'Blue': (54, 88, 128), 'Pale': (196, 208, 214),
    'Green': (74, 110, 66), 'Straw': (214, 178, 96), 'Purple': (104, 70, 126), 'Rope': (184, 152, 104),
    'Apple': (188, 56, 42), 'Leek': (120, 152, 76), 'Bread': (196, 132, 70), 'Cheese': (232, 192, 96), 'Fish': (138, 160, 170),
    'Paper': (232, 218, 184), 'Ink': (70, 56, 52), 'glow rune': (112, 214, 232), 'glow lamp': (255, 190, 92)}


def post(x, y, h, r=.09, z=-.2, m='Beam'): return Solid.box((r*2, r*2, h-z), m, (x, y, z))


def awning(wide, front, back, low, high, names, n=7, drop=.26):
    """Striped cloth from the high back to the low front, with a scalloped edge."""
    out = []
    w = wide/n
    for i in range(n):
        x0, x1 = -wide/2+i*w, -wide/2+(i+1)*w-.004
        sag = -.07*math.sin(math.pi*(i+.5)/n)
        mid, zm = (front+back)/2, (low+high)/2+.1+sag
        top = [vec(x0, front, low), vec(x1, front, low), vec(x1, mid, zm), vec(x0, mid, zm), vec(x1, back, high), vec(x0, back, high)]
        V = top+[p-vec(0, 0, .05) for p in top]
        m = names[i % len(names)]
        F = [(0, 1, 2, 3), (3, 2, 4, 5), (9, 8, 7, 6), (11, 10, 8, 9), (1, 0, 6, 7), (2, 1, 7, 8), (4, 2, 8, 10), (5, 4, 10, 11), (3, 5, 11, 9), (0, 3, 9, 6)]
        out.append(Solid.mesh(V, F, m))
        P = [vec(x0, front, low-.05), vec(x1, front, low-.05), vec(x1, front, low-drop*.7), vec((x0+x1)/2, front, low-drop-.06), vec(x0, front, low-drop*.7)]
        V = P+[p+vec(0, .035, 0) for p in P]
        out.append(Solid.mesh(V, [(4, 3, 2, 1, 0), (5, 6, 7, 8, 9)]+[(k, (k+1) % 5, 5+(k+1) % 5, 5+k) for k in range(5)], m))
    return out


def stall(t, names, wide=3.):
    """Counter, four posts and an awning. The seller stands behind it, toward +Y.
    The camera looks down from the front, so the counter juts out from under the cloth."""
    h = wide/2
    frame = [post(s*(h-.1), y, z) for s in (-1, 1) for y, z in ((-.18, 2.12), (1.25, 2.55))]
    frame += [beam((-h, -.18, 2.1), (h, -.18, 2.1), .12, .12, 'Beam'), beam((-h, 1.25, 2.52), (h, 1.25, 2.52), .12, .12, 'Beam')]
    top = [Solid.box((wide-.3, .24, .07), ('Plank', 'Oak')[i % 2], (0, -1.2+i*.25, .92)) for i in range(4)]
    front = [Solid.box((.3, .06, .84), ('Oak', 'Plank')[i % 2], (-h+.36+i*(wide-.72)/8, -1.27, .06)) for i in range(9)] + [post(s*(h-.22), -1.2, .92, .06) for s in (-1, 1)]
    t.add('full/frame', frame); t.add('full/top', top); t.add('full/front', front)
    t.add('full/cloth', awning(wide+.4, -.32, 1.5, 2.14, 2.72, names, drop=.2))


def crate(x, y, z, w=.5, d=.4, h=.24, m='Plank'):
    return [Solid.box((w, d, .04), 'Oak', (x, y, z)), Solid.box((w, .04, h), m, (x, y-d/2, z)), Solid.box((w, .04, h), m, (x, y+d/2, z)),
            Solid.box((.04, d, h), 'Oak', (x-w/2, y, z)), Solid.box((.04, d, h), 'Oak', (x+w/2, y, z))]


def heap(x, y, z, w, d, size, m, n=11):
    out = []
    for i in range(n):
        out.append(lump(R, (size, size, size*.92), 9, m).moved(x+R.uniform(-w, w)/2, y+R.uniform(-d, d)/2, z+size*.45+(.6*size if i > n*.65 else 0)))
    return out


def lantern(x, y, z, k=1.):
    return [Solid.box((.24*k, .24*k, .3*k), 'glow lamp', (x, y, z)), Solid.box((.32*k, .32*k, .06*k), 'Iron', (x, y, z-.06*k)),
            Solid.loft([[vec(x+a*.18*k, y+b*.18*k, z+.3*k) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))], [vec(x, y, z+.5*k)]], 'Iron')]


def disc(at, r, thick, m, axis='Y', n=10, face=None):
    """A flat round plate that looks toward -Y (or up)."""
    x, y, z = at
    def p(a, d): return vec(x+math.cos(a)*r, y+d, z+math.sin(a)*r) if axis == 'Y' else vec(x+math.cos(a)*r, y+math.sin(a)*r, z+d)
    rows = [thick, 0] if axis == 'Y' else [0, thick]
    return Solid.loft([[p(k*math.tau/n, d) for k in range(n)] for d in rows], m, cap1=face or m)
