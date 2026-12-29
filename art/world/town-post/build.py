"""Where a guard stands: a striped shelter with a spear rack and a lamp."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "town-parts"))
from town import *

t = Thing('town-post', colors)
wall = [Solid.box((.28, .1, 2.3), ('Blue', 'Cream')[i % 2], (-.56+i*.28, .62, 0)) for i in range(5)]
wall += [Solid.box((.1, .28, 2.3), ('Cream', 'Blue')[i % 2], (s*.75, .44-i*.28, 0)) for s in (-1, 1) for i in range(4)]
frame = [post(s*.8, y, 2.45, .08) for s in (-1, 1) for y in (-.62, .68)]
roof = [Solid.loft([[vec(a*1.06, b*.94+.03, 2.4) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))], [vec(a*.98, b*.86+.03, 2.52) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))], [vec(0, .03, 3.3)]], 'Blue'),
        tube([(0, .03, 3.2), (0, .03, 3.75)], [.045, .03], 'Brass', 5), Solid.box((.5, .03, .3), 'Red', (.27, .03, 3.42))]
rack = [post(1.35, .3, 1.2, .05), post(2.15, .3, 1.2, .05), beam((1.25, .3, 1.1), (2.25, .3, 1.1), .08, .1, 'Oak')]
for i in range(3):
    x = 1.5+i*.25
    rack += [tube([(x, .02, 0), (x, .24, 2.15)], [.03, .028], 'End', 5), tube([(x, .24, 2.12), (x, .27, 2.5)], [.07, 0], 'Bright', 4)]
lamp = [beam((-.8, -.62, 2.1), (-1.35, -.62, 2.1), .06, .06, 'Iron')] + lantern(-1.28, -.62, 1.62, .9)
floor = [Solid.box((1.8, 1.6, .1), 'Stone', (0, 0, -.04))]
t.add('full/wall', wall); t.add('full/frame', frame); t.add('full/roof', roof); t.add('full/rack', rack); t.add('full/lamp', lamp); t.add('full/floor', floor)
t.save()
