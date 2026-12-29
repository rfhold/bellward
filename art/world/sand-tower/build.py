"""A corner tower of Sandgate with a lit window under its crown."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sand-parts"))
from sand import *

t = Thing('sand-tower', colors)
def ring4(k, z): return [vec(a*k, b*k, z) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
rows = [Solid.loft([ring4(1.62-.05*i, -.2+i*.7), ring4(1.6-.05*i, -.2+(i+1)*.7-.03)], ('Stone', 'Dark', 'Stone', 'Lit')[i % 4], cap0='Dark', cap1='Lit') for i in range(6)]
t.add('full/body', rows)
t.add('full/ledge', [Solid.box((3.3, 3.3, .2), 'Lit', (0, 0, 4.))])
c = crown(-1.6, 1.6, -1.42, 4.2, .4, 3)+crown(-1.6, 1.6, 1.42, 4.2, .4, 3)
for s in (-1, 1): c += [p.turned(Matrix.Rotation(math.pi/2, 4, 'Z')) for p in crown(-.62, .62, s*1.42, 4.2, .4, 1)]
t.add('full/crown', c)
t.add('full/window', window(0, -1.47, 2.5, .42, .8))
t.add('full/beams', poles(2.4, -1.45, 3.75, 3))
t.save()
