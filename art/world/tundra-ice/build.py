"""Tipped plates of ice on a fractured bank."""
import pathlib, sys
root = pathlib.Path(__file__).resolve().parents[1]
sys.path[:0] = [str(root / d) for d in ('_kit', 'tundra-parts')]
from frost import *

t = Thing('tundra-ice', colors)
pieces = []
for x, y, w, d, h, lean in [(-.41, 0, 1.56, 1, .58, -.22),
                           (.57, .09, 1.2, .77, .39, .15),
                           (.13, -.44, .92, .54, .28, .19)]:
    plate, = slab(x, y, -.15, w, d, h, 'Blue', 0, lean)
    pieces.append(plate.painted(lambda p, m: {'Blue': 'Ice', 'Gneiss': 'Frost', 'Feldspar': 'Powder'}[m]))
t.add('full/plates', pieces)
t.save()
