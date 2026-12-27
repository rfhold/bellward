"""K09 dragonscale cuirass: the shell of K04 in black hide under few large keeled scales, broad umber belly plates, three rows of scales on each shoulder."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/cuirasses'))
from cuir import *
from arms import *
from rare_scale import *
import random
rnd = random.Random(9)
S = Scene('K09', .00074, 559, 678)
M = S.mat('Scale black', (50, 51, 56), .74); LT = S.mat('Scale worn', (66, 66, 70), .72)
ED = S.mat('Scale edge', (88, 86, 86), .72); DK = S.mat('Scale shade', (30, 31, 35), .86)
MD = S.mat('Scale side', (40, 41, 46), .78); CH = S.mat('Scale rim', (94, 90, 88), .74); IN = S.mat('Hide lining', (40, 32, 27), .92)
BL = S.mat('Belly umber', (96, 68, 48), .78); BD = S.mat('Belly side', (80, 56, 40), .82); BE = S.mat('Belly edge', (122, 90, 64), .76)

# --- torso ---------------------------------------------------------------------
N = [(0,362,296),(62,385,283),(116,416,254),(154,490,220),(160,560,206),(142,645,193),(86,700,188),(0,716,186)]
B0, B1 = (0,255,497), (215,338,393); Bm = lerp(B0, B1, .5)
H0, F1, F2, F3, F4 = (214,556,250), (216,482,286), (232,430,358), (262,434,436), (277,466,492)
HB = (263,560,545)
R4, R3, R2, R1 = (277,645,492), (260,672,436), (230,672,358), (216,628,286)
G = [(236,378,455),(192,328,545),(142,318,640),(103,340,724),(92,362,770)]
C = [B0,(0,264,570),(0,288,655),(0,312,745),(0,328,808)]
FS = [F4,(251,478,545),(226,486,612),(204,492,692),(196,496,728)]
MS = [HB,(256,560,562),(233,562,618),(212,563,692),(203,563,724)]
KS = [R4,(252,652,545),(228,640,612),(203,622,692),(194,620,730)]
Y0, Y1, V = (0,742,355), (145,732,355), (214,704,430)
W0, W1 = (0,704,550), (138,694,550); Z0, Z1 = (0,694,690), (112,680,690); Q0, Q1 = (0,690,775), (104,676,748)
t = S.part('Torso')
t.face([N[0], N[1], Bm, B0], M, {0, 1}); t.face([N[1], N[2], B1, Bm], M, {0, 1, 3})
t.face([N[2], N[3], F1, F2, B1], M, {0, 1, 3, 4}); t.face([N[3], N[4], H0, F1], M, {0, 1, 3})
t.face([B1, F2, F3, G[0]], MD, {0, 2}, {3})
t.face([B0, Bm, B1, G[0], G[1], C[1]], MD, {4}, {2, 3}); t.face([C[1], G[1], G[2], C[2]], MD, {0, 2}, {1})
t.face([C[2], G[2], G[3], C[3]], MD, {0, 2}, {1}); t.face([C[3], G[3], G[4], C[4]], MD, {0}, {1})
t.face([G[0], F3, F4, FS[1], G[1]], MD, {0, 2, 3}, {4})
for i in range(1, 4): t.face([G[i], FS[i], FS[i+1], G[i+1]], MD, {0, 1, 2} if i < 3 else {0, 1}, {3})
t.face([F4, HB, MS[1], FS[1]], MD, {1, 2, 3}); t.face([HB, R4, KS[1], MS[1]], MD, {1, 2, 3})
for i in range(1, 4):
    s = {0, 1, 2, 3} if i < 3 else {0, 1, 3}
    t.face([FS[i], MS[i], MS[i+1], FS[i+1]], MD, s); t.face([MS[i], KS[i], KS[i+1], MS[i+1]], MD, s)
t.face([N[4], N[5], R1, H0], M, {0, 1, 3}); t.face([N[5], N[6], Y1, R2, R1], M, {0, 1, 2, 4})
t.face([N[6], N[7], Y0, Y1], M, {0, 1}, {2}); t.face([Y1, V, R3, R2], MD, {1, 3}, {0})
t.face([Y0, Y1, V, W1, W0], MD, {4}, {0, 1, 2, 3}); t.face([V, R3, R4, KS[1], W1], MD, {0, 1, 2, 3}, {4})
t.face([W0, W1, Z1, Z0], MD, {2, 3}, {0, 1}); t.face([Z0, Z1, Q1, Q0], MD, {0, 3}, {1})
t.face([W1, KS[1], KS[2]], MD, {0, 1, 2}); t.face([W1, KS[2], KS[3], Z1], MD, {0, 1, 2}, {3}); t.face([Z1, KS[3], KS[4], Q1], MD, {0, 1}, {3})
t.shell(10, IN, DK, axis=(0,540,500)); t.done(ED, 2.6, dull=(IN, DK))

# --- collar --------------------------------------------------------------------
P = [(0,352),(62,377),(119,421),(154,490),(164,560),(141,640),(85,692),(0,707)]
top = [(*p, z) for p, z in zip(P, (246,232,206,180,163,136,122,117))]
bot = [(x * 1.13, 535 + (y - 535) * 1.05, z) for (x, y), z in zip(P, (305,291,263,228,210,199,193,191))]
rin = [(x * .855, 535 + (y - 535) * .87, z) for (x, y), z in zip(P, (229,217,195,174,160,140,130,127))]
ibt = [(x * .94, 535 + (y - 535) * .92, z - 2) for (x, y, z) in bot]
c = S.part('Collar'); c.lathe([bot, top, rin, ibt, bot], [MD, CH, IN, DK], rows=(0, 3, 4), lit=(1, 2), lit_ribs=(0,)); c.done(ED, 2.2, dull=(IN, DK))

# --- belt plate ----------------------------------------------------------------
a = [(0,303),(60,322),(118,354),(170,414),(200,496),(209,562),(197,625),(157,672),(87,700),(0,714)]
b = [(0,270),(75,296),(150,352),(213,415),(253,498),(266,565),(252,635),(204,700),(112,740),(0,756)]
z0 = [785,751,719,700,692,690,693,704,733,768]; z1 = [950,907,868,843,829,823,829,843,880,934]
row = lambda f, d, dz=0: [(p[0] + (q[0] - p[0]) * f + (d * p[0] / 209), p[1] + (q[1] - p[1]) * f + d * (p[1] - 535) / 220, u + (w - u) * f + dz) for p, q, u, w in zip(a, b, z0, z1)]
R = [row(0, 0), row(.12, 9), row(.90, 6), row(1, 0), row(1, -8, 17)]
w = S.part('Belt plate'); w.lathe(R, [LT, M, CH, DK], rows=(), lit=(1, 2, 3), ribs=(3, 5, 7), lit_ribs=(0,))
w.shell(11, IN, DK, axis=(0,540,800)); w.done(ED, 2.6, dull=(IN, DK))

# --- scales and belly plates -------------------------------------------------------
at = around(S, [o for o in S.obs if o.name in ('Torso', 'Belt plate')], hem=820)
rows_ = [(334, 440, 29), (412, 522, 33), (496, 606, 33), (580, 692, 31), (668, 786, 31), (762, 874, 32), (850, 930, 33)]
BM = (BL, BD, BE, DK)
B = [lay(at, [([-w, -w * .5, 0, w * .5, w], [v0, v0 + (v1 - v0) * .7, v1])], [6, 18, 22], 12, BM, 3, 12) for v0, v1, w in rows_]; assert all(B)
miss, K_ = [], []; R_ = [(322, 484), (424, 598), (538, 710), (650, 812), (764, 920)]; N = 8; st = 360 / N
for n, (v0, v1) in enumerate(R_):
    for i in range(N):
        q = ((i + .5 * (1 - n % 2)) * st + 180) % 360 - 180 + rnd.uniform(-1, 1); a = abs(q); sg = math.copysign(1, q)
        if a < 40 and n % 2 == 0 or a < 5: continue
        h = 1 + rnd.uniform(-.04, .04); d = -40 if n > 2 and 60 < a < 130 else 0; vs = [v0 + d, v0 + d + (v1 - v0) * .6 * h, v0 + d + (v1 - v0) * h]
        out = -1 if a < 90 else 1; c0 = max(a, 53); tries = []
        for sh in (0, 5, 10, 15, 20, 25):
            for wf in (.485, .42, .36):
                c, w = c0 + out * sh, st * wf
                if c - w > 29: tries.append(([sg * c - w, sg * c, sg * c + w], vs))
        r = lay(at, tries, [2 + 2 * (n % 2), 20, 17], 9, (LT if rnd.random() < .4 else M, MD, CH, DK), 12, 58)
        K_.append(r) if r else miss.append((n, round(q)))
print('PART belly groups', groups(S, 'Belly plates', B), 'scale groups', groups(S, 'Scales', K_), 'scales', len(K_), 'missed', miss)

# --- armored sleeves and skirt plate ------------------------------------------------
ar = Arms(S, M, MD, LT, DK, IN, ED, (62, 50, 42), (38, 31, 27), shift=(0, -.008, 0))
V = [-12, -8, -3, 6, 18, 18, 6, -3, -8, -12]
ar.wrap('Upper arm plate', 'U', UP, WU, [(66, 0, TOP), (150, 3, V), (153, 0, V), (214, 5, V)], [M, DK, M], hard=(1,), dull=(2,), keel=())
ar.wrap('Elbow guard', 'F', FO, WE, [(-52, [2,6,12,22,16,6,2], [16,6,-4,-18,-8,4,14]), (-8, [2,9,14,17,14,9,2], 0), (40, 1, [-10,-4,4,14,6,-2,-10])], [M, MD], hard=(1,), keel=(3,))
ar.wrap('Forearm plate', 'F', FO, WR, [(54, 5, [6,2,-6,-10,-12,-12,-10,-6,0,4]), (64, 2, [6,2,-6,-10,-12,-12,-10,-6,0,4]), (121, 1, 0)], [CH, M], ring=True, hard=(1,), keel=(3,))
ar.wrap('Wrist plate', 'F', FO, WR, [(112, -2, 0), (207, 5, [-8,0,6,12,8,2,-2,-6,-8,-10])], [MD], ring=True)
ar.band(178, 145, 95, 86, 18, 74)
ar.wrap('Skirt plate', 'C', WAIST, SK, [(140, 0, dip(72)), (194, 1, tilt(0)), (206, 5, tilt(0))], [M, CH], ring=True, e=2.25, hard=(1,), t=6, gap=0)
p = S.part('Pauldron cap', mirror=False); cap = dome(80, 98, 86, 52, 0, 0, 2, 6); U_ = range(-75, 256, 30); V_ = (.12, .5, .85, 1.3)
out, inn = [[cap(u, v, 0) for u in U_] for v in V_], [[cap(u, v, -5) for u in U_] for v in V_]; n = len(U_)
for G_, m in ((out, MD), (inn, IN)):
    for a, b in zip(G_, G_[1:]):
        for i in range(n - 1): p.face([a[i], a[i+1], b[i+1]], m); p.face([a[i], b[i+1], b[i]], m)
for j in (0, -1):
    for i in range(n - 1): p.face([out[j][i], out[j][i+1], inn[j][i+1], inn[j][i]], DK)
for i in (0, -1):
    for j in range(3): p.face([out[j][i], out[j+1][i], inn[j+1][i], inn[j][i]], DK)
ob = p.done(); S.obs.remove(ob); ar.limb.append((ob, 'U'))
for r, (v0, v1, us, w) in enumerate(((.95, 2.1, (-30, 30, 90, 150, 210), 29), (.5, 1.5, (0, 60, 120, 180), 29.5), (.1, .98, (15, 90, 165), 36)), 1):
    p = S.part(f'Pauldron scales {r}', mirror=False)
    for i, u in enumerate(us): tile(p, cap, [u - w, u, u + w], [v0, v0 + (v1 - v0) * .6, v1], [2, 13, 12], 7, (LT if (i + r) % 3 == 0 else M, MD, CH, DK), 8, .32)
    ob = p.done(); S.obs.remove(ob); ar.limb.append((ob, 'U'))
ar.finish()
