"""Shared pieces of the Sunken Fort: old sandstone that the dunes have half swallowed."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'sand-parts'))
from sand import *

colors = dict(colors, Dune=(232, 170, 104), Crest=(250, 190, 120), Murk=(88, 76, 72), Murk2=(50, 44, 46), Murk3=(24, 22, 26), Gloom=(58, 44, 46), Faded=(150, 74, 62), Indigo=(70, 78, 112))


def dune(x0, x1, y0, y1, high, peak=.62):
    """Sand blown up from y0 against something at y1. `high` is a number or a function of x. A heap
    runs out at both ends, so that no two of them make a straight bank."""
    f = high if callable(high) else lambda x: high
    n, rows, q = max(3, round((x1-x0)/.5)), [], R.uniform(0, 6)
    for i in range(n+1):
        x = x0+(x1-x0)*i/n
        end = min(1., .18+1.5*min(i, n-i)/n)
        h = max(.05, f(x)*R.uniform(.93, 1.05)*end)
        a = y1+(y0-y1)*(.45+.55*end)*R.uniform(.96, 1.04)
        rows.append([vec(x, a, -.12)]+[vec(x, a+(y1-a)*t, h*k+.035*math.sin(j*2.4+x*1.3+q)*end) for j, (t, k) in enumerate(((.12, .13), (.26, .34), (.42, .64), (peak, .97), (peak+.12, 1.)))]+[vec(x, y1, h*.86), vec(x, y1, -.12)])
    return Solid.loft(rows, lambda i, k: tone(('Dune', 'Dune', 'Crest', 'Crest', 'Crest', 'Dune', 'Dune', 'Dune')[k], (.9, 1.02, .97, 1.03, 1.05, .95, .9, .9)[k]*(1.02 if i % 2 else .98)), cap0='Dune', cap1='Dune')


def stump(x, y, half, rows, turn=(0, 0), z=-.2, high=.5, m=('Stone', 'Stone', 'Lit', 'Dark'), lean=.02):
    """A block of old courses that sank to one side."""
    tilt = Matrix.Translation((x, y, 0)) @ Matrix.Rotation(turn[0], 4, 'Y') @ Matrix.Rotation(turn[1], 4, 'X')
    return [p.turned(tilt) for p in tower(R, (0, 0), half, z, rows, high, .9, m, lean, .42, .06)], tilt


def worn(x0, x1, y, high, deep=.9, step=.55):
    """Courses that end at the height `high(x)`, so that the top is broken."""
    out, z, i = [], -.2, 0
    while z < max(high(x0+(x1-x0)*k/20) for k in range(21)):
        x, first = x0, True
        while x < x1-.01:
            w = R.uniform(.9, 1.4)*(.55 if first and i % 2 else 1.)
            if x1-x-w < .5: w = x1-x
            if z+step*.5 < high(x+w/2):
                out.append(Solid.box((w-.03, deep+R.uniform(-.06, .06), step-.025), R.choice(('Stone', 'Stone', 'Lit', 'Dark')), (x+w/2, y+R.uniform(-.02, .02), z)))
            x += w; first = False
        z += step; i += 1
    return out


def fallen(places):
    """Blocks that lie in the sand: x, y, size."""
    return [Solid.box((s, s*.7, s*.6), R.choice(('Stone', 'Lit', 'Dark')), (0, 0, -.12*s)).turned(Matrix.Rotation(R.uniform(0, 3), 4, 'Z') @ Matrix.Rotation(R.uniform(-.25, .25), 4, 'X')).moved(x, y, 0) for x, y, s in places]
