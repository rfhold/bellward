"""A04 mithril scimitar. Pixel coordinates from views/0.png and views/1.png."""
import math, pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/blades'))
from blades import *

# z, concave edge, ridge, convex edge, half depth
ROWS = [(757, 475, 529, 539, 10), (716, 487, 535.5, 541.5, 10), (677, 497, 541, 548, 10), (638, 505, 545, 554.5, 10),
        (600, 510, 548, 560.5, 10), (560, 514, 550.5, 565.5, 10), (513, 516.5, 552.5, 571, 10.2), (466, 517.5, 553, 574, 10.7),
        (419, 513.5, 551.5, 575, 11.2), (380, 507, 548.5, 575, 11.8), (340, 495.5, 543, 572, 12), (312, 484.5, 539, 569.5, 12),
        (296, 477.5, 536.5, 567, 12), (276, 480.5, 532.5, 563.5, 12), (246, 483, 525, 556, 11), (215, 482.5, 515.5, 546, 10),
        (184, 479.5, 504, 534, 8.7), (153, 473.5, 493, 518, 7.2), (121, 462.5, 477, 498.5, 5.4), (90, 449.5, 459.5, 474, 3.3), (64, 434.5, 440.5, 448, 1.7)]
# ricasso crease that leaves the concave edge near z 600
CREASE = [(560, 0), (600, 3), (638, 8.3), (677, 12), (716, 17), (757, 25)]
M, L, D = 'Mithril', 'Mithril edge', 'Mithril shade'
rows = []
for z, a, r, b, h in ROWS:
    w, q = b - a, min(2.6, (r - a) * .22)
    c = max(q, interp(CREASE, z)[0]) if z >= 560 else q
    hc = h * .82 * (c / (r - a)) ** .75 if z > 590 else h * .16
    f = r - min(2.6, (r - a) * .2)
    e = b - min(1.8, (b - r) * .2)
    k = c if c > q + .1 else q + (f - a - q) * .4
    if c <= q + .1: hc = h * (.16 + .81 * .4)
    rows.append([(a, z, 0), (a + q, z, hc * q / k if c > q + .1 else h * .16), (a + k, z, min(h * .93, h * .97 * k / (f - a) * 1.7) if c > q + .1 else hc), (f, z, h * .97), (r, z, h), (e, z, h * .18), (b, z, 0)])
rows.insert(0, [(503 + (x - 503) * .72, 772, h * .8) for x, z, h in rows[0]])
sword = blade('Blade', rows, [L, M, M, L, D, M], M, (421, 43))

# guard: symmetric in (u, dz), turned 4.5 degrees about its centre as drawn
A, CX, CZ = math.radians(4.5), 503, 780
def turn(u, dz): return (round(CX + u * math.cos(A) - dz * math.sin(A), 3), round(CZ + dz * math.cos(A) + u * math.sin(A), 3))
T = [(0, -22, 13), (20, -18.5, 9), (38, -16, 6), (55, -16, 5), (68, -20.5, 4), (77, -26, 3)]
TU, TL = (85, -34, 0), (80, 21, 0)
O = [(90, -25, 3), (93, -15, 4), (91, -2, 4), (87, 9, 3)]
B = [(0, 23, 14), (15, 12, 8), (30, 7, 6), (46, 4, 5), (60, 6, 5), (70, 11, 4)]
R = [(0, -17, 24), (22, -11.5, 18), (45, -8, 14), (62, -10, 13), (74, -16, 10)]
S = [(0, 19, 20), (20, 8, 17), (45, -1, 13.5), (60, -1.5, 13), (71, 4, 10)]
E = [(84, -21, 8), (85, -9, 12), (82, 6, 8)]
half = [(T[0], R[0], R[1], T[1]), (T[1], R[1], R[2], T[2]), (T[2], R[2], T[3]), (T[3], R[2], R[3], T[4]), (T[4], R[3], R[4], T[5]), (T[5], R[4], TU),
        (R[0], S[0], S[1], R[1]), (R[1], S[1], S[2], R[2]), (R[2], S[2], S[3], R[3]), (R[3], S[3], S[4], E[1]), (R[3], E[1], R[4]), (R[4], E[1], E[0]), (R[4], E[0], TU),
        (S[4], E[2], E[1]), (S[4], TL, E[2]),
        (TU, E[0], O[0]), (O[0], E[0], E[1], O[1]), (O[1], E[1], O[2]), (O[2], E[1], E[2], O[3]), (O[3], E[2], TL),
        (S[0], B[0], B[1], S[1]), (S[1], B[1], B[2]), (S[1], B[2], B[3], S[2]), (S[2], B[3], B[4], S[3]), (S[3], B[4], B[5], S[4]), (S[4], B[5], TL)]
tone = ['Gold shade'] * 6 + ['Gold'] * 9 + ['Gold'] * 5 + ['Gold shade'] * 6
faces = []
for side in (1, -1):
    for f, m in zip(half, tone, strict=True):
        faces.append(([(*turn(side * u, dz), h) for u, dz, h in f[::side]], m))
guard = Part('Guard').relief(faces, 'Gold').cut(1.2, 'Gold edge', lines=[
    [(*turn(d * u, dz), h) for u, dz, h in l] for l in ([T[0], R[0], S[0]], R + [TU], S + [TL], [TU] + E + [TL]) for d in (1, -1)])

CENTER = [(790, 505), (825, 501), (860, 500), (890, 501), (922, 504)]
hold = grip(CENTER, [782, 806, 832, 858, 884, 905, 926], [(790, 22, 19.5), (830, 21.5, 20.5), (857, 21, 20), (890, 19, 18.5), (922, 16, 17)],
            'Leather plum', [0, 1, .8, .2, -.3, -.3, 0], n=8)

n, X, Z = 16, 505, 951
def ring(rx, rz, y, dz=0, dx=0): return lens(X + dx, Z + dz, rx, rz, y, n, phase=math.pi / 16)
side = [(10, 19.5, 27.5, 5, -1), (12.5, 22, 26, 4, -1), (22, 23.5, 19, 1.5, 0), (27, 27.5, 10.5, .5, 0), (29.3, 30, 0, 0, 0)]
rings = [ring(a, b, -y, d, e) for a, b, y, d, e in side] + [ring(a, b, y, d, e) for a, b, y, d, e in side[-2::-1]]
pommel = Part('Pommel').loft(rings, ['Gold edge'] + ['Gold'] * 6 + ['Gold edge'], ('Gold', 'Gold'))

finish('A04', [sword, guard, hold, pommel], 1.10, 939, (501, 856))
