"""Six metres of wall that are nearly under the sand."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sunk-parts"))
from sunk import *

t = Thing('sunk-low', colors)
t.add('full/rows', worn(-3, 3, 0, lambda x: 1.75+.28*math.sin(x*2.3)))
t.add('full/dune', [dune(-3, 3, -2.3, -.38, lambda x: 1.15+.28*math.sin(x*1.3+1)), dune(-3, 3, 1.1, .4, .34)])
t.add('full/blocks', fallen([(1.9, .95, .55)]))
t.add('full/turf', tufts(R, [(R.uniform(1.5, 2.9)*R.choice((-1, 1)), R.uniform(.55, .9)) for _ in range(4)], tall=.36))
t.save()
