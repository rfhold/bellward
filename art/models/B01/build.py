"""B01 bronze knife. Pixel coordinates from views/0.png and views/1.png."""
import math, pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/blades'))
from blades import *

C = 512
sword = ridged('Blade', C, [(646, 72, 15), (560, 71, 15), (470, 69, 15), (380, 66, 14.5), (300, 61, 13.5), (235, 52.5, 12), (175, 40, 9.5), (120, 23.5, 6), (85, 12, 3.2)],
               'Bronze', 57, 668, .85, ql=5, qr=5, rib=8)
guard = collar('Guard', C, [(643, 84, 25), (650, 95, 31), (664, 95, 31), (673, 82, 27), (684, 57, 28), (698, 50, 27)],
               ['Bronze edge', 'Bronze', 'Bronze shade', 'Bronze shade', 'Bronze'], ell, n=14, phase=math.pi / 14, power=2.8)
hold = grip([(690, C)], [694, 722, 746, 768, 790, 812, 836, 860, 884, 909], [(694, 45.5, 27), (800, 43.5, 26), (909, 45, 26)],
            'Leather plum', [0, 1, 3, -3, 3.5, -2, 2, -2.5, 1, 0], n=10, phase=math.pi / 10, power=2.4)
pommel = collar('Pommel', C + 1, [(905, 46, 29), (911, 51, 33), (956, 51, 33), (967, 44, 28)], ['Bronze edge', 'Bronze', 'Bronze shade'], ell, n=14, phase=math.pi / 14, power=3)
finish('B01', [sword, guard, hold, pommel], .48, 911, (C, 801))
