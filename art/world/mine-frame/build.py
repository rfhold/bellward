"""A timber frame that holds the roof of the mine, with a lantern."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

t = Thing('mine-frame', colors)
t.add('full/frame', [beam((s*2.7, 0, -.1), (s*2.45, 0, 3.), .34, .34, 'Board') for s in (-1, 1)]+[beam((-3.1, 0, 3.1), (3.1, 0, 3.1), .36, .34, 'Plank')]+[beam((s*2.52, 0, 2.1), (s*1.5, 0, 2.95), .2, .2, 'Oak') for s in (-1, 1)]+[beam((s*2.72, -.3, 0), (s*2.62, -.3, 1.3), .16, .16, 'Oak') for s in (-1, 1)])
t.add('full/lamp', [beam((-1.1, 0, 2.95), (-1.1, 0, 2.55), .03, .03, 'Iron')]+lantern(-1.1, 0, 2.02, .62)+[rock(.26, .24, .2).moved(x, y, .03) for x, y in ((-3.1, -.2), (3.1, .1), (2.9, -.55))])
t.save()
