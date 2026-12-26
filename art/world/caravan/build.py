"""Strip-woven tent under tension across a pair of fork posts."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

t = Thing('caravan', {
    'Madder': (143, 66, 49), 'Rust': (163, 84, 56), 'Wool': (207, 165, 113),
    'Ochre': (187, 128, 73), 'Hemp': (174, 134, 83), 'Weft': (59, 101, 99),
    'Acacia': (102, 67, 45), 'Hide': (114, 72, 52), 'Inside': (48, 34, 35)})

# Each strip crosses both eaves. The centre of the ridge sags between posts.
strips = [(-1.52, 'Madder'), (-1.36, 'Wool'), (-1.28, 'Weft'), (-1.17, 'Wool'),
          (-1.08, 'Rust'), (-.72, 'Ochre'), (-.21, 'Madder'), (-.08, 'Wool'),
          (.08, 'Madder'), (.21, 'Ochre'), (.72, 'Rust'), (1.08, 'Wool'),
          (1.17, 'Weft'), (1.28, 'Wool'), (1.36, 'Madder'), (1.52, None)]


def section(y):
    q = 1 - (y/1.52)**2
    half = [(2.08, -.11), (1.86 - .1*q, .63), (1.82 - .09*q, 1.41 - .19*q),
            (1.12, 1.62 - .17*q), (.43, 2.03 - .19*q)]
    return [vec(side*x, y, z) for side in (-1, 1)
            for x, z in (half if side < 0 else [(0, 2.54 - .24*q)] + half[::-1])]


body = Solid.loft([section(y) for y, _ in strips],
                  lambda i, k: 'Rust' if k == 10 else strips[i][1], 'Rust', 'Madder')
t.add('full/canvas', [body])


def curtain(coords, y, mat):
    return Solid.loft([[vec(x, depth, z) for x, z in coords] for depth in (y, -1.5)], mat)


door = [curtain([(-.96, -.09), (.85, -.09), (.39, 1.86), (-.58, 1.86)], -1.537, 'Inside')]
stakes, ropes, loads = [], [], []
for side in (-1, 1):
    door.append(curtain([(side*x, z) for x, z in ((.78, -.08), (1.52, -.08), (1.13, 1.06),
                                                 (.53, 1.91), (.04, 1.91), (.95, .94))], -1.58, 'Ochre'))
    door.append(curtain([(side*x, z) for x, z in ((.96, .84), (1.19, .9), (1.16, 1.04), (.88, .98))],
                        -1.598, 'Weft'))
    for end in (-1, 1):
        p = vec(1.816*side, end*1.5, 1.41)
        foot = vec(2.57*side, end*1.93, -.085)
        head = foot + vec(.108*side, end*.065, .39)
        stakes.append(tube([foot, head], [.046, .061], 'Acacia', 5))
        stakes.append(tube([vec(side*1.88, end*1.53, -.11), p + UP*.115],
                           [.054, .047], 'Acacia', 6))
        ropes.append(tube([p, p.lerp(head, .49) - UP*.079, head.lerp(foot, .26)],
                          [.024, .021, .024], 'Hemp', 4))
    stakes.append(tube([(0, side*1.47, -.1), (0, side*1.51, 2.69)], [.088, .071], 'Acacia', 6))

door.append(curtain([(-1.65, 1.4), (-.86, 1.63), (0, 1.58), (.86, 1.63), (1.65, 1.4),
                     (.43, 2.03), (0, 2.54), (-.43, 2.03)], -1.627, 'Madder'))
for s in (-1, 1):
    door.append(curtain([(s*x, z) for x, z in ((0, 1.72), (.77, 1.77), (.69, 1.84), (0, 1.81))],
                        -1.638, 'Wool'))
t.add('full/flaps', door)
t.add('full/poles', stakes)
t.add('full/guys', ropes)

for y, z, radius, mat in [(-1.85, .139, .201, 'Wool'), (-1.84, .475, .155, 'Weft')]:
    loads.append(tube([(-1.98, y, z), (-1.01, y, z)], [radius, radius], mat, 9, cap='Hemp'))
    for x in (-1.795, -1.24):
        loads.append(tube([(x, y, z), (x+.06, y, z)], [radius+.013]*2, 'Hide', 9))
for x, h in ((1.16, .68), (1.69, .46)):
    loads.append(Solid.loft([[vec(x, -1.825, z*h) + ring(i*math.tau/7, r) for i in range(7)]
                             for r, z in ((.2, -.14), (.264, .43), (.21, .85), (.064, 1), (.115, 1.16))],
                            lambda i, k: 'Hide' if i == 2 else 'Hemp'))
t.add('full/luggage', loads)
t.save()
