"""J07 leather coif: open hood with a rolled face edge, split shoulder mantle, pleated tongue and brass clasp."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/helmets'))
from forge import *
S = Scene('J07', .00062, 500, 560)
LE = S.mat('Leather', (127, 80, 61), .82); LT = S.mat('Leather edge', (158, 105, 82), .76); DK = S.mat('Leather shade', (84, 53, 43), .88)
IN = S.mat('Leather lining', (48, 31, 25), .92); MI = S.mat('Leather fold', (110, 69, 55), .85)
GO = S.mat('Clasp brass', (206, 158, 86), .52); GS = S.mat('Clasp brass shade', (156, 110, 54), .6)
# arches from the crown line (x=0) down to the neck, front opening to nape
E = [(0,163,230),(87,188,252),(163,262,328),(192,312,405),(186,320,485),(130,300,575),(62,284,634)]
B = [(0,200,186),(95,226,208),(183,298,300),(219,352,395),(217,366,480),(165,338,582),(86,300,644)]
D = [(0,272,120),(92,294,148),(178,352,236),(222,405,345),(231,418,446),(192,385,554),(124,348,624)]
C = [(0,350,82),(88,366,106),(170,412,188),(223,462,305),(240,472,412),(216,440,520),(165,402,600)]
M = [(0,520,52),(82,542,86),(161,582,155),(220,602,258),(243,602,360),(230,572,468),(200,530,550)]
R = [(0,655,160),(68,664,178),(132,678,214),(184,688,288),(204,690,375),(190,668,458),(158,636,520)]
Q = [(0,700,212),(0,722,250),(0,727,300),(0,727,350),(0,722,398),(0,700,450),(0,678,507)]
def inn(p): return (p[0] * .905, 470 + (p[1] - 470) * .905, 400 + (p[2] - 400) * .925)
hood = [E, B, D, C, M, R, Q]
Ei = [(p[0] * .88, p[1] + 4, p[2] + (14 if i < 2 else 5 if i < 4 else 0)) for i, p in enumerate(E)]
Eb = [(p[0] * .87, p[1] + 34, p[2] + (6 if i < 2 else 0)) for i, p in enumerate(E)]
Ih = [Eb] + [[inn(p) for p in c] for c in hood[2:]]
Ih[2][6] = (145, 414, 598); Ih[2][5] = (192, 446, 516); Ih[1][6] = (106, 364, 622); Ih[1][5] = (166, 398, 548)
h = S.part('Leather hood')
h.grid([E, B], LE, True, True, (0, 0, 0, 0), lit=(1, 0, 0, 0)); h.grid(hood[1:4], LE, True, True, (0, 0, 0, 0), lit=(0, 0, 0, 0), plain=True)
h.grid(hood[3:], LE, False, False, (0, 0, 0, 0), plain=True)
h.strip(E, Ei, LT); h.strip(Ei, Eb, DK, plain=True); h.grid(Ih, IN, True, True, (1, 1, 1, 1), lit=(0, 0, 0, 0))
bi = [c[6] for c in Ih]
h.face([E[6], B[6], D[6], bi[1], Eb[6], Ei[6]], DK, (), range(6)); h.strip([D[6], C[6], M[6], R[6], Q[6]], bi[1:], DK, plain=True)
h.done(LT, 2.6, dull=(IN, DK))

# mantle: tucked neck, collar fold, hem
top = [(40,300,640),(98,330,622),(158,410,586),(188,530,538),(150,626,508),(0,664,496)]
mid = [(58,280,702),(116,328,690),(196,424,648),(234,556,606),(176,668,582),(0,706,572)]
hem = [(157,240,938),(236,318,908),(362,440,850),(427,606,776),(276,792,776),(0,858,786)]
neck = [lerp(a, b, .45) for a, b in zip(top, mid)]; neck = [(p[0] * .96, p[1], p[2]) for p in neck]
half = [(108,248,812),(194,299,788),(302,424,732),(352,578,670),(238,738,664),(0,792,664)]  # rounded over the shoulders
def under(p, k): return (p[0] * (.90 if k < 2 else .95), 530 + (p[1] - 530) * (.90 if k < 2 else .95), p[2] + (4 if k < 2 else 13))
m = S.part('Shoulder mantle')
O = [list(c) for c in zip(top, neck, mid, half, hem)]; I = [[under(p, k) for k, p in enumerate(c)] for c in O]
for a in range(5):
    en = (a == 0 and 0, 0, 0, 0)
    m.grid([[p for p in c[:3]] for c in O[a:a+2]], DK if a else MI, True, True, plain=True); m.grid([c[2:] for c in O[a:a+2]], LE, True, True, lit=(a == 0, 0, 0, 1))
m.grid(I, IN, True, True, (1, 1, 0, 0), lit=(0, 0, 0, 0)); m.strip(O[0], I[0], DK, plain=True)
m.strip([c[0] for c in O], [c[0] for c in I], DK, plain=True); m.strip([c[-1] for c in O], [c[-1] for c in I], DK, plain=True)
m.done(LT, 2.6, dull=(IN, DK))

# tongue: raised centre pleat with set-back sides
T = [[(0,254,676),(0,178,968)], [(20,258,676),(82,190,954)], [(22,272,676),(88,214,940)], [(44,282,676),(168,262,930)]]
Tb = [[(x * .97, y + 22, z - (0 if z < 700 else 4)) for x, y, z in c] for c in (T[0], T[1])]; Tb = [Tb[0], [(16,284,676),(70,226,944)], [(24,290,676),(90,234,936)], [(42,298,676),(162,278,926)]]
Tb[0] = [(0,282,676),(0,222,958)]
t = S.part('Pleated tongue')
for a, mt in ((0, LE), (1, DK), (2, MI)): t.grid(T[a:a+2], mt, True, True, lit=(0, a == 0, 0, a == 0))
t.grid(Tb, IN, True, True, (1, 1, 0, 0), lit=(0, 0, 0, 0)); t.strip(T[3], Tb[3], DK, plain=True)
for k in (0, 1): t.strip([c[k] for c in T], [c[k] for c in Tb], DK, plain=True)
t.done(LT, 2.2, dull=(IN, DK))
c = S.part('Brass clasp', False); c.frame(0, 656, 59, 51, 31, 25, 27, 236, 60, 0, GO, GS); c.done()
q = S.part('Clasp centre', False); q.pad(0, 656, 34, 28, 14, 246, 40, 0, GO, GS); q.done()
S.finish()
