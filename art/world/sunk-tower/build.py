"""A leaning corner tower of the Sunken Fort."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sunk-parts"))
from sunk import *

t = Thing('sunk-tower', colors)
def ring4_(k, z): return [vec(a*k, b*k, z) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
tilt = Matrix.Rotation(.085, 4, 'Y') @ Matrix.Rotation(.05, 4, 'X')
parts = tower(R, (0, 0), (1.6, 1.6), -.7, 9, .466, .85, ('Stone', 'Dark', 'Stone', 'Lit'), .03, .42, .06)+flags(R, 0, 0, 3.5, 3.1, 3.1, 3, 3, .18, ('Lit', 'Stone', 'Lit'))+crown(-1.5, .4, -1.32, 3.68, .4, 2)+crown(-1.5, 1.5, 1.32, 3.68, .4, 3)
t.add('full/body', [p.turned(tilt) for p in parts])
t.add('full/window', [p.turned(tilt) for p in [arched(0, -1.5, 1.95, .84, 1.14, .16, 'Lit'), arched(0, -1.56, 2.02, .56, .9, .12, 'Gloom'), Solid.box((.96, .26, .1), 'Stone', (0, -1.52, 1.87))]])
t.add('full/dune', [dune(-2.2, 2.2, -3.1, -1.3, lambda x: 1.25-.18*abs(x)), dune(-2.1, 2.1, 2.5, 1.3, .6)])
t.add('full/blocks', fallen([(2.3, -1.6, .6), (-2.2, .9, .5)]))
t.save()
