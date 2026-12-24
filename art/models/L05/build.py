"""L05 adamant greaves, full leg armor. Lower leg: faceted shin with ankle band, separate pyramid knee cop, closed faceted calf plate with a deep V collar."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/greaves'))
from pants import *
S = Scene('L05', .00046, 485, 235, 1.13)
M = S.mat('Adamant', (108, 78, 112), .72); HI = S.mat('Adamant band', (136, 97, 139), .7); ED = S.mat('Adamant edge', (170, 127, 172), .6)
SD = S.mat('Adamant side', (92, 66, 97), .78); DK = S.mat('Adamant shade', (60, 44, 64), .84); IN = S.mat('Adamant lining', (62, 47, 66), .88)

W = curve((330,180),(420,165),(520,146),(620,129),(720,118),(775,115),(850,126),(960,128))
K = curve((400,330),(480,327),(560,343),(640,354),(740,361),(800,362))
R = curve((330,538),(400,520),(480,509),(580,499),(680,496),(770,498),(850,510),(960,512))
CX = curve((330,140),(480,120),(620,92),(760,83),(850,92),(960,96))
DC = curve((330,104),(400,88),(480,62),(600,46),(760,41),(950,58))
rows = [(396,288,(-7,-9,0)),(456,366,0),(550,480,0),(630,580,0),(715,690,0),(792,848,0),(796,854,(8,14,4)),(890,957,(31,24,4)),(922,969,(14,12,-6))]
shin(S, 'Shin', rows, W, K, R, CX, DC, M, DK, IN, DK, ED, p=1.0, cuff=6, lip=(14, 24), cuffmat=HI, stepmat=HI, bow=.5)

c = S.part('Knee cop')
T, Tb, N, B, Q, U1, U2 = (0,424,52),(0,446,60),(0,305,215),(0,313,470),(160,430,284),(170,572,188),(202,606,214)
L1, V2 = (188,488,308),(210,606,304); B2, Q2, L2, V3 = (0,323,482),(146,438,322),(176,494,341),(198,602,325)
I0, Im, I1 = (0,352,176),(88,426,212),(154,580,258); B3, Q3, L3 = (0,337,474),(134,450,314),(164,502,332)
c.face([T,N,Q,U1], HI); c.face([N,B,Q], M); c.face([Q,L1,U1], SD, {1}); c.face([L1,V2,U1], SD, {1,2}); c.face([V2,U2,U1], SD, {2}, {1})
c.face([B,B2,Q2,Q], DK); c.face([Q,Q2,L2,L1], DK, {2}); c.face([L1,L2,V3,V2], DK, {0})
c.face([T,U1,Tb], SD, {1}); c.face([Tb,Im,I0], SD, {0}); c.face([Tb,U1,Im], SD, {0,1,2}); c.face([U1,U2,I1,Im], SD, {3}, {0}); c.face([U2,V2,V3,I1], SD)
c.face([B2,B3,Q3,Q2], DK, {2}); c.face([Q2,Q3,L3,L2], DK, {0,2}); c.face([L2,L3,I1,V3], DK, {0})
c.face([I0,Im,Q3,B3], IN, {1}); c.face([Im,I1,L3,Q3], IN, {3})
c.done(ED, 2.6, dull=(DK, IN))

# calf: deep V collar and angular ankle band, two broad planes to the keel
back = [(362,336,3),(371,344,10),(464,398,19),(482,413,0),(560,520,0),(660,640,0),(740,760,0),(790,848,0),(795,854,1),(870,957,1),(886,969,0)]
calf(S, rows, W, R, back, [(0,1),(.62,.73),(.97,.34)], [HI,HI,DK,M,M,M,M,HI,HI,DK], M, IN, DK, ED, p=1.0, hard={1,2,3,7,8,9})

# --- upper leg: sharp facets, deep V bands, angular lames ---
LP = S.mat('Adamant padding', (98, 84, 107), .9); LD = S.mat('Adamant padding inside', (61, 52, 66), .92); LQ = S.mat('Adamant padding quilt', (82, 71, 90), .9); mm(S)
vee = lambda A, amp, c, w: [amp * max(0, 1 - abs(a - c) / w) for a in A]
a = [-60, -24, 0, 26, 62, 106, 150, 190, 228, 264]; k = [0, 0, 0, 0, 0, 0, -4, -8, -4, 0]; j = lambda amp: [p + q for p, q in zip(vee(a, amp, 0, 100), k)]
wrap(S, 'Cuisse', LEG, a, [(128, -5, TOP), (250, slim(4), j(74)), (256, slim(10), j(74)), (292, slim(12), j(78)), (299, slim(3), j(78)), (380, slim(1), j(34))], [M, HI, HI, DK, M], IN, DK, ED, hard={1,2,3,4}, keel={2,4}, ring=True)
a = [-22, 18, 60, 108, 162, 214]; b = [14, 24, 22, 14, 22, 18]; u, v = vee(a, 44, 60, 90), vee(a, 58, 60, 90)
wrap(S, 'Tasset', LEG, a, [(44, -7, b), (98, 3, u), (106, -1, u), (140, 13, v), (148, 6, v)], [HI, DK, M, DK], IN, DK, ED, hard={1,2,3}, keel={2,3})
v = [96, 46, 4, 0, 4, 26, 56, 26, 4, 0, 4, 46]
wrap(S, 'Fauld', HIP, RING, [(-20, -5, 0), (56, flare(12), v), (64, flare(4), v)], [M, DK], IN, DK, ED, e=2.35, hard={1}, ring=True, keel={0,3,6,9})
v = [18, 7, 0, 0, 0, 5, 12, 5, 0, 0, 0, 7]
wrap(S, 'Belt', HIP, RING, [(-44, -2, 0), (-39, 1, 0), (-18, 4, v), (-11, 1, v)], [HI, HI, DK], IN, DK, ED, e=2.35, hard={1,2}, ring=True, keel={0,1,6,11}, t=5, gap=2)
boss(S, 'Belt badge', at(HIP, 0, -16, 10, 0, 2.35), (-1, 0, 0), (0, 0, -1), [(-24,8),(0,-34),(24,8),(0,50)], 4, .84, 3, DK, HI, ED, apex=13)
finish(S, (LP, LD, LQ))
