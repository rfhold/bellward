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
        out.append(Solid.box((w-.025, deep+R.uniform(-.05, .05), high-.02), tone(R.choice(m), R.uniform(.93, 1.07)), (x+w/2, y, z)))
        x += w; i += 1
    return out


def masonry(x0, x1, y, z0, z1, deep, high=.42):
    n = max(1, round((z1-z0)/high))
    h = (z1-z0)/n
    return [b for i in range(n) for b in course(x0, x1, y, z0+i*h, deep, h, shift=.55 if i % 2 else 0.)]


def merlons(x0, x1, y, z, deep, n, high=.5, wide=.62):
    step = (x1-x0)/n
    return [Solid.box((step*wide, deep, high), 'Lit' if i % 2 else 'Stone', (x0+(i+.5)*step, y, z)) for i in range(n)]


def bellmark(x, y, z, k=1., m='Gilt'):
    """A small gilt bell, flat against what it hangs on."""
    rows = ((.30, 0), (.31, .05), (.21, .13), (.17, .3), (.12, .4), (.03, .45))
    ring8 = lambda r, h: [vec(x+math.cos(a)*r*k, y+math.sin(a)*r*k*.3, z+h*k) for a in (q*math.tau/8 for q in range(8))]
    return [Solid.loft([ring8(r, h) for r, h in rows], lambda i, q: tone(m, 1.12 if i in (0, 3) else (1., .9)[q % 2]), cap0='Deep', cap1=m), lump(R, (.1*k, .07*k, .1*k), 7, 'Brass').moved(x, y, z-.02*k)]


def banner(x, y, z, w=.7, h=1.7):
    """Cloth that hangs from z, seen from -Y, with a gilt bell on it."""
    return drape(R, x, y-.03, z, w, h, 'Blue')+bellmark(x, y-.13, z-h*.6, w*.8)
