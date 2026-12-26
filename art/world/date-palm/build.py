"""Date palm with swept pinnae and three hanging bunches."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

R = random.Random(129)
t = Thing('date-palm', {
    'Bark': (131, 91, 64), 'Scar': (166, 124, 81), 'Fibre': (100, 71, 53),
    'leaf old': (62, 95, 69), 'leaf palm': (80, 117, 71), 'leaf tip': (126, 147, 74),
    'leaf rib': (142, 137, 74), 'leaf gold': (239, 157, 50), 'leaf amber': (194, 93, 27)})

rows = []
for i, (z, x, r) in enumerate([(-.14, 0, .36), (.27, 0, .27), (.87, .12, .22),
                              (1.5, .3, .21), (2.3, .45, .19), (3, .5, .2),
                              (3.52, .46, .24), (3.82, .42, .34), (4.06, .4, .16)]):
    rows.append([vec(x, .04*z, z) + ring(k*math.tau/9 + i*.23, r, R.uniform(-.085, .085) if i else 0)
                 for k in range(9)])
stem = Solid.loft(rows, lambda i, k: R.choice(('Bark', 'Bark', 'Scar', 'Fibre')))
crown = vec(.4, .16, 3.96)
fronds, dates = [], []
for i in range(13):
    a = i*2.4 + R.uniform(-.09, .09)
    reach = R.uniform(2.24, 2.58) if i < 9 else R.uniform(1.28, 1.7)
    rise = .88 + i*.20
    fall = R.uniform(1.9, 2.25)
    path = [crown + ring(a + .12*u, reach*u, rise*u - fall*u*u) for u in (0, .28, .54, .79, 1)]
    fronds.append(tube(path, [.078, .068, .052, .036, 0], 'leaf rib', 3))
    for j in range(6):
        k, q = divmod(.72 + .51*j, 1)
        p, end = path[int(k):int(k)+2]
        along = (end-p).normalized()
        for side in (-1, 1):
            base = p.lerp(end, q + .043*side)
            across = ring(a + side*math.pi/2, .83 - .085*j, -.31)
            color = R.choice(('leaf old', 'leaf palm') if i < 8 else ('leaf palm', 'leaf tip'))
            fronds.append(blade(base, along*.66 + across, UP, R.uniform(.72, .84) - .023*j,
                                .32 - .014*j, color, .34, .16))

for a in (-2.2, -.68, 1.55):
    p = crown + ring(a, .61, -.28)
    dates.append(tube([crown, p, p - UP*.47], [.041, .037, .02], 'leaf rib', 3))
    for j in range(7):
        mid = p + ring(j*2.4, .092 if j < 6 else 0, -.09 - j*.064)
        dates.append(tube([mid + UP*.16, mid, mid - UP*.17], [0, .119, 0],
                          'leaf gold' if j % 3 else 'leaf amber', 4))

for state in ('full', 'picked'):
    t.add(state + '/stem', [stem])
    t.add(state + '/fronds', fronds, .001)
t.add('full/dates', dates, .001)
t.save()
