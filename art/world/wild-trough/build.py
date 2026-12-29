"""A hollowed log of water and a lick of red salt."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'wild-parts'))
from wild import *

t = Thing('wild-trough', colors)
wood = [Solid.loft([[vec(x, y*f, z) for y, z in ((-.36, .3), (-.3, .06), (.3, .06), (.36, .3), (.34, .56), (-.34, .56))] for x, f in ((-1.35, .9), (-1.2, 1), (1.2, 1), (1.35, .9))], 'Bark', cap0='Sap')]
wood += [Solid.box((2.3, .09, .08), 'Sap', (0, s*.32, .555)) for s in (-1, 1)] + [Solid.box((.1, .56, .08), 'Sap', (s*1.2, 0, .555)) for s in (-1, 1)]
for x in (-.85, .85):
    wood += [limb((x-.02, -.5, -.15), (x+.02, .02, .3), .07), limb((x+.02, .5, -.15), (x-.02, -.02, .32), .07)]
water = [Solid.box((2.25, .54, .035), 'Water', (0, 0, .56))]
lick = [limb((1.95, .1, -.2), (1.97, .1, .8), .09), lump(R, (.38, .36, .36), 12, 'Salt').moved(1.97, .1, .97)]
t.add('full/trough', wood)
t.add('full/water', water)
t.add('full/lick', lick)
t.save()
