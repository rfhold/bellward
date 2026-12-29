"""Six metres of the wall round First Bell. Pieces overlap a little, so a bend shows no gap."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "bell-parts"))
from bell import *

t = Thing('bell-wall', colors)
t.add('full/foot', course(-3.1, 3.1, 0, -.17, 1.35, .5, 1.2, m=('Joint', 'Dark', 'Stone')))
t.add('full/wall', masonry(-3.1, 3.1, 0, .33, 2.3, 1.05))
t.add('full/walk', course(-3.1, 3.1, 0, 2.3, 1.25, .16, 1.4, m=('Lit', 'Stone')))
t.add('full/teeth', merlons(-3.1, 3.1, -.42, 2.46, .36, 5) + merlons(-3.1, 3.1, .42, 2.46, .36, 5))
t.add('full/moss', [Solid.box((R.uniform(.5, 1.1), .1, .22), 'Moss', (x, -.62, z)) for x, z in ((-2.2, .3), (.6, .34), (1.9, .74))])
t.save()
