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
        d, name = R.uniform(-.04, .05), R.choice(('Stone', 'Stone', 'Lit', 'Dark'))
        row = lambda h, c: [vec(math.cos(k)*r, math.sin(k)*r, h) for k, r in ((a+c*.6, 1.45+c), (b-c*.6, 1.45+c), (b-c*.6, 1.95+d-c), (a+c*.6, 1.95+d-c))]
        out.append(Solid.loft([row(z, 0), row(z+.39, 0), row(z+.44, .05)], lambda i, k, name=name: tone(name, 1.2 if i else 1.), cap0=name, cap1=name))
    if out: t.add(f'full/row{q}', out)
t.add('full/floor', [disc((0, 0, -.05), 1.45, .1, 'Soil', 'Z', 12)]+drum(R, .5, 1.3, -.03, .09, 7, ('Stone', 'Dark'))[1:5])
t.add('full/beams', [beam((-.9, .9, -.1), (.35, -.2, 1.5), .16, .16, 'Beam'), beam((.2, 1., .02), (1.0, -.4, .3), .14, .14, 'Beam')])
t.add('full/rocks', rocks([(1.5, -1.75, .62), (.8, -2.05, .42), (2.15, -.7, .5), (.2, -.6, .38), (-1.95, -1.1, .45)]))
t.add('full/ivy', ivy(R, .75, -1.88, 0, .9, 1.5, n=34)+[q.turned(Matrix.Rotation(-.8, 4, 'Z')) for q in ivy(R, 0, -1.98, 0, 1., 2.7, n=46)]+moss(R, [(math.cos(a)*1.7, math.sin(a)*1.7, h, .4) for a, h in ((2.3, 2.55), (4.3, 3.02), (.8, 1.18), (5.3, 2.56))])+tufts(R, [(math.cos(a)*2.1, math.sin(a)*2.1) for a in (.3, 1., 1.9, 2.8, 3.6, 4.4, 5.2)]))
t.add('full/moss', tuft(-1.4, -1.75, .42)+tuft(2.1, .4, .36)+tuft(-2.05, .6, .4))
t.save()
