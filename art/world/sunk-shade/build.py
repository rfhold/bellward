"""Cloth on poles against the sun, with the rugs and goods of the raiders."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sunk-parts"))
from sunk import *

t = Thing('sunk-shade', colors)
X, Y = 2.1, 1.35
t.add('full/poles', [tube([(s*X, y, -.2), (s*X*1.02, y, h)], [.08, .065], 'Beam', 7) for s in (-1, 1) for y, h in ((-Y, 2.05), (Y, 2.65))])
n, rows, out = 8, 5, []
def p(i, k):
    u, v = i/n*2-1, k/(rows-1)
    return vec(u*(X+.15), -Y-.15+(2*Y+.3)*v, 2.06+.6*v-.26*(1-u*u)-.12*math.sin(math.pi*v))
for i in range(n):
    top = [p(i+d, k) for k in range(rows) for d in (0, 1)]
    V, m = top+[q-vec(0, 0, .05) for q in top], len(top)
    F = [(2*k, 2*k+1, 2*k+3, 2*k+2) for k in range(rows-1)]+[(m+2*k+2, m+2*k+3, m+2*k+1, m+2*k) for k in range(rows-1)]
    F += [(2*k+2, m+2*k+2, m+2*k, 2*k) for k in range(rows-1)]+[(2*k+1, m+2*k+1, m+2*k+3, 2*k+3) for k in range(rows-1)]
    F += [(1, 0, m, m+1), (m-2, m-1, 2*m-1, 2*m-2)]
    out.append(Solid.mesh(V, F, ('Faded', 'Clay', 'Faded', 'Ochre')[i % 4]))
t.add('full/cloth', out)
t.add('full/rugs', [Solid.box((1.9, 1.3, .05), 'Faded', (-.7, -.1, 0)), Solid.box((1.5, .9, .06), 'Ochre', (-.7, -.1, .01)), Solid.box((.8, .5, .2), 'Indigo', (-1.1, .7, .04))])
t.add('full/goods', crate(1.3, .7, 0, .8, .6, .55)+crate(1.45, .75, .56, .55, .45, .35)+jar(.55, .95, 0, .9)+jar(1.75, -.3, 0, .75, 'Clay'))
t.save()
