"""K02 iron cuirass: rounded pectoral planes, recessed side panels and a plain pointed belt plate."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/cuirasses'))
from family import *
from arms import *
k = Kit('K02', ('Iron', (104, 99, 95), .74), ('Iron side', (93, 89, 85), .77), ('Iron band', (118, 113, 108), .7),
        ('Iron shade', (58, 55, 52), .86), ('Iron lining', (33, 31, 30), .9), ('Iron edge', (152, 146, 139), .62))
P = [(0,352),(55,363),(110,398),(156,458),(174,545),(158,632),(95,692),(0,708)]
N = k.neck(P, [203,196,174,134,92,72,78,85], [17,17,18,24,38,58,68,72])

# --- breastplate -----------------------------------------------------------------
# pectorals: upper break A, fullest line M and the curved lower edge E, all shaded as one rounded form per side
A = [(0,250,393),(50,257,389),(102,269,377),(155,288,354),(207,312,323)]
M = [(0,245,442),(45,245,458),(95,249,467),(145,260,466),(195,286,452),(240,328,428),(269,374,398)]
E = [(0,255,480),(45,263,514),(95,268,534),(145,275,538),(195,304,523),(240,350,489),(274,394,447),(304,434,405)]
e = [add(p, 0, 9 if i else 5, 6) for i, p in enumerate(E[:7])] + [E[7]]
H0, F1, F2, F3, F4, HB = (250,570,165), (258,480,210), (262,414,280), (290,410,360), (322,474,455), (306,580,500)
R = [(256,668,212), (260,712,282), (290,716,364), (322,682,455)]
G0, G1, G2 = (0,277,640), (158,314,652), (0,298,850)       # abdomen
S1, S2, S3 = (163,320,660), (246,436,646), (150,338,790)    # front plate edge over the side panel
s1, s2, s3 = (170,334,664), (240,448,651), (157,352,788)
S4 = (262,560,640); s4 = (254,560,646)
h = hoop(250, 300, 757, [850,825,795,775,770,775,795,820,840])
t = k.S.part('Breastplate'); m, s, d = k.main, k.side, k.shade; ALL = set(range(8))
t.face([N[0], N[1], A[1], A[0]], m, {0, 1, 2}); t.face([N[1], N[2], A[3], A[2], A[1]], m, ALL)
t.face([N[2], N[3], F1, F2, A[4], A[3]], m, ALL); t.face([N[3], N[4], H0, F1], m, ALL)
for i in range(4): t.face([A[i], A[i+1], M[i+1], M[i]], m, ALL if i else {0, 1, 2})
t.face([A[4], F2, M[5], M[4]], m, ALL); t.face([F2, F3, M[6], M[5]], m, ALL)
for i in range(6): t.face([M[i], M[i+1], E[i+1], E[i]], m, {0, 1, 3} if i else {0, 1})
t.face([M[6], F3, E[7], E[6]], m, {0, 1, 3}); t.strip(E, e, s)
G5 = (80,295,646)
t.face([e[0], e[1], e[2], G5, G0], m, {2, 3}); t.face([e[2], e[3], G1, G5], m, {1, 2, 3}); t.face([e[3], e[4], G1], m, {1, 2})
t.face([e[4], e[5], S2, S1, G1], s, {1, 3, 4}); t.face([e[5], e[6], e[7], F4, S2], s, {2, 3, 4}); t.face([G0, G5, G1, S1, S3, h[0]], m, {0, 1, 2})
t.face([F4, HB, S4, S2], s, {1, 3}); t.strip([S3, S1, S2, S4], [s3, s1, s2, s4], d)
t.face([s1, s2, h[3], h[2], s3], s, {1}); t.face([s2, s4, h[4], h[3]], s, {1, 3}); t.face([S3, s3, h[2], h[1], h[0]], s, {0, 1, 2, 3, 4})
R4 = R[3]; Y0, Y1, V, W0, W1 = (0,744,283), (140,738,283), (246,722,352), (0,742,473), (150,734,473)
S5, s5, U = (244,668,640), (237,660,646), (140,706,662)
t.face([N[4], N[5], R[0], H0], m, {0, 1, 3}); t.face([N[5], N[6], Y1, R[1], R[0]], m, {0, 1, 2, 4}); t.face([N[6], N[7], Y0, Y1], m, {0, 1})
t.face([Y1, V, R[2], R[1]], s, {1, 3}); t.face([Y0, Y1, V, W1, W0], m, {4}); t.face([V, R[2], R4, S5, U, W1], s, {0, 2})
t.face([HB, R4, S5, S4], s, {1, 3}); t.strip([S4, S5, U], [s4, s5, U], d); t.face([s4, s5, h[5], h[4]], s, {1, 3}); t.face([s5, U, h[6]], s, {2}); t.face([s5, h[6], h[5]], s, {0, 2})
t.face([W0, W1, U, h[6], h[7], h[8]], m, {3, 4, 5}); k.close(t, (0,YM,480), thick={U: 6, S5: 6, s5: 6})

# --- belt plate ------------------------------------------------------------------
top = [808,786,768,750,742,750,768,786,806]
k.lame('Belt plate', hoop(270,288,766,top,0,4), hoop(305,238,804,[930,898,872,852,846,852,872,898,922]), [18]*9, creases=(2, 3, 5, 6), proud=3, lip=14)
r = k.S.part('Belt rim'); q = [hoop(270,288,766,top,*v) for v in ((1,-3),(9,3),(11,16),(3,20),(1,-3))]
r.lathe(q, [k.rim, k.rim, k.shade, k.shade], rows=(0, 3, 4), lit=(1, 2), lit_ribs=(0,)); r.done(k.edge, 2, dull=k.dull)

# --- shoulders -------------------------------------------------------------------
k.folds2 = (2,)
k.pauldrons([((246,366,284),(312,392,322)), ((194,352,230),(372,452,250)), ((168,446,130),(424,515,190)), ((181,570,53),(430,570,168))],
            [((305,460,422),(385,460,404)), ((289,421,364),(420,484,372)), ((276,422,332),(442,512,338)), ((263,448,258),(434,535,290)), ((264,570,148),(426,570,256))],
            bulge=9, cap_rear=[((263,683,258),(434,605,290)), ((276,704,332),(442,628,338)), ((289,705,364),(420,656,372)), ((305,683,422),(385,680,404))])

# --- armored sleeves and skirt plate ------------------------------------------------
ar = Arms(k.S, k.main, k.side, k.rim, k.shade, k.lining, k.edge, (92, 82, 75), (57, 51, 46))
B = k.rim
ar.wrap('Upper arm plate', 'U', UP, WU, [(66, 1, TOP), (196, 3, 0), (199, 7, 0), (228, 7, 0)], [k.main, k.shade, B], hard=(2,), t=6)
ar.wrap('Elbow guard', 'F', FO, WE, [(-46, 3, 0), (-14, [4,11,15,16,15,11,4], 0), (14, [4,11,15,16,15,11,4], 0), (40, 3, 0)], [k.main, B, k.main], hard=(1, 2), t=6)
ar.wrap('Forearm plate', 'F', FO, WR, [(52, 6, [6,2,-6,-10,-12,-12,-10,-6,0,4]), (76, 6, 0), (79, 2, 0), (121, 2, 0)], [B, k.shade, k.main], ring=True, hard=(1,))
ar.wrap('Wrist plate', 'F', FO, WR, [(112, -1, 0), (180, 0, 0), (183, 4, 0), (207, 4, 0)], [k.side, k.shade, B], ring=True, hard=(2,), litends=False)
ar.wrap('Skirt plate', 'C', WAIST, SK, [(128, 0, dip(40)), (156, fore(5, 14), tilt(0)), (183, fore(4, 11), tilt(0)), (187, fore(8, 11), tilt(0)), (206, fore(8, 11), tilt(0))], [k.main, k.main, k.shade, B], ring=True, e=2.25, hard=(3,), t=6, gap=0, follow=True)
ar.finish()
