"""What the animals and monsters leave around their homes."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_kit'))
from shape import *

R = random.Random(2207)
colors = {
    'Bone': (222, 207, 172), 'Old': (184, 165, 128), 'Hollow': (62, 48, 44),
    'Bark': (86, 62, 47), 'Knot': (60, 45, 39), 'Sap': (190, 143, 90), 'Raw': (221, 172, 108),
    'Grey': (116, 106, 95), 'Pale': (156, 143, 122),
    'Moss': (98, 118, 62), 'Fern': (74, 98, 58), 'Fungus': (206, 128, 66), 'Cap': (232, 176, 104),
    'Silk': (214, 219, 222), 'Web': (184, 194, 201), 'Husk': (150, 148, 138), 'Yolk': (196, 188, 142),
    'Hide': (158, 104, 64), 'Pelt': (117, 74, 50), 'Rope': (184, 152, 104),
    'Rust': (164, 62, 38), 'Ochre': (201, 134, 52), 'Woad': (62, 98, 122), 'Gold': (232, 184, 74),
    'Stone': (112, 114, 120), 'Lit': (148, 149, 150), 'Dark': (72, 73, 82), 'Deep': (24, 21, 26),
    'Soil': (88, 65, 49), 'Clod': (110, 82, 60), 'Iron': (74, 76, 84),
    'Blood': (120, 22, 26), 'Wax': (232, 220, 186), 'Flame': (255, 178, 70), 'Ember': (255, 110, 40),
    'Basalt': (58, 52, 60), 'Clinker': (84, 72, 76), 'Reed': (142, 134, 78), 'Wet': (90, 88, 54),
    'Water': (70, 108, 122), 'Snow': (232, 239, 244), 'Shade': (190, 208, 224), 'Salt': (226, 206, 200),
    'Thorn': (92, 66, 66), 'Berry': (142, 34, 52)}


def limb(a, b, r, m='Bark', end='Sap', thin=.84, sides=7):
    return tube([a, b], [r, r * thin], m, sides, turn=.2, cap=end)


def stone(size, at, names=('Dark', 'Stone', 'Lit'), cuts=11):
    s = lump(R, size, cuts).painted(shade(R, names))
    return s.turned(Matrix.Rotation(R.uniform(0, 6.28), 4, 'Z')).moved(*at)


def skull(at, size=1., turn=0., horns=0.):
    """Face toward -Y before the turn."""
    k = size
    parts = [lump(R, (.36*k, .42*k, .32*k), 12, 'Bone'), Solid.box((.2*k, .3*k, .15*k), 'Old', (0, -.27*k, -.16*k))]
    for s in (-1, 1):
        parts.append(lump(R, (.1*k, .08*k, .1*k), 8, 'Hollow').moved(s*.09*k, -.19*k, .02*k))
        if horns:
            parts.append(tube([(s*.13*k, .03*k, .09*k), (s*.36*k, .06*k, .2*k), (s*.47*k, -.02*k, .2*k+horns*k)],
                              [.055*k, .042*k, 0], 'Old', 5))
    m = Matrix.Translation(Vector(at)) @ Matrix.Rotation(turn, 4, 'Z')
    return [p.turned(m) for p in parts]


def shank(a, b, r=.045):
    a, b = Vector(a), Vector(b)
    d = (b - a).normalized()
    return [tube([a, a + d*r*2, a.lerp(b, .5), b - d*r*2, b], [r*1.6, r, r*.8, r, r*1.7], 'Bone', 5, cap='Old')]


def flame(at, h=.12):
    x, y, z = at
    return tube([(x, y, z), (x, y, z+h*.4), (x+.01, y, z+h)], [.018, .035, 0], 'Flame', 5)
