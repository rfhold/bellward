"""P09 widow's ring: dark band; eight thin legs reach up and clasp a black stone."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/jewelry"))
from rings import *
from rare_kit import *

I = Rare('P09', "P09 Widow's ring")
iron, side, bore, lit = I.mat('Dark iron', (92, 82, 78), .8), I.mat('Dark iron edge', (68, 60, 58), .82), I.mat('Dark iron bore', (58, 52, 51), .85), I.mat('Dark iron rim', (116, 104, 97), .78)
leg, joint = I.mat('Leg', (84, 68, 58), .8), I.mat('Leg joint', (120, 98, 76), .8)
st = [I.mat('Black stone '+n, c, .6) for n, c in (('light', (84, 78, 84)), ('mid', (56, 51, 57)), ('deep', (38, 34, 39)))]
band(I, iron, side, bore, [(0, 3.5), (52, 3.0), (180, 2.4)], [(0, 12.4), (180, 12.2)], n=14, cham=.7, lit=lit)
S = I.part('Stone'); n = 10
rows = [(4.6, 3.8, 11.7), (6.0, 5.0, 13.0), (6.1, 5.1, 14.2), (5.0, 4.1, 15.9), (2.7, 2.2, 17.1)]
S.loft([ellipse(*r, n, (i % 2)*math.pi/n) for i, r in enumerate(rows)], lambda i, j: [st[2], st[1], st[1] if j % 3 else st[0], st[0] if j in (4, 5, 6) else st[1]][i], (st[2], st[0]))
for k in range(8):
    a = rad((28, 62, 118, 152, 208, 242, 298, 332)[k]); c, s = math.cos(a), math.sin(a); L = I.part(f'Leg {k+1}')
    P = [(4.6, 11.3, .72), (7.3, 12.2, .78), (8.1, 13.5, .92), (7.5, 14.9, .72), (6.6, 16.0, .86), (5.0, 16.7, .55)]
    tube(L, [(p*c, p*s*.84, z, r) for p, z, r in P], lambda i, j: joint if i in (1, 3) else leg, n=4, up=(-s, c, 0), tip=(3.5*c, 3.5*s*.84, 16.75))
I.save()
