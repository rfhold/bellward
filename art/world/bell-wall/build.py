"""Six metres of the wall round First Bell. Pieces overlap a little, so a bend shows no gap."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "bell-parts"))
from bell import *

t = Thing('bell-wall', colors)
t.add('full/foot', course(-3.1, 3.1, 0, -.17, 1.35, .5, 1.2, m=('Joint', 'Dark', 'Stone')))
t.add('full/wall', masonry(-3.1, 3.1, 0, .33, 2.3, 1.05))
t.add('full/walk', course(-3.1, 3.1, 0, 2.3, 1.25, .16, 1.4, m=('Lit', 'Stone')))
t.add('full/teeth', merlons(-3.1, 3.1, -.42, 2.46, .36, 5) + merlons(-3.1, 3.1, .42, 2.46, .36, 5))
# Small blocks that carry the walk.
t.add('full/corbels', [Solid.cube((.2, 1.26, .16), 'Joint', (-2.7+i*.9, 0, 2.15)) for i in range(7)])
t.add('full/moss', moss(R, [(R.uniform(-2.9, 2.9), s*.6, R.uniform(.3, .36), R.uniform(.2, .34)) for s in (-1, 1) for _ in range(4)]+[(R.uniform(-2.8, 2.8), R.uniform(-.2, .2), 2.46, .3) for _ in range(2)]))
t.add('full/turf', tufts(R, [(R.uniform(-3, 3), s*R.uniform(.68, .76)) for s in (-1, 1) for _ in range(4)]))
t.save()
