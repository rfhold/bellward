"""A street lamp."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "town-parts"))
from town import *

t = Thing('town-lamp', colors)
foot = [lump(R, (.6, .6, .5), 10).painted(shade(R, ('Dark', 'Stone', 'Lit'))).moved(0, 0, .1)]
pole = [post(0, 0, 2.75, .075), beam((0, 0, 2.6), (.75, 0, 2.6), .09, .1, 'Beam'), beam((0, 0, 2.15), (.42, 0, 2.55), .07, .07, 'Oak', up=(0, 1, 0)), tube([(.62, 0, 2.58), (.62, 0, 2.4)], [.02, .02], 'Iron', 4)]
t.add('full/foot', foot); t.add('full/pole', pole); t.add('full/lamp', lantern(.62, 0, 1.94))
t.save()
