"""Shared pieces of First Bell: cut stone, blue banners and gilt."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'town-parts'))
from town import *

colors = dict(colors, Moss=(92, 112, 74), Gilt=(214, 166, 74), Slate=(76, 84, 104), Joint=(98, 98, 104))


def course(x0, x1, y, z, deep, high, size=.95, shift=0., m=('Stone', 'Lit', 'Stone', 'Joint')):
    """One row of blocks from x0 to x1."""
    out, x, i = [], x0, 0
    while x < x1-.01:
        w = size*R.uniform(.8, 1.2)*(shift if i == 0 and shift else 1.)
        if x1-x-w < size*.4: w = x1-x
        out.append(Solid.box((w-.025, deep+R.uniform(-.05, .05), high-.02), R.choice(m), (x+w/2, y, z)))
        x += w; i += 1
    return out


def masonry(x0, x1, y, z0, z1, deep, high=.42):
    n = max(1, round((z1-z0)/high))
    h = (z1-z0)/n
    return [b for i in range(n) for b in course(x0, x1, y, z0+i*h, deep, h, shift=.55 if i % 2 else 0.)]


def merlons(x0, x1, y, z, deep, n, high=.5, wide=.62):
    step = (x1-x0)/n
    return [Solid.box((step*wide, deep, high), 'Lit' if i % 2 else 'Stone', (x0+(i+.5)*step, y, z)) for i in range(n)]


def banner(x, y, z, w=.7, h=1.7):
    """Cloth that hangs from z, seen from -Y, with a gilt bell on it."""
    P = [vec(x-w/2, y, z), vec(x+w/2, y, z), vec(x+w/2, y, z-h*.82), vec(x, y, z-h), vec(x-w/2, y, z-h*.82)]
    V = P+[p+vec(0, .05, 0) for p in P]
    cloth = Solid.mesh(V, [(4, 3, 2, 1, 0), (5, 6, 7, 8, 9)]+[(k, (k+1) % 5, 5+(k+1) % 5, 5+k) for k in range(5)], 'Blue')
    return [cloth, beam((x-w*.65, y, z+.03), (x+w*.65, y, z+.03), .08, .08, 'Gilt'),
            Solid.box((w*.36, .04, .3), 'Gilt', (x, y-.03, z-h*.52)), Solid.box((w*.54, .04, .08), 'Gilt', (x, y-.03, z-h*.56))]
