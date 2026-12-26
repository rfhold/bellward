"""Ribbed cactus with upturned branches and crimson fruit."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

t = Thing('cactus', {
    'Wax': (93, 137, 96), 'Rib': (76, 119, 84), 'Crease': (61, 101, 79),
    'Crown': (147, 167, 82), 'leaf pear': (185, 53, 69), 'leaf pink': (219, 84, 80),
    'leaf calyx': (242, 161, 76)})


def rib(i, k):
    return 'Crease' if k % 2 else 'Wax' if k % 6 else 'Rib'


arms = []
for a, sides, rows in [
    (0, 20, [(0, -.1, .128), (0, .45, .19), (.015, 1.28, .167), (.02, 1.54, .146),
             (.02, 1.61, .096), (.02, 1.635, 0)]),
    (.32, 16, [(.065, .52, .1), (.28, .56, .134), (.407, .69, .129), (.44, .97, .119),
               (.445, 1.12, .102), (.445, 1.17, .064), (.445, 1.19, 0)]),
    (3.33, 16, [(.07, .91, .1), (.26, .94, .12), (.37, 1.06, .12), (.39, 1.32, .106),
                (.39, 1.39, .071), (.39, 1.42, 0)]),
    (-1.1, 12, [(.08, .31, .075), (.24, .4, .095), (.29, .58, .096),
                (.3, .7, .065), (.3, .74, 0)])]:
    arms.append(tube([ring(a, x, z) for x, z, r in rows], [r for x, z, r in rows],
                     lambda i, k: 'Crown' if i == len(rows)-2 else rib(i, k),
                     sides, ragged=lambda i, k: .81 if k % 2 else 1))

fruit = []
for center, angles in [(vec(.02, 0, 1.59), (.4, 2.6, 4.65)), (ring(.32, .445, 1.15), (1, 4))]:
    for a in angles:
        base = center + ring(a, .044)
        axis = ring(a, .54, .94)
        fruit.append(tube([base, base + axis*.082, base + axis*.134, base + axis*.153],
                          [.023, .061, .041, .045], lambda i, k: ('leaf pear', 'leaf pink', 'leaf calyx')[i], 6))
for state in ('full', 'picked'):
    t.add(state + '/arms', arms)
t.add('full/fruit', fruit)
t.save()
