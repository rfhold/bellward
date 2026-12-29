"""Ribs, a horned skull and gnawed long bones."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'wild-parts'))
from wild import *

t = Thing('wild-bones', colors)
spine = [tube([(-.1, .95, .1), (.02, .4, .2), (0, -.3, .24), (.12, -.85, .1)], [.05, .085, .085, .05], 'Old', 6)]
ribs = []
for i in range(6):
    y = .72 - i*.27
    w = .62 - abs(i-2.3)*.075
    for s in (-1, 1):
        if (i, s) in ((1, 1), (4, -1)):
            continue
        h = w*R.uniform(1.18, 1.42)
        ribs.append(tube([(s*.05, y, .22), (s*w*.75, y-.03, .2+h*.45), (s*w, y-.08, .2+h*.8),
                          (s*w*.62, y-.12, .22+h)], [.05, .045, .036, 0], 'Bone', 5))
t.add('full/spine', spine)
t.add('full/ribs', ribs)
t.add('full/skull', skull((.3, -1.3, .16), 1.15, .5, .2))
t.add('full/bones', shank((-.95, -.5, .06), (-1.25, .2, .07)) + shank((.95, .3, .06), (1.35, -.25, .06))
      + shank((-.6, -1.15, .05), (-1.1, -1.25, .06), .035) + shank((.8, 1.1, .06), (1.2, .95, .05), .035))
t.save()
