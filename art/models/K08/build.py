"""K08 croc-hide jerkin: the cut of K07 in thick hide, keeled plates in rows on back and shoulders, tooth toggles on thongs."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/cloth'))
from rare_hide import *
import random
S = Scene('K08', (.0008, .0008, .00084), 560, 463, [
    ('Leather', (90, 80, 56), .84), ('Leather edge', (122, 100, 70), .82), ('Leather hem', (76, 67, 47), .86), ('Leather lining', (54, 46, 34), .92),
    ('Leather seam', (52, 50, 36), .9), ('Under-sleeve', (92, 74, 54), .9), ('Under-sleeve fold', (78, 62, 46), .9), ('Thong', (82, 58, 42), .9), ('Tooth', (196, 182, 150), .74), ('Tooth shade', (168, 150, 116), .78),
    ('Hide plate', (82, 77, 52), .82), ('Hide plate light', (104, 96, 66), .8), ('Hide plate dark', (64, 61, 42), .86), ('Hide plate root', (56, 56, 40), .9)])
L, E, H = 'Leather', 'Leather edge', 'Leather hem'
# points below are (x, y, z): half width, side-view column, row
R1, F1, G0, A, Q0, K1, R2 = (305,505,145), (288,450,168), (252,398,300), (218,545,462), (246,692,300), (288,665,166), (305,615,145)
sleeve = [[R1, F1, G0, A, Q0, K1, R2],
          [(374,504,252), (338,444,284), (276,412,396), (225,547,498), (274,698,390), (336,672,282), (374,617,252)],
          [(440,505,366), (386,448,412), (302,428,482), (238,550,528), (302,692,476), (386,668,410), (440,617,366)]]
t = S.part('Jerkin', True); t.grid(sleeve, lambda j, i: L, True)
N = [(0,655,52), (4,655,52), (150,648,55), (154,520,80), (126,424,150), (82,360,202), (28,306,243)]
M = [(0,680,97), (4,680,97), (174,668,92), (180,525,100), (150,418,174), (106,354,230), (54,302,264)]
t.grid([N, M], E)
e = [(28,290,300), (28,283,450), (29,284,635), (32,279,780), (35,274,928), (36,274,963)]
m = [(54,287,300), (54,279,450), (56,280,635), (60,275,780), (64,270,924), (65,270,959)]
t.grid([[N[-1]] + e, [M[-1]] + m], E)
fr = [[(150,303,322), G0], [(166,296,450), (222,388,458), A], [(168,304,640), (200,388,634), (216,545,626)],
      [(200,304,770), (256,388,760), (276,545,756)], [(232,302,904), (300,396,896), (328,545,890)], [(234,302,938), (304,396,929), (333,545,921)]]
re = [[Q0, (150,732,300), (4,740,304), (0,740,304)], [A, (210,692,462), (152,726,455), (4,730,458), (0,730,458)],
      [(216,545,626), (200,672,630), (148,712,638), (4,716,642), (0,716,642)], [(276,545,756), (260,686,760), (184,730,770), (4,736,780), (0,736,780)],
      [(328,545,890), (314,694,890), (216,748,900), (4,760,908), (0,760,908)], [(333,545,921), (318,697,921), (218,751,932), (4,763,940), (0,763,940)]]
t.f([M[3], R1, F1, M[4]], L); t.f([M[4], F1, G0, fr[0][0], M[5]], L); t.f([M[5], fr[0][0], m[0], M[6]], L)
t.f([M[2], M[3], R1, R2], L); t.f([M[2], R2, K1], L); t.f([M[2], K1, Q0, re[0][1]], L); t.f([M[1], M[2], re[0][1], re[0][2]], L); t.f([M[0], M[1], re[0][2], re[0][3]], 'Leather seam')
t.f([m[0], fr[0][0], fr[1][0], m[1]], L); t.f([fr[0][0], G0, fr[1][1], fr[1][0]], L); t.f([G0, A, fr[1][1]], L)
t.f([Q0, A, re[1][1]], L); t.f([Q0, re[0][1], re[1][2], re[1][1]], L); t.f([re[0][1], re[0][2], re[1][3], re[1][2]], L); t.f([re[0][2], re[0][3], re[1][4], re[1][3]], 'Leather seam')
for j in range(1, 5):
    b = H if j == 4 else L
    t.grid([[m[j]] + fr[j], [m[j+1]] + fr[j+1]], b); t.grid([re[j], re[j+1]], lambda _, i: 'Leather seam' if i == 3 else b)
t.out = (0, 545, 480)
t.shell(.007, 'Leather lining', E, thick=lambda p: .007 if math.dist((abs(p[0]), p[1], p[2]), (240, 420, 400)) > 130 else .0022,
        over={G0: (243,411,289), A: (214,546,449), Q0: (238,680,290)}, rims=lambda p: E)
T = tree(t.done())

# --- dark facing behind the front opening ------------------------------------------
k = S.part('Front facing'); st = []
for z, w in ((282, 40), (450, 42), (635, 43), (780, 48), (948, 54)):
    y = table([(282,303), (450,295), (635,297), (780,291), (948,287)])(z); st.append([(-w,y,z), (w,y,z), (w,y+6,z), (-w,y+6,z)])
k.loft(st, 'Leather seam', 'Leather seam'); k.done()

# --- tooth toggles in thong loops -------------------------------------------------------
for n, z in enumerate((367, 532, 692)):
    y0 = S.hit(T, 60, z)[1]; k = S.part(f'Thong loops {n + 1}');
    for x0, x1, dz in ((-108, 22, 0), (108, 38, 5)):
        g = 1 if x1 > x0 else -1; r = []
        for t, w, d in ((0, 12, 6), (.12, 13, 9), (.6, 8, 13), (1, 7, 14)): x = x0 + (x1 - x0) * t; y = min(S.hit(T, x, z)[1] if abs(x) > 40 else y0 - 6, y0 + 20) - d; r.append([(x, y, z + dz - w), (x, y, z + dz + w), (x, y + 13, z + dz + w), (x, y + 13, z + dz - w)][::g])
        k.loft(r, 'Thong', 'Thong')
    k.done(); k = S.part(f'Tooth toggle {n + 1}'); r = []
    for u, w, bx in ((-50, 9, 0), (-40, 15, 0), (-8, 15, 1), (24, 11, 4), (52, 3, 12)):
        r.append([(30 + bx + w * math.cos(a) * .9, y0 - 25 + w * math.sin(a) * .8, z + u) for a in (math.radians(q * 60 + 30) for q in range(6))])
    k.loft(r, lambda j, i: 'Tooth shade' if j == 0 or i in (0, 5) else 'Tooth', 'Tooth shade'); k.done()

# --- hide plates -------------------------------------------------------------------------
rnd = random.Random(1108); ax = lambda p: (0, 545, p[2])
def tone(): return [('Hide plate light', 'Hide plate', 'Hide plate root'), ('Hide plate', 'Hide plate dark', 'Hide plate root'), ('Hide plate light', 'Hide plate dark', 'Hide plate root')][rnd.randrange(3)]
k = S.part('Hide plates back', True)
B = [(M[2], M[1]), (re[0][1], re[0][2])] + [(r[2], r[3]) for r in re[1:5]]; D = [(lerp(Q0, re[0][1], .15), re[0][1])] + [(lerp(r[1], r[2], .08), r[2]) for r in re[1:5]]
for q, nu, nv in [((a[0], a[1], b[1], b[0]), 2, 3 if n == 0 else 2) for n, (a, b) in enumerate(zip(B, B[1:]))] + [((a[0], a[1], b[1], b[0]), 1, 2) for a, b in zip(D, D[1:])]:
    for c in cut(q, nu, nv): scute(k, c, ax, tone(), h=rnd.uniform(11, 17) if q[1][0] < 10 else rnd.uniform(7, 11), skew=rnd.uniform(-.06, .06))
k.done()
k = S.part('Hide plates shoulder', True); arm = lambda p: (p[0] * .72, 560, p[2] + 60)
for a, b in zip(sleeve, sleeve[1:]):
    for i, j, nu in ((6, 0, 1), (0, 1, 1), (5, 6, 1)):
        for c in cut((a[i], a[j], b[j], b[i]), nu, 2): scute(k, c, arm, tone(), h=rnd.uniform(9, 14), skew=rnd.uniform(-.06, .06))
k.done()

# --- under-sleeves from the icon ---------------------------------------------------------
for s, n in ((1, 'L'), (-1, 'R')):
    k = S.part(f'Under-sleeve.{n}'); k.sides = (s,); rings = []
    for cx, cz, w, d, tilt in ((304,385,58,88,24), (294,470,68,104,26), (296,540,64,106,20), (301,592,66,104,24), (304,650,58,94,26)):
        rings.append([(cx + w * math.cos(a), 588 + d * math.sin(a), cz - tilt * math.cos(a)) for a in (math.radians(q) for q in (0, -50, -105, -160, 160, 105, 50))])
    k.grid(rings, lambda j, i: 'Under-sleeve fold' if j == 1 or (j + i) % 5 == 4 else 'Under-sleeve', True)
    k.out = (s * 300, 588, 545); k.shell(.005, 'Leather lining', 'Under-sleeve'); k.done()
# --- armpit gussets: a thin leather web across each cap sleeve, closing the opening around the under-sleeve ---
for s, n in ((1, 'L'), (-1, 'R')):
    k = S.part(f'Armpit gusset.{n}'); r = [lerp(a, b, .8) for a, b in zip(sleeve[1], sleeve[2])]; c = tuple(sum(p[i] for p in r) / 7 for i in range(3))
    r = [(s * q[0], q[1], q[2]) for q in (lerp(c, p, .955) for p in r)]; k.loft([r, [add(p, 0, 0, 7) for p in r]], 'Leather hem', 'Leather hem'); k.done()
S.finish()
