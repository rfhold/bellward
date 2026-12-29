"""Snow blown into a long bank, with dry stalks."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'wild-parts'))
from wild import *

t = Thing('wild-drift', colors)
def bank(x, y, l, w, h, a):
    rows = []
    for f, g in ((0, 0), (.12, .5), (.38, 1), (.7, .78), (.92, .35), (1, 0)):
        u = (f-.5)*l
        if g == 0: rows.append([vec(u, .1*w, -.08)]); continue
        rows.append([vec(u, -w*.5*g-.05, -.1), vec(u+.05, -w*.2*g, h*g*.55), vec(u+.08, w*.08*g, h*g), vec(u+.03, w*.3*g, h*g*.5), vec(u, w*.42*g+.03, -.1)])
    m = Matrix.Translation(vec(x, y, 0)) @ Matrix.Rotation(a, 4, 'Z')
    return Solid.loft(rows, lambda i, k: ('Shade', 'Snow', 'Shade', 'Shade', 'Shade')[k]).turned(m)
t.add('full/snow', [bank(0, 0, 4.4, 1.9, .62, .1), bank(.9, -1.0, 2.6, 1.1, .34, -.12), bank(-1.5, .95, 2.1, .9, .3, .3)])
grass = []
for i in range(9):
    x, y = R.uniform(-1.4, 1.5), R.uniform(-1.35, -.75)
    h = R.uniform(.3, .62)
    grass.append(tube([(x, y, -.05), (x+.05, y, h*.6), (x+.16, y-.04, h)], [.018, .014, 0], 'Rope' if i % 2 else 'Hide', 4))
t.add('full/stalks', grass)
t.save()
