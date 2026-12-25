"""Quickroot: upright green leaves over pale orange root shoulders in loose soil."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *
R = random.Random(37)
t = Thing('quickroot', {'leaf root': (96, 138, 72), 'leaf root light': (134, 168, 88), 'leaf root dark': (64, 104, 62), 'Root': (222, 156, 92), 'Root light': (236, 184, 124), 'Root ring': (186, 116, 66), 'Soil': (88, 64, 50), 'Soil dark': (52, 38, 34), 'Soil light': (108, 80, 60)})
SPOTS = [(-.20, .13, 1.0), (.17, .16, .9), (-.04, -.18, 1.12), (.33, -.13, .76)]
roots, leaves, soil, holes = [], [], [], []
for i, (x, y, k) in enumerate(SPOTS):
    at = vec(x, y, 0); lean = vec(R.uniform(-.02, .02), R.uniform(-.02, .02), 0)
    roots.append(Solid.loft([[at + lean * (z * 8) + ring(j * math.tau / 5 + i, r * k * R.uniform(.93, 1.07), z * k) for j in range(5)] for r, z in ((.052, -.06), (.078, .055), (.066, .092), (.026, .112))], lambda a, b: ('Root', 'Root light', 'Root ring')[a], 'Root', 'Root ring'))
    for j in range(4 if k > .95 else 3):
        a = i + j * math.tau / 4 + R.uniform(-.3, .3); d = ring(a, 1, R.uniform(1.7, 2.6))
        leaves.append(leaf(at + ring(a, .012, .09 * k), d, UP * .3 - ring(a), R.uniform(.32, .40) * k, .125 * k, ('leaf root light', 'leaf root') if j % 2 else ('leaf root', 'leaf root dark'), .35, .58, .008, .10))
    soil.append(lump(random.Random(50 + i), (.27 * k, .24 * k, .10), 6, 'Soil' if i % 2 else 'Soil light').moved(at + UP * -.005))
    # Picked: a dark pit inside a broken rim of earth.
    n = 6; rim = [[at + ring(j * math.tau / n, r * k * (1 + .16 * math.sin(j * 2.3 + i + q)), z) for j in range(n)] for q, (r, z) in enumerate(((.17, -.06), (.150, .012), (.112, .048), (.072, .010), (.045, -.05)))]
    holes.append(Solid.loft(rim, lambda a, b: ('Soil', 'Soil light', 'Soil dark', 'Soil dark')[a], 'Soil dark', 'Soil dark'))
t.add('full/roots', roots, .001); t.add('full/leaves', leaves, .001); t.add('full/soil', soil)
t.add('picked/holes', holes, .002)
t.add('picked/clods', [lump(random.Random(70 + i), (s, s * .8, s * .7), 5, 'Soil light').moved(x, y, .015) for i, (x, y, s) in enumerate(((.0, .05, .07), (.22, -.02, .055), (-.18, -.06, .06), (.10, -.36, .05)))])
t.add('picked/torn leaf', [leaf((.10, .0, .02), (.8, -.3, .05), UP, .20, .07, ('leaf root dark', 'leaf root'))], .001)
t.save()
