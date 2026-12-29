"""A bramble that has closed over itself."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'wild-parts'))
from wild import *

t = Thing('wild-thorns', colors)
cane, spike = [], []
for i in range(13):
    a = i*2.4
    p, q = ring(a, R.uniform(.1, .8)), ring(a + R.uniform(1.4, 2.6), R.uniform(.9, 1.5))
    h = R.uniform(.65, 1.4)
    path = [p.lerp(q, u) + vec(0, 0, 4*h*u*(1-u) - .1) for u in (0, .22, .5, .78, 1)]
    mid = path[2]
    cane.append(tube(path, [.05, .042, .036, .028, .014], 'Thorn' if i % 3 else 'Bark', 5))
    for j in range(1, 4):
        for s in (-1, 1):
            b = path[j].lerp(path[j+1], .3 if s < 0 else .65)
            d = ring(a + j*1.7 + s, .13, .07)
            spike.append(tube([b, b + d], [.022, 0], 'Old', 3))
    if i % 2:
        for j in range(3):
            spike.append(lump(R, (.085, .085, .085), 8, 'Berry').moved(mid + ring(j*2.1 + i, .09, -.05)))
t.add('full/canes', cane)
t.add('full/thorns', spike)
t.save()
