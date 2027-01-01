"""The table of the steward, with a book, scales and a lamp under a small awning."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "ring-parts"))
from ring import *

t = Thing('ring-table', colors)
t.add('full/poles', [post(s*1.7, y, h, .07) for s in (-1, 1) for y, h in ((-.1, 2.2), (1.5, 2.66))]+[beam((-1.75, y, h), (1.75, y, h), .1, .1, 'Beam') for y, h in ((-.1, 2.17), (1.5, 2.62))])
t.add('full/cloth', awning(3.8, -.25, 1.7, 2.3, 2.9, ('Straw', 'Cream', 'Straw', 'Cream', 'Red', 'Cream', 'Straw'), drop=.2))
t.add('full/table', [Solid.box((2.7, .3, .08), ('Plank', 'Oak')[i % 2], (0, -1.1+i*.31, .84)) for i in range(3)]+[post(s*1.2, y, .84, .07) for s in (-1, 1) for y in (-1.1, -.48)])
t.add('full/runner', [Solid.box((.72, .97, .02), 'Red', (0, -.79, .925)), Solid.box((.72, .03, .62), 'Red', (0, -1.28, .32)), Solid.box((.72, .035, .07), 'Gilt', (0, -1.285, .36))])
t.add('full/book', [Solid.box((.5, .36, .05), 'Beam', (0, -.82, .95)), Solid.box((.22, .32, .05), 'Paper', (-.115, -.82, 1.)), Solid.box((.22, .32, .05), 'Paper', (.115, -.82, 1.))]+[Solid.box((.15, .02, .01), 'Ink', (x, -.92+i*.07, 1.05)) for x in (-.115, .115) for i in range(4)])
scales = [Solid.box((.24, .2, .05), 'Brass', (-.85, -.8, .92)), post(-.85, -.8, 1.5, .025, .95, 'Brass'), beam((-1.13, -.8, 1.48), (-.57, -.8, 1.42), .04, .04, 'Brass')]
scales += [disc((x, -.8, z), .13, .03, 'Brass', 'Z', 9) for x, z in ((-1.13, 1.18), (-.57, 1.12))]+[post(x, -.8, h, .008, z, 'Rope') for x, z, h in ((-1.13, 1.2, 1.47), (-.57, 1.14, 1.42))]
t.add('full/scales', scales)
t.add('full/lamp', lantern(.95, -.78, .97, .9))
t.add('full/jars', [Solid.loft([[vec(x+math.cos(k*math.tau/9)*r*q, y+math.sin(k*math.tau/9)*r*q, z*q) for k in range(9)] for r, z in ((.16, 0), (.27, .3), (.25, .5), (.13, .66), (.17, .74))], m, cap0=m, cap1='Deep') for x, y, q, m in ((-1.95, .3, 1., 'Dark'), (-1.9, .95, 1.2, 'Stone'))])
t.save()
