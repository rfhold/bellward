"""Heartleaf: low rosette of heart-shaped leaves with red veins."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *
R = random.Random(31)
t = Thing('heartleaf', {'leaf heart': (82, 122, 74), 'leaf heart light': (108, 148, 86), 'leaf heart dark': (58, 94, 64), 'leaf vein': (176, 58, 58), 'leaf stem': (142, 62, 60), 'Heart stub': (138, 64, 58), 'Heart cut': (208, 160, 130)})
SHAPE = [(.10, 0), (-.10, .30), (.18, .52), (.58, .40), (1, 0), (.58, -.40), (.18, -.52), (-.10, -.30)]


def heart(at, a, tilt, size, m):
    """Heart outline round a raised middle, five veins on top."""
    along = (ring(a) * math.cos(tilt) + UP * math.sin(tilt)).normalized(); up = (UP * math.cos(tilt) - ring(a) * math.sin(tilt)).normalized(); side = up.cross(along)
    p = lambda x, y, z=0: at + along * x * size + side * y * size + up * z * size
    P = [p(x, y, .10 * abs(y) - .10 * max(0, x - .3) + R.uniform(-.015, .015)) for x, y in SHAPE]; mid, low = p(.32, 0, .0), p(.32, 0, -.035); n = len(P)
    leaf = Solid([f for k in range(n) for f in (([P[k], P[(k + 1) % n], mid], m), ([P[(k + 1) % n], P[k], low], m))]); veins = []
    for k in (4, 2, 6, 3, 5):
        q = mid.lerp(P[k], .88); o = mid if k != 4 else P[0]; d = (q - o).normalized(); s = d.cross(up).normalized() * size * (.034 if k == 4 else .024); c = o.lerp(q, .35) + up * size * (.035 if k != 4 else .040)
        veins.append(Solid([([o - up * .004, c + s, c - s], 'leaf vein'), ([c - s, c + s, q], 'leaf vein'), ([o - up * .004, c - s, q], 'leaf vein'), ([o - up * .004, q, c + s], 'leaf vein')]))
    return leaf, veins, p(.10, 0)


leaves, veins, stems, stubs = [], [], [], []
PLAN = [(k * math.tau / 6 + .2, .20, .02, .27, .15) for k in range(6)] + [(k * math.tau / 3 + .7, .09, .35, .235, .27) for k in range(3)]
for i, (a, r, tilt, size, z) in enumerate(PLAN):
    a += R.uniform(-.14, .14); at = ring(a, r * R.uniform(.9, 1.15), z + R.uniform(-.03, .03))
    l, v, foot = heart(at, a, tilt + R.uniform(-.08, .08), size * R.uniform(.92, 1.08), ('leaf heart', 'leaf heart light', 'leaf heart dark')[i % 3] if i < 6 else 'leaf heart light')
    leaves.append(l); veins += v; stems.append(tube([ring(a, .03, -.05), foot - UP * .004], [.014, .009], 'leaf stem', 3))
    h = R.uniform(.05, .09); stubs.append(tube([ring(a, .03 + r * .2, -.05), ring(a, .05 + r * .4, h)], [.017, .015], 'Heart stub', 4, 0, 'Heart cut'))
t.add('full/leaves', leaves, .001); t.add('full/veins', veins, .0005); t.add('full/stems', stems, .001); t.add('picked/stubs', stubs, .001)
l, v, _ = heart(ring(2.2, .12, .035), 2.3, .06, .15, 'leaf heart dark'); t.add('picked/small leaf', [l], .001); t.add('picked/small veins', v, .0005)
t.save()
