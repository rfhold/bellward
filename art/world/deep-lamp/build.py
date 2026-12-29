"""A lantern on a post, as stands along the ways below."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

t = Thing('deep-lamp', colors)
t.add('full/post', [beam((0, 0, -.1), (0, 0, 1.95), .15, .15, 'Oak'), beam((0, .02, 1.82), (0, -.55, 1.82), .11, .11, 'Oak'), beam((0, 0, 1.35), (0, -.36, 1.78), .08, .08, 'Oak')]+[rock(.17, .16, .14).moved(x, y, .02) for x, y in ((.18, .05), (-.16, .1), (.02, -.18))])
t.add('full/lamp', lantern(0, -.5, 1.18, .64))
t.save()
