"""A corner tower of Sandgate with a lit window under its crown."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sand-parts"))
from sand import *

t = Thing('sand-tower', colors)
def ring4(k, z): return [vec(a*k, b*k, z) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
t.add('full/body', tower(R, (0, 0), (1.62, 1.62), -.2, 9, .467, .85, ('Stone', 'Dark', 'Stone', 'Lit'), .03, .42, .04))
t.add('full/ledge', [Solid.box((1.08, 1.08, .2), tone('Lit', R.uniform(.92, 1.06)), ((i-1)*1.1, (k-1)*1.1, 4.)) for i in range(3) for k in range(3)])
c = crown(-1.6, 1.6, -1.42, 4.2, .4, 3)+crown(-1.6, 1.6, 1.42, 4.2, .4, 3)
for s in (-1, 1): c += [p.turned(Matrix.Rotation(math.pi/2, 4, 'Z')) for p in crown(-.62, .62, s*1.42, 4.2, .4, 1)]
t.add('full/crown', c)
t.add('full/window', window(0, -1.47, 2.5, .42, .8))
t.add('full/beams', poles(2.4, -1.45, 3.75, 3))
t.add('full/flag', [tube([(1.2, 1.2, 4.1), (1.2, 1.2, 4.75)], [.05, .04], 'Beam', 6)])
t.add('full/turf', tufts(R, [(s*1.7, R.uniform(-1.5, 1.5)) for s in (-1, 1) for _ in range(2)]+[(R.uniform(-1.5, 1.5), s*1.72) for s in (-1, 1) for _ in range(2)], tall=.36))
t.save()
