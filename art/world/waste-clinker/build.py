"""Angular chunks of a collapsed lava flow."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'waste-parts'))
from cinder import *

R = random.Random(31)
t = Thing('waste-clinker', colors)
t.add('full/bombs', [spoil(R, *p) for p in [
    (-.23, .05, 1.47), (.55, .1, .93), (-.68, -.34, .6), (.1, -.48, .44),
    (.6, -.37, .33), (1.15, .07, .22), (-.87, .48, .25)]])
t.save()
