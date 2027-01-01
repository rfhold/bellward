"""A railed platform with a spyglass, for a view over the sea."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "town-parts"))
from town import *

t = Thing('road-lookout', colors)
S = shade(R, ('Dark', 'Stone', 'Lit'))
t.add('full/deck', [Solid.box((.44, 2.6, .1), ('Plank', 'Oak')[i % 2], (-1.38+i*.46, 0, .1)) for i in range(7)] + [Solid.box((3.3, .16, .3), 'Beam', (0, y, -.19)) for y in (-1.05, 1.05)])
t.add('full/rail', [post(x, y, 1.12, .07, .02) for x, y in ((-1.5, -1.2), (0, -1.2), (1.5, -1.2), (-1.5, 1.2), (1.5, 1.2))] + [beam((-1.62, -1.2, 1.1), (1.62, -1.2, 1.1), .12, .1, 'Oak')] + [beam((s*1.5, -1.2, 1.1), (s*1.5, 1.3, 1.1), .12, .1, 'Oak') for s in (-1, 1)] + [beam((-1.5, -1.2, .65), (1.5, -1.2, .65), .06, .08, 'Oak')])
t.add('full/glass', [post(.7, -.7, 1.3, .06, .15), tube([(.7, -.36, 1.38), (.7, -.7, 1.4), (.7, -.72, 1.4), (.7, -1.15, 1.44)], [.07, .08, .11, .13], 'Brass', 9)])
t.add('full/pennant', [post(-1.5, -1.2, 3.2, .05, 1.1), sheet(lambda u, v: vec(-1.44+1.05*u, -1.2+.09*math.sin(u*5.5)*u, 3.12-.12*u-(.52-.44*u)*v), 6, 2, lambda i, j: tone('Blue' if j == 0 else 'Cream', (1., 1.15, .95, .9, 1.1, 1.)[i]), .025), lump(R, (.14, .14, .14), 8, 'Shine').moved(-1.5, -1.2, 3.24)])
t.add('full/bound', [w for x, y in ((-1.5, -1.2), (1.5, -1.2), (-1.5, 1.2), (1.5, 1.2)) for w in wound((x, y, .92), (x, y, 1.04), .105, 'Rope', 2, .07)]+[beam((s*1.5, -1.2, .65), (s*1.5, 1.2, .65), .06, .08, 'Oak') for s in (-1, 1)]); t.add('full/turf', tufts(R, [(-1.8, .7), (1.75, -.6), (.4, -1.5), (-.8, 1.45), (1.9, 1.)]))
t.add('full/stones', [lump(R, (s, s*.8, s*.7), 9).painted(S).moved(x, y, .05) for x, y, s in ((-1.95, -.9, .5), (1.9, .5, .42), (1.85, -1.2, .6))])
t.save()
