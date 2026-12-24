"""J02 iron barred helm: domed shell with brow band, rear skirt, V jaw band and six face bars."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/helmets'))
from forge import *
S = Scene('J02', .00044, 510, 560)
FE = S.mat('Iron', (104, 99, 95), .74); BD = S.mat('Iron band', (120, 115, 110), .7); LT = S.mat('Iron edge', (164, 158, 151), .62)
SK = S.mat('Iron skirt', (94, 90, 86), .78); DK = S.mat('Iron shade', (58, 55, 52), .86); IN = S.mat('Iron lining', (33, 31, 30), .9)
rows = [(0,557,557,52),(105,440,655,98),(178,345,718,148),(224,292,762,196),(268,243,797,256),(296,214,822,326),(312,193,836,400)]
def keel(z):
    """Front and rear profile at height z, so a crease can rise to the keel without denting the outline."""
    for a, b in zip(rows, rows[1:]):
        if a[3] <= z <= b[3]: return lerp(a, b, (z - a[3]) / (b[3] - a[3]))
dome = []
for (x, yf, yr, z), d in zip(rows, (0, 6, 16, 34, 40, 20, 0)):
    k = keel(z - d) if x else rows[0]; o = oval(x, k[1], k[2], z - d, ym=555 - (z - 52) * .13 if x else 557, dz=d); dome.append(o)
band = [oval(326,173,848,413), oval(328,171,850,488), oval(312,190,836,497)]
inn = [oval(288,214,812,490), oval(284,220,806,400), oval(240,276,768,262), oval(152,372,696,160), oval(0,552,552,84)]
sh = S.part('Iron dome')
sh.lathe(dome + band + inn, [FE]*6 + [LT, BD, DK, IN] + [IN]*4, rows=(4, 6, 9, 10), lit=(7, 8), ribs=(4,), lit_ribs=(0,)); sh.done(LT, 2.4, dull=(IN, DK))

# rear skirt, from the bar opening to the nape
P5 = [(.90,-.24)] + PLAN[3:]
hem = [846, 838, 818, 800, 789, 783]
prof = [(310,190,834,478),(306,190,828,540),(302,190,820,620),(304,190,821,700),(308,190,828,783)]
cols = []
for c in range(6):
    col = []
    for x, yf, yr, z in prof:
        p = oval(x, yf, yr, z, P5, 510)[c]; t = (z - 478) / (783 - 478); col.append((p[0], p[1], 478 + (hem[c] - 478) * t))
    cols.append(col)
ins = lambda c, d=.918: [(p[0] * d, 510 + (p[1] - 510) * d, p[2]) for p in c]
sk = S.part('Rear skirt'); sk.wall(cols, [ins(c) for c in cols], SK, IN, DK, lit=(1, 1, 0, 1), creases=(2,), ridge=0); sk.done(LT, 2, dull=(IN, DK))

# jaw band
PJ = PLAN[:3] + [(.93,-.18),(.955,-.09)]
top, bot = [(815,), (788,), (756,), (732,), (728,)], [965, 922, 880, 847, 841]
O = oval(327,170,850,0,PJ); I = oval(298,204,816,0,PJ); C = oval(312,188,832,0,PJ)
Oc = [[(c[0], c[1], t[0] - 14), (o[0], o[1], t[0]), (o[0], o[1], b)] for c, o, t, b in zip(C, O, top, bot)]
Ic = [[(i[0], i[1], t[0] - 14), (i[0], i[1], t[0] + 2), (i[0], i[1], b - 2)] for i, t, b in zip(I, top, bot)]
jw = S.part('Jaw band')
jw.grid([c[:2] for c in Oc], LT, ends=(0, 0, 0, 0), lit=(1, 1, 0, 1)); jw.grid([c[1:] for c in Oc], BD, ends=(0, 0, 0, 0), lit=(1, 1, 1, 1))
jw.grid(Ic, IN, ends=(1, 1, 0, 0), lit=(0, 0, 0, 0))
jw.strip([c[0] for c in Oc], [c[0] for c in Ic], DK, plain=True); jw.strip([c[2] for c in Oc], [c[2] for c in Ic], DK, plain=True)
jw.face(Oc[-1] + Ic[-1][::-1], DK, (), range(6)); jw.done(LT, 2.4, dull=(IN, DK))

# face bars: tapered prisms standing on the jaw band
bars = S.part('Face bars'); arc = oval(314,186,836,0,PLAN)
def on(x):
    for a, b in zip(arc, arc[1:]):
        if a[0] <= x <= b[0]: return lerp(a, b, (x - a[0]) / (b[0] - a[0])), (b[0] - a[0], b[1] - a[1])
for x, w in ((55, 26), (163, 27), (264, 27)):
    p, d = on(x); n = math.hypot(*d); t = (d[0] / n, d[1] / n); q = (-t[1], t[0]); low = 815 - (815 - 734) * min(x / 300, 1) + 30
    sec = [(p[0] + t[0]*a + q[0]*b, p[1] + t[1]*a + q[1]*b) for a, b in ((-w, 6), (-w + 7, -3), (w - 7, -3), (w, 6), (w - 4, 26), (4 - w, 26))]
    up, dn = [(*s, 474) for s in sec], [(*s, low) for s in sec]
    for k in range(6): bars.face([up[k], up[(k+1) % 6], dn[(k+1) % 6], dn[k]], BD if k == 1 else FE if k in (0, 2) else DK, (), (0, 1, 2, 3))
    bars.face(up, DK, (), range(6)); bars.face(dn, DK, (), range(6))
bars.done(); S.finish()
