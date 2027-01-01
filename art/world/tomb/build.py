"""A sun gate in stepped ashlar, with a shallow passage into darkness."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

R = random.Random(73)
t = Thing('tomb', {
    'Lime': (226, 186, 134), 'Honey': (210, 157, 105), 'Silt': (193, 135, 91),
    'Dust': (213, 167, 122), 'Oxide': (155, 92, 62), 'Wear': (185, 124, 80),
    'Gold': (223, 153, 61), 'Patina': (66, 106, 100), 'Umber': (100, 65, 51),
    'Shade': (66, 44, 39), 'Deep': (36, 28, 32), 'Black': (19, 17, 24)})


def block(x, y, z, w, d, h, color=None):
    color = color or R.choice(('Honey', 'Dust', 'Silt', 'Honey'))
    stone = Solid.box((w, d, h), color)
    for side in (-1, 1):
        for n in [vec(side, -1, 0), vec(0, side, 1), vec(side, 0, 1)]:
            stone = stone.clip(n, stone.reach(n) - R.uniform(.026, .078), color)
        n = vec(side, -1, R.choice((-1, 1)))
        stone = stone.clip(n, stone.reach(n) - R.uniform(.11, min(.53, h*.79)), 'Wear')
    return stone.moved(x, y, z)


stairs, walls, relief, passage = [], [], [], []
for i in range(4):
    y = -2.48 + i*.64
    w = (5.6, 4.85, 4.12, 3.6)[i]
    seam = R.uniform(-.87, .87)
    for left, right in ((-w/2, seam), (seam, w/2)):
        stairs.append(block((left+right)/2, y, -.12, right-left, .64, .22+i*.1, 'Dust'))

# 3.6 m between jambs. Threshold crosses y=0; shadow deepens toward the back.
for i, mat in enumerate(('Umber', 'Shade', 'Deep', 'Black')):
    y = .11 + i*.7
    passage.append(Solid.box((3.6, .7, .53 - i*.085), mat, (0, y, -.13)))
    for side in (-1, 1):
        passage.append(Solid.box((.56, .7, 4.25), mat, (side*2.07, y, -.13)))
passage.append(Solid.box((3.61, .58, 4.27), 'Black', (0, 2.81, -.14)))
passage.append(Solid.box((3.6, 2.8, .35), 'Shade', (0, 1.16, 4.07)))

for side in (-1, 1):
    for i in range(5):
        z = -.14 + i*.844
        w = 1.66 - .083*i
        walls.append(block(side*(1.8 + w/2), .135, z, w, 1.94 - .079*i, .844, 'Dust'))
        walls.append(block(side*2.89, 1.93, z, 1.17, 2.04, .844))
        for j in range(2):
            outer = 6.15 - .33*i - .73*j
            if (i == 4 and j == 0) or (side == 1 and i == 3 and j == 0):
                continue
            start = 3.44 - .083*i if not j else 3.47
            front = -.36 + .115*i if not j else 1.37
            back = 1.37 if not j else 2.86
            walls.append(block(side*(start+outer)/2, (front+back)/2, z,
                               outer-start, back-front, .844))
    walls.append(block(side*2.52, -.1, 3.82, 1.62, 1.69, .31, 'Oxide'))
    walls.append(block(side*2.72, -.1, -.15, 1.82, 2.06, .79, 'Honey'))
    for i in range(3):
        z = 1.32 + i*.95
        y = -.85 + (i+1)*.0395
        for size, depth, mat in ((.315, .075, 'Oxide'), (.176, .122, 'Lime')):
            relief.append(Solid.loft([[vec(side*2.52 + dx*size, y-offset, z + dz*size*1.18)
                                       for dx, dz in ((-1, 0), (0, 1), (1, 0), (0, -1))]
                                      for offset in (-.04, depth)], mat))

walls += [block(0, .015, 4.08, 6.68, 1.92, 1.19, 'Honey'),
          block(0, -.035, 5.27, 7.08, 2.14, .29, 'Oxide'),
          *[block((i-2)*1.49+d, -.035, 5.56, 1.47, 2.41+.06*(i == 2), .43+h, ('Lime', 'Dust')[i % 2]) for i, d, h in ((0, 0, 0), (1, .02, -.03), (2, 0, .05), (3, -.02, 0), (4, 0, -.04))]]
for i in range(3):
    walls.append(block((i-1)*2.14, 1.912, 4.08, 2.14, 1.874, .94))
    walls.append(block((i-1)*1.96, 1.84, 5.02, 1.96, 1.59, .43, 'Dust'))
for radius, y, mat in ((.577, -1.06, 'Oxide'), (.429, -1.182, 'Gold')):
    relief.append(tube([(0, -.925, 4.67), (0, y, 4.67)], [radius, radius*.91], mat, 12))
for side in (-1, 1):
    for i in range(7):
        x = .61 + i*.34
        z = 4.27 + i*.07
        relief.append(Solid.loft([[vec(side*(x+dx), y, h) for dx, h in
                                   ((0, z), (.255, z+.047), (.45, 5.07), (.14, 5.07))]
                                  for y in (-.936, -1.047)], 'Patina' if i < 5 else 'Oxide'))

    for i in range(5):
        x, z = .62 + i*.3, 4.2 + i*.06
        relief.append(Solid.loft([[vec(side*(x+dx), y, h) for dx, h in ((0, z+.42), (0, z+.04), (.14, z-.02), (.285, z+.09), (.285, z+.5))] for y in (-1.03, -1.1)], ('Oxide', 'Wear')[i % 2]))
t.add('full/steps', stairs)
t.add('full/stone', walls)
t.add('full/relief', relief)
t.add('full/passage', passage)
t.save()
