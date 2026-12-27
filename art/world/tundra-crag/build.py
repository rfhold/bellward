"""A broken ledge."""
import pathlib, sys
root = pathlib.Path(__file__).resolve().parents[1]
sys.path[:0] = [str(root / d) for d in ('_kit', 'tundra-parts')]
from frost import *

t = Thing('tundra-crag', colors)
rocks = slab(-.39, .21, -.15, 3.42, 2.71, 1.43, 'Slate', .22, -.24)
rocks += slab(-.79, .29, .83, 2.69, 1.97, 1.21, 'Gneiss', .17, -.23)
rocks += slab(1.32, -.26, -.16, 1.8, 1.93, 1.06, 'Coal', .18)
rocks += slab(-.5, -1.1, -.15, 1.61, .94, .58, 'Gneiss', .09)
t.add('full/ledge', rocks)
t.save()
