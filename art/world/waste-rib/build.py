"""One joint of a dragon that was much larger. Its rib arches far out over the drop toward -y."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'waste-parts'))
from bones import *

t = Thing('waste-rib', colors)
joint(t, [(0, -.35, .9), (0, -.95, 2.8), (.1, -2.3, 4.7), (.15, -4.3, 5.4), (.1, -6.3, 4.4), (0, -7.4, 2.2), (-.05, -7.6, -.2)], [.54, .52, .47, .42, .35, .24, 0])
t.save()
