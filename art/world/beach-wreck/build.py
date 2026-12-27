"""A listing coaster, planking torn from the near side."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

R = random.Random(194)
t = Thing('beach-wreck', {
    'Tar': (68, 47, 42), 'Oak': (116, 73, 51), 'Teak': (147, 94, 65),
    'Split': (192, 142, 94), 'Sun': (169, 121, 85), 'Sea': (48, 101, 100),
    'Hemp': (191, 155, 101), 'Iron': (64, 68, 66), 'Salt': (208, 186, 139)})
frames, skin, deck, spar = [], [], [], []
stations = [-5, -4.3, -3.5, -2.55, -1.6, -.65, .3, 1.25, 2.2, 3.1, 3.9, 4.6, 5.1]
width = [1.05, 1.45, 1.69, 1.84, 1.92, 1.95, 1.93, 1.85, 1.68, 1.4, 1.04, .6, .13]


def hull(i, side, row, offset=0):
    q = row / 9
    y = side * width[i] * (.24 + 1.29*q - .53*q*q)
    rise = .64 * (abs(stations[i])/5)**3
    return vec(stations[i] * (.94 + .06*q), y + side*offset,
               -.14 + (2.06 + rise)*q + y*.18)


for side in (-1, 1):
    for i in range(12):
        height = ([9, 9, 7, 4, 6, 3, 5, 7, 4, 5, 8, 9] if side < 0 else
                  [9, 9, 9, 9, 8, 6, 8, 9, 9, 9, 9, 9])[i] + R.uniform(.2, .85)
        rows = [0, height*.45, height*.78, height]
        frames.append(Solid.loft([
            [hull(i, side, j + (R.uniform(-.43, .43) if j == height else 0), d)
             + vec(x, 0, 0) for x, d in ((-.1, -.18), (.1, -.18), (.1, .04), (-.1, .04))]
            for j in rows], 'Oak', 'Tar', 'Split'))
    for j in range(9):
        left = ([12, 12, 4, 3, 2, 2, 1, 1, 1] if side < 0 else
                [12, 12, 12, 12, 12, 12, 12, 5, 4])[j]
        right = ([12, 12, 7, 8, 9, 10, 10, 11, 11] if side < 0 else
                 [12, 12, 12, 12, 12, 12, 12, 6, 7])[j]
        for a, b in ((0, left), (right, 12)):
            if a == b:
                continue
            color = 'Sea' if j in (6, 7) else 'Salt' if j == 8 else R.choice(('Sun', 'Teak', 'Oak'))
            rings = []
            for i in range(a, b+1):
                torn = i in (a, b) and i not in (0, 12)
                row = []
                for h, d in ((0, .03), (0, .135), (.94, .135), (.94, .03)):
                    point = hull(i, side, j+h, d)
                    if torn:
                        next_point = hull(i+1 if i == a else i-1, side, j+h, d)
                        point = point.lerp(next_point, R.uniform(-.24, .15))
                    row.append(point)
                rings.append(row)
            skin.append(Solid.loft(rings, color, 'Split'))

for j in range(9):
    skin.append(Solid.loft([[hull(0, s, j+h) + vec(x, 0, 0)
                            for h, x in ((0, 0), (0, -.13), (.95, -.13), (.95, 0))]
                           for s in (-1, 1)], 'Sea' if j in (6, 7) else 'Teak'))
for i in range(-4, 5):
    y = i*.29
    deck.append(beam((-4.92, y, 1.65+y*.18), (R.uniform(-3.8, -2.5), y, 1.36+y*.18),
                     .28, .115, R.choice(('Sun', 'Teak')), end='Split'))
    deck.append(beam((-3.2, y, .12), (R.uniform(1.3, 3.1), y, .06),
                     .27, .15, R.choice(('Tar', 'Oak'))))
for i in (1, 2, 10):
    deck.append(beam(hull(i, -1, 6.1), hull(i, 1, 6.1), .17, .17, 'Oak'))
for i in range(-2, 3):
    y = i*.197
    deck.append(beam((1.37, y, .01), (4.75-abs(y)*2.8, y, .19), .194, .11, 'Tar'))
spar.append(beam((4.6, 0, -.1), (5.33, 0, 3.07), .32, .32, 'Oak', end='Split'))
spar.append(beam((3.14, 0, 1.35), (6.55, 0, 3.04), .2, .21, 'Sun'))
foot, top = vec(-.94, .13, 0), vec(-1.78, .74, 4.45)
spar.append(tube([foot, top], [.245, .16], 'Teak', 9, cap='Split'))
for dx, dy, h in ((-.11, 0, .48), (.06, .06, .22), (.05, -.08, .34)):
    spar.append(tube([top + vec(dx, dy, -.14), top + vec(dx-.08, dy, h)],
                     [.083, .024], 'Split', 5))
for p in (.24, .265, .29, .81, .835, .86):
    r = .266 - .08*p
    spar.append(tube([foot.lerp(top, p), foot.lerp(top, p+.022)], [r, r], 'Hemp', 9))
for tip in (hull(0, 1, 9), hull(9, 1, 9)):
    start = foot.lerp(top, .83)
    spar.append(tube([start, start.lerp(tip, .48)-UP*.55, tip], [.034]*3, 'Hemp', 5))
for i in (1, 2, 9, 10, 11):
    p = hull(i, 1, 7.55)
    spar.append(tube([p, p+vec(0, .18, 0)], [.079, .064], 'Iron'))
t.add('full/frames', frames)
t.add('full/planks', skin)
t.add('full/deck', deck)
t.add('full/rig', spar)
t.save()
