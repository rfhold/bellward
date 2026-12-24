"""O01 reed cape: five overlapping tiers of flat slats over a woven backing, rolled collar, ring clasp."""
import sys, pathlib, random
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/cloth'))
from cape import *
S = Scene('O01', (.001, .001, .001), 0, 0, [
    ('Reed', (178, 134, 78), .9), ('Reed light', (192, 148, 90), .9), ('Reed shade', (160, 117, 66), .9), ('Reed edge', (120, 84, 46), .92), ('Reed backing', (96, 66, 38), .94),
    ('Straw collar', (186, 142, 86), .88), ('Straw collar light', (204, 160, 102), .86), ('Straw brass', (198, 146, 78), .68), ('Straw brass light', (214, 164, 96), .64)])
drape(S, 'Backing', [1462, 1425, 1385, 1300, 1200, 1090, 970, 850, 752], 8, [0] * 9, lambda h: 0, ('Reed backing', 'Reed edge', 'Reed backing', 'Reed backing'), None, 0)
rnd = random.Random(7)
def slat(k, f0, f1, top, bot, mat, dz, sk):
    """One flat reed: f is the share of the way to the front edge; the foot stands off over the tier below."""
    def ps(h, out, d=0): return [at(h + d + (sk if q else -sk), f * edge(h), out) for q, f in enumerate((f0, f1))]
    a, m, b = ps(top, 15), ps((top + bot) / 2, 20), ps(bot, 27, dz); A, M, B = ps(top, 6), ps((top + bot) / 2, 11), ps(bot, 17, dz)
    k.loft([[r[0], r[1], q[1], q[0]] for r, q in ((a, A), (m, M), (b, B))], lambda j, i: mat if i == 0 else 'Reed edge', 'Reed edge')
for n, (top, bot, c) in enumerate(((1440, 1306, 12), (1335, 1168, 11), (1200, 1026, 12), (1058, 878, 11), (910, 734, 12))):
    k = S.part(f'Reed tier {n + 1}'); w = [rnd.uniform(.82, 1.2) for _ in range(c)]; t = sum(w); x = -1
    for q in w:
        g = .0035 * 300 / FORM(-bot)[0]; y = x + 2 * q / t
        slat(k, x + g, y - g, top, bot, rnd.choice(('Reed', 'Reed', 'Reed light', 'Reed shade')), rnd.uniform(-6, 6), rnd.uniform(-2, 2)); x = y
    k.done()
collar(S, ('Reed edge', 'Straw collar light', 'Straw collar', 'Straw collar', 'Reed edge', 'Reed edge', 'Reed edge', 'Reed backing'), 2, .92)
ring(S, 1408, -232, 64, 48, 26, ('Straw brass', 'Straw brass light', 'Straw brass light', 'Straw brass', 'Straw brass', 'Straw brass'))
S.finish()
