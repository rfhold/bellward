"""E05 brood staff: a dark crooked shaft; curled spider legs hold a silk sac at its end. Units are mm."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/staves'))
from family import *
PALETTE.update({
    'Black wood': ((82, 65, 54), .9), 'Black wood light': ((102, 82, 67), .9), 'Black wood shade': ((60, 47, 41), .92), 'Black wood dark': ((42, 33, 30), .95),
    'Leg': ((72, 56, 46), .82), 'Leg light': ((98, 78, 60), .82), 'Leg shade': ((48, 38, 34), .85), 'Leg joint': ((146, 122, 90), .88), 'Leg claw': ((36, 29, 28), .75),
    'Silk': ((186, 176, 154), .95), 'Silk light': ((206, 197, 176), .95), 'Silk shade': ((158, 146, 124), .95), 'Silk thread': ((134, 121, 100), .95)})
it = Item('E05', 0, 0, .001); TOP = -560; MID = -662
C = [(6, 4, 1069, 13), (2, 2, 1030, 15.5), (-8, 0, 860, 16), (6, 4, 660, 16.5), (10, 0, 470, 17), (0, 0, 280, 17.5), (0, 0, 0, 18), (0, 0, -160, 18), (7, 0, -300, 18.5), (3, 0, -420, 20), (0, 0, -500, 24), (0, 0, TOP, 31), (0, 0, TOP - 18, 27)]
R = tube_rings(C, 7, .9, (1, 1.05, .95, 1.03, .97, 1.05, .96)); W = 'Black wood'
it.loft('Shaft', R, [(W, W + ' light', W, W + ' shade', W + ' shade', W, W + ' light')] * (len(R) - 1), W + ' dark', W + ' dark')
# sac: an uneven egg, tied off at the top
g = random.Random(3); rings = []
for z, r in ((58, 22), (44, 47), (14, 67), (-22, 74), (-54, 61), (-78, 37), (-92, 15), (-106, 19)):
    r *= 1.24; rings.append([(r * f * math.sin(a), -r * f * math.cos(a), MID - 22 + z * 1.24 + g.uniform(-3, 3)) for k in range(9) for a, f in ((2 * math.pi * k / 9 + z * .004, 1 + g.uniform(-.07, .07)),)])
it.loft('Silk sac', rings, [[g.choice(('Silk', 'Silk light', 'Silk', 'Silk shade')) for _ in range(9)] for _ in range(5)] + [['Silk shade'] * 9, ['Silk thread'] * 9], 'Silk shade', 'Silk shade')
# legs: root in the collar, knee outside, foot curled in over the sac; no two alike
for i in range(6):
    a = 2 * math.pi * (i + .5) / 6 + (.10, -.08, .05, .12, -.10, -.04)[i]; h = (0, 10, -14, 6, -8, 16)[i]; w = (0, 5, -4, 6, -3, 2)[i]; s, c = math.sin(a), -math.cos(a)
    P = [(20, TOP + 34, 10.5), (44, TOP + 10, 12.5), (84, TOP - 44, 13.5), (97 + w, TOP - 78 + h * .5, 10.5), (102 + w, TOP - 92 + h * .5, 13.5), (99 + w, TOP - 140 + h, 11), (89 + w, TOP - 172 + h, 8.8), (84 + w, TOP - 184 + h, 11), (62, TOP - 218 + h, 8), (34, TOP - 232 + h, 5.2)]
    P = [(p * 1.24, TOP + (z - TOP) * 1.2 if z < TOP else z, q * 1.28) for p, z, q in P]
    r = tube_rings([(p * s + 7 * c * (j / 9), p * c - 7 * s * (j / 9), z, q) for j, (p, z, q) in enumerate(P)], 5, 0, (1, .94, .98, 1.02, .96))
    e = (14, TOP + (h - 226) * 1.2); L = ('Leg', 'Leg light', 'Leg', 'Leg shade', 'Leg')
    it.loft(f'Leg {i + 1}', r + [[(e[0] * s + 7 * c, e[0] * c - 7 * s, e[1])]], [L, L, L, 'Leg joint', L, L, 'Leg joint', L, 'Leg claw', 'Leg claw'], 'Leg shade')
it.lathe('Silk binding', [(TOP - 8, 38, 'Silk shade'), (TOP + 2, 45, 'Silk', None, 2), (TOP + 14, 44, 'Silk thread', None, 2), (TOP + 19, 39, 'Silk', None, 1), (TOP + 24, 42, 'Silk light', None, -2), (TOP + 38, 38, 'Silk thread', None, -2), (TOP + 43, 33, 'Silk', None, 0), (TOP + 48, 35, 'Silk', None, 2), (TOP + 64, 28, 'Silk thread'), (TOP + 68, 21, 'Silk thread')], 9, cap='Silk thread')
it.lathe('Grip', wrap(-120, 130, 22.5, [-84, -40, 4, 48, 90], ('Silk shade', 'Silk thread', 'Silk'), 6, 2.5, 5), 8, cap='Silk thread')
it.lathe('Lower binding', [(470, 18.5, 'Silk thread', None, 0, ), (473, 22, 'Silk shade', None, 3), (500, 21.8, 'Silk thread', None, -3), (503, 18.5, 'Silk thread')], 8, cap='Silk thread', x=9)
it.save()
