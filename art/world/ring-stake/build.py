"""The chest that holds what two people fight for, on its stone, with two sacks."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "ring-parts"))
from ring import *

t = Thing('ring-stake', colors)
t.add('full/stone', [Solid.box((2.9, 1.9, .34), 'Dark', (0, .3, -.12)), Solid.box((2.3, 1.45, .52), 'Stone', (0, .35, .22)), Solid.box((2.44, 1.58, .13), 'Lit', (0, .35, .74))])
z = .87
wood = [Solid.box((.34, 1., .62), ('Beam', 'Oak')[i % 2], (-.7+i*.35, .35, z)) for i in range(5)]
n = 6
def P(a, r, x): return vec(x, .35-math.cos(a)*r, z+.62+math.sin(a)*r*.8)
def band(x, w, r0, r1, m):
    out = []
    for i in range(n):
        a, b = math.pi*i/n, math.pi*(i+1)/n
        V = [P(q, r, x+d) for r in (r0, r1) for q, d in ((a, -w), (b, -w), (b, w), (a, w))]
        out.append(Solid.mesh(V, [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (2, 3, 7, 6), (1, 2, 6, 5), (3, 0, 4, 7)], m if isinstance(m, str) else m[i % 2]))
    return out
t.add('full/chest', wood); t.add('full/lid', band(0, .87, .52, .1, ('Oak', 'Beam')))
t.add('full/iron', [s for x in (-.8, -.3, .3, .8) for s in [Solid.box((.12, 1.08, .66), 'Iron', (x, .35, z-.01))]+band(x, .06, .58, .4, 'Iron')])
t.add('full/lock', [disc((0, -.24, z+.56), .19, .08, 'Gilt', n=9, face='Shine'), Solid.box((.06, .04, .14), 'Deep', (0, -.27, z+.48))])
rug = [Solid.box((2.3, 1.15, .035), 'Red', (0, -1.45, 0)), Solid.box((2.1, .95, .04), 'Purple', (0, -1.45, .005)), Solid.box((1.9, .76, .045), 'Red', (0, -1.45, .008))]
t.add('full/rug', rug)
def sack(x, y, m):
    rows = ((.24, 0), (.4, .14), (.42, .36), (.26, .56), (.09, .64), (.17, .8))
    return [Solid.loft([[vec(x+math.cos(k*math.tau/9)*r*R.uniform(.95, 1.05), y+math.sin(k*math.tau/9)*r, .05+h) for k in range(9)] for r, h in rows], m, cap0=m, cap1=m),
            Solid.loft([[vec(x+math.cos(k*math.tau/7)*.12, y+math.sin(k*math.tau/7)*.12, .05+h) for k in range(7)] for h in (.6, .67)], 'Rope', cap0='Rope', cap1='Rope')]
t.add('full/sacks', sack(-.5, -1.45, 'Red')+sack(.48, -1.42, 'Cream'))
t.save()
