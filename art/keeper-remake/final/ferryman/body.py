"""Clothing, limbs and leather traced from the painting; hidden sides authored to match."""
import numpy as np
from kit import C, R, S, Part, at_depth, at_z, fit_light, inside, mid, normals, project, relief, sheet, tones

W = np.array([0.35, 0.5, 0.15])
OCHRE = np.array([196, 132, 38]) @ W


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
    nb0=(394, 249, -4), nb1=(413, 265, 0), nb2=(440, 280, 5.5), nb3=(498, 302, 11.5), nb4=(520, 340, 14.8), nb5=(533, 347, 15.6), nb6=(548, 341, 15.4), nb7=(553, 306, 13.2), nb8=(591, 286, 8), nb9=(592, 268, 3.5),
    sh=(337, 297, 2.5), l1=(298, 291, -3.5), l2=(246, 344, -4), s3=(280, 351, 3.5), l3=(194, 480, -5), s4=(249, 464, 4), s5=(280, 505, 4.5), l4=(200, 501, -5),
    c0=(206, 530, -5), c1=(250, 532, 3), c2=(285, 537, 3.5), c3=(322, 552, 1.5),
    s6=(338, 399, 4), s7=(317, 492, 4), s8=(339, 520, 3.2), s9=(325, 541, 2.2), sf=(352, 357, 5), i1=(368, 430, 4), i2=(351, 470, 3.5), ax=(376, 416, 4), ap=(380, 403, 8),
    t1=(378, 438, 4), t2=(364, 505, 0), t3=(359, 550, -3), t4=(338, 580, -4), t5=(334, 618, -4.4),
    ch1=(458, 427, 18), chc=(553, 446, 19.5), ch3=(584, 437, 19.2), ch2=(651, 416, 15.5), f1=(430, 483, 16.5), f7=(362, 597, 6), f3=(383, 588, 11), f4=(555, 554, 19.5), f5=(525, 575, 18.4), f6=(410, 627, 12.5), f0=(349, 620, 3),
    ch4=(640, 560, 14), f8=(651, 575, 13), f9=(600, 630, 15.5), f10=(490, 629, 16.6), fm=(556, 632, 17), fx=(555.7, 607, 17.6),
    w0=(335, 630, -4.4), w1=(350, 634, 2.5), w2=(410, 641, 11.5), w3=(490, 645, 15.3), w4=(556, 647, 15.6), w5=(600, 645, 14), w6=(645, 638, 4.4),
    u5=(645, 624, 4.4), u4=(668, 585, 5), u3=(654, 550, 6), u2=(655, 460, 7), xx=(664, 436, 5),
    r0=(678, 308, 2.5), e2=(726, 377, -2), e3=(743, 477, -4), e4=(754, 501, -4), d0=(752, 530, -4), d1=(725, 545, 0), d2=(690, 555, 0), d3=(664, 562, -3),
    r1=(675, 340, 6), r2=(677, 394, 5), r3=(686, 425, 3.6), r4=(688, 507, 1.5), r5=(721, 520, 1.5), q1=(668, 450, 1.2), q2=(662, 500, -1), q3=(660, 530, -2),
)
TOP_LOOP = "nb0 nb1 nb2 nb3 nb4 nb5 nb6 nb7 nb8 nb9 r0 e2 e3 e4 d0 d1 d2 d3 q3 q2 q1 xx u2 u3 u4 u5 w6 w5 w4 w3 w2 w1 w0 t5 t4 t3 t2 t1 ax i1 i2 s8 s9 c3 c2 c1 c0 l4 l3 l2 l1".split()
TOP_BREAKS = [b.split() for b in (
    "nb1 sh l1", "sh s3 l2", "sh ch1 chc ch3 ch2 r1", "sh sf ap", "sf i1", "s3 s6 i1", "s6 s7 s5 s4 l3", "s7 s8", "s3 s4", "s5 s9", "s5 l4", "ap ax", "s6 i2",
    "ch1 f1 t3", "ch1 t2", "t4 f7 f3 f4 f5 f6", "f7 f0", "ch3 ch4 f8", "f10 fx f8 f9", "f8 u4", "chc f4 fx fm", "t5 f0 f6 f10 fm f9 u5",
    "r0 r1 r2 r3 e2", "r2 xx", "ch2 xx", "ch2 u2", "r3 r4 r5 e3", "r4 q3", "r3 q1", "r5 e4", "ch4 u3", "ap t1", "ap ch1", "c1 s5", "f4 ch4",
)]


def tunic_top():
    P = Part("Tunic")
    for n in "t5 f0 f6 f10 fm f9 u5 w0 w1 w2 w3 w4 w5 w6".split():
        k = (19.0, 15.0) if n[0] == "w" else (19.7, 15.6)
        TOP[n] = (*TOP[n][:2], ellipse_z(*TOP[n][:2], *k))
    tris = sheet(TOP, TOP_LOOP, TOP_BREAKS)
    hid = "c0 c1 c2 c3 d0 d1 d2 d3 w0 w1 w2 w3 w4 w5 w6 q1 q2 q3 xx t5 f0 f6 f10 fm f9 u5".split()
    edge = {k: 0.5 for k in "nb0 nb1 nb2 nb3 nb4 nb5 nb6 nb7 nb8 nb9 l1 l2 l3 l4 e2 e3 e4 t1 t2 t3 t4 t5 u2 u3 u4 u5 ax i1 i2 s8 s9".split()}
    pos = solve(TOP, tris, OCH, OCHRE, {"*": 2.2, **edge, **{f"nb{i}": 0.6 for i in range(10)}, "r0": 1.5}, dark=hid[:19] + ["t1", "i1", "ax"], fixed=hid)
    for n, p in pos.items():
        P.add(p, n)
    for t in tris:
        P.face(t, "tunic")
    P.front = tris
    back = {}

    flat = {}

    def b(n, x, py, z, real=None):
        flat[n] = (x, row_y(py, z))
        back[n] = np.array([x if real is None else real, row_y(py, z), z])

    b("n1", -7.6, 252, -9.6); b("n2", 0, 250, -11.2); b("n3", 7.6, 252, -9.6)
    for s, t in ((-1, "l"), (1, "r")):
        b("A" + t, s * 10, 296, -13.2); b("B" + t, s * 19, 312, -10.6); b("C" + t, s * 11.5, 382, -16.8); b("D" + t, s * 20, 378, -12.6)
        b("E" + t, s * 9.5, 452, -16.0); b("F" + t, -13.6 if s < 0 else 17.2, 446, -6.5, s * 18.9); b("G" + t, s * 11, 528, -15.0); b("H" + t, -14.8 if s < 0 else 16.6, 545, -6.5, s * 19.8)
        b("I" + t, s * 12.5, 588, -16.2); b("J" + t, s * 17.2, 590, -8.0, s * 19.2); b("K" + t, s * 12.6, 622, -13.4); b("L" + t, s * 17.6, 624, -8.4)
        b("a" + t, s * 27, 352, -11.2); b("b" + t, s * 31.5, 408, -11.8); b("c" + t, s * 26, 414, -13.4); b("d" + t, s * (21.2 if s < 0 else 24.0), 432, -9.6, s * 21.6)
        b("e" + t, s * 33.4, 470, -12.0); b("f" + t, s * 27.8, 478, -13.8); b("g" + t, s * (22.8 if s < 0 else 24.6), 482, -9.2, s * 22.0)
        b("h" + t, s * 33.5, 534, -11.4); b("i" + t, s * 28.5, 536, -13.0); b("j" + t, s * 24.8, 538, -8.8, s * 22.8)
    b("A0", 0, 300, -13.6); b("C0", 0, 384, -15.6); b("E0", 0, 450, -14.6); b("G0", 0, 530, -13.8); b("I0", 0, 592, -16.0); b("K0", 0, 624, -14.0)
    loop = ["nb0", "n1", "n2", "n3"] + TOP_LOOP[TOP_LOOP.index("nb9"):TOP_LOOP.index("d0") + 1] + ["hr", "ir", "jr"] + TOP_LOOP[TOP_LOOP.index("d3"):TOP_LOOP.index("w6") + 1]
    loop += ["Lr", "Kr", "K0", "Kl", "Ll"] + TOP_LOOP[TOP_LOOP.index("w0"):TOP_LOOP.index("c3") + 1] + ["jl", "il", "hl"] + TOP_LOOP[TOP_LOOP.index("c0"):]
    uv = {n: (pos[n][0], pos[n][1]) if n in pos else flat[n] for n in loop}
    uv.update({n: p for n, p in flat.items() if n not in uv})
    br = ["n2 A0 C0 E0 G0 I0 K0", "Al A0 Ar", "Cl C0 Cr", "El E0 Er", "Gl G0 Gr", "Il I0 Ir"]
    for t in "lr":
        br += [x.replace("*", t) for x in ("n%s A* C* E* G* I* K*" % (1 if t == "l" else 3), "A* B* D* %s" % ("ax" if t == "l" else "xx"), "%s F* H* J* L*" % ("t1" if t == "l" else "u2"), "C* D*", "E* F*", "G* H*", "I* J*", "B* a* c* f* i*", "a* b* e* h*", "D* c* b*", "d* g* j*", "D* d* c*", "g* f* e*")]
    tb = sheet(uv, loop, [x.split() for x in br])
    for n, p in back.items():
        P.add(p, n)
    for t in tb:
        P.face(t, "tunic")
    ring = lambda ns: [P.key[n] for n in ns]
    P.fan(ring("c0 c1 c2 c3 jl il hl".split()), "tunic_in"); P.fan(ring("d0 d1 d2 d3 jr ir hr".split()), "tunic_in")
    P.fan(ring("w0 w1 w2 w3 w4 w5 w6 Lr Kr K0 Kl Ll".split()), "tunic_in")
    P.fan(ring("nb0 nb1 nb2 nb3 nb4 nb5 nb6 nb7 nb8 nb9 n3 n2 n1".split()), "tunic_in", (0, -1.5, 0))
    return P


def collar(T):
    P = Part("Collar")
    low = [T.v[T.key[f"nb{i}"]] for i in range(10)] + [T.v[T.key[k]] for k in ("n3", "n2", "n1")]
    top = [at_z(*q) for q in ((408, 234, -5), (420, 245, -1.6), (447, 266, 4.4), (507, 290, 10.4), (529, 335, 14.3), (534.5, 338.5, 15), (540, 335, 14.6), (543, 291, 11.4), (571, 271, 6.6), (577, 252, 2.2))]
    top += [np.array([x, row_y(py, z), z]) for x, py, z in ((6.6, 239, -8.0), (0, 237, -9.6), (-6.6, 239, -8.0))]
    for i in range(10):
        q = project(top[i]); top[i] = at_z(q[0], q[1], top[i][2] + 0.8 * (low[i][2] - TOP[f"nb{i}"][2]))
    rings = []
    for i, (l, t) in enumerate(zip(low, top)):
        c = np.array([0, t[1], 1.5])
        out = (l - [0, l[1], 1.5]) / np.linalg.norm(l - [0, l[1], 1.5])
        front = 3 <= i <= 7
        out = np.array([0, 0.1, 1.0]) if front else out
        lift = 0.45
        inn = -out if not front else np.array([0, 0, -1.0])
        rings.append([l + out * lift, t + out * 0.32, t + inn * 0.35 + [0, -0.1, 0], l + inn * (0.9 if front else 1.6) + [0, 0.4, 0]])
    ids = [[P.add(p) for p in r] for r in rings]
    n = len(ids)
    for i in range(n):
        a, b = ids[i], ids[(i + 1) % n]
        for k, m in ((0, "tunic"), (1, "tunic"), (2, "tunic_in"), (3, "tunic_in")):
            P.face([a[k], b[k], b[(k + 1) % 4], a[(k + 1) % 4]], m)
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
    c = surface(T, T.front, 543, 362, 0)
    axis = c + [0, 0, 2.0]
    k = 1 / 7.97
    n = 10
    rows = [(346, 5), (349.5, 8.5), (356, 10), (365, 12.5), (369.5, 16.5), (374, 17.8), (376.5, 17.0)]
    rings = []
    for py, r in rows:
        y = row_y(py, axis[2])
        rings.append([[axis[0] + r * k * np.cos(a), y, axis[2] + r * k * np.sin(a)] for a in 2 * np.pi * np.arange(n) / n])
    rings.append([[axis[0] + 13 * k * np.cos(a), row_y(368, axis[2]), axis[2] + 13 * k * np.sin(a)] for a in 2 * np.pi * np.arange(n) / n])
    P.loft(rings, "brass", mats=["brass"] * 6 + ["bell_in"])
    P.m = [("bell_in" if i >= 7 * n + n else m) for i, m in enumerate(P.m)]
    y = lambda py: row_y(py, axis[2])
    P.loft([[[axis[0] + 3.6 * k * np.cos(a), y(py), axis[2] + 3.6 * k * np.sin(a)] for a in np.radians([0, 60, 120, 180, 240, 300])] for py in (366, 381)], "brass")
    # hanging loop
    loop = []
    for a in np.radians(np.arange(0, 360, 45)):
        o = np.array([0, np.sin(a), np.cos(a)])
        m = np.array([axis[0], y(341.5), axis[2] - 0.3]) + o * [0, 0.62, 0.55]
        loop.append([m + o * 0.17, m + [0.2, 0, 0], m - o * 0.17, m - [0.2, 0, 0]])
    ids = [[P.add(p) for p in r] for r in loop]
    for i in range(8):
        P.strip(ids[i], ids[(i + 1) % 8], "brass", True)
    Q = Part("Cord")
    path = [at_z(519, 330, 15.4), at_z(524, 336.5, 15.9), at_z(531, 341.5, 16.4), at_z(538, 342.5, 16.6), at_z(544, 338.5, 16.3), at_z(548.5, 330.5, 15.8)]
    tube(Q, path, [0.22, 0.38, 0.42, 0.42, 0.38, 0.22], "cord", 5)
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


def tracetube(P, rows, center, depth, mat, offs=(-0.12, 0.74, 1.0, 0.7, 0.0), caps=(True, True), mats=None):
    """Loft rows of five traced front columns, closing the hidden side with a mirrored bow."""
    rings = []
    each = offs if np.ndim(offs) == 2 else [offs] * len(rows)
    for row, c, h, of in zip(rows, center, depth, each):
        q = np.array(row, float)
        f = [at_depth(*p, c + h * o) for p, o in zip(q, of)]
        for t, o in ((0.80, -0.70), (0.5, -1.0), (0.2, -0.74)):
            e = q[0] + (q[-1] - q[0]) * t
            near = np.interp(e[0], q[:, 0], q[:, 1])
            f.append(at_depth(e[0], 2 * e[1] - near, c + h * o))
        rings.append(f)
    return P.loft(rings, mat, caps=caps, mats=mats)


def cuffs():
    P = Part("Cuffs")
    near = [
        [(212, 512), (232, 510), (276, 512), (300, 528), (316, 546)],
        [(199, 501), (228, 500), (280, 504.5), (306, 523), (326, 541)],
        [(173, 518), (224, 510.5), (282, 515), (312, 534), (331, 551)],
        [(170.5, 542), (232, 547), (286, 528), (320, 556), (334, 556.5)],
        [(168, 567), (222, 552.5), (262, 562), (298, 577), (318, 596)],
        [(188, 596), (215, 566), (254, 570), (287, 587), (299, 617)],
        [(197, 575), (216, 560), (252, 562), (284, 575), (292, 595)],
    ]
    far = [
        [(668, 566), (690, 556), (722, 532), (738, 524), (744, 515)],
        [(655, 562), (680, 545.5), (721, 521), (741, 513), (754, 501)],
        [(650, 574), (679, 553), (724, 524), (752, 507), (774, 516)],
        [(647, 590), (679.5, 566), (740, 550), (772, 518), (776, 543)],
        [(650, 618), (680, 598), (728, 573), (770, 565), (777, 570)],
        [(660, 626), (690, 604), (728, 583), (757, 577), (763, 589)],
        [(670, 606), (692, 592), (728, 574), (750, 570), (755, 578)],
    ]
    dep = (7.0, 7.6, 9.0, 9.6, 9.2, 7.7, 7.2)
    m = ["tunic"] * 5 + ["tunic_in"]
    for rows, c, off in ((near, (7.0, 7.0, 7.2, 7.4, 7.6, 7.8, 7.8), (-0.1, 0.72, 1.0, 0.72, 0.05)), (far, (-14.4, -14.4, -14.6, -14.8, -15, -15, -15), (0.05, 0.62, 0.95, 0.8, -0.05))):
        ids = tracetube(P, rows, c, dep, "tunic", off, caps=(True, True), mats=m)
    return P


def arms():
    P = Part("Arms")
    near = [
        [(215, 540), (228, 536), (250, 537), (275, 545), (285, 556)],
        [(193, 574), (216, 561), (250, 562), (283, 578), (292, 592)],
        [(188.5, 589), (215, 575), (252, 579.5), (289, 604), (298, 612)],
        [(180, 641), (209, 629), (246, 627), (294, 646), (298, 651)],
        [(192.5, 707), (217, 704), (258.5, 701), (262, 704), (274.5, 710)],
        [(194.5, 748), (220, 747), (255, 748), (260, 750), (267.5, 754)],
        [(197, 768), (224, 757.5), (258, 772), (268, 767), (282, 772)],
        [(191.5, 800), (224, 800), (256, 803), (268, 803), (296, 798)],
        [(187.5, 837), (205, 838.5), (226, 838.5), (258, 838), (263, 829)],
    ]
    far = [
        [(676, 560), (693, 552), (720, 538), (738, 530), (744, 538)],
        [(664, 612), (690, 604), (728, 580), (752, 572), (758, 580)],
        [(660, 626), (687.5, 627), (728, 596), (756, 586.5), (763, 592)],
        [(666, 667), (688, 653), (738, 633), (763, 632), (778.5, 639)],
        [(702, 720), (727.5, 706), (735, 704), (766, 700), (775, 721)],
        [(717, 760), (733.5, 751), (740, 750.5), (767, 751), (778.5, 750)],
        [(709.5, 781), (717, 774), (744, 776), (771, 772), (778, 768)],
        [(705, 797), (711, 799), (742, 801), (776, 802), (783.5, 802)],
        [(736, 831), (749, 838), (757, 837), (780, 835), (789, 837)],
    ]
    d = (5.0, 5.8, 6.3, 6.5, 4.6, 3.5, 3.2, 2.9, 2.6)
    tracetube(P, near, (7.5, 7.8, 8.0, 8.4, 10.3, 12.2, 12.6, 13.0, 13.2), d, "skin", [(-0.1, 0.72, 1.0, 0.62, 0.05)] * 6 + [(-0.1, 0.85, 1.0, 0.95, 0.5), (-0.15, 0.85, 1.0, 1.0, 0.72), (-0.2, 0.8, 1.0, 0.9, 0.2)])
    tracetube(P, far, (-15.4, -15.2, -15, -14.4, -12.6, -11.4, -11.0, -10.9, -11.2), d, "skin", [(0.05, 0.62, 0.7, 0.98, 0.0)] * 6 + [(0.7, 1.2, 1.1, 0.9, 0.0), (1.2, 1.7, 1.2, 0.95, 0.0), (0.4, 1.0, 1.1, 0.9, 0.0)])
    return P


def slab(P, pts, loop, breaks, back, mat, shrink=0.9):
    """Traced front sheet with a softened copy behind it, joined round the rim."""
    tris = sheet(pts, loop, breaks)
    c = np.mean([pts[k][:2] for k in loop], 0)
    f = {k: P.add(at_depth(*v)) for k, v in pts.items()}
    b = {}
    for k, v in pts.items():
        q = c + (np.array(v[:2]) - c) * (shrink if k in loop else 1.0)
        b[k] = P.add(at_depth(*q, v[2] - (back[k] if isinstance(back, dict) and k in back else back["*"] if isinstance(back, dict) else back)))
    for t in tris:
        P.face([f[k] for k in t], mat); P.face([b[k] for k in t], mat)
    for a, d in zip(loop, loop[1:] + loop[:1]):
        P.face([f[a], f[d], b[d], b[a]], mat)
    return f, b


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
    """Fingers and thumbs; each side is traced from its own view in the painting."""
    P = Part("Hands")
    digit(P, [((225, 822), (257, 822), 14.6, 2.2, 0.1), ((224.5, 838.8), (259, 838.3), 15.7, 2.7, 0.08), ((239, 887), (264, 880), 14.9, 2.5, 0.06), ((262, 911), (285.5, 900), 12.6, 2.2, 0.06), ((270, 918), (284, 911), 11.5, 1.5, 0.15)])
    digit(P, [((204, 822), (226, 822), 14.2, 2.2, 0.2), ((203, 838.8), (227, 838.8), 15.4, 2.7, 0.16), ((217, 888), (242, 889), 14.2, 2.5, 0.12), ((237, 907), (264, 911), 11.8, 2.2, 0.12), ((250, 915), (270, 918), 10.7, 1.5, 0.2)])
    digit(P, [((195, 822), (206, 822), 13.0, 2.2, 0.2), ((192, 838), (207, 838.8), 14.5, 2.6, 0.3), ((206, 881), (221, 888), 12.9, 2.4, 0.3), ((222, 898), (243, 907), 10.6, 2.1, 0.2), ((236, 906), (252, 914), 9.5, 1.4, 0.2)])
    digit(P, [((192, 822), (199, 822), 11.2, 2.0, 0.3), ((187.5, 837.3), (198, 838.8), 12.7, 2.4, 0.5), ((200, 872), (212, 882), 11.0, 2.2, 0.4), ((214, 889), (229, 900), 8.9, 1.9, 0.3), ((226, 898), (239, 906), 7.9, 1.3, 0.3)])
    digit(P, [((262, 778), (282, 780), 13.4, 2.2, 0.2), ((265.5, 801), (297, 799.5), 15.7, 3.0, 0.12), ((269, 838), (301, 836), 15.7, 3.0, 0.27), ((273, 860), (302, 866.5), 15.4, 2.7, 0.36), ((282, 872.5), (299, 872), 14.8, 1.7, 0.3)])
    nail(P, [(285.5, 853.5, 15.62), (297.2, 852, 15.62), (299, 865.5, 15.52), (286.5, 867.5, 15.46)])
    digit(P, [((752, 822), (782, 822), -9.4, 2.4, 0.2), ((748.5, 838.2), (789, 837.3), -8.3, 2.7, 0.05), ((741.5, 872), (770.5, 887), -8.4, 2.5, 0.1), ((722, 892), (748, 908), -8.9, 2.2, 0.1), ((715, 899), (724, 913), -9.4, 1.6, 0.3)])
    digit(P, [((742, 822), (782, 822), -11.6, 2.2, 0.2), ((738, 838), (788, 838), -11.0, 2.5, 0.2), ((730, 866), (769, 886), -11.0, 2.4, 0.2), ((714, 882), (744, 908), -11.2, 2.2, 0.2), ((709.5, 891), (718, 910), -11.4, 1.6, 0.3)])
    digit(P, [((744, 822), (780, 822), -13.8, 2.2, 0.2), ((740, 838), (786, 838), -13.4, 2.4, 0.2), ((734, 864), (766, 884), -13.3, 2.3, 0.2), ((719, 880), (742, 904), -13.4, 2.0, 0.2), ((713, 889), (721, 906), -13.5, 1.5, 0.3)])
    digit(P, [((748, 822), (778, 822), -15.8, 2.0, 0.2), ((744, 838), (783, 838), -15.6, 2.2, 0.2), ((740, 860), (763, 878), -15.4, 2.1, 0.2), ((727, 874), (742, 896), -15.4, 1.8, 0.2), ((721, 883), (729, 898), -15.4, 1.3, 0.3)])
    digit(P, [((716, 778), (740, 778), -8.0, 2.2, 0.2), ((704, 799.5), (741.5, 802), -5.7, 3.0, 0.17), ((707, 837), (734, 838.5), -5.4, 3.0, 0.14), ((706, 862), (729.5, 865), -5.6, 2.7, 0.2), ((711, 871.5), (724, 873), -6.1, 1.7, 0.3)])
    nail(P, [(712.5, 852, -5.47), (726.5, 853, -5.47), (727.5, 866, -5.58), (711.5, 865, -5.55)])
    return P


def ellipse_z(px, py, rx, rz):
    """Front intersection of a pixel ray with an upright elliptic cylinder."""
    a, b = at_depth(px, py, -60.0), at_depth(px, py, 60.0)
    d = b - a
    q = np.array([1 / rx**2, 0, 1 / rz**2])
    A, B, K = (d * d * q).sum(), 2 * (a * d * q).sum(), (a * a * q).sum() - 1
    D = max(B * B - 4 * A * K, 0)
    return (a + d * (-B + np.sqrt(D)) / (2 * A))[2]


SK_L = [(341, 636), (337, 646), (320, 675), (307, 718), (293, 785), (272, 905), (261.5, 974), (248, 1042)]
SK_R = [(639, 640), (643, 653), (655, 678), (664, 716), (675, 787), (693.5, 905), (704, 974), (714, 1042)]


def skirt_r(py):
    py = max(py, 653)
    l = np.interp(py, [p[1] for p in SK_L], [p[0] for p in SK_L]); r = np.interp(py, [p[1] for p in SK_R], [p[0] for p in SK_R])
    ext = (r - l) / 2 / 7.97
    rx = ext / np.hypot(C, 0.76 * S)
    return rx, 0.76 * rx


def skirt():
    P = Part("Skirt")
    pts = {}

    def add(n, px, py, z=None):
        rx, rz = np.array(skirt_r(min(py, 1042))) * (0.95 if n[0] == "a" else 0.985 if n in ("d0", "e0", "p0") else 1)
        pts[n] = (px, py, ellipse_z(px, py, rx, rz) if z is None else z)

    for i, (a, b) in enumerate(zip(SK_L, SK_R)):
        rx, rz = np.array(skirt_r(a[1])) * (1, 1); e = np.hypot(rx * C, rz * S)
        add(f"l{i}", *a, -rz * rz * S / e); add(f"r{i}", *b, rz * rz * S / e)
    for n, x, y in (
        ("a0", 349, 640), ("a1", 371, 645), ("a2", 452, 653), ("a3", 540, 655), ("a4", 632, 646),
        ("d0", 346.5, 651), ("d1", 333, 680), ("d2", 304, 818), ("d3", 311, 850), ("d4", 297, 948), ("d5", 280, 1051),
        ("e0", 371, 656), ("e1", 348, 818), ("e2", 312.5, 1059),
        ("k0", 451, 720), ("k1", 474, 957), ("k2", 519, 992),
        ("g0", 404, 888), ("g1", 384, 1070), ("g2", 447, 1053), ("g3", 563, 1053),
        ("h0", 470, 1078), ("h1", 515, 1080), ("h2", 580, 1077), ("h3", 670, 1060),
        ("m0", 560, 716), ("m1", 501, 912), ("p0", 632, 660), ("p1", 641, 720), ("p2", 658, 940),
    ):
        add(n, x, y)
    loop = [f"l{i}" for i in range(8)] + "d5 e2 g1 h0 h1 h2 h3".split() + [f"r{i}" for i in range(7, -1, -1)] + "a4 a3 a2 a1 a0".split()
    br = "a0 d0 d1 d2 d3 d4 l6|d4 d5|a1 e0 e1 e2|k0 k1 k2 k0|g1 g0 g2 g3 h2|m0 m1|a4 p0 p1 p2 h3|l1 d0|a3 m0|a2 k0|g2 h0|e1 g0|m1 k2".split("|")
    tris = sheet(pts, loop, [b.split() for b in br])
    fix = ["a0", "a1", "a2", "a3", "a4", "l0", "r0", "l1", "r1", "d0", "e0", "p0", "d1", "d2", "d3", "d4"]
    sig = {"*": 1.5, **{k: 0.5 for k in loop}}
    pos = solve(pts, tris, OCH, OCHRE, sig, dark=["d1", "d2", "d3", "d4", "l1", "l2", "l3", "l4", "l5"], fixed=fix)
    for n, p in pos.items():
        P.add(p, n)
    P.front = tris
    outer = []
    for t in tris:
        outer.append([P.key[k] for k in t])
    # back: shallow pleats between the two silhouettes
    cols = 9
    rows = []
    for i, (a, b) in enumerate(zip(SK_L, SK_R)):
        rx, rz = np.array(skirt_r(a[1])) * (0.95 if i == 0 else 0.985 if i == 1 else 1)
        u, v = pos[f"l{i}"], pos[f"r{i}"]
        t0, t1 = np.arctan2(u[0] / rx, u[2] / rz), np.arctan2(v[0] / rx, v[2] / rz)
        t0 += 2 * np.pi if t0 < 0 else 0
        row = [P.key[f"r{i}"]]
        for c in range(1, cols):
            t = t1 + (t0 - t1) * c / cols
            k = 1 + (0.035 if c % 2 else -0.03) * min(1, max(0, (i - 1) / 5)) + (0.03 if 2 < i < 6 and 2 < c < 7 else 0)
            row.append(P.add([rx * k * np.sin(t), (u[1] * c + v[1] * (cols - c)) / cols - 0.8 * np.sin(np.pi * c / cols) * (i == 7), rz * k * np.cos(t)]))
        row.append(P.key[f"l{i}"])
        rows.append(row)
    for a, b in zip(rows, rows[1:]):
        for i in range(cols):
            outer.append([a[i], a[i + 1], b[i + 1], b[i]])
    for f in outer:
        P.face(f, "tunic")
    # lining
    n = len(P.v)
    v = np.array(P.v)
    r = np.linalg.norm(v[:, [0, 2]], axis=1)
    k = 1 - 0.9 / r
    P.v += list(v * np.c_[k, np.ones(n), k])
    for f in outer:
        P.face([i + n for i in f], "tunic_in")
    rim = [P.key[k] for k in loop]
    hem = [P.key[k] for k in "l7 d5 e2 g1 h0 h1 h2 h3 r7".split()] + rows[7][1:]
    top = [P.key[k] for k in "l0 a0 a1 a2 a3 a4 r0".split()] + rows[0][1:]
    for line in (hem, top):
        for a, b in zip(line, line[1:]):
            P.face([a, b, b + n, a + n], "tunic")
    return P


def belt(K):
    P = Part("Belt")
    n = 22
    rings = []
    for i in range(n):
        a = 2 * np.pi * i / n
        x, z = 20.1 * np.sin(a), 16.2 * np.cos(a)
        t = 622.5 + 0.62 * z; b = t + 28.5
        r = []
        for s, py in ((1.0, t), (1.012, (t + b) / 2), (1.0, b), (0.93, b - 1), (0.93, t + 1)):
            r.append([x * s, row_y(py, z * s), z * s])
        rings.append(r)
    ids = [[P.add(p) for p in r] for r in rings]
    for i in range(n):
        P.strip(ids[i], ids[(i + 1) % n], "belt", True)
    B = Part("Buckle")
    z = lambda px: ellipse_z(px, 650, 20.3, 16.5)
    out = [(520.5, 631.5), (570.5, 632), (571, 668), (520, 667.5)]
    inn = [(529, 639), (562, 639), (562, 661.5), (529, 661)]
    loops = []
    for lp, lift in ((out, 0.15), ([(o[0] * 0.72 + i[0] * 0.28, o[1] * 0.72 + i[1] * 0.28) for o, i in zip(out, inn)], 0.75), ([(o[0] * 0.3 + i[0] * 0.7, o[1] * 0.3 + i[1] * 0.7) for o, i in zip(out, inn)], 0.75), (inn, 0.1)):
        loops.append([B.add(at_z(x, y, z(x) + lift)) for x, y in lp])
    lo = [B.add(at_z(x, y, z(x) - 0.4)) for x, y in inn]; lp = [B.add(at_z(x, y, z(x) - 0.4)) for x, y in out]
    seq = loops + [lo, lp]
    for a, b in zip(seq, seq[1:] + seq[:1]):
        B.strip(a, b, "brass", True)
    pr = [(524, 647.5), (530, 647), (536.5, 649.8), (530, 652.5), (524, 652)]
    a = [B.add(at_z(x, y, z(x) + 0.95 - 0.3 * (x > 535))) for x, y in pr]; b = [B.add(at_z(x, y, z(x) + 0.2)) for x, y in pr]
    B.strip(a, b, "brass", True); B.fan(a, "brass"); B.fan(b, "brass")
    T = Part("Belt tail")
    left = [(562, 658), (563, 669), (570, 714), (572, 800), (572, 888)]
    right = [(592.5, 656), (594, 669), (601.5, 711), (606, 800), (607.5, 887)]
    rows = []
    for l, r in zip(left, right):
        sec = []
        for q, up in ((l, 1.15), (r, 1.15)):
            y = max(q[1], 657)
            s = surface(K, K.front, q[0], y, 0)
            d = project(s)[2]
            if q[1] < 668:
                d = project(at_z(*q, ellipse_z(q[0], 650, 19.9, 15.6)))[2]
            sec.append((q, d))
        d = max(sec[0][1], sec[1][1])
        d0, d1 = (sec[0][1] + d) / 2, (sec[1][1] + d) / 2
        rows.append([at_depth(*l, d0 + 0.75), at_depth(*r, d1 + 0.75), at_depth(*r, d1 + 0.2), at_depth(*l, d0 + 0.2)])
    tip = surface(K, K.front, 590, 906, 0); d = project(tip)[2]
    ids = [[T.add(p) for p in r] for r in rows]
    for a, b in zip(ids, ids[1:]):
        T.strip(a, b, "belt", True)
    T.face(ids[0], "belt")
    e = ids[-1]
    tf, tb = T.add(at_depth(590, 906, d + 0.8)), T.add(at_depth(590, 906, d + 0.2))
    T.face([e[0], e[1], tf], "belt"); T.face([e[3], e[2], tb], "belt"); T.face([e[0], tf, tb, e[3]], "belt"); T.face([e[1], tf, tb, e[2]], "belt")
    return P, B, T


def legs():
    P, Q = Part("Breeches"), Part("Shins")
    near = [
        [(316, 760), (340, 760), (385, 762), (425, 762), (462, 760)],
        [(306, 900), (335, 900), (380, 902), (430, 902), (474, 900)],
        [(299.5, 1030), (322, 1034), (343, 1036), (420, 1040), (472, 1040)],
        [(299.5, 1094), (325, 1091), (343, 1085), (414, 1104), (459, 1098)],
        [(299, 1127), (316, 1136), (350, 1150), (428, 1132), (448.5, 1131)],
        [(285, 1181.5), (323, 1192), (402, 1201), (438, 1194), (446.5, 1191)],
        [(305, 1237), (334, 1246.5), (388, 1251), (412, 1246), (425.5, 1243)],
        [(318, 1232), (340, 1238), (384, 1241), (403, 1238), (413, 1235)],
    ]
    far = [
        [(504, 760), (530, 760), (580, 762), (612, 762), (640, 760)],
        [(510, 900), (535, 900), (585, 902), (628, 902), (662, 900)],
        [(512, 1040), (540, 1040), (590, 1038), (620, 1034), (672, 1030)],
        [(516, 1100), (545, 1110), (582, 1106), (634, 1108), (665, 1095)],
        [(518, 1123), (547, 1134), (580, 1145), (651, 1134), (662, 1124)],
        [(510.5, 1178), (555, 1190), (602, 1193.5), (642, 1186), (665.5, 1180)],
        [(525, 1230.5), (561, 1240.5), (597, 1245), (625, 1241), (645, 1236)],
        [(536, 1226), (562, 1232), (597, 1236), (618, 1232), (631, 1228)],
    ]
    d = (8.4, 9.6, 10.0, 10.0, 9.9, 9.9, 7.6, 5.8)
    cz = np.array((-1.0, -1.5, -3.0, -3.8, -4.2, -4.8, -5.4, -5.6))
    tracetube(P, near, 14.0 * S + cz * C, d, "breeches", (-0.1, 0.62, 1.0, 0.72, 0.05))
    tracetube(P, far, -14.0 * S + cz * C, d, "breeches", (0.0, 0.7, 1.0, 0.7, 0.0))
    near = [
        [(317, 1200), (345, 1200), (380, 1202), (402, 1201), (415, 1200)],
        [(317, 1250), (345, 1255), (381, 1257), (402, 1254), (415, 1250)],
        [(325.5, 1308), (346, 1310), (379.5, 1311), (396, 1311), (402.5, 1308)],
        [(334, 1350), (346, 1352), (375, 1353), (386, 1352), (392, 1350)],
    ]
    far = [
        [(533, 1200), (556, 1200), (597, 1202), (617, 1201), (634, 1200)],
        [(535, 1245), (557, 1250), (597, 1252), (616, 1250), (631, 1246)],
        [(544.5, 1305), (560.5, 1307), (594, 1308), (612, 1307), (620, 1305)],
        [(554, 1350), (563, 1352), (592, 1353), (606, 1352), (611, 1350)],
    ]
    d = (5.6, 5.5, 3.5, 2.2)
    cz = np.array((-5.6, -5.8, -6.5, -7.0))
    tracetube(Q, near, 14.7 * S + cz * C, d, "skin", (-0.1, 0.78, 0.95, 0.55, 0.0))
    tracetube(Q, far, -14.7 * S + cz * C, d, "skin", (0.0, 0.62, 1.0, 0.72, 0.0))
    return P, Q


def boots(cfg=(14.9, -6.6, 31.0)):
    P = Part("Boots")
    x0, z0, turn = cfg
    a = np.radians(turn)

    def ring(h, pts):
        """pts: half outline from heel to toe as (forward, half width); h scalar or per point."""
        hs = np.broadcast_to(h, len(pts))
        return [(f, w, y) for (f, w), y in zip(pts, hs)] + [(f, -w, y) for (f, w), y in list(zip(pts, hs))[::-1]]

    for s in (-1, 1):
        def place(r):
            return [np.array([s * (x0 + f * np.sin(a) + w * np.cos(a)), h, z0 + f * np.cos(a) - w * np.sin(a)]) for f, w, h in r]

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
        P.loft([place(ring(h, [(f * k, w * k) for f, w in heel])) for h, k in ((3.9, 0.98), (3.3, 1.0), (0.0, 0.985))], "sole")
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
    return [T, collar(T), cuffs(), K, B, U, L, bl, cd, arms(), hands(), br, sh, boots()]
