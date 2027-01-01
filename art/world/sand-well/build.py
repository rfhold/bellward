"""The well of Sandgate under a cloth on four poles."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sand-parts"))
from sand import *

t = Thing('sand-well', colors)
def rim(r0, r1, z0, z1, m, n=10):
    out = []
    for k in range(n):
        a, b = k*math.tau/n+.012, (k+1)*math.tau/n-.012
        P = [vec(math.cos(q)*r, math.sin(q)*r, z) for z in (z0, z1) for r, q in ((r0, a), (r1, a), (r1, b), (r0, b))]
        out.append(Solid.mesh(P, [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], m if isinstance(m, str) else m[k % len(m)]))
    return out
t.add('full/step', rim(1.0, 1.75, -.1, .12, ('Stone', 'Lit', 'Dark')))
t.add('full/ring', rim(.72, 1.08, .1, .72, ('Stone', 'Stone', 'Dark', 'Lit'))+rim(.68, 1.14, .73, .86, 'Lit'))
t.add('full/jars', jar(1.02, -.9, .05, .62, 'Teal')+jar(-1.04, .89, .05, .5))
t.add('full/wound', wound((-.16, 0, 2.4), (.16, 0, 2.4), .1, 'Rope', 5, .06))
t.add('full/water', [disc((0, 0, .4), .7, .04, 'Teal', 'Z', 12)])
t.add('full/poles', [post(x, y, h, .07, .1) for x in (-1.3, 1.3) for y, h in ((-1.2, 2.5), (1.2, 2.82))]+[beam((-1.4, 0, 2.4), (1.4, 0, 2.4), .12, .12, 'Beam')])
t.add('full/cloth', awning(3., -1.4, 1.4, 2.55, 2.98, ('Red', 'Cream', 'Ochre', 'Cream', 'Red'), n=5, drop=.2))
t.add('full/bucket', [tube([(0, 0, 1.4), (0, 0, 2.38)], [.02, .02], 'Rope', 5), Solid.loft([[vec(math.cos(k*math.tau/9)*r, math.sin(k*math.tau/9)*r, z) for k in range(9)] for r, z in ((.15, 1.08), (.2, 1.4))], 'Oak', cap0='Oak', cap1='Deep')])
t.save()
