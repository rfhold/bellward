"""L04 mithril greaves, full leg armor. Lower leg: keeled shin plate with ankle flare, separate diamond knee cop, closed calf plate."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/greaves'))
from pants import *
S = Scene('L04', .00046, 530, 225, 1.16)
M = S.mat('Mithril', (166, 182, 160), .7); ED = S.mat('Mithril edge', (214, 224, 210), .6); DK = S.mat('Mithril shade', (106, 124, 104), .82)
SD = S.mat('Mithril side', (140, 158, 136), .76); IN = S.mat('Mithril lining', (86, 104, 92), .88)

W = curve((275,180),(340,171),(400,160),(500,141),(600,123),(700,114),(780,108),(870,108))
K = curve((380,391),(425,392),(520,408),(640,421),(760,424),(830,421))
R = curve((275,578),(300,577),(360,563),(440,549),(560,543),(660,548),(760,562),(870,582))
CX = curve((300,120),(400,108),(500,88),(600,74),(700,63),(800,60),(900,62))
DC = curve((300,56),(352,50),(440,27),(600,24),(900,26))
rows = [(388,268,(-4,-6,0)),(440,330,(-1,-1,0)),(520,430,0),(600,540,0),(690,660,0),(770,780,(10,3,0)),(818,866,(20,5,0)),(822,872,(27,11,0)),(898,958,(42,18,20)),(916,969,(33,9,12))]
shin(S, 'Shin', rows, W, K, R, CX, DC, M, SD, IN, DK, ED, p=1.75, cuff=7, lip=(13, 20))

c = S.part('Knee cop')
T, k1, k2, k3, B = (0,428,70),(0,385,118),(0,349,190),(0,345,300),(0,345,405)
m1, p1, p2, mB, C = (88,456,124),(92,413,185),(94,398,240),(93,406,304),(186,527,208)
T2, m1b, C2, C3, B2, mB2 = (0,443,52),(94,478,112),(198,552,202),(198,572,268),(0,374,431),(98,412,353)
I0, Im, I2, I3, B3, mB3 = (0,382,158),(90,430,204),(176,566,206),(174,578,262),(0,390,426),(92,428,346)
qB, qB2, qB3 = (145,458,252),(150,470,309),(140,490,302)
for f, s in (([T,k1,m1],{1}),([k1,k2,p1,m1],{1,2,3}),([k2,k3,p2,p1],{1,2,3}),([k3,B,mB,p2],{2,3}),([m1,p1,C],{0,1}),([p1,p2,C],{0,1,2}),([p2,mB,qB,C],{0,3})): c.face(f, M, s)
c.face([T,m1,m1b,T2], M, {1}); c.face([m1,C,C2,m1b], M, {3})
c.face([B,B2,mB2,mB], SD, {2}); c.face([mB,mB2,qB2,qB], SD, {0,2}); c.face([qB,qB2,C3,C], SD, {0}); c.face([C,C3,C2], SD, {0})
c.face([T2,m1b,Im,I0], M, {1}); c.face([m1b,C2,I2,Im], M, {3,2}); c.face([Im,I2,I3], M, {0}); c.face([C2,C3,I3,I2], M)
c.face([B2,B3,mB3,mB2], DK, {2}); c.face([mB2,mB3,qB3,qB2], DK, {0,2}); c.face([qB2,qB3,I3,C3], DK, {0})
c.face([I0,Im,mB3,B3], IN, {1}); c.face([Im,I3,qB3], IN, {1,2}); c.face([Im,qB3,mB3], IN, {0,2})
c.done(ED, 2.6, dull=(DK, IN))

# calf: slim collar with a soft dip, full calf, flared ankle arch
back = [(308,290,3),(315,297,8),(386,356,14),(400,369,0),(470,450,0),(570,560,0),(680,680,0),(780,800,0),(814,866,0),(819,872,1),(880,958,1),(894,969,0)]
calf(S, rows, W, R, back, [(0,1),(.48,.84),(.86,.48)], [M,M,SD,M,M,M,M,M,M,M,SD], M, IN, DK, ED, p=1.5, hard={1,2,3,8,9,10}, depth=1.03)

# --- upper leg: centre creases and pointed diamond edges ---
LP = S.mat('Mithril padding', (90, 104, 99), .9); LD = S.mat('Mithril padding inside', (56, 64, 61), .92); LQ = S.mat('Mithril padding quilt', (76, 87, 83), .9); mm(S)
vee = lambda A, amp, c, w: [amp * max(0, 1 - abs(a - c) / w) for a in A]
a = SLEEVE; k = [0, 0, 0, 0, 0, 0, -2, -4, -2, 0]; j = lambda amp: [p + q for p, q in zip(vee(a, amp, 0, 110), k)]
wrap(S, 'Cuisse', LEG, a, [(128, -5, TOP), (270, 0, j(58)), (276, slim(6), j(58)), (296, slim(7), j(60)), (302, 0, j(60)), (372, -1, j(40))], [M, ED, M, SD, M], IN, DK, ED, hard={1,2,3,4}, keel={2}, dull={1,2,4}, ring=True)
a = [-26, 8, 44, 84, 126, 172, 218]; b = [44, 40, 20, 0, 12, 34, 46]; v = vee(a, 52, 44, 100)
wrap(S, 'Tasset', LEG, a, [(44, -7, b), (142, 8, v), (148, 14, v), (168, 15, v)], [M, ED, M], IN, DK, ED, hard={1,2}, keel={2}, dull={1,2})
v = [84, 42, 6, 0, 4, 22, 44, 22, 4, 0, 6, 42]
wrap(S, 'Fauld', HIP, RING, [(-20, 0, 0), (40, flare(4), v), (45, flare(9), v), (62, flare(9), v)], [M, ED, M], IN, DK, ED, e=2.35, hard={1,2}, ring=True, keel={0,6}, dull={1,2})
v = [12, 4, 0, 0, 0, 3, 8, 3, 0, 0, 0, 4]
wrap(S, 'Belt', HIP, RING, [(-58, 0, 0), (-53, 5, 0), (-18, 7, v), (-12, 1, v)], [ED, M, SD], IN, DK, ED, e=2.35, hard={1,2}, ring=True, keel={0,6}, dull={1})
boss(S, 'Belt badge', at(HIP, 0, -31, 15, 0, 2.35), (-1, 0, 0), (0, 0, -1), [(-30,0),(0,-38),(30,0),(0,38)], 4, .86, 3, SD, M, ED, apex=12)
finish(S, (LP, LD, LQ))
