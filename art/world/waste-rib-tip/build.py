"""The outer half of the broken rib, half sunk into the ash of the ramp, which falls toward +x."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'waste-parts'))
from bones import *

t = Thing('waste-rib-tip', colors)
lie = lambda x, y, z: (x, y, z-.02-.14*x)
t.add('full/bone', [limb([lie(*p) for p in ((-2.0, -.45, .20), (-.9, .10, .24), (.4, .25, .20), (1.7, -.15, .12), (2.7, -.95, -.02))], [.44, .43, .37, .27, 0])])
t.add('full/snap', [limb([lie(*p) for p in ((-1.8, -.35, .24), (-2.5, -.62, .34), (-2.9, -.8, .34))], [.28, .16, 0], 5), limb([lie(*p) for p in ((-1.8, -.3, .02), (-2.35, -.75, .04), (-2.6, -.95, .06))], [.24, .13, 0], 5)])
t.save()
