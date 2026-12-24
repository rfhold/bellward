"""B05 adamant knife. Pixel coordinates from views/0.png and views/1.png."""
import math, pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/blades'))
from blades import *

C = 520
M, L, D = 'Adamant lilac', 'Adamant lilac edge', 'Adamant lilac shade'
TIP = (593, 52, 0)
# columns: cutting edge, crest strip, crest, back flat, back edge; rows from base to tip
Q = 5
ROWS = [[(452, 666, 0), (482, 666, 14), (513, 666, 25), (567, 666, 11), (577, 666, 0)],
        [(427, 636, 0), (513 - Q, 586, 27), (513, 581, 28), (579, 562, 11), (594, 557, 0)],
        [(442.6, 608, 0), (513 - Q, 583, 27.4), (513, 581, 28), (579, 562, 11), (594, 557, 0)],
        [(443, 341, 0), (513 - Q, 357, 27.4), (513, 357, 28), (580, 351, 11), (598, 345, 0)],
        [(512, 190, 0), (546, 190, 17), (548.5, 190, 17.5), (584, 190, 8), (596, 190, 0)],
        [(561, 98, 0), (575.5, 98, 8.5), (577, 98, 9), (590, 98, 4.5), (595, 98, 0)]]
hue = [[D, D, D, M], [L, L, D, M], [M, L, D, M], [L, L, D, M], [L, L, D, M]]
sunk = [(516 + (x - 516) * .86, 686, h * .85) for x, z, h in ROWS[0]]
faces = [([sunk[j], sunk[j + 1], ROWS[0][j + 1], ROWS[0][j]], D) for j in range(4)]
for i, (a, b) in enumerate(zip(ROWS, ROWS[1:])):
    faces += [([a[j], a[j + 1], b[j + 1], b[j]], hue[i][j]) for j in range(4) if not (i == 1 and j > 1)]
faces += [([ROWS[-1][j], ROWS[-1][j + 1], TIP], m) for j, m in enumerate([L, L, D, M])]
sword = Part('Blade').relief(faces, M)
guard = collar('Guard', C, [(668, 63, 42), (677, 68, 48), (697, 68, 48), (706, 60, 45), (714, 50, 38)], [L, M, M, D])
hold = grip([(700, C)], [710, 740, 766, 791, 817, 842, 867, 892, 918], [(710, 47, 35.5), (918, 45.5, 35)],
            'Leather brown', [0, 1.5, -1, .5, -.8, 1.2, -1, .8, 0], n=10, phase=math.pi / 10, power=2.4)
pommel = collar('Pommel', C, [(914, 46, 36), (923, 52.5, 41), (958, 52.5, 41), (971, 38, 30)], [L, M, D])
finish('B05', [sword, guard, hold, pommel], .50, 920, (C, 814))
