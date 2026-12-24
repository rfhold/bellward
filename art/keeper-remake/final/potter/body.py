"""Clothing, limbs and leather traced from the painting; hidden sides authored to match."""
import numpy as np
from head import COLLAR
from kit import C, R, S, Part, at_depth, at_z, ellipse_z, fit_light, inside, mid, normals, project, relief, sheet, tones

W = np.array([0.35, 0.5, 0.15])
OCHRE = np.array([205, 126, 32]) @ W
WAIST = (18.1, 14.3, 0.75, 4.2)  # half width, half depth, centre x and z


def row_y(py, z=0.0):
    return mid(py, z)[1]


def solve(pts, tris, accept, albedo, sigma, dark=(), fixed=()):
    """Depth-solve one traced sheet and return its 3D points."""
    names = list(pts)
    px = np.array([pts[n][:2] for n in names], float)
    z0 = np.array([pts[n][2] for n in names], float)
    a, b = at_depth(*px.T, -60.0), at_depth(*px.T, 60.0)

    def pos(z):
        return a + (b - a) * ((z - a[:, 2]) / (b[:, 2] - a[:, 2]))[:, None]

    ix = {n: i for i, n in enumerate(names)}
    T = np.array([[ix[k] for k in t] for t in tris])
    n = normals(pos(z0), T) @ R
    T[n[:, 2] < 0] = T[n[:, 2] < 0][:, ::-1]
    col, cnt = tones({i: p for i, p in enumerate(px)}, T, accept)
    target = col @ W / albedo
    ok = np.array([not any(names[i] in dark for i in t) for t in T])
    w = np.sqrt(np.minimum(cnt, 3000) / 150) * ok
    sig = np.array([sigma.get(n, sigma["*"]) if isinstance(sigma, dict) else sigma for n in names], float)
    z, _ = relief(pos, z0, T, target, w, sig, steps=18, pin=np.array([n in fixed for n in names]))
    fit_light(normals(pos(z), T), target, w)
    v = pos(z)
    return {n: v[i] for n, i in ix.items()}


OCH = lambda c: (c[:, 0] - c[:, 2] > 60)

TOP = dict(
    n0=(402, 263), n1=(413, 280), n2=(437, 297.5), n3=(470, 310.5), n4=(512, 317), n5=(526.5, 360), n6=(538.5, 362), n7=(541, 317.5), n8=(570, 313), n9=(584, 303), n10=(590.5, 290), n11=(588, 274),
    Ta=(378, 281, -0.5), Lb=(314, 316, -0.5), Lc=(274, 340, -1), Ld=(235, 426, -2), Le=(229, 485, -2.5), Lf=(218, 521, -2.5), Lg=(214, 545, -2.5), Lh=(236, 549, 3), Li=(285, 561, 4), Lj=(320, 575, 2),
    Ls1=(325, 337, 7.2), Ls4=(288, 434, 5), Ls5=(326, 473, 7.5), Ls6=(300, 518, 5.8), Ls7=(327, 561, 3.0), Lu=(262, 431, 2.5), Lk=(254, 460, 1.5), Lv=(232, 521, 2.0), Lx=(372, 440, 7.5), Ly=(359, 504, 1.5),
    Tap=(382, 395, 12.4), T2=(394, 295, 5.8), T3=(399, 350, 11.0), T4=(450, 463, 18), T5=(559, 431, 19), T6=(518, 480, 18.6), T7=(391, 563, 12), T8=(356, 580, 3), T9=(382, 475, 10.5), T10=(375, 530, 6), T11=(344, 607, 1.5), T12=(367, 613, 7.8), T13=(476, 565, 19), T14=(411, 637, 12.6), T15=(353, 636, 0),
    S1=(376, 440, 5), S2=(363, 505, -1), S3=(347, 563, -2), S4=(348, 580, -2), S5=(338, 607, -1.6),
    T16=(497, 632, 19), T17=(576, 609, 20.3), T18=(628, 637, 15.4), T19=(657.5, 632, 6.5), T20=(615, 434, 17), T21=(601, 505, 18.4),
    E1=(655, 445, 11.5), E2=(645, 489, 9), E3=(647, 550, 7), E4=(653, 600, 6.5), Rap=(662, 408, 12.4), Rb=(673, 413, 11),
    Tb=(607, 293, 3.4), Rd=(640, 314, 2.4), Re=(679, 339, 2.4), Rf=(697, 354, 1.1), Rg=(719.5, 428, 0.3), Rh=(720.5, 483, 0), Ri=(736, 532, -0.5), R1=(588, 326, 10.8), R2=(628, 315, 5.5), R4=(651, 355, 9.5), R5=(683, 347, 7.4), R6=(698, 483, 5), R7=(673, 535, 4), R8=(716, 545, 4),
    Rj=(663, 445, 6.5), Rk=(658, 489, 2), Rl=(652, 552, 0), Rn=(657, 577, -1), Ro=(682, 573, 2), Rp=(717, 560, 2.5), Rq=(738, 548, -0.8),
    W0=(360, 639), W1=(383, 638), W2=(412, 640), W3=(450, 645.5), W4=(512, 651), W5=(555, 650.5), W6=(605, 644), W7=(646, 640), V0=(361, 654), V1=(383, 654), V2=(412, 657), V3=(450, 661), V4=(512, 666), V5=(555, 665), V6=(605, 659), V7=(646, 655),
)
TOP_LOOP = "n0 n1 n2 n3 n4 n5 n6 n7 n8 n9 n10 n11 Tb Rd Re Rf Rg Rh Ri Rq Rp Ro Rn Rl Rk Rj Rap E1 E2 E3 E4 T19 W7 V7 V6 V5 V4 V3 V2 V1 V0 W0 T15 S5 S4 S3 S2 S1 Tap Lx Ly Ls7 Lj Li Lh Lg Lf Le Ld Lc Lb Ta".split()
TOP_BREAKS = [b.split() for b in (
    "Ta T2 T3 Tap", "Lc Ls1 Tap", "Ls1 Ls4 Lu Ld", "Lb Ls1 Ta", "Lu Lk Lv", "Ls4 Ls5", "Tap Ls5 Ls6 Ls7", "Ls6 Lv", "Lf Lv Li Ls7", "Ls6 Li", "Lf Lh", "Lv Lh",
    "Tap T4 T5 T6 T7 T8", "Tap T7", "Tap T9 T10 T8 T11 T15", "T9 T7", "S3 T10", "S4 T8", "S5 T11", "T11 T12 T13 T14", "T12 T14", "T12 T15", "T14 W2", "T7 T13", "T14 W3 T16 T17 T18 T19", "T18 W6", "T18 W7",
    "Rap T20 T21 T17", "T5 T20", "n10 R1 n9", "R1 R2 Tb", "R2 Rd", "R2 R4 Rap", "Rd R5 Rb", "Rap Rb Rj", "R5 R6 R7 R8 Ri", "R5 Rf", "Rb R6", "Rb R7", "R7 Rl", "R7 Ro", "R8 Rp", "Ri Rq", "n4 T4", "n7 R1", "n3 T3", "n2 T2",
    "W0 W1 W2 W3 W4 W5 W6 W7", "n6 T5", "n5 T5", "R8 Rh", "R6 Rh", "R6 R8", "T4 T7", "T10 T7",
)]


def tunic_top():
    P = Part("Tunic")
    for n, q in TOP.items():
        if n[0] == "n":
            z = ellipse_z(*q[:2], COLLAR[0], COLLAR[1], 0, COLLAR[3])
            TOP[n] = (*q, {"n10": 7.0, "n11": 3.6, "n4": 17.0, "n7": 17.2, "n5": 19.0, "n6": 19.2}.get(n, z))
        elif n[0] in "WV":
            TOP[n] = (*q, ellipse_z(*q, WAIST[0] - 0.3 - 0.5 * (n[0] == "V"), WAIST[1] - 0.3 - 0.5 * (n[0] == "V"), *WAIST[2:]))
    tris = sheet(TOP, TOP_LOOP, TOP_BREAKS)
    fixed = [k for k in TOP if k[0] in "nWVS"] + "Lg Lh Li Lj Rn Ro Rp Rq Rl Rk Rj Lx Ly E1 E2 E3 E4 T19 T15 Ls7 Lf Ri".split()
    edge = {k: 0.5 for k in TOP_LOOP}
    pos = solve(TOP, tris, OCH, OCHRE, {"*": 1.8, **edge}, dark=[k for k in fixed if k[0] not in "nW"] + ["R7", "R8"], fixed=fixed)
    for n, p in pos.items():
        P.add(p, n)
    for t in tris:
        P.face(t, "tunic")
    P.front = tris
    back, flat = {}, {}

    def b(n, x, py, z, real=None):
        flat[n] = (x, row_y(py, z)); back[n] = np.array([x if real is None else real, row_y(py, z), z])

    b("N1", -7.4, 254, -6.8); b("N2", 0, 252, -9.0); b("N3", 7.4, 256, -6.8)
    for s, t in ((-1, "l"), (1, "r")):
        b("A" + t, s * 10, 297, -11.4); b("B" + t, s * 18, 320, -9.6); b("C" + t, s * 10.5, 388, -14.4); b("D" + t, s * 17.6, 388, -10.8)
        b("E" + t, s * 9.0, 458, -14.0); b("F" + t, s * 14.6, 452, -8.0, s * 17.2); b("G" + t, s * 10.0, 535, -13.0); b("H" + t, s * 14.2, 550, -7.5, s * 17.0)
        b("I" + t, s * 11.0, 596, -13.2); b("J" + t, s * 14.6, 598, -7.5, s * 17.3); b("K" + t, s * 11.0, 645, -8.6); b("L" + t, s * 15.0, 647, -4.0)
        b("a" + t, s * 25.5, 356, -10.0); b("b" + t, s * 30.0, 412, -10.6); b("c" + t, s * 25.0, 420, -12.0); b("d" + t, -20.9 if s < 0 else 23.4, 440, -8.4, s * 20.9)
        b("e" + t, s * 30.6, 478, -10.6); b("f" + t, s * 26.6, 486, -12.2); b("g" + t, -22.2 if s < 0 else 24.2, 492, -8.0, s * 22.2)
        b("h" + t, s * 32.0, 545, -10.0); b("i" + t, s * 27.8, 549, -11.6); b("j" + t, -23.8 if s < 0 else 24.8, 552, -7.6, s * 23.8)
    b("A0", 0, 300, -11.8); b("C0", 0, 390, -13.4); b("E0", 0, 456, -12.8); b("G0", 0, 536, -12.2); b("I0", 0, 598, -13.4); b("K0", 0, 647, -9.8)
    at = TOP_LOOP.index
    loop = ["n0", "N1", "N2", "N3"] + TOP_LOOP[at("n11"):at("Rq") + 1] + ["hr", "ir", "jr"] + TOP_LOOP[at("Rn"):at("V7") + 1] + ["Lr", "Kr", "K0", "Kl", "Ll"] + TOP_LOOP[at("V0"):at("Lj") + 1] + ["jl", "il", "hl"] + TOP_LOOP[at("Lg"):]
    uv = {n: (pos[n][0], pos[n][1]) if n in pos else flat[n] for n in loop}
    uv.update({n: p for n, p in flat.items() if n not in uv})
    P.uvb, P.loopb = uv, loop
    br = ["N2 A0 C0 E0 G0 I0 K0", "Al A0 Ar", "Cl C0 Cr", "El E0 Er", "Gl G0 Gr", "Il I0 Ir"]
    for t in "lr":
        br += [x.replace("*", t) for x in ("N%s A* C* E* G* I* K*" % (1 if t == "l" else 3), "A* B* D* %s" % ("Tap" if t == "l" else "Rap"), "F* H* J* L*", "C* D*", "E* F*", "G* H*", "I* J*", "B* a* c* f* i*", "a* b* e* h*", "D* c* b*", "d* g* j*", "D* d* c*", "g* f* e*")]
    tb = sheet(uv, loop, [x.split() for x in br])
    for n, p in back.items():
        P.add(p, n)
    for t in tb:
        P.face(t, "tunic")
    ring = lambda ns: [P.key[n] for n in ns.split()]
    P.fan(ring("Lg Lh Li Lj jl il hl"), "tunic_in"); P.fan(ring("Rn Ro Rp Rq hr ir jr"), "tunic_in")
    P.fan(ring("V0 V1 V2 V3 V4 V5 V6 V7 Lr Kr K0 Kl Ll"), "tunic_in")
    # turned edge of the plain neckline
    rim = ring("n0 n1 n2 n3 n4 n5 n6 n7 n8 n9 n10 n11 N3 N2 N1")
    low = []
    for i in rim:
        p = P.v[i]; d = np.array([p[0], 0, p[2] - 4.0]); d /= np.linalg.norm(d)
        low.append(P.add(p - d * 0.45 + [0, -2.0, 0]))
    for k in (4, 7):
        low[k] = P.add(P.v[rim[k]] - [0, 1.0, 0.7])
    for k in (5, 6):
        low[k] = P.add(P.v[rim[k]] - [0, 0.6, 0.7])
    for k, d in ((7, (0.0, 0.05, -0.9)), (8, (-0.5, 0.05, -0.9)), (9, (-0.7, -0.4, -0.6))):  # the cloth falls straight back here; a deeper lining came through it
        low[k] = P.add(P.v[rim[k]] + d)
    P.strip(rim, low, "collar_in", True); P.fan(low, "collar_in", (0, -3, -1))
    return P


def surface(P, tris, px, py, lift=0.0):
    """Point on a traced front sheet under a pixel, lifted toward the viewer."""
    for t in tris:
        q = np.array([project(P.v[P.key[k]]) for k in t])
        A = np.c_[q[:, :2], np.ones(3)].T
        w = np.linalg.solve(A, [px, py, 1])
        if (w >= -1e-6).all():
            return at_depth(px, py, float(w @ q[:, 2]) + lift)
    raise ValueError((px, py))


def bell(T):
    P = Part("Bell")
    k = 1 / 8.01
    s = surface(T, T.front, 539, 385, 0)
    axis = s + [0, 0, 1.75]
    cx = at_z(539, 385, axis[2])[0]
    n = 10
    y = lambda py: row_y(py, axis[2])
    ring = lambda py, r: [[cx + r * k * np.cos(a), y(py), axis[2] + r * k * np.sin(a)] for a in 2 * np.pi * np.arange(n) / n]
    rows = [(369.5, 3.5), (371.5, 6.5), (379, 8.6), (387, 10.8), (391, 13.2), (395, 16.2), (397.5, 15.4)]
    P.loft([ring(*q) for q in rows] + [ring(389, 11)], "brass")
    P.m = [("bell_in" if i >= 6 * n and i < 7 * n or i >= 8 * n else m) for i, m in enumerate(P.m)]
    P.loft([[[cx + 3.2 * k * np.cos(a), y(py), axis[2] + 3.2 * k * np.sin(a)] for a in np.radians(np.arange(0, 360, 60))] for py in (388, 400)], "brass")
    loop = []
    for a in np.radians(np.arange(0, 360, 45)):
        o = np.array([0, np.sin(a), np.cos(a)]); m = np.array([cx, y(364.5), axis[2] - 0.1]) + o * [0, 0.62, 0.55]
        loop.append([m + o * 0.2, m + [0.24, 0, 0], m - o * 0.2, m - [0.24, 0, 0]])
    ids = [[P.add(p) for p in r] for r in loop]
    for i in range(8):
        P.strip(ids[i], ids[(i + 1) % 8], "brass", True)
    Q = Part("Cord")
    near = [(503.5, 331, .0), (507, 338, .25), (512, 348, .3), (518, 356.5, .3), (526, 361.5, .35)]
    far = [(551, 331, .0), (551, 341, .25), (549.5, 351, .3), (545, 358.5, .3), (540, 362, .35)]
    path = lambda pts: [surface(T, T.front, a, b, h) for a, b, h in pts] + [at_z(535, 363.8, axis[2] - 0.05)]
    for pts in (near, far):
        tube(Q, path(pts), [0.26, 0.29, 0.31, 0.33, 0.33, 0.3], "cord", 5)
    return P, Q


def tube(P, path, rad, mat, n=6, squash=(1, 1), up=None, twist=0.0):
    """Sweep an n-gon along a 3D polyline with parallel frames. rad may be scalars or (a, b) pairs."""
    path = [np.asarray(p, float) for p in path]
    d = [path[1] - path[0]] + [path[i + 1] - path[i - 1] for i in range(1, len(path) - 1)] + [path[-1] - path[-2]]
    ref = np.array([0, 0, 1.0]) if up is None else np.asarray(up, float)
    rings = []
    for p, t, r in zip(path, d, rad):
        t = t / np.linalg.norm(t)
        u = np.cross(t, ref); u /= np.linalg.norm(u)
        v = np.cross(u, t)
        a, b = (r, r) if np.isscalar(r) else r
        rings.append([p + a * np.cos(q) * u + b * np.sin(q) * v for q in twist + 2 * np.pi * (np.arange(n) + 0.5) / n])
    return P.loft(rings, mat)


def tracetube(P, rows, center, depth, mat, offs=(-0.12, 0.74, 1.0, 0.7, 0.0), caps=(True, True), mats=None, bow=1.0):
    """Loft rows of five traced front columns, closing the hidden side with a mirrored bow."""
    rings = []
    each = offs if np.ndim(offs) == 2 else [offs] * len(rows)
    for row, c, h, of in zip(rows, center, depth, each):
        q = np.array(row, float)
        f = [at_depth(*p, c + h * o) for p, o in zip(q, of)]
        for t, o in ((0.80, -0.70), (0.5, -1.0), (0.2, -0.74)):
            e = q[0] + (q[-1] - q[0]) * t
            near = np.interp(e[0], q[:, 0], q[:, 1])
            f.append(at_depth(e[0], e[1] + bow * (e[1] - near), c + h * o))
        rings.append(f)
    return P.loft(rings, mat, caps=caps, mats=mats)


def cuffs():
    """Bulky rolled cuffs, each traced with its own creases."""
    P = Part("Cuffs")
    near = [
        [(215, 536), (234, 537), (278, 548), (304, 562), (320, 574)],
        [(209.5, 520.5), (232, 521), (285, 542.5), (311, 556), (325.5, 563.5)],
        [(195, 529), (217, 528), (256, 552), (294, 560), (334, 575)],
        [(195.5, 562), (218, 550), (261, 566), (318, 573), (341, 587)],
        [(190, 584), (230, 579), (272, 587), (317, 594), (328, 608)],
        [(203, 597), (230, 583), (272, 591), (306, 616), (320, 625)],
        [(212, 588), (230, 577), (270, 584), (298, 602), (308, 614)],
    ]
    far = [
        [(664, 580), (686, 568), (712, 556), (730, 548), (738, 543)],
        [(651.5, 571), (677, 560.5), (716, 545), (737, 532.5), (742, 531.5)],
        [(652, 580), (667, 577.5), (724, 552), (740, 544), (756, 539)],
        [(655, 604), (671, 583), (720, 578), (742, 557), (756, 566)],
        [(657.5, 622), (673, 614), (723, 597), (746, 592), (761, 588)],
        [(664, 621), (686, 612), (723, 599), (741, 594.5), (749, 600)],
        [(668, 612), (690, 602), (722, 590), (738, 586), (744, 591)],
    ]
    m = ["tunic"] * 5 + ["tunic_in"]
    tracetube(P, near, (7.0, 7.0, 7.2, 7.5, 7.8, 8.2, 8.2), (7.6, 7.8, 9.0, 9.9, 9.4, 7.7, 7.2), "tunic", (-0.1, 0.72, 1.0, 0.72, 0.05), mats=m)
    tracetube(P, far, (-9.4, -9.4, -9.4, -9.4, -9.4, -9.3, -9.3), (7.4, 7.6, 8.8, 9.7, 9.2, 7.7, 7.2), "tunic", (0.05, 0.66, 1.0, 0.76, -0.05), mats=m)
    return P


def arms():
    P = Part("Arms")
    near = [
        [(212, 566), (222, 562), (238, 562), (272, 572), (296, 590)],
        [(203, 600), (213, 594), (228, 594), (270, 608), (306, 630)],
        [(188, 656), (212, 663), (228, 673), (266, 674), (306, 671)],
        [(199, 736), (218, 729), (236, 730), (258, 729), (277, 738)],
        [(202.5, 778), (218, 775), (236, 775), (255, 774), (269, 778)],
        [(197, 807), (222, 805), (240, 806), (263, 803), (295, 813)],
        [(194.5, 842), (210, 842), (236, 842), (262, 838), (275, 838)],
        [(192.5, 875), (210, 877), (232, 876), (255, 873.5), (267, 869)],
    ]
    far = [
        [(668, 594), (694, 582), (722, 572), (738, 568), (744, 576)],
        [(657, 634), (688, 622), (727, 609), (742, 608), (750, 612)],
        [(662, 685), (695, 675), (722, 677), (745, 677), (767, 657)],
        [(694, 738), (712, 735), (738, 737), (751, 737), (764.5, 735)],
        [(709, 778), (724, 774), (740, 773), (753, 774), (764.5, 774)],
        [(695, 813), (728, 802), (745, 800), (758, 800), (770, 798)],
        [(728, 838), (736, 838), (747, 838), (760, 838), (774.5, 838)],
        [(736, 876), (748, 872), (757, 872.5), (769, 873), (778.5, 874)],
    ]
    d = (4.4, 5.0, 6.4, 5.0, 4.3, 4.0, 3.7, 3.3)
    o = [(-0.1, 0.72, 1.0, 0.68, 0.0)] * 5 + [(-0.1, 0.85, 1.0, 0.95, 0.5), (-0.15, 0.85, 1.0, 1.0, 0.72), (-0.2, 0.8, 1.0, 0.9, 0.35)]
    tracetube(P, near, (8.2, 8.6, 9.2, 11.0, 12.2, 14.0, 15.4, 16.6), d, "skin", o)
    o = [(0.0, 0.7, 1.0, 0.74, 0.0)] * 5 + [(0.7, 1.05, 1.1, 0.9, 0.0), (0.7, 1.05, 1.1, 0.9, 0.0), (0.4, 1.0, 1.1, 0.9, 0.0)]
    tracetube(P, far, (-9.3, -9.3, -9.0, -7.6, -6.8, -4.6, -3.0, -1.6), d, "skin", o)
    return P


def digit(P, st):
    """Finger from traced edges: (left px, right px, front depth, thickness, front break fraction)."""
    rings = []
    for l, r_, d, h, f in st:
        l, r_ = np.array(l, float), np.array(r_, float)
        at = lambda t, o: at_depth(*(l + (r_ - l) * t), d - h * o)
        rings.append([at(0, 0.42), at(f, 0), at(0.86, 0), at(1, 0.38), at(0.8, 1), at(0.2, 1)])
    P.loft(rings, "skin")


def nail(P, q):
    up = at_depth(0, 0, 10) - at_depth(0, 0, 0)
    t = [P.add(at_depth(*p)) for p in q]; u = [P.add(at_depth(*p) - up * 0.05) for p in q]
    P.strip(t, u, "nail", True); P.face(t, "nail"); P.face(u, "nail")


def hands():
    """Large hands; fingers and thumbs traced from each side's own view."""
    P = Part("Hands")
    digit(P, [((236, 858), (266, 850), 18.4, 3.0, 0.1), ((232, 876), (268, 870), 19.9, 3.2, 0.08), ((243, 925.5), (270, 912), 19.7, 2.9, 0.06), ((260, 953), (287.5, 942), 18.4, 2.4, 0.06), ((267, 960), (282, 957.5), 17.2, 1.6, 0.15)])
    digit(P, [((213, 858), (234, 858), 18.0, 2.8, 0.2), ((210, 877), (233, 876), 19.5, 3.1, 0.16), ((222, 928), (244.5, 927), 18.9, 2.8, 0.12), ((242, 947), (263, 956), 17.0, 2.4, 0.12), ((254, 957.5), (268, 960), 16.0, 1.6, 0.2)])
    digit(P, [((201, 858), (213, 858), 16.6, 2.6, 0.2), ((198, 876), (212, 877), 18.1, 2.9, 0.3), ((213, 922), (225, 930), 17.0, 2.6, 0.3), ((231, 940), (248, 949), 15.2, 2.2, 0.2), ((244, 949), (258, 957), 14.2, 1.5, 0.2)])
    digit(P, [((196, 858), (204, 858), 14.6, 2.3, 0.3), ((192.5, 874.5), (202, 876.5), 16.1, 2.7, 0.5), ((210, 922), (219, 927), 14.6, 2.4, 0.4), ((225, 935), (238, 944), 12.9, 2.0, 0.3), ((238, 945), (248, 950), 12.0, 1.4, 0.3)])
    digit(P, [((262, 812), (293, 813), 17.4, 2.8, 0.2), ((272, 843), (302, 840), 19.6, 3.5, 0.18), ((277, 872), (306.5, 872), 19.8, 3.4, 0.27), ((281, 893), (306, 893), 19.3, 3.0, 0.36), ((290, 905), (303, 905.5), 18.4, 1.9, 0.3)])
    nail(P, [(292.5, 888.5, 19.55), (304.5, 887, 19.55), (305.5, 900, 19.2), (293.5, 902.5, 19.1)])
    digit(P, [((742, 858), (775, 858), 0.6, 2.8, 0.2), ((736, 876), (778.5, 874), 2.4, 3.2, 0.3), ((732, 908), (760, 925), 2.4, 2.8, 0.25), ((711.5, 938), (736, 946), 2.0, 2.4, 0.2), ((709, 948), (721, 956), 1.4, 1.6, 0.3)])
    digit(P, [((736, 858), (773, 858), -2.2, 2.6, 0.2), ((732, 876), (776, 874), -0.7, 2.9, 0.2), ((724, 902), (757, 922), -0.5, 2.6, 0.2), ((706, 930), (732, 944), -0.7, 2.2, 0.2), ((704, 940), (715, 953), -1.1, 1.5, 0.3)])
    digit(P, [((736, 858), (770, 858), -4.8, 2.5, 0.2), ((732, 874), (772, 874), -3.6, 2.7, 0.2), ((722, 896), (752, 916), -3.3, 2.4, 0.2), ((704, 922), (728, 938), -3.3, 2.0, 0.2), ((702.5, 931), (711, 943), -3.5, 1.4, 0.3)])
    digit(P, [((738, 858), (766, 858), -7.2, 2.3, 0.2), ((735, 872), (767, 872), -6.4, 2.5, 0.2), ((726, 892), (748, 908), -5.9, 2.2, 0.2), ((710, 914), (726, 928), -5.6, 1.8, 0.2), ((706, 922), (713, 934), -5.6, 1.3, 0.3)])
    digit(P, [((704, 806), (730, 800), 0.2, 2.8, 0.2), ((696.5, 837), (730, 840), 3.0, 3.5, 0.14), ((697.5, 870), (724, 872), 3.3, 3.4, 0.14), ((697, 895), (720, 895), 3.0, 3.0, 0.2), ((702.5, 903), (714, 903), 2.3, 1.9, 0.3)])
    nail(P, [(701.5, 886, 3.22), (715, 887, 3.22), (715.5, 899.5, 2.8), (702, 898.5, 2.8)])
    return P


SK_L = [(364, 650), (361.5, 667), (345, 683), (326, 733), (314, 777), (302, 840), (290, 905), (282, 968), (269.5, 1061)]
SK_R = [(641, 650), (643.5, 667), (654.5, 681), (669, 736), (677.5, 777), (683.5, 840), (691, 905), (697, 968), (706, 1061)]
STAIN = [
    [(581, 1058), (596, 1045), (602, 1033), (610, 1028), (620, 1026), (628, 1016), (639, 1012), (641, 1043.5), (631, 1048), (626, 1060), (621, 1064), (612, 1063), (605, 1066.5), (590, 1066)],
    [(607, 1015), (612, 1005), (621, 1001), (622, 1005), (616, 1013), (609, 1016)], [(573, 1043), (576, 1036), (584, 1031.5), (588, 1031.5), (583, 1040), (576, 1044)], [(555, 1068), (559, 1062), (566, 1060.5), (564, 1066), (558, 1070)],
]


def skirt_e(py):
    """Half width, half depth and centre of the skirt section on a painted row."""
    py = np.clip(py, 660, 1061); t = (py - 660) / 401
    l = np.interp(py, [p[1] for p in SK_L], [p[0] for p in SK_L]); r = np.interp(py, [p[1] for p in SK_R], [p[0] for p in SK_R])
    k = 0.79 - 0.07 * t
    rx = (r - l) / 2 / 8.02 / np.hypot(C, k * S)
    cz = 4.2 - 3.3 * t
    return rx, k * rx, (((l + r) / 2 - 485.7) / 8.02 - cz * S) / C, cz


def skirt():
    P = Part("Skirt")
    pts = {}
    add = lambda n, x, y: pts.update({n: (x, y, ellipse_z(x, y, *(np.array(skirt_e(y)) * ([0.97, 0.95, 1, 1] if n[0] == "a" else 1))))})
    N = len(SK_L)
    for i, (a, b) in enumerate(zip(SK_L, SK_R)):
        for t, q, s in (("l", a, -1), ("r", b, 1)):
            rx, rz, _, cz = skirt_e(q[1]); pts[f"{t}{i}"] = (*q, cz + s * rz * rz * S / np.hypot(rx * C, rz * S))
    for n, x, y in (
        ("a1", 378, 657), ("a2", 421, 662), ("a3", 500, 667), ("a4", 611, 662), ("d1", 357, 700), ("d2", 309, 845), ("d3", 298, 960), ("h1", 291, 1067), ("h2", 320, 1075), ("h3", 430, 1087), ("h4", 500, 1086), ("h5", 645, 1078),
        ("f1", 420, 677), ("f2", 376, 790), ("f3", 340, 930), ("f4", 324, 1047), ("g1", 418, 780), ("g0", 414, 806), ("g2", 378, 905), ("m1", 447, 949), ("m2", 415, 1017), ("p1", 497, 684), ("p2", 480, 780), ("p3", 462, 870),
        ("q1", 612, 680), ("q2", 621, 780), ("q3", 639, 1000), ("u1", 552, 990),
    ):
        add(n, x, y)
    loop = [f"l{i}" for i in range(N)] + "h1 h2 h3 h4 h5".split() + [f"r{i}" for i in range(N - 1, -1, -1)] + "a4 a3 a2 a1".split()
    br = [b.split() for b in "a1 d1 d2 d3 h1|a2 f1 f2 f3 f4 h2|f1 g1 g0 g2 f4|f4 m1 m2 f4|a3 p1 p2 p3 m1 h3|a4 q1 q2 q3 h5|m2 h3|g0 p2|g2 m1|q3 u1 h4".split("|")]
    tris = sheet(pts, loop, br)
    fix = [k for k in pts if k[0] in "alr" or k in ("d2", "d3", "h1", "q3", "h5", "h4", "u1")]
    pos = solve(pts, tris, OCH, OCHRE, {"*": 1.5, **{k: 0.5 for k in loop}}, dark=["d2", "d3", "l4", "l5", "l6", "l7"], fixed=fix)
    for n, p in pos.items():
        P.add(p, n)
    P.front = tris
    # clay stain: its outline becomes mesh edges lying in the solved cloth
    uv, lines = dict(pts), list(br)
    for i, s in enumerate(STAIN):
        ks = [f"s{i}_{j}" for j in range(len(s))]
        for k, q in zip(ks, s):
            P.add(surface(P, tris, *q, 0), k); uv[k] = q
        lines.append(ks + ks[:1])
    outer = []
    for t in sheet(uv, loop, lines):
        c = np.mean([uv[k][:2] for k in t], 0)
        outer.append(([P.key[k] for k in t], "stain" if any(inside(c, s) for s in STAIN) else "tunic_side" if all(k[0] == "r" or k in ("q1", "q2", "q3", "h5") for k in t) else "tunic"))
    cols, rows = 9, []
    for i in range(N):
        rx, rz, cx, cz = skirt_e(SK_L[i][1])
        u, v = pos[f"l{i}"] - [cx, 0, cz], pos[f"r{i}"] - [cx, 0, cz]
        t0, t1 = np.arctan2(u[0] / rx, u[2] / rz), np.arctan2(v[0] / rx, v[2] / rz)
        t0 += 2 * np.pi if t0 < 0 else 0
        row = [P.key[f"r{i}"]]
        for c in range(1, cols):
            t = t1 + (t0 - t1) * c / cols
            k = 1 + (0.035 if c % 2 else -0.03) * min(1, max(0, (i - 1) / 5)) + (0.03 if 2 < i < 7 and 2 < c < 7 else 0)
            row.append(P.add([cx + rx * k * np.sin(t), (u[1] * c + v[1] * (cols - c)) / cols - 0.8 * np.sin(np.pi * c / cols) * (i == N - 1), cz + rz * k * np.cos(t)]))
        row.append(P.key[f"l{i}"]); rows.append(row)
    for a, b in zip(rows, rows[1:]):
        for i in range(cols):
            outer.append(([a[i], a[i + 1], b[i + 1], b[i]], "tunic"))
    for f, m in outer:
        P.face(f, m)
    n = len(P.v); v = np.array(P.v); c = np.array([0.4, 0, 2.5])
    r = np.linalg.norm((v - c)[:, [0, 2]], axis=1); k = 1 - 0.9 / r
    P.v += list(c + (v - c) * np.c_[k, np.ones(n), k])
    for f, _ in outer:
        P.face([i + n for i in f], "tunic_in")
    hem = [P.key[k] for k in f"l{N-1} h1 h2 h3 h4 h5 r{N-1}".split()] + rows[-1][1:]
    top = [P.key[k] for k in "l0 a1 a2 a3 a4 r0".split()] + rows[0][1:]
    for line in (hem, top):
        for a, b in zip(line, line[1:]):
            P.face([a, b, b + n, a + n], "tunic")
    return P


def belt(K):
    P = Part("Belt")
    n, rings = 22, []
    ax, az, cx, cz = WAIST; ax, az = ax + 0.45, az + 0.5
    for i in range(n):
        a = 2 * np.pi * (i + 0.5) / n
        x, z = ax * np.sin(a), az * np.cos(a)
        t = 640.5 + 0.56 * (z + cz) - 0.5; b = t + 29
        rings.append([[cx + x * s, row_y(py, cz + z * s), cz + z * s] for s, py in ((1.0, t), (1.012, (t + b) / 2), (1.0, b), (0.93, b - 1), (0.93, t + 1))])
    ids = [[P.add(p) for p in r] for r in rings]
    for i in range(n):
        P.strip(ids[i], ids[(i + 1) % n], "belt", True)
    z = lambda px: ellipse_z(px, 665, ax, az, cx, cz)
    B = Part("Buckle")  # plain leather keeper wrapped round the belt
    f = [(516, 653), (544, 652.5), (544, 684), (516, 685.5)]
    r = [(513.5, 648.5), (546, 648), (546.5, 687), (513, 688.5)]
    sec = [[at_z(x, y, z(x) + h) for x, y in q] for q, h in ((f, 1.15), (r, 0.8), (r, -0.3))]
    B.loft(sec, "belt")
    T = Part("Belt tail")
    left, right = [(516, 684), (516.5, 740), (517.5, 800), (519, 864)], [(543, 684), (544, 740), (545, 800), (546, 849)]
    rows = []
    for l, q in zip(left, right):
        ds = [project(surface(K, K.front, *p, 0))[2] for p in (l, q)]
        d = max(ds); d0, d1 = (ds[0] + d) / 2, (ds[1] + d) / 2
        if l[1] < 700:
            d0, d1 = d0 + 0.3, d1 + 0.3
        rows.append([at_depth(*l, d0 + 0.75), at_depth(*q, d1 + 0.75), at_depth(*q, d1 + 0.2), at_depth(*l, d0 + 0.2)])
    ids = [[T.add(p) for p in r] for r in rows]
    for a, b in zip(ids, ids[1:]):
        T.strip(a, b, "belt", True)
    T.face(ids[0], "belt"); T.face(ids[-1], "belt")
    return P, B, T


def legs():
    P, Q = Part("Breeches"), Part("Shins")
    near = [
        [(345, 760), (362, 760), (395, 762), (432, 762), (470, 760)],
        [(314, 900), (338, 900), (382, 902), (432, 902), (478, 900)],
        [(291, 1060), (318, 1064), (348, 1062), (422, 1066), (469, 1062)],
        [(287, 1090), (317, 1105), (348, 1096), (421, 1118), (459, 1118)],
        [(270, 1200), (308, 1205), (343, 1195), (396, 1190), (438, 1182)],
        [(288, 1258.5), (310, 1246), (332, 1233.5), (392, 1257), (434, 1241)],
        [(303, 1263), (320, 1267.5), (338, 1270), (375, 1270), (407, 1265)],
        [(313, 1252), (325, 1256), (340, 1258), (370, 1258), (394, 1254)],
    ]
    far = [
        [(500, 760), (530, 760), (580, 762), (612, 762), (636, 760)],
        [(502, 900), (533, 900), (580, 902), (626, 902), (656, 900)],
        [(504, 1060), (536, 1064), (572, 1066), (640, 1062), (665, 1058)],
        [(499, 1115), (534, 1140), (572, 1124), (638, 1123), (654, 1130)],
        [(494, 1174), (527, 1160), (578, 1168), (632, 1166), (657, 1168)],
        [(500, 1200), (525, 1195), (575, 1219), (627, 1219), (659, 1193)],
        [(510.5, 1249), (535, 1254), (566, 1259), (612, 1256), (636, 1253)],
        [(526, 1244), (542, 1249), (566, 1251), (602, 1250), (622, 1246)],
    ]
    dn = (7.0, 7.8, 9.0, 9.6, 10.4, 9.6, 6.6, 5.6); df = (7.2, 8.4, 10.0, 10.4, 10.6, 10.4, 7.2, 5.6)
    tracetube(P, near, (3.4, 3.8, 3.6, 3.2, 2.0, 1.2, 1.0, 1.0), dn, "breeches", (-0.1, 0.66, 1.0, 0.72, 0.05), bow=0.2)
    tracetube(P, far, (-3.2, -4.0, -5.4, -6.0, -7.0, -7.6, -8.6, -8.8), df, "breeches", (0.0, 0.7, 1.0, 0.7, 0.0), bow=0.2)
    near = [
        [(303, 1230), (325, 1230), (357, 1232), (385, 1231), (404, 1230)],
        [(304.5, 1268), (323, 1282), (356, 1288), (384, 1282), (398, 1268)],
        [(308, 1308), (324, 1310), (353, 1311), (378, 1310), (388, 1306)],
        [(312, 1355), (324, 1356), (352, 1357), (372, 1356), (380, 1354)],
    ]
    far = [
        [(522, 1220), (550, 1220), (594, 1222), (612, 1221), (627, 1220)],
        [(525.5, 1262), (550, 1274), (592, 1283), (609, 1276), (622, 1260)],
        [(533, 1310), (554, 1312), (591, 1313), (605, 1311), (613, 1308)],
        [(540, 1350), (556, 1352), (588, 1353), (600, 1352), (607, 1350)],
    ]
    d = (6.2, 5.9, 4.6, 3.6)
    tracetube(Q, near, (1.0, 1.0, 0.8, 0.8), d, "skin", (0.0, 0.7, 1.0, 0.6, 0.0))
    tracetube(Q, far, (-8.8, -9.0, -9.6, -9.8), d, "skin", (0.0, 0.66, 1.0, 0.7, 0.0))
    return P, Q


BOOTS = {-1: (17.3, -3.6, 25.0, 1.07), 1: (13.8, -6.2, 32.0, 1.07)}  # ankle x and z, turn-out, scale


def boots():
    P = Part("Boots")

    def ring(h, pts):
        """pts: half outline from heel to toe as (forward, half width); h scalar or per point."""
        hs = np.broadcast_to(h, len(pts))
        return [(f, w, y) for (f, w), y in zip(pts, hs)] + [(f, -w, y) for (f, w), y in list(zip(pts, hs))[::-1]]

    for s in (-1, 1):
        x0, z0, turn, k = BOOTS[s]
        a = np.radians(turn)

        def place(r):
            return [np.array([s * (x0 + k * (f * np.sin(a) + w * np.cos(a))), h, z0 + k * (f * np.cos(a) - w * np.sin(a))]) for f, w, h in r]

        shaft = [
            ring(16.5, [(-4.9, 2.1), (-2.6, 4.9), (2.0, 4.9), (4.8, 2.1)]),
            ring(19.6, [(-5.0, 2.2), (-2.7, 5.05), (2.1, 5.05), (4.9, 2.2)]),
            ring([20.0, 19.8, 19.3, 19.0], [(-5.7, 2.5), (-3.0, 5.7), (2.4, 5.7), (5.5, 2.5)]),
            ring([13.4, 13.2, 12.6, 12.6], [(-5.4, 2.5), (-2.8, 5.3), (2.6, 5.2), (5.6, 2.9)]),
        ]
        foot = [
            ring([13.4, 13.2, 12.8, 12.6, 12.6], [(-5.4, 2.5), (-2.8, 5.3), (0.6, 5.3), (2.6, 5.2), (5.6, 2.9)]),
        ]
        ids = [[P.add(p) for p in place(r)] for r in shaft]
        P.fan(ids[0], "boot")
        for u, v in zip(ids, ids[1:]):
            P.strip(u, v, "boot", True)
        top = ids[-1]  # heel, side back, side front, shin, mirrored
        r2 = [P.add(p) for p in place(ring([8.6, 8.2, 7.6, 8.4], [(-6.2, 3.0), (-3.2, 5.9), (6.2, 6.2), (11.6, 3.5)]))]
        r3 = [P.add(p) for p in place(ring([6.0, 5.6, 5.0, 6.0], [(-6.5, 3.2), (-3.2, 6.1), (10.6, 6.6), (16.9, 3.6)]))]
        r4 = [P.add(p) for p in place(ring([3.6, 3.4, 3.4, 3.6], [(-6.8, 3.4), (-3.2, 6.3), (12.4, 7.0), (18.5, 3.5)]))]
        r5 = [P.add(p) for p in place(ring([2.6, 2.6, 2.6, 2.6], [(-6.0, 3.0), (-3.2, 5.6), (12.2, 6.2), (17.4, 3.0)]))]
        for u, v in ((top, r2), (r2, r3), (r3, r4), (r4, r5)):
            P.strip(u, v, "boot", True)
        P.fan(r5, "sole")
        heel = [(-6.9, 3.4), (-3.3, 6.35), (-1.0, 6.3)]
        P.loft([place(ring(h, [(f * e, w * e) for f, w in heel])) for h, e in ((3.9, 0.98), (3.3, 1.0), (0.0, 0.985))], "sole")
        fore = [(2.6, 6.35), (6.8, 6.75), (12.6, 7.1), (17.4, 5.4), (18.8, 3.3)]
        low = [(4.6, 6.3), (6.8, 6.7), (12.6, 7.0), (17.4, 5.3), (18.7, 3.2)]
        P.loft([place(ring(3.7, [(f - 0.2, w * 0.98) for f, w in fore])), place(ring(3.2, fore)), place(ring(0.0, low))], "sole")
    return P


def parts():
    T = tunic_top()
    K = skirt()
    B, U, L = belt(K)
    bl, cd = bell(T)
    br, sh = legs()
    return [T, cuffs(), K, B, U, L, bl, cd, arms(), hands(), br, sh, boots()]
