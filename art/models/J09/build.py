"""J09 bull-horn helmet: dark iron cap with strap and nose guard, hide lining that hangs over ears and nape, two bull horns to the side and forward."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/helmets'))
from rare_head import *
S = Scene('J09', .00044, 510, 560); rnd = random.Random(909)
for n, c, r in (('Dark iron', (64, 63, 64), .76), ('Dark iron band', (76, 74, 73), .74), ('Dark iron edge', (110, 106, 102), .68), ('Dark iron shade', (46, 44, 44), .86),
                ('Hide', (104, 74, 54), .9), ('Hide shade', (84, 59, 44), .92), ('Hide edge', (128, 95, 70), .88), ('Hide dark', (56, 42, 33), .94),
                ('Bull hair', (128, 104, 80), .92), ('Bull hair shade', (106, 84, 64), .94), ('Horn', (184, 166, 136), .74), ('Horn shade', (160, 140, 110), .76), ('Horn root', (124, 104, 80), .8), ('Horn tip', (62, 52, 46), .7)): S.mat(n, c, r)
rows = [(0,557,557,52),(105,440,655,98),(178,345,718,148),(224,292,762,196),(268,243,797,256),(296,214,822,326),(312,193,836,400)]
def keel(z):
    for a, b in zip(rows, rows[1:]):
        if a[3] <= z <= b[3]: return lerp(a, b, (z - a[3]) / (b[3] - a[3]))
dome = []
for (x, yf, yr, z), d in zip(rows, (0, 6, 16, 34, 40, 20, 0)): k = keel(z - d) if x else rows[0]; dome.append(oval(x, k[1], k[2], z - d, ym=555 - (z - 52) * .13 if x else 557, dz=d))
band = [oval(330,169,852,408), oval(332,167,854,486), oval(314,190,836,494)]
inn = [oval(292,212,814,488), oval(284,220,806,400), oval(240,276,768,262), oval(152,372,696,160), oval(0,552,552,84)]
c = S.part('Iron cap'); c.lathe(dome + band + inn, ['Dark iron']*6 + ['Dark iron edge', 'Dark iron band', 'Dark iron shade'] + ['Hide dark']*5, rows=(4, 6, 9, 10), lit=(7, 8), ribs=(2, 4, 6)); c.done('Dark iron edge', 2.4, dull=('Hide dark', 'Dark iron shade'))

# hide lining: rolled at the brow, long over ears and nape, with a cut edge
def plan(u): i = min(int(u), 6); return lerp(PLAN[i], PLAN[i+1], u - i)
H = [(0, 530), (1, 530), (2, 540), (2.5, 566), (3, 640), (3.5, 716), (4, 730), (4.5, 694), (5, 700), (5.5, 722), (6, 700), (6.5, 716), (7, 704)]
out, ins = [], []
for u, z in H:
    p = plan(u); q = lambda x, yf, yr, z: oval(x, yf, yr, z, [p], 510)[0]; z += rnd.uniform(-7, 7) if u > 2.5 else 0; t = max(0, (z - 540) / 190)
    out.append([q(304, 200, 826, 478), q(322, 178, 848, 505), q(314, 188, 842, 505 + (z - 505) * .55), q(306 + 14 * t, 198, 838 + 16 * t, z)])
    ins.append([q(288, 214, 810, 478), q(286, 216, 808, 505), q(284, 220, 806, 505 + (z - 505) * .55), q(284 + 14 * t, 220, 808 + 16 * t, z - 6)])
l = S.part('Hide lining'); l.wall(out, ins, 'Hide', 'Hide dark', 'Hide edge', lit=(0, 0, 0, 1), creases=range(1, 12)); l.done('Hide edge', 3.4, dull=('Hide dark',))

def hang(v, f, o=0):
    u = max(0, min(7, 7 * (1 - abs(f)))); t = max(0, (v - 540) / 190); p = oval(320 + 10 * t + o, 180 - o, 846 + 14 * t + o, v, [plan(u)], 510)[0]; return (p[0] if f >= 0 else -p[0], p[1], p[2])
def fur(r): return (('Bull hair', 'Bull hair shade') if r.random() < .5 else ('Bull hair shade', 'Bull hair')) + ('Bull hair shade', 'Hide dark')
plumes(S, 'Hide fringe', rnd, hang, lambda v: .78, 19, 480, 556, fur, out=(3, 13, 16), long=.4, thick=9, swell=6)

# strap over the crown and nose guard
P = [(0, r[1] - 4, r[3]) for r in rows[::-1]] + [(0, r[2] + 4, r[3]) for r in rows[1:]]; P[6] = (0, 557, 50)
k = S.part('Iron strap', False); V = [Vector(p) for p in P]; R = []
for i, v in enumerate(V):
    d = (V[min(i+1, 12)] - V[max(i-1, 0)]).normalized(); n = Vector((1, 0, 0)).cross(d); n = n if n.dot(v - Vector((0, 520, 400))) > 0 else -n
    R.append([tuple(v + Vector((a, 0, 0)) + n * b) for a, b in ((-34, -14), (-34, 5), (-26, 13), (26, 13), (34, 5), (34, -14))])
k.loft(R, lambda j, i: ('Dark iron band', 'Dark iron shade')[i == 5], 'Dark iron shade'); k.done('Dark iron edge', 2)
g = S.part('Nose guard', False); g.loft([[(-w, y + 20, z), (-w, y + 6, z), (0, y - 6, z), (w, y + 6, z), (w, y + 20, z)] for w, y, z in ((44, 164, 418), (40, 163, 486), (25, 164, 535), (26, 163, 590), (30, 160, 628), (18, 160, 646))], lambda j, i: ('Dark iron band', 'Dark iron shade')[i == 4], 'Dark iron shade'); g.done('Dark iron edge', 2)

# horns
A = [((256, 500, 366), 78, 74), ((350, 494, 366), 78, 74), ((446, 468, 376), 73, 70), ((536, 410, 384), 65, 62), ((598, 322, 374), 54, 52), ((622, 222, 338), 41, 40), ((610, 134, 278), 26, 25), ((584, 78, 214), 7, 7)]
h = S.part('Bull horn'); h.tube(A, lambda j, i: 'Horn root' if j < 2 else 'Horn tip' if j > 5 else ('Horn', 'Horn shade')[(i * 3 + j * 5) % 4 == 0], 'Horn tip', (0, 0, -1), 8); h.done()
w = S.part('Horn wrap'); w.tube([((366, 492, 367), 80, 76), ((376, 490, 368), 88, 84), ((408, 480, 371), 86, 82), ((418, 477, 372), 72, 69)], 'Hide', 'Hide shade', (0, 0, -1), 8); w.done('Hide edge', 2)
disc(S, 'Horn socket', (276, 499, 371), (1, -.1, .02), (0, 0, -1), [(108, -20), (108, 24), (96, 38), (90, 62), (72, 62)], ['Dark iron shade', 'Dark iron band', 'Dark iron band', 'Dark iron', 'Dark iron edge', 'Dark iron shade'], 10)
S.finish()
