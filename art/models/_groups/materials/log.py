"""U05 log. Views 0 and 1: length 920, diameter 450, wood face radius 208, growth rings at 158, 103 and 50."""
from forge import *
I = Item('U05')
bark, dark, lite = I.mat('Bark', (124, 86, 64), .95), I.mat('Bark crack', (88, 58, 43), .95), I.mat('Bark ridge', (142, 98, 74), .95)
wood, ring, lip = I.mat('Cut wood', (220, 184, 138), .9), I.mat('Growth ring', (184, 149, 107), .9), I.mat('Bark lip', (92, 62, 49), .95)
N = 18; S = [-460, -438, -395, -215, -40, 150, 330, 395, 438, 460]
P = I.part('Log')
wob = lambda j, k=0: math.sin(j*2.4 + k*1.7)*.6 + math.sin(j*4.1 + k)*.4
def ang(j, i): return math.tau*(j + .5)/N + (.045*wob(j, i) if 2 <= i <= 7 else 0)
CR = {1: (2, 5), 4: (4, 7), 6: (3, 6), 8: (2, 4), 11: (4, 7), 13: (2, 6), 16: (3, 7)}   # tapered cracks: panel edge -> stations
COL = [(j, h) for j in range(N) for h in ((0, 1) if j in CR else (0,))]
R, ends = [], []
for i, x in enumerate(S):
    r = {0: 208, 9: 208, 1: 217, 8: 217}.get(i, 225); row = []
    for j, h in COL:
        w = .05*(j in CR and CR[j][0] < i < CR[j][1]); q = r + (3.5*wob(j, i) if 2 <= i <= 7 else 0) - (5 if w else 0)
        if h and not w: row.append(row[-1]); continue
        a = ang(j, i) + (h-.5)*2*w*(1 if j in CR else 0); row.append(P.v((x, q*math.cos(a), q*math.sin(a))))
    R.append(row)
nxt = [COL[c][0] in CR and COL[c][1] == 0 for c in range(len(COL))]
P.loft(R, lambda i, j: lip if i in (0, 8) else dark if nxt[j] else lite if COL[j][0] in (3, 7, 12) else bark)
R = [[v for v, (j, h) in zip(row, COL) if not h] for row in R]
for s, L in ((-1, R[0]), (1, R[-1])):
    loops = [L]
    for r in (163, 152, 108, 97, 55, 44):
        ox = 5*(1 - r/208)
        loops.append([P.v((s*460, ox*2 + r*(1 + .02*wob(j))*math.cos(math.tau*(j+.5)/N), ox + r*(1 + .02*wob(j))*math.sin(math.tau*(j+.5)/N))) for j in range(N)])
    P.loft(loops, lambda i, j: ring if i % 2 else wood, (None, wood))
I.save('Log', .60, 0)
