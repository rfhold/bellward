"""L02 iron greaves, full leg armor. Lower leg: plain thigh cuff, shield-shaped knee band, ringed shin with flared ankle, closed calf plate with a broad cuff."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/greaves'))
from pants import *
S = Scene('L02', .00046, 524, 262, 1.15)
M = S.mat('Iron', (104, 99, 95), .74); BD = S.mat('Iron band', (120, 115, 110), .7); ED = S.mat('Iron edge', (138, 132, 126), .62)
SK = S.mat('Iron skirt', (86, 82, 78), .78); DK = S.mat('Iron shade', (58, 55, 52), .86); IN = S.mat('Iron lining', (48, 46, 44), .9)

W = curve((104,176),(215,181),(240,174),(380,167),(410,152),(480,140),(600,122),(720,110),(790,106),(880,110))
K = curve((74,368),(190,342),(226,362),(405,352),(440,386),(600,398),(720,410),(805,417),(880,415))
R = curve((104,634),(205,618),(235,584),(330,570),(480,556),(580,547),(680,550),(760,565),(830,585),(940,622))
CX = curve((90,142),(230,144),(340,138),(400,96),(480,86),(600,74),(800,60),(900,66))
DC = curve((90,86),(230,94),(340,92),(440,60),(600,56),(800,48),(900,54))

# knee band: raised shield face over a wrapped lower band
c = S.part('Knee band')
A = [(0,360,214),(62,384,216),(142,458,224),(170,534,232),(158,570,234)]
G = [(0,355,310),(60,378,310),(138,450,318),(169,528,326),(157,566,328)]
H = [(0,352,392),(50,366,388),(100,404,362)]
Lb = [(0,356,410),(56,372,404),(112,420,400),(163,520,384),(152,558,384)]
U = [(0,387,440),(54,402,436),(102,436,428),(151,520,404),(140,552,402)]
IA = [(0,378,216),(56,400,218),(130,468,226),(156,536,234),(150,562,236)]
IU = [(0,398,436),(50,414,432),(94,446,424),(140,520,402),(136,546,400)]
IG = [(0,376,315),(55,398,315),(127,462,322),(155,532,328),(147,560,329)]
# front shield
c.face([A[0],G[0],G[1],A[1]], BD, {1,2}); c.face([A[1],G[1],G[2],A[2]], BD, {0,1})
c.face([G[0],H[0],H[1],G[1]], BD, {2,3}); c.face([G[1],H[1],H[2],G[2]], BD, {0,3})
# side and lower bevel of the shield
c.face([A[2],G[2],G[3],A[3]], M, {1}); c.face([G[2],H[2],Lb[2],Lb[3],G[3]], M, {1,4}); c.face([H[2],H[1],Lb[1],Lb[2]], M, {3,1}); c.face([H[1],H[0],Lb[0],Lb[1]], M, {1}, {2})
c.face([A[3],G[3],G[4],A[4]], M, {1}); c.face([G[3],Lb[3],Lb[4],G[4]], M, {3})
for i in range(4):
    c.face([Lb[i],U[i],U[i+1],Lb[i+1]], SK, {0,2} if 0 < i < 3 else {2} if i == 0 else {0}); c.face([U[i],IU[i],IU[i+1],U[i+1]], DK, {0,2})
    c.face([A[i],A[i+1],IA[i+1],IA[i]], DK, {1,3}); c.face([IA[i],IA[i+1],IG[i+1],IG[i]], IN, {0,1,2,3}); c.face([IG[i],IG[i+1],IU[i+1],IU[i]], IN, {0,1,2,3})
c.face([A[4],G[4],IG[4],IA[4]], M, {1}); c.face([G[4],Lb[4],U[4],IU[4],IG[4]], M, {4})
c.done(ED, 2.2, dull=(DK, IN))

rows = [(400,360,(-10,-12,-4)),(440,410,(-2,-3,0)),(560,555,0),(720,722,0),(806,820,(12,4,0)),(832,846,(27,10,2)),(856,868,(28,4,2)),(943,945,(47,26,6)),(969,970,(36,14,-6))]
shin(S, 'Shin', rows, W, K, R, CX, DC, M, SK, IN, DK, ED, p=2, lip=(13,26), hard={4,5,6,7}, plain={4,6}, mats=[M]*4 + [BD, SK, M, SK])
# calf: broad plain cuff with straight edges, flat facets below
back = [(328,332,4),(334,338,11),(410,408,13),(421,419,0),(560,565,0),(720,730,0),(800,820,0),(822,846,0),(842,868,0),(914,945,1),(932,969,0)]
calf(S, rows, W, R, back, [(0,1),(.44,.90),(.84,.52)], [BD,BD,SK,M,M,M,BD,SK,M,SK], M, IN, DK, ED, p=1.6, hard={1,2,3,6,7,8,9}, plain={3,6,8})

# --- upper leg: plain broad bands, straight edges ---
LP = S.mat('Iron padding', (104, 89, 77), .9); LD = S.mat('Iron padding inside', (64, 55, 48), .92); LQ = S.mat('Iron padding quilt', (87, 75, 65), .9); mm(S)
a = SLEEVE; k = [0, 0, 0, 0, 0, -6, -16, -20, -16, -5]
wrap(S, 'Cuisse', LEG, a, [(128, -5, TOP), (320, 0, k), (326, slim(9), k), (388, slim(9), k), (394, 0, k)], [M, BD, BD, SK], IN, DK, ED, hard={1,2,3}, keel={2}, dull={3}, ring=True)
a = [-26, 8, 44, 84, 126, 172, 218]; b = [44, 40, 20, 0, 12, 34, 46]
wrap(S, 'Tasset', LEG, a, [(44, -7, b), (108, 6, 0), (114, 12, 0), (182, 14, 0), (188, 8, 0)], [M, BD, BD, SK], IN, DK, ED, hard={1,2,3}, keel=(), dull={3})
v = [44, 44, 0, 0, 0, 22, 22, 22, 0, 0, 0, 44]
wrap(S, 'Fauld', HIP, RING, [(-20, 0, 0), (36, flare(4), v), (41, flare(10), v), (70, flare(11), v)], [M, BD, BD], IN, DK, ED, e=2.35, hard={1,2}, ring=True, keel={0})
wrap(S, 'Belt', HIP, RING, [(-58, 0, 0), (-52, 6, 0), (-14, 6, 0), (-9, 1, 0)], [BD, BD, SK], IN, DK, ED, e=2.35, hard={1,2}, ring=True)
boss(S, 'Belt badge', at(HIP, 0, -31, 16, 0, 2.35), (-1, 0, 0), (0, 0, -1), [(-34,-20),(-28,-26),(28,-26),(34,-20),(34,20),(28,26),(-28,26),(-34,20)], 5, .84, 4, SK, BD, ED)
finish(S, (LP, LD, LQ))
