"""A waterfall that froze."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

t = Thing('cave-fall', colors); ice = shade(R, ('glow ice deep', 'glow ice', 'glow ice pale'), .2)
t.add('full/fall', [tube([(x, .5, 3.3+h), (x+.05, -.15, 2.7+h*.6), (x, -.35-d, 1.2), (x, -.5-d, -.1)], [r*.8, r, r*.85, r*1.25], 'rock', 7).painted(ice) for x, r, h, d in ((-2.4, .5, -.5, 0), (-1.4, .62, .1, .15), (-.2, .75, .3, .3), (1.1, .66, .15, .15), (2.2, .5, -.4, 0))])
t.add('full/foot', [lump(R, (5.4, 2.4, .7), 13).painted(ice).moved(0, -.6, .05)])
t.save()
