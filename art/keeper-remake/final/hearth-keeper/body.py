"""Clothing, limbs and leather traced from the painting; hidden sides authored to match."""
import numpy as np
from kit import C, R, S, Part, at_depth, at_z, at_x, inside, mid, project, sheet

row_y = lambda py, z=0.0: mid(py, z)[1]


def edges(names):
    return [list(e) for e in zip(names, names[1:] + names[:1])]


def ellipse_z(px, py, c, r):
    """Front intersection of a pixel ray with an upright elliptic cylinder; the limb when it misses."""
    a, b = at_depth(px, py, -60.0), at_depth(px, py, 60.0)
    q = np.array([1 / r[0], 0, 1 / r[1]])
    o, d = (a - [c[0], 0, c[1]]) * q, (b - a) * q
    A, B, K = d @ d, 2 * o @ d, o @ o - 1
    return (a + (b - a) * (-B + np.sqrt(max(B * B - 4 * A * K, 0))) / (2 * A))[2]


# Front of the tunic body and both sleeves: pixel column, row, depth z (cm).
TOP = dict(
    nb0=(398, 316, -1.0), nbh=(413, 328, 2.2), nb1=(430, 338, 5.0), nb2=(462, 351, 9.6), nb3=(509, 364, 14.6), nb4=(532, 402, 18.8), nb5=(551, 402, 19.0), nb6=(551, 362, 15.4), nb7=(573, 350, 12.0), nb8=(581, 334, 7.6), nb9=(581, 322, 1.0),
    l1=(320, 351, -2.0), sh=(338, 359, 3.6), l2=(278, 412, -3.0), l3=(258, 483, -3.4), l4=(236, 519, -3.4), l5=(197, 612, -3.0), l6=(183, 685, -2.6),
    s1=(316, 428, 5.4), s2=(286, 528, 6.8), s3=(235, 612, 5.6), s4=(224, 666, 5.6), s5=(322, 433, 5.6), s6=(344, 590, 6.4), s7=(294, 690, 8.0), s8=(313, 702, 6.6),
    i4=(319, 713, 4.6), i3=(341, 640, 6.0), i2=(364, 555, 7.0), i1=(376, 508, 7.4), ax=(383, 463, 5.4),
    fold=(389, 414, 10.5),
    ch1=(458, 498, 21.0), ch2=(618, 476, 23.2), ch3=(672, 470, 17.0), chm=(545, 430, 20.8), be1=(448, 570, 19.4), dk=(403, 543, 13.6), dp=(392, 568, 13.4), ed=(425, 585, 15.8), ec=(568, 598, 20.4), ep=(583, 575, 21.4), es=(642, 572, 17.0), et=(644, 550, 17.2), ew=(628, 588, 18.2),
    t1=(382, 509, 0.6), t2=(368.5, 555, 0.4), t3=(376.5, 573, 0.6),
    w0=(377, 584, 1.4), w1=(425, 598, 15.4), w2=(500, 610, 19.6), w3=(568, 612, 20.0), w4=(628, 604, 17.6), w5=(636, 594, 10.0), es2=(637, 582, 11.0),
    r0=(648, 355, 0.6), r1=(648, 403, 7.6), r2=(682, 417, -2.0), r3=(673, 440, 5.0), r4=(701, 498, -3.2), r5=(680, 567, 4.4), r6=(752, 605, -3.4), r7=(772, 663, -3.0), r8=(718, 684, 6.4), r9=(680, 704, 1.0),
    q1=(657, 624, 0.6), q0=(660, 652, 0.4), q2=(641, 605, -1.4), q3=(645, 575, -1.0), q4=(647, 551, 0.6),
)
TOP_LOOP = "nb0 nbh nb1 nb2 nb3 nb4 nb5 nb6 nb7 nb8 nb9 r0 r2 r4 r6 r7 r8 r9 q0 q2 q3 q4 ch3 et es es2 w5 w4 w3 w2 w1 w0 t3 t2 t1 ax i1 i2 i3 i4 s8 s7 s4 l6 l5 l4 l3 l2 l1".split()
FACET = {k: v.split() for k, v in dict(
    chest="nb0 nbh nb1 nb2 nb3 nb4 nb5 nb6 nb7 nb8 nb9 r0 r1 ch3 ch2 ch1 fold sh l1", capdark="l1 sh s1 l3 l2", cap="sh fold ax s5 s1", outer="l3 s1 s2 s3 l5 l4", outlow="l5 s3 s4 l6",
    front="s1 s5 s6 s2", frontlow="s2 s6 s8 s7 s4 s3", inner="s5 ax i1 i2 s6", inlow="s6 i2 i3 i4 s8",
    side="fold ch1 be1 dp dk ax", pit="ax dk dp t3 t2 t1", under="ch1 ch2 be1", belly="ch2 ec be1", bellyr="ch2 ch3 ep ec", bellyd="ch3 et ep", bellyl="et es ew ec ep", hip="dp be1 ed", hipl="be1 ec ed",
    rcap="r0 r2 r3 r1", rfront="r1 r3 r4 r5 ch3", rinner="ch3 r5 q1 q0 q2 q3 q4", rmid="r5 r8 r9 q0 q1", rlight="r4 r6 r7 r8 r5",
).items()}


def tunic_top():
    P = Part("Tunic")
    brk = [e for r in FACET.values() for e in edges(r)] + [["r3", "r2"], ["nb4", "chm"], ["nb5", "chm"], ["nb3", "ch1"], ["nb6", "ch3"], ["chm", "ch1"], ["chm", "ch2"], ["fold", "nb2"], ["ew", "es2"]]
    for n in "ed ec ew t3 es2".split():
        TOP[n] = (*TOP[n][:2], ellipse_z(*TOP[n][:2], WAIST[0], WAIST[1]) + (0.5 if n in ("ed", "ec", "ew") else -0.8))
    for n in "w0 w1 w2 w3 w4 w5".split():
        TOP[n] = (*TOP[n][:2], ellipse_z(*TOP[n][:2], WAIST[0], [q - 0.5 for q in WAIST[1]]))
    TOP["es2"] = (*TOP["es2"][:2], 12.9)  # behind the belt: further back it folds over its neighbours
    tris = sheet(TOP, TOP_LOOP, brk)
    pos = {n: at_z(*q) for n, q in TOP.items()}
    for n, p in pos.items():
        P.add(p, n)
    for t in tris:
        c = np.mean([TOP[k][:2] for k in t], 0)
        g = next((k for k, r in FACET.items() if inside(c, [TOP[i][:2] for i in r])), "")
        P.face(t, f"tunic|{g}")
    P.front = tris
    back, flat = {}, {}

    def b(n, x, y, z, fx=None):
        back[n] = np.array([x, y, z], float); flat[n] = (x if fx is None else fx, y)

    b("n1", -7.4, 145.0, -6.6); b("n2", 0, 145.4, -8.6); b("n3", 7.4, 145.0, -6.6)
    for s, t in ((-1, "l"), (1, "r")):
        L = s < 0
        b("A" + t, s * 9, 139, -11.0); b("B" + t, s * 16.0, 136.0, -8.6); b("C" + t, s * 9.4, 128.5, -12.2); b("D" + t, s * 16.6, 128.0, -7.6, -14.6 if L else 16.4)
        b("E" + t, s * 8.6, 117, -11.2); b("F" + t, s * 15.4 + 0.5, 116, -4.4, s * 12.4); b("G" + t, s * 8.6, 109, -9.6); b("H" + t, s * 15.0 + 0.7, 108, -3.2, s * 12.6 + 0.2); b("K" + t, s * 8.4, 104, -9.4); b("L" + t, s * 14.4 + 0.7, 104, -3.0, s * 12.4 + 0.6)
        # sleeve back, wide to the hem
        b("a" + t, s * 23.2, 134, -7.4); b("b" + t, s * 26.4, 125, -9.0); b("c" + t, s * (21.6 if L else 23.4), 122.5, -8.2); b("d" + t, s * 19.6, 121, -2.6, -19.0 if L else 21.6)
        b("e" + t, s * 31.6, 112, -9.8); b("f" + t, s * 26.0, 111, -9.0); b("g" + t, s * 21.6, 110.5, -3.0, -20.6 if L else 23.4)
        b("h" + t, s * 34.2, 101.0, -9.4); b("i" + t, s * (28.4 if L else 30.4), 99.0, -8.6); b("j" + t, s * 23.8, 98.0, -3.0, -23.4 if L else 27.2)
    for n, q in dict(hl=(196, 698, -8.0), il=(248, 722, -9.0), jl=(301, 723, -3.4), hr=(752, 690, -9.4), ir=(716, 706, -10.0), jr=(688, 712, -4.6)).items():
        back[n] = at_z(*q); flat[n] = tuple(back[n][:2])
    flat["jl"] = (-24.4, flat["jl"][1])
    b("A0", 0, 139, -11.4); b("C0", 0, 128, -12.4); b("E0", 0, 117, -11.4); b("G0", 0, 109, -10.6); b("K0", 0, 104, -10.6)
    loop = ["nb0", "n1", "n2", "n3"] + TOP_LOOP[TOP_LOOP.index("nb9"):TOP_LOOP.index("r7") + 1] + ["hr", "ir", "jr"] + TOP_LOOP[TOP_LOOP.index("r9"):TOP_LOOP.index("w5") + 1]
    loop += ["Lr", "Kr", "K0", "Kl", "Ll"] + TOP_LOOP[TOP_LOOP.index("w0"):TOP_LOOP.index("i4") + 1] + ["jl", "il", "hl"] + TOP_LOOP[TOP_LOOP.index("l6"):]
    uv = {n: (pos[n][0], pos[n][1]) if n in pos else flat[n] for n in loop}
    uv.update({n: p for n, p in flat.items() if n not in uv})
    br = ["n2 A0 C0 E0 G0 K0", "Al A0 Ar", "Cl C0 Cr", "El E0 Er", "Gl G0 Gr"]
    for t in "lr":
        br += [x.replace("*", t).replace("AX", "ax" if t == "l" else "ch3") for x in ("n%s A* C* E* G* K*" % (1 if t == "l" else 3), "A* B* D*", "D* F* H* L*", "C* D*", "E* F*", "G* H*", "B* a* c* f* i*", "a* b* e* h*", "D* c* b*", "d* g* j*", "D* AX d* c*", "g* f* e*")]
    P.uvb = uv
    tb = sheet(uv, loop, [x.split() for x in br])
    for n, p in back.items():
        P.add(p, n)
    for t in tb:
        P.face(t, "tunic")
    ring = lambda ns: [P.key[n] for n in ns.split()]
    for names, t, s in (("l6 s4 s7 s8 i4 jl il hl", "l", -1), ("r7 r8 r9 jr ir hr", "r", 1)):
        hem = ring(names)
        up = np.array([-s * 2.6, 6.5, 0.2])
        c = np.mean([P.v[i] for i in hem], 0)
        top = [P.add(c + (P.v[i] - c) * (0.6 if s < 0 else 0.74) + up) for i in hem]
        P.strip(hem, top, "tunic_in|cuff" + t, True); P.fan(top, "tunic_in")
    P.fan(ring("w0 w1 w2 w3 w4 w5 Lr Kr K0 Kl Ll"), "tunic_in")
    nk = ring("nb0 nbh nb1 nb2 nb3 nb4 nb5 nb6 nb7 nb8 nb9 n3 n2 n1")
    v = [P.v[i] for i in nk]
    low = [P.add(p * [0.93, 1, 1] + [0, -0.7, -1.1 if p[2] > 3 else 0.9 if p[2] < -4 else 0]) for p in v]
    P.strip(nk, low, "tunic|hemline", True); P.fan(low, "tunic_in", (0, -4, 0))
    return P


def surface(P, tris, px, py, lift=0.0):
    """Point on a traced front sheet under a pixel, lifted toward the viewer."""
    for t in tris:
        q = np.array([project(P.v[P.key[k]]) for k in t])
        w = np.linalg.solve(np.c_[q[:, :2], np.ones(3)].T, [px, py, 1])
        if (w >= -1e-6).all():
            return at_depth(px, py, float(w @ q[:, 2]) + lift)
    raise ValueError((px, py))


def bell(T):
    """Cast bell hanging in the neck notch, tilted a little to show its mouth."""
    P = Part("Bell")
    k = 1 / 8.2
    n = 10
    c = at_z(547, 415, 21.0)
    rows = [(-16.0, 4.5), (-14.4, 8.5), (-9.0, 11.6), (2.0, 14.0), (11.5, 16.8), (15.5, 18.4)]
    a = 2 * np.pi * (np.arange(n) + 0.35) / n
    tip = np.radians(13)
    lean = np.radians(5)

    def place(dy, r):
        x, y, z = r * np.cos(a), np.full(n, -dy), r * np.sin(a)
        y, z = y * np.cos(tip) + z * np.sin(tip), -y * np.sin(tip) * -1 + z * np.cos(tip)
        x, y = x - y * np.sin(lean), y * np.cos(lean) + x * np.sin(lean)
        return [c + k * np.array(p) for p in zip(x, y, z)]

    rings = [place(*r) for r in rows] + [place(15.0, 16.2), place(-6.0, 9.0)]
    P.loft(rings, "brass", mats=["brass"] * 5 + ["brass", "bell_in", "bell_in"])
    loop = [at_z(539, 402, 20.4), at_z(541.5, 397, 20.9), at_z(539.5, 391.5, 20.5), at_z(536.5, 389.5, 19.2), at_z(534.5, 392, 17.6)]
    tube(P, loop, [(0.36, 0.3)] * 4 + [(0.22, 0.2)], "brass", 5)
    return P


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


def tracetube(P, rows, center, depth, mat, offs=(-0.12, 0.74, 1.0, 0.7, 0.0), join=()):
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
    ids = [[P.add(p) for p in r] for r in rings]
    for k, (a, b) in enumerate(zip(ids, ids[1:])):
        tag = tag if k in join else f"{mat}|t{len(P.f)}"
        for i in range(8):  # the two middle strips are one painted plane
            P.face([a[i], a[(i + 1) % 8], b[(i + 1) % 8], b[i]], tag if i in (1, 2) else f"{tag}-{i}")
    P.fan(ids[0], mat); P.fan(ids[-1], mat)
    return ids


def digit(P, st):
    """Finger from traced edges: (left px, right px, front depth, thickness, front break fraction)."""
    rings = []
    for l, r_, d, h, f in st:
        l, r_ = np.array(l, float), np.array(r_, float)
        at = lambda t, o: at_depth(*(l + (r_ - l) * t), d - h * o)
        rings.append([at(0, 0.42), at(f, 0), at(0.86, 0), at(1, 0.38), at(0.8, 1), at(0.2, 1)])
    P.loft(rings, "skin")


def arms():
    """Forearm and mitten-blocked hand as one shell per side, starting inside the loose sleeve."""
    P = Part("Arms")
    near = [
        [(214, 640), (232, 634), (262, 640), (286, 650), (296, 660)],
        [(208, 690), (229, 684), (262, 692), (288, 702), (292, 716)],
        [(208, 712), (228, 700), (260, 708), (283, 716), (290, 728)],
        [(207, 756), (224, 752), (250, 754), (272, 758), (278, 762)],
        [(206, 797), (220, 795), (246, 797), (258, 797), (266, 798)],
        [(195, 838), (212, 838), (244, 840), (264, 842), (274, 836)],
        [(190, 862), (209, 869), (240, 876), (262, 880), (268, 868)],
        [(206, 909), (222, 913), (246, 921), (261, 914), (266, 902)],
        [(230, 931), (237, 928), (253, 934), (268, 934), (270.5, 924)],
        [(252, 949.5), (256, 948), (262, 949), (269, 950), (270.5, 944)],
    ]
    far = [
        [(684, 656), (696, 654), (718, 646), (734, 642), (742, 650)],
        [(682, 706), (697, 706), (724, 692), (744, 686), (751.5, 692)],
        [(687, 740), (703, 730), (730, 716), (750, 712), (755, 716)],
        [(702, 770), (715, 764), (738, 758), (756, 756), (761, 758)],
        [(717, 800), (726, 794), (742, 796), (762, 794), (767, 792)],
        [(711, 832), (722, 836), (746, 838), (768, 836), (776, 836)],
        [(726, 850), (742, 848), (752, 866), (770, 860), (779.5, 852)],
        [(712.5, 897), (741, 897), (749, 901), (761, 904), (766, 906)],
        [(715, 916), (722, 925), (733, 922), (744, 920), (749, 919)],
        [(717.5, 932), (722, 935), (726, 936), (730, 937), (735, 932)],
    ]
    tracetube(P, near, (9.0, 10.0, 10.4, 11.4, 12.4, 13.4, 13.7, 12.4, 10.6, 9.2), (4.6, 5.2, 5.2, 4.4, 3.5, 3.2, 3.4, 3.0, 2.4, 1.3), "skin", [(-0.1, 0.78, 1.0, 0.72, 0.05)] * 5 + [(0.0, 0.85, 1.0, 0.8, 0.2)] * 5)
    tracetube(P, far, (-15.6, -14.6, -13.4, -11.4, -9.4, -9.0, -9.6, -10.6, -11.4, -12.0), (3.0, 4.2, 5.0, 4.4, 3.5, 3.2, 3.5, 3.2, 2.6, 1.3), "skin", [(0.05, 0.66, 1.0, 0.86, -0.05)] * 5 + [(0.4, 1.0, 1.05, 0.8, -0.1), (-0.2, 0.2, 1.05, 0.9, -0.1), (-0.5, 0.1, 1.0, 0.8, -0.1), (-0.4, 0.8, 0.9, 0.6, 0.0), (0.0, 0.8, 1.0, 0.6, 0.0)])
    return P


def thumbs():
    P = Part("Thumbs")
    digit(P, [((252, 806), (264, 808), 14.2, 2.4, 0.45), ((262, 838), (287, 842), 17.0, 3.0, 0.64), ((264, 866), (290, 866), 17.0, 3.0, 0.60), ((269, 890), (292, 890), 16.6, 2.8, 0.42), ((276, 908), (291, 906), 15.6, 1.9, 0.35)])
    digit(P, [((721, 806), (738, 808), -6.6, 2.4, 0.3), ((710.5, 833), (742, 838), -4.8, 3.0, 0.14), ((713, 868), (738.5, 868), -4.7, 2.8, 0.1), ((713.5, 888), (735, 888), -5.1, 2.5, 0.15), ((719, 896), (729, 898), -5.9, 1.6, 0.3)])
    return P


# Skirt silhouettes: waist to hem.
SK_L = [(384, 596), (374, 604), (341, 641), (318, 713), (303, 762), (282, 850), (262, 960), (243, 1067)]
SK_R = [(630, 602), (638, 612), (659, 650), (680, 704), (690, 760), (703, 850), (718, 945), (734, 1066)]
WAIST = ((0.7, 5.6), (15.2, 14.2))


def skirt_r(py):
    """Centre and radii of the guide ellipse for a pixel row."""
    l, r = (np.interp(py, [p[1] for p in k], [p[0] for p in k]) for k in (SK_L, SK_R))
    k = 1628.0
    off = lambda px: (px + 334) / k - 0.5
    ext = (r - l) / 2 / 8.12
    cx = (off(l) + off(r)) / 2 * k / 8.12  # camera-right offset of the centre
    t = np.clip((py - 600) / 220, 0, 1)
    zc = 5.6 * (1 - t) + 1.6 * t
    ratio = 0.94 * (1 - t) + 0.70 * t
    xc = (cx - zc * S - 0.13) / C
    rx = ext / np.hypot(C, ratio * S)
    return (xc, zc), (rx, ratio * rx)


def skirt():
    P = Part("Skirt")
    pts = {}

    def add(n, px, py):
        c, r = skirt_r(py - 26 * max(0, 1 - max(0, py - 600) / 180))  # the belt line sags toward the front
        pts[n] = (px, py, ellipse_z(px, py, c, r))

    def limb(n, px, py, s):
        (xc, zc), (rx, rz) = skirt_r(py)
        pts[n] = (px, py, zc + s * rz * rz * S / np.hypot(rx * C, rz * S))

    for i, (a, b) in enumerate(zip(SK_L, SK_R)):
        limb(f"l{i}", *a, -1); limb(f"r{i}", *b, 1)
    for n, x, y in (
        ("a1", 430, 604), ("a2", 500, 612), ("a3", 572, 614),
        ("d1", 363, 640), ("d2", 324, 727), ("d3", 306, 770), ("d5", 252, 1074), ("g", 293, 1088),
        ("e0", 429, 618), ("e1", 372, 716), ("e2", 345, 884), ("e3", 327, 1099),
        ("k0", 533, 716), ("k1", 465, 870), ("k2", 373, 898), ("m0", 604, 967), ("m1", 538, 1048), ("m2", 449, 1076),
        ("h0", 410, 1105), ("h5", 447, 1107.5), ("h1", 500, 1109), ("h2", 560, 1107), ("h3", 640, 1098), ("h4", 693, 1090),
        ("p0", 612, 612), ("p1", 676, 716), ("p2", 686, 900),
    ):
        add(n, x, y)
    loop = [f"l{i}" for i in range(8)] + "d5 g e3 h0 h5 h1 h2 h3 h4".split() + [f"r{i}" for i in range(7, -1, -1)] + "p0 a3 a2 a1".split()
    br = "l1 d1 d2 d3 l5|a1 e0 e1 e2 e3|k0 k1 k2 k0|m0 m1 m2 m0|r1 p1 p2 h4|e1 k2|k1 m2|k0 m0|e2 m2|a3 k0|m2 h5".split("|")
    facets = {k: v.split() for k, v in dict(edge="l0 l1 l2 l3 l4 l5 d3 d2 d1", side="a1 e0 e1 e2 e3 g d5 l7 l6 l5 d3 d2 d1 l1 l0", foldup="k0 k1 k2", folddn="m0 m1 m2", far="r1 r2 r3 r4 r5 r6 r7 h4 p2 p1", frontl="a1 a2 a3 k0 k1 m2 h5 h0 e3 e2 e1 e0", frontr="a3 p0 r0 r1 p1 p2 h4 h3 h2 h1 h5 m2 k1 k0").items()}
    tris = sheet(pts, loop, [b.split() for b in br])
    tone = lambda t: next((k for k, r in facets.items() if inside(np.mean([pts[i][:2] for i in t], 0), [pts[i][:2] for i in r])), "")
    # sink the two painted folds so they shade as real creases
    for k, d in (("k1", 1.1), ("m1", 0.8), ("k0", -0.2), ("k2", -0.3), ("m0", -0.2)):
        pts[k] = (*pts[k][:2], pts[k][2] - d)
    pos = {n: at_z(*q) for n, q in pts.items()}
    for n, p in pos.items():
        P.add(p, n)
    P.front = tris
    outer = [([P.key[k] for k in t], tone(t)) for t in tris]
    cols, rows = 9, []
    for i, (a, b) in enumerate(zip(SK_L, SK_R)):
        (xc, zc), (rx, rz) = skirt_r(a[1])
        u, v = pos[f"l{i}"], pos[f"r{i}"]
        t0, t1 = np.arctan2((u[0] - xc) / rx, (u[2] - zc) / rz), np.arctan2((v[0] - xc) / rx, (v[2] - zc) / rz)
        t0 += 2 * np.pi if t0 < 0 else 0
        row = [P.key[f"r{i}"]]
        for c in range(1, cols):
            t = t1 + (t0 - t1) * c / cols
            k = 1 + (0.03 if c % 2 else -0.03) * min(1, max(0, (i - 1) / 5))
            row.append(P.add([xc + rx * k * np.sin(t), (u[1] * c + v[1] * (cols - c)) / cols - 0.8 * np.sin(np.pi * c / cols) * (i == 7), zc + rz * k * np.cos(t)]))
        row.append(P.key[f"l{i}"]); rows.append(row)
    for a, b in zip(rows, rows[1:]):
        for i in range(cols):
            outer.append(([a[i], a[i + 1], b[i + 1], b[i]], ""))
    for f, g in outer:
        P.face(f, f"tunic|{g}" if g else "tunic")
    n = len(P.v)
    v = np.array(P.v)
    w = v[:, [0, 2]] - [0.4, 2.5]
    k = 1 - 0.9 / np.linalg.norm(w, axis=1)
    w = w * k[:, None] + [0.4, 2.5]
    P.v += list(np.c_[w[:, 0], v[:, 1], w[:, 1]])
    for f, g in outer:
        P.face([i + n for i in f], "tunic_in")
    hem = [P.key[k] for k in "l7 d5 g e3 h0 h5 h1 h2 h3 h4 r7".split()] + rows[7][1:]
    top = [P.key[k] for k in "l0 a1 a2 a3 p0 r0".split()] + rows[0][1:]
    for line in (hem, top):
        for a, b in zip(line, line[1:]):
            P.face([a, b, b + n, a + n], "tunic")
    return P


def belt(K):
    P = Part("Belt")
    n = 22
    (cx, cz), (rx, rz) = WAIST[0], WAIST[1]
    rx, rz = rx + 1.2, rz + 1.2
    rings = []
    for i in range(n):
        a = 2 * np.pi * i / n
        x, z = rx * np.sin(a), rz * np.cos(a)
        q = x * -S + z * C  # toward the viewer
        t = 580.0 + 0.98 * q + 0.35 * (x * C + z * S); b = t + 27.0
        r = []
        for s, py in ((1.0, t), (1.014, (t + b) / 2), (1.0, b), (0.9, b - 1), (0.9, t + 1)):
            r.append([cx + x * s, row_y(py, cz + z * s), cz + z * s])
        rings.append(r)
    ids = [[P.add(p) for p in r] for r in rings]
    for i in range(n):
        P.strip(ids[i], ids[(i + 1) % n], "belt", True)
    front = lambda px, py, up: at_z(px, py, ellipse_z(px, py, (cx, cz), (rx, rz)) + up)
    # plain leather keeper folded over the belt
    B = Part("Buckle")
    lp = [(572, 597.5), (596, 595.5), (601, 624), (598, 631), (577, 632), (575, 612)]
    ins = [(576, 599.5), (593.5, 598), (597.5, 623), (595, 628.5), (579.5, 629), (578, 612)]
    lo = [B.add(front(x, y, 0.1)) for x, y in lp]; hi = [B.add(front(x, y, 0.75)) for x, y in lp]; md = [B.add(front(x, y, 0.95)) for x, y in ins]
    B.strip(lo, hi, "belt", True); B.strip(hi, md, "belt", True); B.face(md, "belt"); B.face(lo, "belt")
    T = Part("Belt tail")
    left = [(576, 626), (578, 700), (582, 800), (587, 911)]
    right = [(597, 625), (604.5, 700), (613, 800), (621.5, 901)]
    rows, prev = [], None
    for l, r in zip(left, right):
        d = []
        for q in (l, r):
            e = project(surface(K, K.front, q[0], max(q[1], 636), 0))[2]
            if q[1] < 640:
                e = project(front(*q, 0.0))[2]
            d.append(e)
        m = max(d)
        d = [(x + m) / 2 for x in d]
        rows.append([at_depth(*l, d[0] + 0.85), at_depth(*r, d[1] + 0.85), at_depth(*r, d[1] + 0.3), at_depth(*l, d[0] + 0.3)])
    ids = T.loft(rows, "belt")
    return P, B, T


def legs():
    P, Q = Part("Breeches"), Part("Shins")
    near = [
        [(312, 800), (338, 800), (380, 802), (424, 802), (462, 800)],
        [(300, 960), (330, 960), (376, 962), (428, 962), (470, 960)],
        [(293, 1090), (328, 1094), (372, 1098), (420, 1098), (474, 1095)],
        [(291.5, 1122), (332, 1147), (374, 1144), (416, 1141), (459, 1172)],
        [(290, 1182), (328, 1192), (372, 1194), (415, 1192), (454, 1190)],
        [(300.5, 1261), (332, 1273.5), (372, 1276), (411, 1276), (440, 1264)],
        [(312, 1256), (336, 1265), (372, 1267), (404, 1266), (428, 1258)],
    ]
    far = [
        [(506, 800), (532, 800), (578, 802), (620, 802), (650, 800)],
        [(507, 960), (536, 960), (582, 962), (628, 962), (676, 960)],
        [(508, 1100), (546, 1100), (590, 1100), (625, 1098), (686, 1092)],
        [(509.3, 1176), (546, 1182), (586, 1159), (625, 1137), (677, 1148)],
        [(511, 1196), (549, 1206), (592, 1206), (625, 1205), (669, 1196)],
        [(521.5, 1262), (554, 1272.5), (592, 1273), (623, 1272), (660, 1259)],
        [(534, 1256), (558, 1264), (592, 1265), (616, 1264), (648, 1254)],
    ]
    d = (8.6, 9.4, 9.8, 9.8, 9.6, 8.8, 6.8)
    cz = np.array((1.0, 0.6, -0.6, -1.0, -1.7, -3.0, -3.4))
    tracetube(P, near, 11.6 * S + cz * C, d, "breeches", (-0.1, 0.72, 1.0, 0.76, 0.05), join=(4,))
    tracetube(P, far, -13.6 * S + cz * C, d, "breeches", (0.05, 0.72, 1.0, 0.8, -0.05), join=(4,))
    near = [
        [(320, 1240), (334, 1242), (366, 1243), (394, 1242), (420, 1240)],
        [(322, 1272), (334, 1275), (366, 1277), (394, 1276), (419, 1271)],
        [(326, 1308), (336, 1310), (364, 1311), (391, 1310), (412, 1307)],
        [(331, 1352), (338, 1354), (364, 1355), (388, 1354), (402, 1351)],
    ]
    far = [
        [(538, 1240), (569, 1242), (596, 1243), (628, 1242), (641, 1240)],
        [(539, 1269), (570, 1273), (598, 1274), (628, 1272), (639, 1267)],
        [(546, 1306), (573, 1309), (600, 1310), (625, 1308), (634, 1305)],
        [(554, 1350), (577, 1353), (600, 1354), (620, 1352), (629, 1349)],
    ]
    d = (5.4, 5.3, 4.0, 2.8)
    cz = np.array((-4.2, -4.6, -6.2, -7.6))
    tracetube(Q, near, 13.0 * S + cz * C, d, "skin", (-0.1, 0.80, 1.0, 0.70, 0.0))
    tracetube(Q, far, -15.0 * S + cz * C, d, "skin", (0.0, 0.70, 1.0, 0.78, 0.0))
    return P, Q


def boots():
    P = Part("Boots")

    def ring(h, pts):
        """pts: half outline from heel to toe as (forward, half width); h scalar or per point."""
        hs = np.broadcast_to(h, len(pts))
        return [(f, w, y) for (f, w), y in zip(pts, hs)] + [(f, -w, y) for (f, w), y in list(zip(pts, hs))[::-1]]

    for s, x0, z0, turn in ((-1, 13.3, -6.6, 35.0), (1, 16.8, -6.6, 31.0)):
        a = np.radians(turn)

        def place(r):
            return [np.array([s * (x0 + f * np.sin(a) + w * np.cos(a)), h, z0 + f * np.cos(a) - w * np.sin(a)]) for f, w, h in r]

        shaft = [
            ring(14.8, [(-4.9, 2.1), (-2.6, 4.9), (2.0, 4.9), (4.8, 2.1)]),
            ring(18.2, [(-5.0, 2.2), (-2.7, 5.05), (2.1, 5.05), (4.9, 2.2)]),
            ring([18.8, 18.6, 18.1, 17.8], [(-5.7, 2.5), (-3.0, 5.7), (2.4, 5.7), (5.5, 2.5)]),
            ring([13.4, 13.2, 12.6, 12.6], [(-5.4, 2.5), (-2.8, 5.3), (2.6, 5.2), (5.6, 3.5)]),
        ]
        foot = [
            ring([13.4, 13.2, 12.8, 12.6, 12.6], [(-5.4, 2.5), (-2.8, 5.3), (0.6, 5.3), (2.6, 5.2), (5.6, 3.5)]),
        ]
        ids = [[P.add(p) for p in place(r)] for r in shaft]
        P.fan(ids[0], "boot")
        for u, v in zip(ids, ids[1:]):
            P.strip(u, v, "boot", True)
        top = ids[-1]  # heel, side back, side front, shin, mirrored
        r2 = [P.add(p) for p in place(ring([8.6, 8.2, 7.6, 8.4], [(-6.2, 3.0), (-3.2, 5.9), (5.4, 6.0), (10.8, 5.0)]))]
        r3 = [P.add(p) for p in place(ring([6.0, 5.6, 5.0, 6.0], [(-6.5, 3.2), (-3.2, 6.1), (11.6, 6.7), (16.4, 4.9)]))]
        r4 = [P.add(p) for p in place(ring([3.6, 3.4, 3.4, 3.6], [(-6.8, 3.4), (-3.2, 6.3), (12.4, 7.0), (17.9, 4.6)]))]
        r5 = [P.add(p) for p in place(ring([2.6, 2.6, 2.6, 2.6], [(-6.0, 3.0), (-3.2, 5.6), (12.2, 6.2), (16.8, 3.8)]))]
        for u, v in ((top, r2), (r2, r3), (r3, r4), (r4, r5)):
            P.strip(u, v, "boot", True)
        P.fan(r5, "sole")
        heel = [(-6.9, 3.4), (-3.3, 6.35), (-1.0, 6.3)]
        P.loft([place(ring(h, [(f * k, w * k) for f, w in heel])) for h, k in ((3.9, 0.98), (3.3, 1.0), (0.0, 0.985))], "sole")
        fore = [(2.6, 6.35), (6.8, 6.75), (12.6, 7.1), (16.9, 5.6), (18.6, 4.4)]
        low = [(4.6, 6.3), (6.8, 6.7), (12.6, 7.0), (16.9, 5.5), (18.5, 4.3)]
        P.loft([place(ring(3.7, [(f - 0.2, w * 0.98) for f, w in fore])), place(ring(3.2, fore)), place(ring(0.0, low))], "sole")
    return P


def parts():
    T = tunic_top()
    K = skirt()
    B, U, L = belt(K)
    br, sh = legs()
    return [T, K, B, U, L, bell(T), arms(), thumbs(), br, sh, boots()]
