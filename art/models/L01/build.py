"""L01 bronze greaves, full leg armor. Lower leg: thigh cuff, domed knee cop, ringed shin with flared ankle, closed double-collared calf plate."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/greaves'))
from pants import *
S = Scene('L01', .00046, 524, 278, 1.15)
M = S.mat('Bronze', (172, 119, 80)); BD = S.mat('Bronze band', (136, 90, 64), .76); ED = S.mat('Bronze light', (200, 146, 102), .64)
DK = S.mat('Bronze shade', (92, 58, 38), .85); IN = S.mat('Bronze lining', (84, 55, 37), .9)

W = curve((104,157),(250,161),(340,166),(385,155),(480,140),(600,123),(700,114),(800,110),(900,108))
K = curve((76,386),(155,379),(330,378),(480,388),(600,400),(750,412),(830,412))
R = curve((92,540),(140,568),(240,588),(345,610),(400,592),(460,575),(560,562),(700,554),(760,555),(830,566),(900,570))
CX = curve((90,126),(330,114),(440,103),(600,86),(800,72),(900,74))
DC = curve((90,92),(330,96),(440,80),(600,72),(800,60),(900,60))
rows = [(328,330,(-13,-14,-13)),(372,366,(-1,-1,-1)),(450,455,0),(600,605,0),(806,830,0),
        (817,842,(13,14,8)),(847,874,(15,16,11)),(935,943,(37,22,18)),(964,970,(24,11,12))]
shin(S, 'Shin', rows, W, K, R, CX, DC, M, BD, IN, DK, ED, p=2, cuff=5, lip=(13,22), hard=set(range(1,9)) - {2,3}, mats=None, plain={1,4,6,7})

n = 12; c = S.part('Knee cop', mirror=False); ang = [math.radians(360 * i / n) for i in range(n)]
def ring_(r, y, k=.0040, clip=170):
    return [(.94 * max(-clip, min(clip, r * math.sin(a))), y + k * (r * math.sin(a)) ** 2, 318 - r * math.cos(a)) for a in ang]
rings = [ring_(152,400), ring_(172,386,.0044,169), ring_(151,361), ring_(131,358), ring_(116,352), ring_(88,329), ring_(45,316)]
c.loop(rings, [DK, M, M, BD, M, M], rows=(0,2,3,4), lit=(1,))
for r, m in ((rings[0][::-1], IN), (rings[-1], M)): c.face(r, m, range(n))
c.done(ED, 2.4, dull=(DK, IN)); studs(S, 'Knee pivots', 150, 180, 500, 318, 23, M, None)

# calf: rounded, double-ridged collar and the ankle ring carried round
back = [(354,358,1),(359,363,8),(382,386,10),(389,393,5),(396,400,10),(420,424,11),(429,433,0),(620,630,0),(808,830,0),(818,842,1),(846,874,1),(918,943,1),(938,969,0)]
calf(S, rows, W, R, back, [(0,1),(.40,.92),(.80,.60)], [M,ED,BD,BD,M,BD,M,M,M,BD,M,BD], M, IN, DK, ED, p=2, hard={1,2,4,5,6,8,9,10,11}, plain={1,2,4,6,7,8,9,10})

# --- upper leg: rolled rims, rounded lames and round bosses ---
LP = S.mat('Bronze padding', (116, 84, 66), .9); LD = S.mat('Bronze padding inside', (72, 52, 41), .92); LQ = S.mat('Bronze padding quilt', (97, 71, 55), .9); mm(S)
arc = lambda A, amp, c=45, w=105: [amp * (1 - min(1, abs(a - c) / w) ** 2) for a in A]
a = SLEEVE; k = [0, 0, 0, 0, 0, -6, -16, -22, -18, -6]; j = lambda amp: [p + q for p, q in zip(arc(a, amp, 0), k)]
wrap(S, 'Cuisse', LEG, a, [(128, -5, TOP), (322, 0, j(8)), (327, slim(6), j(8)), (346, slim(7), j(8)), (398, -1, j(12))], [M, ED, BD, M], IN, DK, ED, hard={1,2,3}, keel={2}, dull={1,2,3}, ring=True)
a = [-26, 8, 44, 84, 126, 172, 218]; b = [44, 40, 20, 0, 12, 34, 46]
wrap(S, 'Tasset', LEG, a, [(44, -7, b), (100, 6, arc(a, 14)), (106, 12, arc(a, 14)), (178, 12, arc(a, 26)), (184, 18, arc(a, 26)), (200, 18, arc(a, 28))], [M, ED, M, ED, BD], IN, DK, ED, hard={1,2,3,4}, keel=(), dull={1,2,3,4})
v = [58, 40, 8, 0, 6, 26, 34, 26, 6, 0, 8, 40]
wrap(S, 'Fauld', HIP, RING, [(-20, 0, 0), (42, flare(5), v), (47, flare(10), v), (62, flare(10), v)], [M, ED, BD], IN, DK, ED, e=2.35, hard={1,2}, ring=True, dull={1,2})
wrap(S, 'Belt', HIP, RING, [(-58, 0, 0), (-53, 5, 0), (-41, 5, 0), (-36, 2, 0), (-24, 5, 0), (-12, 5, 0)], [ED, BD, M, ED, BD], IN, DK, ED, e=2.35, hard={1,2,3,4}, ring=True, dull={1,2,3})
p = at(LEG, 76, 88, 14); disc = lambda r, n=8: [(r * math.cos(math.tau * i / n), r * math.sin(math.tau * i / n)) for i in range(n)]
boss(S, 'Tasset boss', p, (-.31, -.95, 0), (0, 0, -1), disc(23), 3, .72, 5, BD, M, ED, apex=16)
boss(S, 'Belt badge', at(HIP, 0, -31, 13, 0, 2.35), (-1, 0, 0), (0, 0, -1), disc(26, 8), 5, .74, 5, BD, M, ED, apex=12)
finish(S, (LP, LD, LQ))
