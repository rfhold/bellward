"""A stall with rolled and hanging rugs."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sand-parts"))
from sand import *

t = Thing('sand-stall-rugs', colors)
stall(t, ('Red', 'Red', 'Cream', 'Blue', 'Cream'))
rolls = [tube([(x, -1.25+d, .99+z), (x, -.5+d, .99+z)], [.11, .11], m, 9, cap='Cream') for x, d, z, m in ((-1.1, 0, .1, 'Red'), (-.86, .02, .1, 'Teal'), (-.98, .01, .29, 'Ochre'), (.86, 0, .1, 'Blue'), (1.1, .02, .1, 'Red'))]
t.add('full/rolls', rolls)
flat = [Solid.box((1.1-.05*i, .7-.04*i, .05), m, (0, -.86, .99+.05*i)) for i, m in enumerate(('Purple', 'Cream', 'Red', 'Ochre'))]
t.add('full/flat', flat)
hung = []
for x, m, n in ((-.86, 'Blue', 'Cream'), (0, 'Red', 'Ochre'), (.86, 'Teal', 'Cream')):
    hung += drape(R, x, -1.44, .95, .78, .82, m, n, 1, .02, .03, None)+[Solid.loft([[vec(x+a*.2, -1.5-s, .52+b*.22) for a, b in ((-1, 0), (0, -1), (1, 0), (0, 1))] for s in (0, .03)], n), Solid.loft([[vec(x+a*.1, -1.52-s, .52+b*.11) for a, b in ((-1, 0), (0, -1), (1, 0), (0, 1))] for s in (0, .03)], m)]
t.add('full/hung', hung)
t.add('full/stand', [tube([(1.8+i*.24, -.5+.1*(i % 2), 0), (1.86+i*.2, -.4, 1.5-.12*i)], [.12, .12], m, 9, cap='Cream') for i, m in enumerate(('Ochre', 'Purple', 'Red'))])
t.save()
