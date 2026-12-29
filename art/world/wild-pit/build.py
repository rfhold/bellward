"""A grave dug open from below, with its earth and a leaning slab."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'wild-parts'))
from wild import *

t = Thing('wild-pit', colors)
hole = [Solid.loft([[vec(x*w, y*d, z) for x, y in ((-.5, -.42), (-.3, -.5), (.32, -.5), (.5, -.38), (.48, .4), (.28, .5), (-.34, .49), (-.5, .36))]
                    for z, w, d in ((-.12, .9, 1.9), (.012, .95, 2.0))], 'Deep')]
earth = [stone((s, s*.85, h), (x, y, h*.22), ('Soil', 'Soil', 'Clod'), 10) for x, y, s, h in
         ((.92, .5, .85, .5), (1.05, -.25, .95, .62), (.85, -.9, .7, .4), (-.78, .85, .55, .3), (-.75, -.75, .5, .28), (-.2, -1.25, .55, .26), (.3, 1.22, .5, .24))]
slab = [Solid.loft([[vec(x, 1.42+y-.02*z*6, z) for x, y in ((-.42, -.08), (.42, -.08), (.42, .08), (-.42, .08))] for z in (-.15, .72)]
                   + [[vec(x, 1.36+y, 1.0) for x, y in ((-.24, -.07), (.24, -.07), (.24, .07), (-.24, .07))]], 'Stone', cap1='Lit')
        .turned(Matrix.Rotation(.12, 4, 'Y'))]
hand = shank((-.1, -.5, .05), (-.38, -.72, .32), .035)
spade = [limb((1.25, -.2, .3), (1.6, .1, 1.45), .035, 'Sap'), Solid.box((.32, .05, .06), 'Bark').turned(Matrix.Rotation(.7, 4, 'Z')).moved(1.61, .11, 1.44)]
t.add('full/hole', hole)
t.add('full/earth', earth)
t.add('full/slab', slab)
t.add('full/hand', hand)
t.add('full/spade', spade)
t.save()
