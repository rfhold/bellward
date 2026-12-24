"""J03 steel helm: pointed dome with brow band, keeled visor plate below a slit, and a waisted skirt."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/helmets'))
from forge import *
S = Scene('J03', .00045, 512, 560)
ST = S.mat('Steel', (164, 163, 163), .68); BD = S.mat('Steel band', (152, 151, 151), .7); LT = S.mat('Steel edge', (212, 210, 208), .58)
SK = S.mat('Steel skirt', (126, 125, 126), .76); DK = S.mat('Steel shade', (78, 77, 79), .84); IN = S.mat('Steel lining', (40, 41, 47), .9)
rows = [(0,582,582,52),(62,482,640,102),(122,398,694,152),(173,340,734,204),(216,288,765,258),(238,258,785,312),(262,228,804,360),(277,207,816,398)]
dome = [oval(x, yf, yr, z, ym=582 - (z - 52) * .2 if x else 582) for x, yf, yr, z in rows]
band = [oval(296,188,836,411), oval(298,186,838,470), oval(291,196,828,480)]
inn = [oval(264,226,800,472), oval(254,236,790,390), oval(190,322,746,250), oval(100,448,672,150), oval(0,578,578,88)]
sh = S.part('Steel dome')
sh.lathe(dome + band + inn, [ST]*7 + [LT, BD, DK, IN] + [IN]*4, rows=(7, 10, 11), lit=(8, 9), ribs=(3, 5), lit_ribs=(0,)); sh.done(LT, 2.4, dull=(IN, DK))

# visor plate
edge = [(245,402,503),(226,364,570),(192,347,640),(172,330,720),(153,309,805),(136,286,892)]
keel = [(0,206,517),(0,192,534),(0,192,640),(0,192,745),(0,192,850),(0,192,965)]
U = (0, .3, .65, 1); G = (0, .19, .51, 1)
def col(u, g, back=0):
    c = []
    for i, (k, e) in enumerate(zip(keel, edge)):
        x, y, z = e[0] * u, k[1] + (e[1] - k[1]) * g, k[2] + (e[2] - k[2]) * u
        c.append((max(x - back * .35 * u, 0), y + back, z))
    return c
O = [col(u, g) for u, g in zip(U, G)]; I = [col(u, g, 24) for u, g in zip(U, G)]
for c in I: c[0] = (c[0][0], c[0][1] - 6, c[0][2] + 6)
vz = S.part('Visor'); vz.wall(O, I, ST, IN, DK, lit=(1, 1, 1, 1), ridge=1); vz.done(LT, 2.4, dull=(IN,))

# skirt behind the visor edge
n = 6; ts = [i / (n - 1) for i in range(n)]
def side(P): return even(P, n)
K = [side([(236,410,462),(217,371,570),(185,350,640),(165,331,730),(130,299,874)]),
     side([(268,490,462),(256,462,560),(238,442,650),(220,425,750),(190,404,842)]),
     side([(276,596,462),(264,580,560),(252,574,650),(250,574,730),(250,580,796)]),
     side([(248,704,462),(234,696,560),(222,688,650),(222,690,720),(226,694,782)]),
     side([(142,778,462),(134,772,560),(127,762,650),(128,764,720),(130,770,780)]),
     side([(0,812,462),(0,796,560),(0,783,650),(0,785,720),(0,792,783)])]
Ki = [[(p[0] * .905, 512 + (p[1] - 512) * (.91 if p[1] > 512 else .84), p[2]) for p in c] for c in K]
Ki[0] = [(p[0] - 18, p[1] + 14, p[2]) for p in K[0]]
sk = S.part('Skirt'); sk.wall(K, Ki, SK, IN, DK, lit=(0, 1, 0, 1), creases=(1, 3), ridge=0); sk.done(LT, 2, dull=(IN, DK))
S.finish()
