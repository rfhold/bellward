"""The Wisp lantern: six posts between a foot and a roof, and a small light that floats in the middle.
Units: x right from the centre, z down, y back. 100 of them are the height of 0.2 m."""
import math
from magic import Item
GOLD, DARK, LIGHT = 'Old gold', 'Old gold edge', 'Wisp'
COLORS = {GOLD: (122,98,62), DARK: (86,70,50), LIGHT: (186,232,218)}


def loft(item, name, rings, mats):
    """A closed solid through rings of equally many corners. `mats`: one for each band, then bottom and top."""
    n = len(rings[0]); V = [v for r in rings for v in r]; F = []
    for k in range(len(rings) - 1):
        a, b = k*n, (k + 1)*n
        F += [((a + i, a + (i + 1) % n, b + (i + 1) % n, b + i), mats[k]) for i in range(n)]
    F += [(tuple(range(n)), mats[-2]), (tuple(range(len(V) - n, len(V))), mats[-1])]
    item.add(name, V, F, COLORS)


def six(r, z, turn=.5):
    """Corners around the middle. With half a turn a flat side faces the front."""
    return [(r*math.sin((k + turn)*math.tau/6), -r*math.cos((k + turn)*math.tau/6), z) for k in range(6)]


def post(k):
    """A bent bar at a corner of the cage."""
    a = (k + .5)*math.tau/6; out = (math.sin(a), -math.cos(a)); side = (math.cos(a), math.sin(a)); rings = []
    for r, z in ((19.5, 90.5), (24.5, 72), (23.5, 52), (16.5, 35.5)):
        rings.append([(out[0]*(r + i) + side[0]*j, out[1]*(r + i) + side[1]*j, z) for i, j in ((-1.6, -1.9), (1.6, -1.9), (1.6, 1.9), (-1.6, 1.9))])
    return rings


def lantern(tag):
    it = Item(tag, .002, (0, 100))
    loft(it, 'Foot', [six(24, 100), six(26, 96), six(23, 91), six(13, 87)], [DARK, GOLD, GOLD, DARK, GOLD])
    for k in range(6): loft(it, f'Post {k + 1}', post(k), [GOLD, GOLD, GOLD, DARK, DARK])
    loft(it, 'Roof', [six(15, 39), six(23, 37), six(21, 33), six(9, 23.5), six(6, 18)], [DARK, DARK, GOLD, GOLD, DARK, GOLD])
    # The ring to carry it by, in the plane of the front.
    ring = []
    for i in range(10):
        a = i*math.tau/10; c = (10*math.sin(a), 0, 10.6 - 9*math.cos(a)); d = (math.sin(a), 0, -math.cos(a))
        ring.append([(c[0] + d[0]*u, v, c[2] + d[2]*u) for u, v in ((-1.7, -1.7), (1.7, -1.7), (1.7, 1.7), (-1.7, 1.7))])
    V = [v for r in ring for v in r]
    it.add('Ring', V, [((i*4 + j, i*4 + (j + 1) % 4, (i + 1) % 10*4 + (j + 1) % 4, (i + 1) % 10*4 + j), DARK) for i in range(10) for j in range(4)], COLORS)
    # A drop with a lean, like a flame without wind.
    lean = lambda r, x: [(p[0] + x, p[1], p[2]) for p in r]
    loft(it, 'Wisp', [six(3.5, 81, 0), six(9.5, 75, 0), six(11.5, 67, 0), lean(six(8, 57.5, 0), .8), lean(six(3.8, 49.5, 0), 2.2), lean(six(1, 44, 0), 1.2)], [LIGHT]*7)
    it.save()
