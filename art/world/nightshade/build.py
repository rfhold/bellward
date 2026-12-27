"""Arching violet stems with pendant bells and clusters of black berries."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

R = random.Random(48)
t = Thing('nightshade', {'leaf stem': (101, 67, 82), 'leaf green': (67, 101, 76),
                        'leaf sage': (100, 125, 86), 'leaf berry': (45, 30, 57),
                        'leaf bloom': (154, 78, 158), 'leaf bell': (191, 115, 177)})
stems, leaves, fruit = [], [], []
for i in range(5):
    a = 2.4*i
    b = ring(a, .045, -.11)
    mid = ring(a, .13, R.uniform(.32,.53))
    p = ring(a, .42, mid.z+.31)
    stems.append(tube([b,mid], [.025,.018], 'leaf stem', 5))
    stems.append(leaf(b.lerp(mid,.62), ring(a,.7,.3), UP, .29, .164, 'leaf green', droop=.34))
    leaves.append(tube([mid,p], [.019,.012], 'leaf stem', 4))
    for j in range(5):
        at = mid.lerp(p, j*.25)
        d = ring(a+(-1)**j*1.1, .86, .47)
        leaves.append(leaf(at, d, UP, .32-.022*j, .16, ('leaf green','leaf sage'), droop=.26))
    for j in range(3):
        at = p+ring(j*math.tau/3, .083, -.088)
        fruit.append(tube([p,at], [.012,.009], 'leaf stem', 4))
        if j == 0:
            fruit.append(tube([at,at-UP*.08,at-UP*.12], [.026,.051,.077], 'leaf bloom', 6, cap='leaf bell'))
        else:
            fruit.append(lump(R, (.114,.114,.127), 11, 'leaf berry').moved(at-UP*.045))
for state in ('full', 'picked'):
    t.add(state+'/stems', stems, .001)
t.add('full/leaves', leaves, .001)
t.add('full/fruit', fruit, .001)
t.save()
