"""B03 steel knife. Pixel coordinates from views/0.png and views/1.png."""
import math, pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/blades'))
from blades import *

C = 511.5
# broad outer flats meet a low inner crest at about two thirds of the half width
rows = []
for z, w, h in [(664, 67.5, 22), (589, 64, 21), (466, 57, 19), (389, 50.5, 18), (297, 40, 15.5), (205, 28, 12), (144, 17.5, 8), (98, 9.5, 4.6)]:
    half = [(w, 0), (w * .62, h * .66), (w * .08, h * .96), (0, h)]
    rows.append([(C - x, z, y) for x, y in half] + [(C + x, z, y) for x, y in half[1::-1]])
rows.insert(0, [(C + (x - C) * .8, 686, h * .8) for x, z, h in rows[0]])
sword = blade('Blade', rows, ['Steel', 'Steel', 'Steel edge', 'Steel shade', 'Steel shade'], 'Steel', (C, 52))
guard = collar('Guard', C, [(664, 76, 35), (674, 89.5, 45), (697, 89.5, 45), (709, 60, 36), (714, 50, 34)], ['Steel edge', 'Steel', 'Steel shade', 'Steel shade'])
hold = grip([(700, C)], [710, 737, 762, 788, 813, 839, 865, 891, 918], [(710, 42.5, 33), (918, 42.5, 33)],
            'Leather red', [0, 1, -1, .5, -1, 1, -.5, .5, 0], n=10, phase=math.pi / 10, power=2.4, gap=2.4)
pommel = collar('Pommel', C, [(914, 43, 34), (922, 49, 39), (958, 49, 39), (971, 38, 30)], ['Steel edge', 'Steel', 'Steel shade'])
finish('B03', [sword, guard, hold, pommel], .50, 920, (C, 814))
