"""A bent post with a lantern. It stands where a way begins."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'isle-parts'))
from isle import *

t = Thing('isle-lamp', colors)
t.add('full/post', [gnarl([(0, 0, -.2), (-.05, 0, .8), (.02, 0, 1.6), (.28, 0, 2.05), (.55, 0, 2.0)], [.11, .085, .07, .055, .03], bark, 7, 2, .12, .5, 4), lump(R, (.5, .46, .3), 9).painted(pale).moved(.02, 0, .03), lump(R, (.3, .28, .2), 8).painted(pale).moved(-.25, .12, .02), tube([(.52, 0, 2.0), (.52, 0, 1.9)], [.015, .015], 'Rope', 4)])
t.add('full/lamp', lantern(.52, 0, 1.27, .95)); t.add('full/green', tuft(.1, -.25, 0, .8)); t.save()
