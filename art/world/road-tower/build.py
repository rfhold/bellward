"""The stump of a watchtower that nobody has manned for a long time."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "road-parts"))
from road import *

t = Thing('road-tower', colors)
n, rows = 12, 8
top = [2.0, 1.6, 1.2, 1.5, 2.3, 2.9, 3.5, 3.6, 3.3, 2.9, 2.7, 2.4]
for q in range(rows):
    z, out = -.2+q*.46, []
    for i in range(n):
        if z+.25 > top[i] or i in (9,) and q < 5: continue
        a, b = math.tau*(i+(q % 2)*.5)/n+.012, math.tau*(i+1+(q % 2)*.5)/n-.012
        P = [vec(math.cos(k)*r, math.sin(k)*r, h) for h in (z, z+.44) for k, r in ((a, 1.45), (b, 1.45), (b, 1.95), (a, 1.95))]
        out.append(Solid.mesh(P, [(0, 1, 2, 3), (7, 6, 5, 4), (1, 0, 4, 5), (2, 1, 5, 6), (3, 2, 6, 7), (0, 3, 7, 4)], R.choice(('Stone', 'Stone', 'Lit', 'Dark', 'Moss' if q < 2 else 'Stone'))))
    if out: t.add(f'full/row{q}', out)
t.add('full/floor', [disc((0, 0, -.05), 1.45, .1, 'Soil', 'Z', 12)])
t.add('full/beams', [beam((-.9, .9, -.1), (.35, -.2, 1.5), .16, .16, 'Beam'), beam((.2, 1., .02), (1.0, -.4, .3), .14, .14, 'Beam')])
t.add('full/rocks', rocks([(1.5, -1.75, .62), (.8, -2.05, .42), (2.15, -.7, .5), (.2, -.6, .38), (-1.95, -1.1, .45)]))
t.add('full/moss', tuft(-1.4, -1.75, .42)+tuft(2.1, .4, .36)+tuft(-2.05, .6, .4))
t.save()
