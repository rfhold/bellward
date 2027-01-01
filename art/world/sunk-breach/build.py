"""Here the dune broke the wall. The way through is 2.8 m wide."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sunk-parts"))
from sunk import *

t = Thing('sunk-breach', colors)
t.add('full/left', worn(-3, -1.45, 0, lambda x: 2.3 if x < -2.3 else 1.3))
t.add('full/right', worn(1.45, 3, 0, lambda x: 2. if x > 2.3 else 1.))
t.add('full/dune', [dune(-3, -1.5, -1.9, -.38, .95), dune(1.5, 3, -1.9, -.38, .8)])
t.add('full/blocks', fallen([(-1.75, 1., .62), (-2.6, 1.15, .45), (1.8, .95, .7), (2.6, -2.1, .5), (-1.95, -2.05, .55)]))
t.add('full/turf', tufts(R, [(R.uniform(1.5, 2.9)*R.choice((-1, 1)), R.uniform(.55, .9)) for _ in range(4)], tall=.36))
t.save()
