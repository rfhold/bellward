"""Bent runners with a lashed roll of wool."""
import pathlib, sys
root = pathlib.Path(__file__).resolve().parents[1]
sys.path[:0] = [str(root / d) for d in ('_kit', 'tundra-parts')]
from frost import *

t = Thing('tundra-sledge', colors)
parts = []
for s in (-1, 1):
    x = .36*s
    parts.append(tube([(x, 1, .02), (x, -.8, .03), (x, -1.14, .25), (x, -1.23, .48)],
                      [.076, .082, .069, .05], 'Dry', 6))
    for y in (-.56, .64):
        parts.append(Solid.box((.096, .097, .29), 'Leather', (x, y, .02)))
for i in range(6):
    parts.append(Solid.box((.94, .25, .084), 'Pine' if i%3 else 'Dry', (0, -.63+i*.27, .27)))
parts.append(tube([(-.43, .37, .56), (.43, .37, .56)], [.22, .22], 'Wool', 10, cap='Leather'))
for x in (-.29, .29):
    parts.append(tube([(x, .37, .56), (x+.045, .37, .56)], [.231, .231], 'Flax', 10))
parts.append(lump(R, (.73, .59, .43), 10, 'Bark').moved(0, -.24, .52))
t.add('full/sledge', parts)
t.save()
