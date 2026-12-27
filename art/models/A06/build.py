"""A06 thirsting blade: slim old sword, blackened steel round a deep groove, worn dark grip. Pixels as in the blade family."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/blades'))
from blades import *

PALETTE.update({
    'Black steel': (92, 86, 88), 'Black steel shade': (70, 65, 68), 'Black steel edge': (150, 142, 140), 'Groove wall': (58, 50, 53), 'Groove': (88, 38, 36),
    'Old iron': (88, 80, 76), 'Old iron shade': (64, 58, 56), 'Old iron edge': (124, 114, 106),
    'Leather dark': (70, 50, 46), 'Leather bare': (92, 68, 58)})
C = 511
S, D, E, W, G = 'Black steel', 'Black steel shade', 'Black steel edge', 'Groove wall', 'Groove'
# z, left edge, right edge, half depth, groove half width, groove floor; the edges are worn unevenly and nicked
ROWS = [(748, 23, 23, 9.6, 8.4, 2.2), (700, 23.5, 22.5, 9.4, 8.4, 2.2), (640, 22, 22.5, 9.2, 8.2, 2.2), (590, 22, 21, 9, 8, 2.2), (578, 19.4, 21, 9, 8, 2.2), (566, 21.6, 20.8, 8.9, 7.9, 2.2),
        (480, 20, 19.6, 8.6, 7.4, 2.2), (410, 18.8, 19, 8.3, 7, 2.2), (396, 18.6, 16.4, 8.2, 6.9, 2.2), (384, 18.4, 18.6, 8.2, 6.8, 2.2), (330, 17.6, 17.4, 7.9, 6.2, 2.4), (296, 17, 16.8, 7.6, 4.2, 6.2),
        (276, 16.6, 16.4, 7.4, 1.6, 7.4), (210, 14.4, 14.8, 6.6, 1.4, 6.6), (140, 11.4, 11.2, 5.4, 1.2, 5.4), (92, 7.4, 7.2, 3.8, .9, 3.8)]
rows = []
for z, a, b, h, g, f in ROWS:
    q = 3.4
    rows.append([(C - a, z, 0), (C - a + q, z, h * .34), (C - g, z, h), (C - g * .55, z, f), (C + g * .55, z, f), (C + g, z, h), (C + b - q, z, h * .34), (C + b, z, 0)])
rows.insert(0, [(C + (x - C) * .6, 770, h * .75) for x, z, h in rows[0]])
faces = []
for i, (a, b) in enumerate(zip(rows, rows[1:])):
    deep = i < 12
    hue = [E, S, W if deep else S, G if i < 11 else W if deep else S, S if deep else D, D, E]
    faces += [([a[j], a[j + 1], b[j + 1], b[j]], m) for j, m in enumerate(hue)]
faces += [([rows[-1][j], rows[-1][j + 1], (C - 1, 50, 0)], m) for j, m in enumerate([E, S, S, S, D, D, E])]
sword = Part('Blade').relief(faces, S)

# guard: two worn arms that reach a little toward the blade, one tip broken off short
I, IS, IE = 'Old iron', 'Old iron shade', 'Old iron edge'
half = lambda s, k: [(0, 762, 15, 20), (s * 26, 763, 12.5, 17), (s * 58, 759, 9.5, 12.5), (s * 88 * k, 748, 8.5, 9.5), (s * 112 * k, 729, 8, 8.5), (s * 121 * k, 711, 5, 5.5)]
line = half(-1, 1)[::-1] + half(1, .93)[1:]
rings = []
for i, (x, z, w, d) in enumerate(line):
    a, b = line[max(i - 1, 0)], line[min(i + 1, len(line) - 1)]; tx, tz = b[0] - a[0], b[1] - a[1]; l = math.hypot(tx, tz); nx, nz = -tz / l, tx / l
    rings.append([(C + x + nx * w * p, d * q, z + nz * w * p) for p, q in ((-1, -.42), (-.35, -1), (.45, -1), (1, -.35), (1, .35), (.45, 1), (-.35, 1), (-1, .42))])
guard = Part('Guard')
for a, b in zip(rings, rings[1:]):
    for j, m in enumerate((IE, I, IS, IS, IS, I, IE, IE)): guard.face([a[j], a[(j + 1) % 8], b[(j + 1) % 8], b[j]], m)
guard.face(rings[0], IE); guard.face(rings[-1], IE)

GX = 510
hold = grip([(770, GX)], [774, 787, 803, 818, 836, 851, 868, 884, 899, 915], [(774, 15, 13), (820, 17.5, 14.5), (870, 16, 13.5), (915, 13.5, 12)],
            'Leather dark', [0, 2.2, -1.6, 2, -1.2, 2.4, -2, 1.4, -1, 0], n=8, phase=math.pi / 8)
for f in list(hold.bm.faces):   # leather rubbed bare where the thumb lies
    c = f.calc_center_median()
    if f.material_index == hold.mat('Leather dark') and c.x > GX and c.y < 0 and -872 < c.z < -800: f.material_index = hold.mat('Leather bare')
pommel = Part('Pommel').loft([box8(GX, z, w, d) for z, w, d in ((909, 13, 12), (918, 18, 15.5), (936, 27, 17.5), (956, 31, 16), (967, 25, 12.5))], [IS, I, IE, IS], (IS, IS))
finish('A06', [sword, guard, hold, pommel], 1.06, 920, (GX, 844))
