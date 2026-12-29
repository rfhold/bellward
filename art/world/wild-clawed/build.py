"""A trunk that a bear broke, with its marks."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'wild-parts'))
from wild import *

t = Thing('wild-clawed', colors)
def torn(i, k): return 1 + (.12 if k % 2 else -.06) * (i > 1)
wood = [tube([(0, 0, -.2), (0, 0, .15), (.03, 0, 1.2), (.06, .02, 2.05)], [.5, .38, .31, .29], 'Bark', 9, cap='Raw', ragged=torn)]
for i in range(6):
    a = i*1.047
    h = R.uniform(.25, .75)
    c = vec(.06, .02, 1.98) + ring(a, .17)
    wood.append(tube([c, c + ring(a, .03, h*.6), c + ring(a, .06, h)], [.1, .06, 0], 'Raw' if i % 2 else 'Sap', 4))
for i in range(5):
    a = i*1.257 + .3
    wood.append(tube([ring(a, .25, .32), ring(a, .62, .08), ring(a, .95, -.1)], [.16, .1, .04], 'Bark', 5))
marks = []
for h, x0 in ((1.05, -.16), (1.5, -.05)):
    for i in range(4):
        x = x0 + i*.085
        marks.append(beam((x, -.345+abs(x)*.35, h+.3), (x-.09, -.36+abs(x-.09)*.35, h-.18), .034, .05, 'Raw', up=(0, -1, 0)))
crown = [tube([(.7, .5, .22), (1.7, .9, .26), (2.7, 1.15, .2)], [.26, .2, .09], 'Bark', 7, cap='Raw')]
for x, y, dx, dy, z in ((1.3, .74, .1, .9, .7), (1.8, .93, .35, -.75, .6), (2.2, 1.04, .5, .5, .8)):
    crown.append(tube([(x, y, .27), (x+dx*.6, y+dy*.6, z*.8), (x+dx, y+dy, z)], [.08, .05, 0], 'Knot', 5))
t.add('full/trunk', wood)
t.add('full/marks', marks)
t.add('full/crown', crown)
t.save()
