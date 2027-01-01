"""A side of the Oath Ring without seats, low enough to look over."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "ring-parts"))
from ring import *

t = Thing('ring-wall', colors)
rows = []
for i in range(3):
    n = 5+i % 2
    for k in range(n): rows.append(slab(14.95, 15.8, -.2 if i == 0 else i*.42, (i+1)*.42-.015, R.choice(('Stone', 'Stone', 'Dark')), 'Stone', -1+2*k/n, -1+2*(k+1)/n))
t.add('full/rows', rows)
t.add('full/cap', [slab(14.85, 15.9, 1.26, 1.44, 'Lit', 'Lit', -1+k/2, -.5+k/2) for k in range(4)])
t.add('full/pier', [Solid.box((1.1, 1.25, 1.75), 'Stone', (0, 1.4, -.1)), Solid.box((1.3, 1.45, .2), 'Lit', (0, 1.4, 1.65))])
# The way out of the ring is +Y, so the banner hangs there, turned round.
t.add('full/turf', tufts(R, [(R.uniform(-3.8, 3.8), R.choice((.8, 1.95))) for _ in range(6)]))
t.add('full/banner', [s.turned(Matrix.Rotation(math.pi, 4, 'Z')).moved(0, 2.08, 0) for s in banner(0, 0, 1.6, .62, 1.3)])
t.save()
