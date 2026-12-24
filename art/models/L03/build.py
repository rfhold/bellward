"""L03 steel greaves, full leg armor. Lower leg: rimmed thigh plate that sweeps up on the inner side, V knee chevron, ringed flared shin.
Built as the left leg; the concept views show the right one."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/greaves'))
from pants import *
S = Scene('L03', .00046, 524, 262, 1.13)
M = S.mat('Steel', (164, 163, 163), .68); BD = S.mat('Steel band', (152, 151, 151), .7); ED = S.mat('Steel edge', (198, 196, 194), .58)
SK = S.mat('Steel skirt', (126, 125, 126), .76); DK = S.mat('Steel shade', (78, 77, 79), .84); IN = S.mat('Steel lining', (62, 63, 68), .9)

W = curve((340,162),(440,146),(600,126),(720,114),(850,106),(900,106))
K = curve((400,366),(525,391),(700,406),(814,412))
R = curve((262,590),(440,585),(600,570),(740,556),(850,550),(900,558),(940,572))
CX = curve((400,110),(600,84),(820,66),(900,68)); DC = curve((400,80),(600,66),(820,54),(960,54))
rows = [(396,300,(-10,-12,-8)),(470,440,0),(600,590,0),(720,730,0),(816,848,(12,4,0)),(836,868,(27,12,8)),(856,886,(29,8,5)),(940,943,(46,22,14)),(969,970,(36,11,2))]
shin(S, 'Shin', rows, W, K, R, CX, DC, M, SK, IN, DK, ED, p=1.9, lip=(13,26), hard={4,5,6,7}, mats=[M]*4 + [BD, SK, M, SK])

v = S.part('Knee chevron')
a = [(0,362,340),(60,398,326),(110,440,302),(152,526,268)]; b = [(0,377,504),(60,410,456),(110,438,418),(158,512,350)]
d = [(0,393,526),(58,427,474),(107,455,434),(152,524,364)]; e = [(0,382,342),(56,418,328),(103,462,304),(141,540,270)]
for i in range(3):
    f = {1} if i == 0 else {3} if i == 2 else {1,3}
    v.face([a[i],b[i],b[i+1],a[i+1]], BD, {2} if i == 0 else {0,2} if i == 1 else {0}); v.face([b[i],d[i],d[i+1],b[i+1]], SK, {2,0} - ({0} if i == 0 else set()))
    v.face([a[i],a[i+1],e[i+1],e[i]], DK, {1,3}); v.face([e[i],e[i+1],d[i+1],d[i]], IN, {1,3})
v.face([a[3],b[3],d[3],e[3]], BD); v.done(ED, 2.2, dull=(DK, IN))

# calf: tall collar dipping to a shallow point, sharp keel, arched ankle
back = [(334,338,3),(341,345,10),(424,390,16),(441,404,0),(510,490,0),(620,610,0),(730,740,0),(806,848,0),(824,868,0),(842,886,0),(898,943,1),(914,969,0)]
calf(S, rows, W, R, back, [(0,1),(.52,.80),(.92,.40)], [M,M,SK,M,M,M,M,BD,SK,M,SK], M, IN, DK, ED, p=1.2, hard={1,2,3,7,8,9,10})

# --- upper leg: large rimmed thigh plate carried up from the knee, V edges like the cuirass lames ---
LP = S.mat('Steel padding', (99, 102, 111), .9); LD = S.mat('Steel padding inside', (61, 63, 69), .92); LQ = S.mat('Steel padding quilt', (83, 86, 93), .9)
S.z0 = 262 + THIGH / .46  # the thigh plate is drawn in shin pixels but hangs from the hip joint
Kt = curve((-330,262),(-130,304),(68,350),(200,362),(330,340),(376,340)); Rt = curve((-330,632),(-130,612),(88,592),(200,584),(330,566)); Wt = curve((-330,192),(-130,178),(68,160),(200,172),(314,186),(376,186))
def on(x, z, out=0):
    q = min(1, abs(x) / Wt(z)); g = Kt(z) - 22 + (Rt(z) - Kt(z)) * (.05 * q + .95 * q ** 3.3)
    return (x + math.copysign(out * q, x) if x else 0, g - out * (1 - q * .7), z)
O = [(0,-322),(150,-322),(190,-300),(176,-110),(166,80),(184,296),(95,330),(0,356),(-95,314),(-172,246),(-158,90),(-146,-110),(-132,-322)]
P = [(0,-286),(132,-286),(162,-268),(150,-110),(140,80),(160,268),(84,288),(0,306),(-104,258),(-130,212),(-130,90),(-120,-110),(-108,-286)]
Q = [(0,-274),(124,-274),(150,-258),(139,-110),(129,80),(148,256),(80,276),(0,293),(-98,248),(-120,204),(-119,90),(-109,-110),(-98,-274)]
t = S.part('Thigh plate', mirror=False); n = len(O); o = [on(*c) for c in O]; p = [on(*c) for c in P]; q = [on(*c, -9) for c in Q]
low = {5: .55, 6: 1, 7: 1, 8: .9, 9: .4}; i2 = []; sm = (1, 3, 4, 6, 8, 9, 10, 11)
for k, (x, z) in enumerate(O):
    y = on(x, z)[1]; s = min(1, abs(x) / Wt(z)); h = low.get(k, 0); i2.append((x * (.90 if s > .85 else .94), y + 17 * (1 - s) + 12 * h * (1 - s) + 2, z + 22 * h))
for k in range(n):
    m = (k + 1) % n; r = {a for a, c in ((0, k), (2, m)) if c in sm}
    t.face([o[k], p[k], p[m], o[m]], M, r); t.face([p[k], q[k], q[m], p[m]], BD, r); t.face([o[k], o[m], i2[m], i2[k]], SK if 5 <= k <= 8 else M, {a for a, c in ((3, k), (1, m)) if c in sm})
c = [on(0, z, -9) for z in (-110, 80, 230)]
for f, s in (([q[0],c[0],q[3],q[2],q[1]],{1}),([c[0],c[1],q[4],q[3]],{1,3}),([c[1],c[2],q[5],q[4]],{1,3}),([c[2],q[7],q[6],q[5]],{3}),([c[2],q[9],q[8],q[7]],{0}),([c[1],q[10],q[9],c[2]],{0,2}),([c[0],q[11],q[10],c[1]],{0,2}),([q[0],q[12],q[11],c[0]],{2})): t.face(f, M, s)
d = [(0, a[1] + 15, a[2]) for a in c]
for f in ([i2[0],i2[1],i2[2],i2[3],d[0]],[d[0],i2[3],i2[4],d[1]],[d[1],i2[4],i2[5],d[2]],[d[2],i2[5],i2[6],i2[7]],[d[2],i2[7],i2[8],i2[9]],[d[1],d[2],i2[9],i2[10]],[d[0],d[1],i2[10],i2[11]],[i2[0],d[0],i2[11],i2[12]]): t.face(f, IN, range(5))
t.done(ED, 2.2, dull=(DK, IN)); mm(S)
vee = lambda A, amp, c, w: [amp * max(0, 1 - abs(a - c) / w) for a in A]
a = [104, 146, 188, 228, 264, 296]; k = [0, -14, -20, -16, -6, 0]; top = [0, 0, 2, 16, 40, 40]
wrap(S, 'Rear cuisse', LEG, a, [(130, -5, top), (356, -1, k), (361, [5, 5, 5, 3, 1, 0], k), (380, [5, 5, 5, 3, 1, 0], k)], [M, ED, BD], IN, DK, ED, hard={1,2}, keel=(), dull={1,2})
a = [-26, 8, 44, 84, 126, 172, 218]; b = [44, 40, 20, 0, 12, 34, 46]; v = vee(a, 24, 44, 100)
fr = lambda o: [o + d for d in (8, 18, 12, 0, 0, 0, 0)]  # stands clear of the thigh plate's keel
wrap(S, 'Tasset', LEG, a, [(44, -7, b), (98, fr(7), v), (104, fr(13), v), (158, fr(13), v), (164, fr(19), v), (180, fr(19), v)], [M, ED, M, ED, BD], IN, DK, ED, hard={1,2,3,4}, keel=(), dull={1,2,3,4})
v = [52, 26, 4, 0, 4, 16, 28, 16, 4, 0, 4, 26]
wrap(S, 'Fauld', HIP, RING, [(-20, -5, 0), (44, flare(4), v), (49, flare(10), v), (64, flare(10), v)], [M, ED, BD], IN, DK, ED, e=2.35, hard={1,2}, ring=True, keel={0,6}, dull={1,2})
v = [8, 3, 0, 0, 0, 2, 6, 2, 0, 0, 0, 3]
wrap(S, 'Belt', HIP, RING, [(-46, -1, 0), (-41, 3, 0), (-16, 3, v), (-9, 0, v)], [ED, M, SK], IN, DK, ED, e=2.35, hard={1,2}, ring=True, keel={0,6}, dull={1}, t=5, gap=2)
boss(S, 'Belt badge', at(HIP, 0, -18, 9, 0, 2.35), (-1, 0, 0), (0, 0, -1), [(-28,-18),(28,-18),(28,8),(0,32),(-28,8)], 3, .80, 3, BD, M, ED)
finish(S, (LP, LD, LQ))
