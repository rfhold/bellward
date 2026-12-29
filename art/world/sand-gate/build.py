"""The gate of Sandgate: two towers, an arch and a banner of the caravans. Its face looks toward -Y."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sand-parts"))
from sand import *

t = Thing('sand-gate', colors)
def tower(x):
    def ring4(k, z): return [vec(x+a*k, b*k*1.1, z) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    return [Solid.loft([ring4(1.12-.03*i, -.2+i*.62), ring4(1.11-.03*i, -.2+(i+1)*.62-.03)], ('Stone', 'Lit', 'Dark', 'Stone')[i % 4], cap0='Dark', cap1='Lit') for i in range(7)]
t.add('full/towers', tower(-3.05)+tower(3.05))
# The opening is 4 m wide. Wedges make the arch, courses fill the front above it.
n, arch = 9, []
for i in range(n):
    a, b = math.pi*i/n+.012, math.pi*(i+1)/n-.012
    P = [vec(math.cos(q)*r, y, 2.25+math.sin(q)*r*.62) for y in (-.62, .62) for r, q in ((2., a), (2.5, a), (2.5, b), (2., b))]
    arch.append(Solid.mesh(P, [(0, 1, 2, 3), (7, 6, 5, 4), (1, 0, 4, 5), (2, 1, 5, 6), (3, 2, 6, 7), (0, 3, 7, 4)], 'Lit' if i % 2 else 'Stone'))
t.add('full/arch', arch)
t.add('full/over', blocks(-2.05, 2.05, 0, 3.72, 4.5, 1.15, .4)+[Solid.box((4.3, 1.4, .16), 'Lit', (0, 0, 4.5))])
t.add('full/crown', crown(-2., 2., -.35, 4.66, .5, 4)+[c for s in (-1, 1) for c in crown(s*3.05-1.05, s*3.05+1.05, -.6, 4.14, .5, 2)])
t.add('full/banner', banner(-3.05, -1.24, 3.5, .8, 2., 'Red')+banner(3.05, -1.24, 3.5, .8, 2., 'Ochre'))
lamps = []
for s in (-1, 1): lamps += [beam((s*1.75, -.6, 2.75), (s*1.75, -1.15, 2.75), .08, .08, 'Beam')]+lantern(s*1.75, -1.12, 2.28, .8)
t.add('full/lamps', lamps)
t.save()
