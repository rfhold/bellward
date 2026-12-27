"""K10 silk robe: the tunic of K06 with bell sleeves and a long skirt of uneven limp folds, wrapped over at the front, narrow collar, plain dark sash."""
import sys, pathlib, random
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/cloth'))
from cloth import *
S = Scene('K10', (.0009, .00105, .00094), 545, 463, [
    ('Pale silk', (178, 174, 163), .8), ('Hem silk', (150, 145, 135), .84), ('Pale lining', (100, 96, 90), .9),
    ('Shaded silk', (160, 155, 146), .82), ('Shaded edge', (134, 129, 121), .84), ('Shaded lining', (86, 82, 78), .9),
    ('Sash dark', (62, 56, 58), .86), ('Sash fold', (49, 44, 47), .88)])
L, H, C = 'Pale silk', 'Hem silk', 'Shaded silk'
rnd = random.Random(10)

# --- tunic: right half, mirrored -------------------------------------------------
Nb0, Nb1, Ns, Nf, V = (0,150,676), (128,150,668), (160,136,588), (112,203,404), (0,300,354)
Nb0, Nb1, Ns, Nf, V = [(x, y, z) for x, z, y in (Nb0, Nb1, Ns, Nf, V)]
def P(x, z, y): return (x, y, z)
R0, F0, G0, A, Q0, K0 = P(275,182,560), P(263,221,443), P(203,340,404), P(194,470,540), P(202,330,708), P(262,225,672)
rows = [[R0, F0, G0, A, Q0, K0],
        [P(338,300,562), P(254,312,438), P(212,402,436), P(197,524,546), P(214,398,706), P(254,312,694)],
        [P(387,398,566), P(248,404,434), P(224,482,446), P(202,552,552), P(226,480,700), P(249,404,700)],
        [P(420,461,568), P(289,522,436), P(246,560,452), P(210,580,556), P(247,566,690), P(290,524,694)]]
cuff = [[P(426,458,568), P(290,520,428), P(243,560,446), P(205,579,556), P(244,567,697), P(291,522,702)],
        [P(484,560,570), P(336,650,412), P(290,668,440), P(240,672,560), P(290,670,704), P(336,652,716)]]
t = S.part('Tunic', True)
t.grid(rows, L, True); t.grid([rows[-1], cuff[0]], L, True); t.grid(cuff, L, True)
c0, c1 = P(0,350,338), P(98,345,346)
b0, b1 = P(0,330,712), P(128,330,714)
t.f([Ns, R0, F0], L); t.f([Ns, F0, G0, Nf], L); t.f([Nf, G0, c1], L); t.f([Nf, c1, c0, V], L)
t.f([Ns, Nb1, K0, R0], L); t.f([Nb1, b1, Q0, K0], L); t.f([Nb0, b0, b1, Nb1], L)
u = [P(0,492,332), P(118,486,341), P(184,476,392), A, P(186,480,652), P(124,500,688), P(0,505,690)]
t.f([c0, c1, u[1], u[0]], L); t.f([c1, G0, u[2], u[1]], L); t.f([G0, A, u[2]], L)
t.f([Q0, u[4], A], L); t.f([Q0, b1, u[5], u[4]], L); t.f([b1, b0, u[6], u[5]], L)
w1 = [P(0,535,344), P(114,533,350), P(174,530,398), P(186,540,540), P(174,535,645), P(122,548,672), P(0,550,674)]
w2 = [P(0,662,346), P(116,660,352), P(174,655,402), P(188,655,540), P(178,665,642), P(126,680,668), P(0,682,670)]
b = [P(0,712,350), P(72,711,343), P(122,708,364), P(200,704,420), P(228,703,540), P(218,706,622), P(176,722,664), P(120,730,674), P(0,730,676)]
m = [P(0,800,362), P(84,800,350), P(142,796,370), P(226,790,424), P(252,788,545), P(244,792,640), P(196,806,690), P(128,812,692), P(0,812,696)]
h1 = [P(0,889,370), P(96,890,358), P(166,884,374), P(246,872,436), P(270,866,550), P(262,868,652), P(212,872,704), P(134,876,702), P(0,876,708)]
t.grid([u, w1], L); t.grid([w1, w2], C)
def walk(half, q):
    """Point at share q of the length of a half ring."""
    d = [0]
    for i, j in zip(half, half[1:]): d.append(d[-1] + math.dist(i, j))
    return table([(e / d[-1], tuple(map(float, p))) for e, p in zip(d, half)])(q)
N = 17; cols = [0.] + [(i + rnd.uniform(-.34, .34)) / N for i in range(1, N)] + [1.]
cols = [(c, 1) for c in cols] + [(min(max(c + rnd.uniform(-.012, .012), .02), .98), -1) for c in cols[-2:0:-1]]
fold = [(1 if i % 2 else -1) * rnd.uniform(.3, 1.3) + .3 * math.sin(i * .9) for i in range(len(cols))]
knee = [(x * 1.08, 540 + (y - 540) * (1.3 if y > 540 else 1.12), 1150) for x, y, z in h1]
sk = []
for n, (ring, nxt, f, amp) in enumerate(((w2, b, .55, 3), (b, m, .5, 9), (m, h1, .55, 16), (h1, knee, .4, 22), (h1, knee, .9, 25), (h1, knee, 1, 26))):
    r = []
    for i, (c, sg) in enumerate(cols):
        p = lerp(walk(ring, c), walk(nxt, c), f); x, y = p[0] * sg, p[1] - 540; d = math.hypot(x, y); o = 5 + amp * (1 + fold[i]) * .62
        if y < 0 and c < .3: o += (18 + 3 * n) * (1 if x > -52 - 6 * n else 0) * min(1, (.3 - c) / .1)   # the left front lies over the right
        r.append((x * (1 + o / d), 540 + y * (1 + o / d), p[2] + (n > 2) * (9 * math.sin(i * .7 + 1) - (14 if -140 < x < -50 and y < 0 else 0))))
    sk.append(r)
t.sides = (1,); loop_ = lambda r: r + [r[0]]
t.bridge(loop_(full(w2)), loop_(sk[0]), C)
shade = lambda i: 'Shaded edge' if i == len(cols) - 2 else C if fold[i] + fold[(i + 1) % len(fold)] < -.15 else L
t.grid(sk[:-1], lambda j, i: shade(i), True, lambda j, i: ('fold', i)); t.grid(sk[-2:], H, True); t.sides = (1, -1)
t.out = (0, 540, 480)
t.shell(.007, over={G0: P(197,328,416), A: P(192,456,541)}, thick=lambda p: .005 if p[2] > 690 and abs(p[0]) < 1e4 and not (abs(p[0]) > 215 and p[2] < 712) else .007 if math.dist((abs(p[0]), p[1], p[2]), (206, 420, 430)) > 140 else .0022, inner='Pale lining', rim=L, rims=lambda p: H)
tunic = t.done(); T = tree(tunic)

# --- lapels: one slab from the tucked end, round the neck, over the front ----------
yi = table([(84,652), (92,590), (110,482), (180,408), (265,352), (310,340), (385,330), (480,326), (540,334)])
yo = table([(150,620), (165,540), (210,455), (300,420), (385,385), (480,360), (560,360)])
xi, xo = lambda z: 123 - (z - 90) * .672, lambda z: 190 - (z - 150) * .72
def strip(z1, z2, lift, sg, push=0):
    """Inner edge, middle and outer edge of the lapel, each lifted clear of the tunic front."""
    a, o = (sg * xi(z1), yi(z1), z1), (sg * xo(z2), yo(z2), z2); r = []
    for t in (0, .5, 1):
        p = lerp(a, o, t); ys = [q[1] for d in (-14, 0, 14) if (q := S.hit(T, p[0], p[2] + d, lift))]
        r.append((p[0], min([p[1]] + ys) - push, p[2]))
    r[1] = (r[1][0], min(r[1][1], (r[0][1] + r[2][1]) / 2), r[1][2]); return r
def sec(e, th, n=(0, 1, 0)):
    n = Vector(n) * th; return [tuple(p) for p in e] + [tuple(Vector(p) + n) for p in reversed(e)]
st = []
lean = lambda z, sg: (-.45 * sg, .87, .15) if z < 160 else (-.2 * sg, .97, .05) if z < 200 else (0, 1, 0)
for z1, z2, l in ((306, 384, 9), (270, 340, 9), (225, 285, 9), (180, 232, 9), (140, 196, 9), (112, 170, 9)): st.append(sec(strip(z1, z2, l, -1), 8, lean(z1, -1)))
back = [((-126,612,90), (-196,610,154), (.75,-.6,.3)), ((-112,652,85), (-176,668,155), (.5,-.85,.2)), ((0,656,84), (0,683,156), (0,-1,.2))]
mid = lambda a, o: [a, lerp(a, o, .5), o]
for a, o, n in back: st.append(sec(mid(a, o), 9, n))
for a, o, n in back[1::-1]: st.append(sec(mid(flip(a), flip(o)), 9, flip(n)))
for z1, z2, l in ((112, 170, 9), (140, 196, 9), (180, 232, 11), (225, 285, 19), (270, 340, 22), (320, 390, 22), (370, 430, 17), (420, 465, 13), (470, 505, 10), (546, 562, 7)): st.append(sec(strip(z1, z2, 9, 1, l - 9), 8, lean(z1, 1)))
c = S.part('Crossed collar'); c.loft(st, lambda j, i: (C, C, 'Shaded edge', 'Shaded lining', 'Shaded lining', 'Shaded edge')[i], C); c.done()

# --- sash: closed band with diagonal folds ----------------------------------------
def band(j, k, z, out):
    p, q = [lerp(a, b, k) for a, b in zip(w1, w2)][j], (0, 540)
    d = math.hypot(p[0], p[1] - q[1]); return (p[0] * (1 + out / d), q[1] + (p[1] - q[1]) * (1 + out / d), z)
loop = [(i, 1) for i in range(7)] + [(i, -1) for i in range(5, 0, -1)]
top = [540, 540, 537, 541, 549, 554, 554, 554, 549, 543, 535, 536]; bot = [672, 670, 664, 664, 676, 686, 688, 688, 678, 664, 660, 668]
gr = [.46, .36, .62, .50, .40, .55, .66, .50, .36, .60, .72, .58]
rings = []
for n, (j, s) in enumerate(loop):
    a, b_, g = top[n], bot[n], gr[n]; h = b_ - a; col = []
    for f, o in ((0, 1), (0, 11), (.12, 15), (g - .03, 12), (g + .03, 8.5), (g + .16, 13), (.88, 12), (1, 7), (1, 1)): col.append(band(j, .5, a + h * f, o))
    rings.append([(p[0] * s, p[1], p[2]) for p in col])
k = S.part('Sash'); k.loft(rings, lambda j, i: ('Sash dark', 'Sash dark', 'Sash dark', 'Sash fold', 'Sash dark', 'Sash dark', 'Sash fold', 'Sash fold', 'Sash fold')[i]); k.done()

# --- knot and tails -----------------------------------------------------------------
def oct_(cx, z, w, y1, y2, dz=0, sk=0):
    y = lambda t: y1 + (y2 - y1) * t
    return [(cx + a * w, y(t), z + dz * abs(a) + sk * a) for a, t in ((-.45, .06), (.30, 0), (.82, .22), (1, .62), (.7, 1), (-.7, 1), (-1, .62), (-.85, .24))]
k = S.part('Sash knot'); R = [oct_(86, 531, 30, 328, 372), oct_(87, 541, 42, 310, 376, 3), oct_(93, 610, 46, 304, 378), oct_(94, 642, 36, 316, 376, -8), oct_(95, 654, 24, 332, 372, -5)]
k.loft(R, lambda j, i: 'Sash fold' if i in (2, 7) or j == 3 else 'Sash dark', 'Sash dark'); k.done()
def tail(name, sts, th=9):
    """Hanging strip with a lengthwise fold: left, ridge, right points per station, then their backs."""
    k = S.part(name); k.loft([[l, r, q, add(q, 0, th), add(r, 0, th), add(l, 0, th)] for l, r, q in sts], lambda j, i: 'Sash dark' if i in (0, 3, 4) else 'Sash fold', 'Sash fold'); k.done()
def hang(name, xs, th=8, lift=7):
    """Tail that lies on the folds: (centre x, half width, z) per station."""
    st = []
    for x, w, z in xs:
        y = min(q[1] for d in (-w, -w / 2, 0, w / 2, w) for e in (-25, 0, 25) if (q := S.hit(T, x + d, z + e, lift + th))) if z > 700 else 338
        st.append((P(x - w, z - 3, y), P(x - w * .1, z + 3, y - 7), P(x + w, z, y + 2)))
    tail(name, st, th)
hang('Sash tail long', [(100, 22, 632), (112, 25, 730), (118, 27, 840), (126, 29, 960), (130, 30, 1010)])
hang('Sash tail short', [(74, 15, 630), (64, 21, 730), (56, 24, 850), (52, 25, 905)])
S.finish()
