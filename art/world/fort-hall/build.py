"""The log hall of a wooden fort, 6.4 by 4.6 m. The door looks toward -Y."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'fort-parts'))
from fort import *

t = Thing('fort-hall', colors)
W, D, H = 3.1, 2.2, 2.3
walls = [Solid.box((W*2-.1, D*2-.1, H), 'Gloom', (0, 0, -.1))]
for i in range(7):
    z, j = .16+.33*i, .28 if i % 2 else .05
    walls += [tube([(-W-j, s*D, z), (W+j, s*D, z)], [.18, .17], bark, 7, cap='Sap') for s in (-1, 1)]+[tube([(s*W, -D-.33+j, z), (s*W, D+.33-j, z)], [.18, .17], bark, 7, cap='Sap') for s in (-1, 1)]
t.add('full/walls', walls)
# The gable ends and a roof of thatch with a ridge of hides.
t.add('full/gables', [Solid.mesh([vec(s*W+x, y, z) for x in (-.12, .12) for y, z in ((-D, 2.3), (D, 2.3), (0, 4.02))], [(0, 2, 1), (3, 4, 5), (0, 1, 4, 3), (1, 2, 5, 4), (2, 0, 3, 5)], 'Board') for s in (-1, 1)])
roof = []
for s in (-1, 1):
    for row in range(4):
        y0, z0, y1, z1 = D+.62-row*.72, 1.98+row*.55, D-.36-row*.72, 2.86+row*.55-.06
        for i in range(6):
            x0, x1 = -W-.5+(2*W+1)*i/6, -W-.5+(2*W+1)*(i+1)/6-.02
            d = R.uniform(-.07, .07)
            P = [vec(x0, s*(y0+d), z0-d*.7), vec(x1, s*(y0+d), z0-d*.7), vec(x1, s*max(y1, 0), z1), vec(x0, s*max(y1, 0), z1)]
            V = P+[p+vec(0, 0, .2) for p in P]
            roof.append(Solid.mesh(V, [(0, 1, 2, 3), (7, 6, 5, 4), (1, 0, 4, 5), (2, 1, 5, 6), (3, 2, 6, 7), (0, 3, 7, 4)], R.choice(('Thatch', 'Thatch', 'Straw', 'Hide'))))
t.add('full/roof', roof)
t.add('full/ridge', [tube([(-W-.7, 0, 4.36), (W+.7, 0, 4.4)], [.16, .15], bark, 7, cap='Sap')]+[Solid.loft([[vec(x+a, b, z) for a in (-.3, .3) for b in ()] or [vec(x-.3, -.62, 3.98), vec(x+.3, -.62, 3.98), vec(x+.3, 0, 4.62), vec(x-.3, 0, 4.62)], [vec(x-.3, -.56, 3.9), vec(x+.3, -.56, 3.9), vec(x+.3, 0, 4.5), vec(x-.3, 0, 4.5)]], 'Pelt') for x in (-2., 0., 2.) for z in (0,)])
t.add('full/door', [Solid.box((1.5, .2, 2.02), 'Knot', (-.8, -D-.2, 0)), Solid.box((1.12, .12, 1.84), 'Board', (-.8, -D-.3, 0)), Solid.box((1.12, .07, .1), 'Iron', (-.8, -D-.37, .45)), Solid.box((1.12, .07, .1), 'Iron', (-.8, -D-.37, 1.35)), Solid.box((1.6, .7, .16), 'Ash', (-.8, -D-.62, -.04))])
t.add('full/window', [Solid.box((.92, .16, .72), 'Knot', (1.5, -D-.18, 1.02)), Solid.box((.7, .12, .5), 'glow window', (1.5, -D-.24, 1.13)), Solid.box((.07, .1, .5), 'Knot', (1.5, -D-.3, 1.13))])
t.add('full/signs', skull(-.8, -D-.42, 2.36, 1.1)+torch(.22, -D-.62, 1.86, .85)+cloth(2.62, -D-.28, 2.2, .62, 1.3, 'Red', False))
t.save()
