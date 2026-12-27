"""A clump of marsh pennywort with sprays of small ivory blooms."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

R = random.Random(46)
t = Thing('swamp-herbs', {'leaf stem': (102, 129, 75), 'leaf dark': (51, 96, 76),
                         'leaf round': (83, 138, 89), 'leaf vein': (122, 157, 91),
                         'leaf bloom': (240, 222, 172)})
small, large, flowers = [], [], []
for i in range(15):
    a = i*2.4
    b = ring(a, .085, -.095)
    p = ring(a, R.uniform(.16,.38), R.uniform(.28,.54) if i < 10 else .16)
    r = .159 if i < 10 else .101
    group = large if i < 10 else small
    group.append(tube([b, b.lerp(p,.54)-ring(a,.072), p], [.022, .017, .012], 'leaf stem', 4))
    edge = [p+ring(a+k*math.tau/8, r, .03+.05*math.cos(k*math.tau/8)) for k in range(8)]
    group.append(Solid.loft([[p-UP*.018], edge, [p]], lambda j,k:
                            'leaf dark' if j == 0 else 'leaf vein' if k%3 == 1 else 'leaf round'))
for a in (0, 2.4, 4.8):
    p = ring(a, .14, R.uniform(.6, .77))
    flowers.append(tube([vec(0,0,-.08), p], [.018,.01], 'leaf stem', 4))
    for k in range(5):
        tip = p+ring(k*2.4, .062, .048)
        flowers.append(tube([p, tip, tip+UP*.03], [.008,.038,.019], 'leaf bloom', 5))
for state in ('full', 'picked'):
    t.add(state+'/sprouts', small)
t.add('full/greens', large)
t.add('full/blooms', flowers)
t.save()
