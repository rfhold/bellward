"""A05 adamant estoc. Pixel coordinates from views/0.png and views/1.png."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/blades'))
from blades import *

C = 511
# z, half width, half depth
EDGE = [(120, 3.2, 3), (190, 5.8, 4.2), (270, 8.6, 5.2), (360, 12.3, 6.2), (450, 15.4, 7.2), (540, 19, 8.5),
        (620, 23, 9.6), (680, 27, 10.4), (715, 32, 10.6), (745, 39, 9)]
rows = []
for z, w, h in reversed(EDGE):
    e, r = min(2.6, w * .22), min(5.2, w * .34)
    half = [(w, 0), (w - e, h * .2), (r, h * .72), (0, h)]
    rows.append([(C - x, z, y) for x, y in half] + [(C + x, z, y) for x, y in half[-2::-1]])
rows.insert(0, [(C + (x - C) * .5, 764, h * .7) for x, z, h in rows[0]])
B, L, D = 'Adamant blade', 'Adamant light', 'Adamant blade shade'
sword = blade('Blade', rows, [L, B, L, B, D, B], D, (C, 52))

T = [(0, 717, 12), (11, 731, 9.5), (26, 744, 6), (41, 751, 3), (54, 753, 2.5), (67, 749, 2.5), (75, 739, 2.5), (79, 725, 2.2), (80, 709, 1.6)]
TU, TL = (80, 691, 0), (64, 840, 0)
O = [(88, 705, 1.6), (94, 722, 2.2), (97, 738, 2.5), (98, 752, 2.5), (95, 772, 2.5), (90, 788, 2.5), (83, 804, 2.2), (75, 820, 1.6)]
I = [(65, 824, 1.6), (65, 810, 2.2), (61, 797, 2.5), (54, 788, 2.5), (44, 782.5, 3), (33, 782, 4), (23, 787, 5), (16, 796, 6), (0, 801, 13.8)]
R = [(0, 738, 23), (26, 752, 17), (46, 763, 13.5), (62, 771, 12)]
S = [(0, 791, 16), (13, 780, 15.5), (28, 772, 14), (46, 769, 13)]
N = (76, 784, 13)
K = [(85, 708, 4), (89, 725, 7), (88, 745, 10), (83, 766, 12), (75.5, 800, 10), (71, 818, 6)]
half = [(T[0], R[0], R[1], T[1]), (T[1], R[1], T[2]), (T[2], R[1], R[2], T[3]), (T[3], R[2], R[3], T[4]),
        (T[4], R[3], N), (T[4], N, K[3], T[5]), (T[5], K[3], K[2], T[6]), (T[6], K[2], K[1], T[7]), (T[7], K[1], K[0], T[8]), (T[8], K[0], TU),
        (TU, K[0], O[0]), (O[0], K[0], K[1], O[1]), (O[1], K[1], K[2], O[2]), (O[2], K[2], O[3]), (O[3], K[2], K[3], O[4]),
        (O[4], K[3], N, O[5]), (O[5], N, K[4], O[6]), (O[6], K[4], K[5], O[7]), (O[7], K[5], TL),
        (TL, K[5], I[0]), (I[0], K[5], K[4], I[1]), (I[1], K[4], N, I[2]), (I[2], N, R[3], I[3]), (I[3], R[3], S[3], I[4]),
        (I[4], S[3], S[2], I[5]), (I[5], S[2], S[1], I[6]), (I[6], S[1], S[0], I[7]), (I[7], S[0], I[8]),
        (R[0], S[0], S[1], R[1]), (R[1], S[1], S[2], R[2]), (R[2], S[2], S[3]), (R[2], S[3], R[3])]
# top bevels, crescent hollows and tips sit in shade, as on the icon
tone = ['Adamant deep'] * 10 + ['Adamant plum'] * 9 + ['Adamant deep'] * 3 + ['Adamant plum'] * 10
faces = [([(C + x, z, h) for x, z, h in f], m) for f, m in zip(half, tone, strict=True)]
faces += [([(C - x, z, h) for x, z, h in reversed(f)], m) for f, m in zip(half, tone, strict=True)]
ridges = [R + [N], S[:3] + [S[3], R[3]], [K[0], K[1], K[2], K[3], N, K[4], K[5]]]
lines = [[(C + d * x, z, h) for x, z, h in l] for l in ridges for d in (1, -1)] + [[T[0], R[0], S[0]]]
lines[-1] = [(C + x, z, h) for x, z, h in lines[-1]]
guard = Part('Guard').relief(faces, 'Adamant plum').cut(1.1, 'Adamant edge', lines=lines)

G = 508.5
hold = grip([(780, G)], [790, 804, 827, 850, 872, 890, 902.6], [(790, 15.5, 13), (850, 14, 12), (890, 13.5, 11.5), (903, 14.5, 11.5)],
            'Leather brown', [0, .6, .5, 1, -1.4, -1.6, 0])
d4 = lambda z, w, d, dz=0: [(G + w, 0, z + dz), (G, d, z - dz), (G - w, 0, z + dz), (G, -d, z - dz)]
pommel = Part('Pommel').loft([d4(902, 17, 14.5), d4(931, 29.5, 24.5, 4), d4(971, 1.2, 1.2)], ['Adamant deep', 'Adamant pale'], (None, 'Adamant pale')).cut(1.3, 'Adamant edge', 20, 120)

finish('A05', [sword, guard, hold, pommel], 1.25, 920, (G, 848))
