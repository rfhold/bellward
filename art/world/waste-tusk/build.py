"""A tusk of the old dragon, set upright in stones. Two of them stand at every way out of the pit."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'waste-parts'))
from bones import *

t = Thing('waste-tusk', colors)
# It leans out toward +x and turns back in at the tip.
t.add('full/tusk', [tube([(0, 0, -.3), (.18, 0, .9), (.62, 0, 2.2), (.95, 0, 3.5), (.88, 0, 4.7), (.42, 0, 5.8)], [.56, .54, .46, .36, .23, 0], 'rock', 8).painted(shade(R, ('Old', 'Bone', 'Bone')))])
t.add('full/root', [tube([(.06, 0, .35), (.12, 0, .75)], [.68, .64], 'Burnt', 8)])
stones = []
for a, r, h, d in ((.4, .74, 1.0, .62), (1.7, .8, .62, .5), (2.9, .72, .95, .58), (4.1, .82, .55, .48), (5.3, .76, .78, .55)):
    stones.append(column(R, math.cos(a)*r, math.sin(a)*r, d, h, .02))
t.add('full/stones', stones)
t.save()
