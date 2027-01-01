"""Six metres of the wall of the Sunken Fort. The dune lies on its outer side."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sunk-parts"))
from sunk import *

t = Thing('sunk-wall', colors)
t.add('full/rows', worn(-3, 3, 0, lambda x: 2.35+.3*math.sin(x*1.9+.6)))
t.add('full/crown', crown(-2.9, -.6, -.15, 2.55, .5, 2))
t.add('full/dune', [dune(-3, 3, -1.75, -.4, lambda x: .62+.3*math.sin(x*1.1))])
t.add('full/blocks', fallen([(-1.9, .75, .5), (1.4, .7, .38)]))
t.add('full/turf', tufts(R, [(R.uniform(1.5, 2.9)*R.choice((-1, 1)), R.uniform(.55, .9)) for _ in range(4)], tall=.36))
t.save()
