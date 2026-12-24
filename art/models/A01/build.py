"""A01 bronze short sword. Pixel coordinates from views/0.png and views/1.png."""
import math, pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/blades'))
from blades import *

C = 510
sword = ridged('Blade', C, [(668, 46.5, 12), (440, 45.5, 12), (330, 41.5, 12), (185, 38.5, 12), (144, 32, 9.5), (110, 22, 6.2), (80, 12, 3.2)],
               'Bronze', 53, 690, ql=4, qr=4, rib=8)

def bar(x, top, bot, d):
    return [(C + x, y, z) for y, z in ((-d * .6, top), (d * .6, top), (d, top + 9), (d, bot - 10), (d * .6, bot), (-d * .6, bot), (-d, bot - 10), (-d, top + 9))]
guard = Part('Guard').loft([bar(-104, 680, 710, 17), bar(-96, 674, 716, 23), bar(-45, 671, 721, 25), bar(0, 670.5, 724, 26),
                            bar(45, 671, 721, 25), bar(96, 674, 716, 23), bar(104, 680, 710, 17)], 'Bronze').cut(2, 'Bronze edge', 30, 60)
hold = grip([(715, C)], [715, 744, 767, 789, 812, 834, 857, 884], [(715, 34, 17), (760, 33.5, 16.5), (820, 34, 16.5), (884, 31, 15)],
            'Leather plum', [0, 1.5, -2, 2, -1.5, 2, .5, 0], n=10, phase=math.pi / 10, power=2.4)
side = [(17, 21), (28, 19.5), (33, 15), (39, 15.5), (46.5, 8)]
rings = [lens(C + 1.5, 922, r, r * 1.03, -y, 16, phase=math.pi / 16) for r, y in side] + [lens(C + 1.5, 922, r, r * 1.03, y, 16, phase=math.pi / 16) for r, y in side[::-1]]
pommel = Part('Pommel').loft(rings, ['Bronze', 'Bronze shade', 'Bronze', 'Bronze edge', 'Bronze', 'Bronze edge', 'Bronze', 'Bronze shade', 'Bronze'])
finish('A01', [sword, guard, hold, pommel], .74, 920, (C, 805))
