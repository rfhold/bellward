"""A shored adit cut underneath the basalt shelf."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'waste-parts'))
from cinder import *

R = random.Random(74)
t = Thing('waste-cave', colors)
rocks, shore, tunnel = [], [], []
for s in (-1, 1):
    for x, y, r, h in [(3.08, .13, .99, 4.4), (3.29, 1.56, 1.2, 5.1),
                       (4.59, .57, 1.1, 3.6), (4.3, -.77, .81, 2.31),
                       (5.77, .1, .85, 2.2), (3.26, -1.23, .71, 1.43),
                       (5.32, 1.9, 1, 2.77), (2.54, 3.21, 1.28, 5.45)]:
        rocks.append(column(R, x*s, y, r, h*R.uniform(.76, 1.14), .065*s))
    rocks.extend(spoil(R, s*x, y, d) for x, y, d in
                 [(5.4, -1, 1.24), (6.2, -.51, .79), (3.88, -1.69, .85), (2.8, -1.84, .52)])
    shore.append(timber((2*s, -.51, -.16), (2.13*s, -.51, 3.53), .41))
    shore.append(timber((2.1*s, -.53, 2.61), (1.48*s, -.53, 3.47), .26))
    for z in (.36, 2.39, 3.04):
        shore.append(Solid.box((.49, .46, .17), 'Iron', (s*(2+.038*z), -.51, z)))
    shore.extend([band(2*s, -.92, 1.97, .17, .3, 'Hot', 6),
                  band(2*s, -.92, 1.9, .2, .09, 'Iron', 6),
                  tube([(2*s, -.92, 2.27), (2*s, -.92, 2.47)], [.24, .064], 'Rust', 6),
                  Solid.box((.12, .5, .1), 'Iron', (2*s, -.79, 2.43))])
    for i, mat in enumerate(('Char', 'Soot', 'Pit')):
        tunnel.append(Solid.box((.81, 1, 3.97), mat, (2.32*s, i+.04, -.14)))
for i, mat in enumerate(('Flint', 'Coal', 'Soot', 'Pit')):
    tunnel.append(Solid.box((3.85, .82, .155), mat, (0, i*.82-.36, -.12)))
tunnel.append(Solid.box((4.32, 1.14, 4.33), 'Pit', (0, 3.07, -.13)))
shore.append(timber((-3.1, -.5, 3.58), (3.03, -.5, 3.58), .45, 'Heart'))
for x in (-2.32, -1.82, 1.82, 2.32):
    shore.append(Solid.box((.18, .51, .5), 'Iron', (x, -.5, 3.33)))
for x, h in [(-1.1, 5.27), (.41, 6.17), (1.48, 5.53)]:
    rocks.append(column(R, x, 3.71, 1.04, h))
for i in range(2):
    slab = Solid.box((6.14-i*.67, 3.84-i*.76, .91-i*.19), 'Flint' if not i else 'Violet')
    for s in (-1, 1):
        for n in (vec(s, -1, .4), vec(.15*s, -1, 1), vec(s, -.4, 1)):
            slab = slab.clip(n, slab.reach(n)-R.uniform(.29, .65), R.choice(('Ash', 'Violet')))
    rocks.append(slab.moved(-i*.23, 1.43+i*.48, 3.75+i*.89))
t.add('full/shoring', shore)
t.add('full/tunnel', tunnel)
t.add('full/shelf', rocks)
t.save()
