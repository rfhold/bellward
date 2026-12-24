"""A03 steel side sword. Pixel coordinates from views/0.png and views/1.png."""
import math, pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/blades'))
from blades import *

C = 513.5
sword = ridged('Blade', C, [(735, 30.5, 9.5), (600, 29, 9.5), (400, 26, 9.3), (260, 20.5, 9), (185, 16.5, 7.5), (120, 11, 5), (84, 6.5, 2.8)],
               'Steel', 54, 748, ql=5, qr=3, rib=4.5)

# quillon bar: distance from centre, top row, bottom row, half depth
BAR = [(126.5, 739.5, 747, 3), (120, 737.5, 749, 5), (60, 737, 752.5, 8), (34, 735, 757, 13), (23, 732, 765, 19), (0, 731.5, 767, 22)]
def bar(u, t, b, d, s=1):
    return [(C + s * u, y * d, t + (b - t) * k) for y, k in ((-.45, 0), (.45, 0), (1, .42), (.62, 1), (-.62, 1), (-1, .42))]
guard = Part('Guard').loft([bar(*b, s=-1) for b in BAR] + [bar(*b) for b in BAR[-2::-1]], 'Steel').cut(1.4, 'Steel edge', 25, 85)
hold = grip([(760, C)], [762, 786, 805, 824, 843, 862, 881, 901], [(762, 25.5, 14.5), (830, 25, 14), (901, 24.5, 13)],
            'Leather red', [0, 0, .8, -.8, .6, -.6, 0, 0], n=8, phase=math.pi / 8, power=2.4)
pommel = Part('Pommel').loft([ell(C + .5, z, r, r * .72, 14, math.pi / 14) for z, r in ((898, 18), (905, 26.5), (917, 34), (934, 37), (951, 33.5), (963, 24), (970, 11))], 'Steel')
finish('A03', [sword, guard, hold, pommel], 1.0, 917, (C, 832))
