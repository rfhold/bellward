"""A black altar with a full bowl and burnt-down candles."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'wild-parts'))
from wild import *

t = Thing('wild-altar', colors)
def tier(w, d, z, h, m, top): return Solid.loft([[vec(x*w*f, y*d*f, z+u) for x, y in ((-.5, -.42), (-.42, -.5), (.42, -.5), (.5, -.42), (.5, .42), (.42, .5), (-.42, .5), (-.5, .42))] for u, f in ((0, 1), (h*.7, 1), (h, .95))], m, cap1=top)
rock = [tier(2.7, 1.9, -.12, .32, 'Dark', 'Stone'), tier(2.0, 1.2, .2, .22, 'Dark', 'Stone'), tier(1.45, .75, .42, .55, 'Basalt', 'Dark'), tier(1.9, 1.05, .97, .17, 'Stone', 'Lit')]
for s in (-1, 1):
    rock.append(tube([(s*1.12, .62, .18), (s*1.16, .66, 1.3), (s*1.0, .6, 2.15), (s*.7, .5, 2.6)], [.17, .13, .09, 0], 'Basalt', 6))
bowl = [tube([(0, 0, 1.13), (0, 0, 1.2), (0, 0, 1.34)], [.13, .16, .29], 'Iron', 9, cap='Blood')]
run = [beam((.26, -.535, 1.15), (.3, -.55, .82), .06, .035, 'Blood', up=(0, -1, 0)), beam((-.12, -.535, 1.15), (-.13, -.55, .95), .045, .035, 'Blood', up=(0, -1, 0))]
wax = []
for x, y, z, h in ((-.7, -.2, 1.13, .22), (-.62, .22, 1.13, .34), (.68, .1, 1.13, .28), (.6, -.28, 1.13, .14), (-1.1, -.72, .19, .3), (1.05, -.75, .19, .22), (1.2, -.55, .19, .36)):
    wax += [tube([(x, y, z), (x, y, z+h)], [.06, .045], 'Wax', 6), flame((x, y, z+h+.012))]
t.add('full/altar', rock)
t.add('full/bowl', bowl)
t.add('full/blood', run)
t.add('full/candles', wax)
t.save()
