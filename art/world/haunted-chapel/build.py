"""Three open lancets above an abandoned altar."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "haunted-parts"))
from masonry import *

t = Thing('haunted-chapel', colors)
walls, detail = [], []
for i in range(4):
    for j in range(5):
        walls.append(stone((j-2)*1.8, 4, -.14+i*.52, 1.8, .94, .52))
walls.append(stone(0, 4, 1.94, 9.14, 1.19, .24, 'Lime'))
for x in (-3.6, -1.2, 1.2, 3.6):
    w = 1.8 if abs(x) > 2 else .6
    for i in range(5):
        walls.append(stone(x, 4, 2.18+i*.49, w, .94, .49))
    walls.append(stone(x, 4, 4.63, w+.13, 1.08, .24, 'Lime'))
for x in (-2.4, 0, 2.4):
    walls.extend(arch(x, 4, 4.87, .9, .3, 1.84 if not x else 1.36, 1, 9))
    if not x:
        detail.append(stone(0, 4, 6.94, .21, .29, 1.15, 'Lime'))
        detail.append(stone(0, 4, 7.56, .86, .31, .21, 'Lime'))
for s in (-1, 1):
    for j, courses in enumerate(([11, 7, 5, 3, 2, 2, 1] if s < 0 else [9, 6, 3, 2, 1, 1, 2])):
        for i in range(courses):
            top = i == courses-1
            block = stone(0, 0, 0, .82, 1.22, .54, 'Moss' if top and j > 1 else None)
            if top and j < 5:
                block = block.clip(vec(.23, -.55, 1), .54, 'Chip')
            walls.append(block.moved(s*4.09, 2.92-j*1.22, -.14+i*.54))
    for i in range(4 if s < 0 else 6):
        walls.append(stone(s*3.9, -5.04, -.14+i*.58, 1.25, 1.28, .58))
    walls.append(stone(s*2.63, -5.04, -.14, 1.29, .81, .67, 'Moss'))
    for i in range(3):
        walls.append(stone(s*1.06, 2.28, -.12+i*.34, .62, .91, .34, 'Flint'))
detail.append(stone(0, 2.28, .9, 3.2, 1.12, .27, 'Lime'))
for x, y, z, n in [(-4.15, 3.51, 4.9, 17), (-3.74, 3.51, 4.8, 9),
                    (1.19, 3.5, 4.92, 13), (3.87, -5.7, 3.36, 16)]:
    detail.extend(ivy(x, y, z, n))
t.add('full/walls', walls)
t.add('full/altar', detail)
t.add('full/turf', H.tufts(R, [(-4.7, 2.), (-3.4, 1.), (-3.4, -1.6), (-2.6, -5.6), (3.4, -.6), (3.3, 2.6), (4.7, -2.), (2.4, 3.3), (-1.6, 3.3), (1.8, 1.8), (0, -4.6)])); t.add('full/moss', H.moss(R, [(-2., 3.6, 2.22, .6), (.2, 3.7, 2.22, .4), (2., 3.6, 2.22, .5), (-.9, 2.1, 1.2, .4), (3.8, -4.8, 3.4, .5), (-3.7, -5.2, 2.2, .5)]))
t.add('full/fallen', [q.turned(Matrix.Rotation(a, 4, 'Z') @ Matrix.Rotation(.25, 4, 'X')).moved(x, y, -.08) for x, y, a in ((-2.6, 2.4, .5), (2.7, -1.2, 1.2), (-2.9, -2.9, 2.1)) for q in [stone(0, 0, 0, .8, .55, .42)]])
t.save()
