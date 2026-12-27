import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_kit'))
from shape import *

colors = {
    'Coal': (36, 32, 41), 'Flint': (54, 50, 62), 'Violet': (70, 63, 76),
    'Ash': (92, 84, 90), 'Scoria': (73, 48, 48), 'Oxide': (120, 64, 46),
    'Rust': (172, 90, 47), 'Ochre': (197, 129, 67), 'Iron': (51, 45, 47),
    'Steel': (92, 86, 81), 'Pit': (18, 14, 21), 'Soot': (31, 24, 28),
    'Brick': (129, 76, 59), 'Fireclay': (155, 95, 68), 'Mortar': (97, 66, 58),
    'Wood': (101, 64, 47), 'Heart': (148, 94, 59), 'Char': (64, 43, 40),
    'Heat': (225, 65, 27), 'Hot': (255, 158, 50), 'Crust': (129, 40, 32)}


def column(rnd, x, y, r, h, lean=.08):
    n = rnd.choice((5, 6, 7))
    start = rnd.random()
    edge = [ring(start + math.tau*k/n, r*rnd.uniform(.92, 1.1)) for k in range(n)]
    skew = vec(rnd.uniform(-.36, .36), rnd.uniform(-.32, .32), 0)
    mantle = rnd.choice(('Flint', 'Violet', 'Flint', 'Coal', 'Scoria'))
    crown = 'Violet' if mantle == 'Coal' else 'Ash'
    return Solid.loft([[p*s + vec(x + lean*z, y, z + p.dot(skew)*tilt) for p in edge]
                       for z, s, tilt in [(-.16, 1.06, 0), (.24*h, 1, .1),
                                          (.9*h, .93, .87), (h, .76, 1)]],
                      lambda j, k: 'Coal' if j == 0 else mantle if j == 1 else 'Violet',
                      cap1=crown)


def spoil(rnd, x, y, d, z=0):
    return lump(rnd, (d, .74*d, .7*d), 10).painted(
        shade(rnd, ('Coal', 'Flint', rnd.choice(('Violet', 'Scoria', 'Ash'))))
    ).moved(x, y, z + d*.21).clip(UP * -1, .16, 'Coal')


def band(x, y, z, r, h, mat, sides=12):
    return tube([(x, y, z), (x, y, z+h)], [r, r], mat, sides)


def timber(a, b, size, mat='Wood'):
    return beam(a, b, size, size, mat, up=(0, 1, 0), end='Heart')
