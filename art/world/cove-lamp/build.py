"""A shaded lamp on a crooked pole. It shows the way only to those who come from its front."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cove-parts'))
from cove import *

t = Thing('cove-lamp', colors)
t.add('full/pole', [tube([(0, 0, -.2), (.08, .03, 1.2), (-.04, 0, 2.35)], [.09, .075, .06], 'Hull', 6, cap='Oak'), beam((-.04, 0, 2.2), (-.04, -.5, 2.26), .07, .07, 'Hull')]+[tube([(0, 0, z), (0, 0, z+.09)], [.11, .11], 'Rope', 7) for z in (1.98, 2.08)])
t.add('full/lamp', shaded(-.04, -.46, 1.55, .85))
t.add('full/stones', [lump(R, (.34, .3, .26), 8, 'Slab').moved(x, y, .06) for x, y in ((.2, .1), (-.18, .12), (.02, -.2))])
t.save()
