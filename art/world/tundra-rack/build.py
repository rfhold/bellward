"""Fish split and hung to dry in the cold wind."""
import pathlib, sys
root = pathlib.Path(__file__).resolve().parents[1]
sys.path[:0] = [str(root / d) for d in ('_kit', 'tundra-parts')]
from frost import *

t = Thing('tundra-rack', colors | {'Flesh': (197, 118, 74), 'Skin': (97, 125, 128)})
parts = [tube([(-1.56, 0, 1.73), (1.51, 0, 1.7)], [.087, .07], 'Dry', 7, cap='Cut')]
for s in (-1, 1):
    for y in (-.48, .48):
        parts.append(tube([(s*1.21, y, -.14), (s*1.15, -y*.19, 1.94)], [.09, .064], 'Bark', 6))
    parts.append(tube([(s*1.17, 0, 1.62), (s*1.17, 0, 1.79)], [.148, .13], 'Flax', 7))
for i in range(7):
    x = -.9+i*.294
    y = R.uniform(-.11, .11)
    z = R.uniform(.75, 1.07)
    parts.append(tube([(x, 0, 1.73), (x, -.06, 1.43), (x+y, y, z+.09), (x+y, y, z)],
                      [.028, .099, .083, .042], lambda j, k: 'Flesh' if k < 2 else 'Skin', 6, i*.69))
    parts.append(tube([(x+y, y, z+.035), (x+y, y, z-.103)], [.023, .078], 'Slate', 4))
t.add('full/rack', parts)
t.save()
