"""What is left of the old dragon: colours and limbs shared by its ribs, skull and tusks."""
from cinder import *
import random

R = random.Random(77)
colors = dict(colors, Bone=(246, 216, 160), Old=(212, 172, 118), Worn=(150, 110, 78), Burnt=(66, 48, 48))
pale = lambda: shade(R, ('Worn', 'Old', 'Bone'))


def limb(path, radii, sides=7): return tube(path, radii, 'rock', sides).painted(pale())


def joint(t, arch, radii):
    """A vertebra with its spike, a rib toward -y, and the other one, which goes into the ash behind."""
    t.add('full/arch', [limb(arch, radii)])
    t.add('full/back', [limb([(0, .35, .9), (0, 1.2, 1.75), (-.1, 2.6, 1.7), (-.15, 3.7, .5), (-.15, 4.3, -1.3), (-.15, 4.5, -2.2)], [.50, .48, .42, .36, .32, .28])])
    t.add('full/disc', [lump(R, (.7, 1.25, 1.1), 11, 'Worn').moved(1.15, 0, .4)])
    t.add('full/body', [lump(R, (1.75, 1.7, 1.45), 15).painted(pale()).moved(0, 0, .55)])
    t.add('full/spike', [limb([(-.1, 0, 1.0), (.15, .05, 1.9), (.75, .1, 2.6)], [.42, .30, 0], 6)])
