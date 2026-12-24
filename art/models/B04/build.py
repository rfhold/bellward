"""B04 mithril knife. Pixel coordinates from views/0.png and views/1.png."""
import math, pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/blades'))
from blades import *

C = 502
# z, convex edge, crest, inner edge, half depth, hollow bevel width
ROWS = [(676, 441.5, 515, 557, 24, 10, .64), (634, 434, 510.5, 562, 24.5, 9, .53), (603, 429, 506, 574, 25.5, 6, .36), (588, 427, 505, 581.5, 26, 2.5), (560, 424, 502, 578, 25, 2.5),
        (509, 423, 496.5, 571, 23.5, 2.5), (435, 426, 496, 562, 20.5, 2.5), (369, 438, 500, 560, 19, 2.5), (312, 452, 505, 560, 18, 2.5), (257, 471, 516.5, 563, 16.5, 2.5),
        (205, 492, 533, 568, 14.5, 2.5), (154, 518, 551, 572, 11.5, 2.5), (113, 546, 567, 582, 8, 2), (83, 571, 583, 590, 4.5, 1.5)]
rows = [section(z, a, x, b, h, ql=5, qr=q[0], rib=4, low=.22) for z, a, x, b, h, *q in ROWS]
# keep the main flat level past the notch so only the hollow bevel turns away
for r, (z, a, x, b, h, *q) in zip(rows, ROWS):
    if len(q) > 1: r[4] = (r[4][0], z, h * q[1])
rows.insert(0, [(502 + (x - 502) * .82, 696, h * .85) for x, z, h in rows[0]])
sword = blade('Blade', rows, ['Mithril jade edge', 'Mithril jade', 'Mithril jade edge', 'Mithril jade shade', 'Mithril jade shade'], 'Mithril jade', (600, 52))
guard = collar('Guard', C - 1, [(672, 58, 37), (678, 63, 42), (691, 61.5, 42), (706, 55, 42), (714, 48, 36)], ['Steel edge', 'Steel', 'Steel', 'Steel shade'])
hold = grip([(700, C)], [710, 738, 758, 781, 802, 824, 846, 868, 891, 918], [(710, 44, 35), (800, 42, 35), (918, 41, 34.5)],
            'Leather red', [0, 3, -3, 4, -3.5, 3.5, -3, 4, -3, 0], n=10, phase=math.pi / 10, power=2.4)
pommel = collar('Pommel', C, [(914, 42, 34), (922, 46, 40), (958, 45, 40), (970, 35, 30)], ['Mithril jade edge', 'Mithril jade', 'Mithril jade shade'])
finish('B04', [sword, guard, hold, pommel], .48, 919, (C, 814))
