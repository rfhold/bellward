"""The round seal in the floor before the king."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

t = Thing('deep-seal', colors)
def band(r0, r1, z, m, n=24):
    V = [p for r, h in ((r0, -.05), (r1, -.05), (r1, z), (r0, z)) for p in ring(0, 0, h, r, n)]
    return Solid.mesh(V, [(q*n+i, q*n+(i+1) % n, (q+1) % 4*n+(i+1) % n, (q+1) % 4*n+i) for q in range(4) for i in range(n)], m)
t.add('full/floor', [band(.08, 1.15, .02, 'Ash'), band(1.15, 1.3, .03, 'Gold'), band(1.3, 1.95, .02, 'Lime'), band(1.95, 2.06, .03, 'Gold'), band(2.06, 2.45, .02, 'Flint')])
t.add('full/sign', [beam((0, -.8, .03), (0, .85, .03), .16, .02, 'Gold')]+[beam((0, .85, .03), (s*.5, .25, .03), .14, .02, 'Gold') for s in (-1, 1)]+[beam((s*.62, -.5, .03), (s*.62, .1, .03), .1, .02, 'Gold') for s in (-1, 1)])
t.save()
