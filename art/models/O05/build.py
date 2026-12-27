"""O05 bearskin cape: heavy brown pelt in overlapping tiers of uneven locks, darker along the spine, fur ruff, the two forelegs crossed at the collar with their paws."""
import sys, pathlib, random
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/cloth'))
from rare_fur import *
S = Scene('O05', (.001, .001, .001), 0, 0, [
    ('Bear fur', (108, 75, 50), .94), ('Bear fur light', (140, 101, 67), .94), ('Bear fur dark', (80, 56, 40), .95), ('Bear fur under', (62, 44, 33), .96),
    ('Raw hide lining', (150, 116, 82), .92), ('Hide edge', (118, 88, 60), .92), ('Claw', (74, 64, 54), .7), ('Claw tip', (124, 110, 90), .7), ('Paw pad', (48, 38, 34), .9)])
rnd = random.Random(11)
def tone(phi, r):
    if phi < 0: return ('Bear fur under',) * 2
    c = r.choice(['Bear fur dark'] * 3 + ['Bear fur'] if phi < 24 else ['Bear fur'] * 4 + ['Bear fur light', 'Bear fur dark'] if phi < 90 else ['Bear fur'] * 2 + ['Bear fur light'])
    return c, r.choice((c, c, 'Bear fur dark' if phi < 24 else 'Bear fur'))
drape(S, 'Pelt', [1462, 1425, 1385, 1300, 1200, 1090, 970, 850, 790], 8, [0] * 9, lambda h: 0, ('Bear fur under', 'Hide edge', 'Raw hide lining', 'Raw hide lining'), None, 0, .010)
for n, (top, bot, w, long, out) in enumerate(((1462, 1290, 17, (24, 74), (6, 30, 40)), (1350, 1120, 16, (28, 92), (6, 26, 34)), (1185, 960, 15, (30, 100), (6, 26, 34)), (1030, 806, 14, (30, 104), (6, 24, 30)))):
    tier(S, f'Fur tier {n + 1}', rnd, top, bot, w, tone, out, long)
ruff(S, 'Fur ruff', rnd, tone)
for s, side in ((1, 'L'), (-1, 'R')):
    f = 30 if s > 0 else 0; m = lambda p: (p[0] * s, p[1], p[2]); k = S.part(f'Foreleg.{side}')
    path = [((206, -74, -236), 40, 20), ((158, -182, -240), 50, 28), ((70, -240 - f, -226), 44, 27), ((-4, -256 - f, -192), 40, 26), ((-52, -258 - f, -156), 46, 28), ((-88, -256 - f, -122), 62, 31), ((-114, -250 - f, -92), 58, 27), ((-130, -244 - f, -72), 38, 18)]
    tube(k, [(m(p), a, b) for p, a, b in path], lambda j, i: 'Bear fur under' if i > 3 else 'Bear fur dark' if j > 3 else 'Bear fur light' if i in (1, 2) else 'Bear fur', 'Bear fur under'); k.done()
    d = Vector((-.66, .1, .74)); q = Vector((.74, 0, .66))
    for c in range(5):
        u = (c - 2) * 23; p = Vector((-118, -258 - f, -86)) + q * u + d * (12 - abs(c - 2) * 5); claw(S, f'Claw {c + 1}.{side}', m(p), m(d + q * (c - 2) * .09), (0, -1, 0), 54, 9.5, 'Claw', 'Claw tip')
S.finish()
