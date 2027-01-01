"""The same joint with its rib broken short, so that the way under it lies open."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'waste-parts'))
from bones import *

t = Thing('waste-rib-low', colors)
joint(t, [(0, -.35, .9), (0, -.95, 2.7), (.06, -1.7, 3.9), (.1, -2.3, 4.5)], [.54, .52, .47, .42])
# It split along the grain: one long splinter and a short one round a dark core.
t.add('full/snap', [limb([(.02, -2.1, 4.42), (.0, -2.75, 5.0), (-.02, -3.1, 5.4)], [.30, .17, 0], 5), limb([(.25, -2.15, 4.2), (.36, -2.6, 4.45), (.42, -2.85, 4.7)], [.22, .13, 0], 5), lump(R, (.6, .42, .6), 9, 'Burnt').moved(.1, -2.32, 4.46)])
t.save()
