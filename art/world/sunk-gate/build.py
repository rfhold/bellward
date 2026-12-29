"""The gate of the Sunken Fort. Its arch stands in the sand up to the shoulders."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sunk-parts"))
from sunk import *

t = Thing('sunk-gate', colors)
def tower(x, high, lean):
    def ring4(k, z): return [vec(x+a*k+lean*z, b*k*1.05, z) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    n = round(high/.55)
    return [Solid.loft([ring4(1.08-.03*i, -.2+i*.55), ring4(1.07-.03*i, -.2+(i+1)*.55-.03)], ('Stone', 'Lit', 'Dark', 'Stone')[i % 4], cap0='Dark', cap1='Lit') for i in range(n)]
t.add('full/towers', tower(-2.95, 3.9, -.02)+tower(2.95, 2.9, .03))
n, arch = 9, []
for i in range(n):
    a, b = math.pi*i/n+.012, math.pi*(i+1)/n-.012
    P = [vec(math.cos(q)*r, y, 1.55+math.sin(q)*r*.62) for y in (-.6, .6) for r, q in ((1.95, a), (2.45, a), (2.45, b), (1.95, b))]
    arch.append(Solid.mesh(P, [(0, 1, 2, 3), (7, 6, 5, 4), (1, 0, 4, 5), (2, 1, 5, 6), (3, 2, 6, 7), (0, 3, 7, 4)], 'Lit' if i % 2 else 'Stone'))
t.add('full/arch', arch)
t.add('full/over', blocks(-2., 1.1, 0, 3.05, 3.6, 1.1, .5))
t.add('full/crown', crown(-3.9, -2.2, -.6, 3.68, .5, 2))
t.add('full/banner', banner(-3., -1.2, 3.1, .8, 1.7, 'Faded')+[beam((1.9, -1.3, -.1), (2.35, -1.05, 2.7), .1, .1, 'Beam')])
lamps = []
for s in (-1, 1): lamps += [beam((s*1.8, -.6, 2.1), (s*1.8, -1.1, 2.1), .08, .08, 'Beam')]+lantern(s*1.8, -1.07, 1.63, .75)
t.add('full/lamps', lamps)
t.add('full/dune', [dune(-3.9, -2.05, -2.2, -.95, .85), dune(2.05, 3.9, -2.4, -.95, 1.15)])
t.save()
