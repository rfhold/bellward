"""Cloth on poles against the sun, with the rugs and goods of the raiders."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sunk-parts"))
from sunk import *

t = Thing('sunk-shade', colors)
X, Y = 2.1, 1.35
t.add('full/poles', [tube([(s*X, y, -.2), (s*X*1.02, y, h)], [.08, .065], 'Beam', 7) for s in (-1, 1) for y, h in ((-Y, 2.05), (Y, 2.65))])
n, rows, out = 8, 7, []
def p(i, k):
    u, v = i/n*2-1, k/(rows-1)
    return vec(u*(X+.15), -Y-.15+(2*Y+.3)*v, 2.06+.6*v-.28*(1-u*u)-.14*math.sin(math.pi*v)+.03*math.sin(i*2.3+k))
for i in range(n):
    top = [p(i+d, k) for k in range(rows) for d in (0, 1)]
    V, m = top+[q-vec(0, 0, .05) for q in top], len(top)
    F = [(2*k, 2*k+1, 2*k+3, 2*k+2) for k in range(rows-1)]+[(m+2*k+2, m+2*k+3, m+2*k+1, m+2*k) for k in range(rows-1)]
    F += [(2*k+2, m+2*k+2, m+2*k, 2*k) for k in range(rows-1)]+[(2*k+1, m+2*k+1, m+2*k+3, 2*k+3) for k in range(rows-1)]
    F += [(1, 0, m, m+1), (m-2, m-1, 2*m-1, 2*m-2)]
    m2 = ('Faded', 'Clay', 'Faded', 'Ochre')[i % 4]
    out.append(Solid.mesh(V, F, m2))
    out.append(sheet(lambda u, v: p(i+.02+.96*u, 0)+vec(0, -.02-.03*v, -.03-.26*v*R.uniform(.7, 1.)*(.5+.5*math.sin(math.pi*u))), 3, 1, tone(m2, .86), .03))
t.add('full/cloth', out)
t.add('full/rugs', carpet(-.7, -.1, 0, 1.9, 1.3, 'Faded', 'Ochre', 'Indigo')+[lump(R, (.62, .42, .28), 11, m).moved(x, y, .15) for x, y, m in ((-1.2, .78, 'Indigo'), (-.5, .82, 'Ochre'), (-1.45, .3, 'Clay'))])
t.add('full/ropes', [rope([(s*X, y, h-.05), (s*(X+.42), y*1.35, .02)], .022, 'Rope') for s in (-1, 1) for y, h in ((-Y, 2.05), (Y, 2.65))]+[w for s in (-1, 1) for y, h in ((-Y, 1.85), (Y, 2.45)) for w in wound((s*X*1.01, y, h), (s*X*1.01, y, h+.14), .085, 'Rope', 2, .06)])
t.add('full/goods', crate(1.3, .7, 0, .8, .6, .55)+crate(1.45, .75, .56, .55, .45, .35)+jar(.55, .95, 0, .9)+jar(1.75, -.3, 0, .75, 'Clay'))
t.save()
