"""A small stand of ripe grain with broken stubble after cutting."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

R = random.Random(38)
t = Thing('wheat', {'leaf straw': (180, 134, 66), 'leaf blade': (163, 147, 72),
                    'leaf grain': (228, 177, 78), 'leaf tip': (245, 203, 113)})
stalks, ears, stubble = [], [], []
for i in range(20):
    a = i*2.4
    b = ring(a, .086*math.sqrt(i), -.09)
    p = b + ring(a+.55, .12, R.uniform(.84, 1.19))
    cut = b.lerp(p, R.uniform(.21, .31))
    stubble.append(tube([b, cut], [.022, .017], 'leaf straw', 4))
    stalks.append(tube([b, p], [.022, .014], 'leaf straw', 4))
    for j in range(2):
        stalks.append(blade(b.lerp(p, .35+.32*j), ring(a+math.pi*j, 1, .72),
                            UP, .34, .065, 'leaf blade'))
    d = ring(a+.55, .34, 1)
    ears.append(tube([p+d*k for k in (0, .04, .16, .26)], [.016, .05, .042, 0],
                     lambda j, k: 'leaf grain' if (j+k)%3 else 'leaf tip', 5))
    for s in (-1, 1):
        ears.append(blade(p+d*.1, d+ring(a+1.57, .35*s), ring(a), .16, .04, 'leaf tip'))
t.add('full/stalks', stalks, .001)
t.add('full/ears', ears, .001)
t.add('picked/stubble', stubble)
t.save()
