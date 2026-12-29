"""A rack with new blades and shields."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'ember-parts'))
from ember import *

t = Thing('ember-rack', colors)
t.add('full/frame', [beam((s*1.2, 0, -.15), (s*1.2, 0, 1.75), .14, .14, 'Char') for s in (-1, 1)]+[beam((-1.35, 0, z), (1.35, 0, z), .1, .12, 'Wood') for z in (.55, 1.5)])
blades = []
for i, x in enumerate((-.95, -.6, -.25, .1)):
    blades += [Solid.box((.09, .03, 1.15), 'Edge', (x, -.13, .1)), Solid.box((.3, .06, .06), 'Brass' if i % 2 else 'Iron', (x, -.13, 1.25)), Solid.box((.06, .06, .24), 'Hide', (x, -.13, 1.31))]
t.add('full/blades', blades)
t.add('full/shields', [p for x, z, r, m in ((.65, .62, .36, 'Rust'), (.98, 1.12, .33, 'Plate')) for p in (Solid.loft([[vec(x+math.cos(q*math.tau/9)*r*k, y, z+math.sin(q*math.tau/9)*r*k) for q in range(9)] for y, k in ((-.1, 1), (-.16, .95), (-.24, .3))], m), Solid.box((.12, .08, .12), 'Brass', (x, -.27, z-.06)))])
t.save()
