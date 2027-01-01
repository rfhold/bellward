"""The gate of the Sunken Fort. Its arch stands in the sand up to the shoulders."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sunk-parts"))
from sunk import *

t = Thing('sunk-gate', colors)
left, tl = stump(-2.98, 0, (1.08, 1.13), 8, (-.02, .01), high=.5); right, tr = stump(3., 0, (1.08, 1.13), 6, (.03, -.02), high=.5)
right = [p for p in right if max(q.z for q in p.points()) < 2.6 or R.random() < .55]
t.add('full/towers', left+right)
t.add('full/arch', voussoirs(R, 1.95, 2.45, 0, 1.2, 1.55, 11, ('Lit', 'Stone'), .62, .1))
t.add('full/over', blocks(-2., 1.1, 0, 3.05, 3.6, 1.1, .5))
t.add('full/broken', [p.turned(tr) for p in flags(R, .1, .1, 2.78, 1.86, 1.9, 2, 2, .16, ('Stone', 'Dark', 'Lit'))[:3]+[Solid.box((.7, .42, .4), 'Stone', (-.5, .7, 2.9)), Solid.box((.5, .44, .36), 'Lit', (.62, .72, 2.92))]])
t.add('full/ledge', [p.turned(tl) for p in flags(R, 0, 0, 3.78, 1.98, 2.1, 2, 2, .14, ('Lit', 'Stone'))])
t.add('full/crown', crown(-3.9, -2.2, -.6, 3.9, .5, 2))
t.add('full/banner', banner(-3., -1.2, 3.1, .8, 1.7, 'Faded')+[beam((1.9, -1.3, -.1), (2.35, -1.05, 2.7), .1, .1, 'Beam')])
lamps = []
for s in (-1, 1): lamps += [beam((s*1.8, -.6, 2.1), (s*1.8, -1.1, 2.1), .08, .08, 'Beam')]+lantern(s*1.8, -1.07, 1.63, .75)
t.add('full/lamps', lamps)
t.add('full/dune', [dune(-3.9, -2.05, -2.2, -.95, .85), dune(2.05, 3.9, -2.4, -.95, 1.15)])
t.save()
