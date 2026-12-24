"""Clothing, limbs and leather traced from the painting; hidden sides authored to match."""
import numpy as np
from kit import C, R, S, Part, at_depth, at_z, fit_light, mid, normals, project, relief, sheet, tones

W = np.array([0.35, 0.5, 0.15])
OCHRE = np.array([192, 125, 38]) @ W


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


def ellipse_z(px, py, rx, rz, zc=0.0):
    """Front intersection of a pixel ray with an upright elliptic cylinder centred at depth zc."""
    a, b = at_depth(px, py, -60.0), at_depth(px, py, 60.0)
    d = b - a
    o = a - [0, 0, zc]
    q = np.array([1 / rx**2, 0, 1 / rz**2])
    A, B, K = (d * d * q).sum(), 2 * (o * d * q).sum(), (o * o * q).sum() - 1
    D = max(B * B - 4 * A * K, 0)
    return (a + d * (-B + np.sqrt(D)) / (2 * A))[2]


OCH = lambda c: (c[:, 0] - c[:, 2] > 60)

# Front of the tunic: painted pixel and model depth.
TOP = dict(
    # neckline with its front notch, then the lower edge of the facing
    n0=(405, 281, -1), n1=(427, 296, 3), n2=(450, 309, 7.5), n3=(480, 317, 11.5), n4=(509, 323, 13.8), n5=(532, 346, 15.8), n6=(539.6, 345.6, 15.7), n7=(540.4, 324.5, 14.2), n8=(553, 320, 12.6), n9=(565, 312, 9.8), n10=(571, 299, 5.5), n11=(566.5, 291, 1.6), n12=(559, 285, -2),
    v1=(450, 321, 8.6), v2=(503, 332, 14.6), v3=(514, 346, 15.9), v4=(535, 354.5, 16.8), v5=(549, 350, 16.0), v6=(554.5, 331, 13.7), v7=(574, 312, 8.2), v8=(577, 297, 2.4),
    # shoulders and armholes
    t1=(614, 308, 0), aS=(336, 310, 0.8), aC=(365, 317, 4.0), aF=(405, 365, 10.0), aI=(405, 385, 7.5), aQ=(376, 393, 1.0), bS=(636, 325, 0.8), bC=(625.5, 361, 7.0), bF=(630, 372, 10.0),
    x1=(612, 345, 12.0),
    # bust, ribs and waist folds
    c1=(470, 429, 19.4), c2=(632, 423, 15.6), e1=(640, 395, 13.6), e2=(641, 440, 12.8), e3=(620, 510, 11.0), e4=(627, 549, 9.6),
    s1=(412, 477, 14.0), s2=(409, 531, 13.2), s3=(401, 545, 11.6), o1=(374, 487, 1.6), o2=(388, 525, 1.6), o3=(387, 541, 1.6),
    d1=(460, 519, 17.6), d2=(594, 487, 18.2), d3=(502, 562, 18.9), d4=(574, 555, 18.2), u1=(616, 505, 13.4), u2=(612, 553, 14.0),
    w0=(394, 562, 2.4), w1=(411, 566, 9.6), w2=(457, 573, 15.6), w3=(503, 578, 18.0), w4=(572, 582, 17.9), w5=(601, 578, 15.4), w6=(620, 570, 9.0),
)
TOP_LOOP = "n0 n1 n2 n3 n4 n5 n6 n7 n8 n9 n10 n11 n12 t1 bS bC bF e1 e2 e3 e4 w6 w5 w4 w3 w2 w1 w0 o3 o2 o1 aQ aI aF aC aS".split()
TOP_BREAKS = [b.split() for b in (
    "n1 v1 v2 v3 v4 v5 v6 v7 v8 n11", "n1 aC", "aF c1 c2", "x1 e1", "x1 bC", "v8 bS", "x1 bS", "aI s1 s2 s3 w1", "s1 c1 d1", "s2 d1 d2", "d2 d3 w3", "d2 d4 d3", "c2 d2",
    "c2 e2", "c2 e1", "c2 u1 u2 w5", "u1 e3", "d4 w4", "s3 o3", "u2 e4", "v2 n4", "v6 n7", "v4 c1", "v4 c2",
)]
ARMHOLE = {"": "aS aC aF aI aQ aB aA".split(), "'": "bS bC bF bI bQ bB bA".split()}


def tunic_top():
    P = Part("Tunic")
    tris = sheet(TOP, TOP_LOOP, TOP_BREAKS)
    fixed = "d3 d4 aS aC aF aI aQ bS bC bF w0 w1 w2 w3 w4 w5 w6 o1 o2 o3 n0 n12 t1 v4".split()
    edge = {k: 0.35 for k in TOP_LOOP}
    pos = solve(TOP, tris, OCH, OCHRE, {"*": 1.0, "c1": 1.6, "d1": 1.6, "d2": 1.6, **edge}, dark=["aQ", "o1", "w0", "w1", "w2", "w3", "w4", "w5", "w6", "n5", "n6", "v4"], fixed=fixed)
    for n, p in pos.items():
        P.add(p, n)
    for t in tris:
        P.face(t, "tunic")
    P.front = tris
    P.tags = [(n, {P.key[k] for k in q.split()}) for n, q in (
        ("facing", "n1 n2 n3 n4 n5 v1 v2 v3 v4"), ("facing'", "n6 n7 n8 n9 n10 n11 v4 v5 v6 v7 v8"),
        ("chest", "aC aF n1 v1 v2 v3 v4 v5 v6 v7 v8 c1 c2 x1 t1 e1 bS"), ("ribs", "c1 c2 d1 d2"), ("fold", "s2 s3 d1 d2 d3 w1 w2 w3"), ("dark", "d2 d3 d4 w3 w4"), ("waist", "c2 u1 u2 w5 w4 d4 d2"),
    )]
    a, b = pos["aS"], pos["aI"]
    for n, q in dict(
        aB=(-17.2, 139.4, -5.2), aA=(-19.7, 143.0, -4.0), bI=(16.2, b[1] - 0.6, 6.4), bQ=(16.6, b[1] - 1.6, 0.6), bB=(17.2, 139.4, -5.2), bA=(19.7, 143.0, -4.0),
    ).items():
        P.add(q, n)
    for t in (("n12", "t1", "bS"), ("bF", "bI", "e1"), ("bI", "e2", "e1"), ("bI", "bQ", "e2")):
        P.face(t, "tunic")
    # back: three columns between the two side seams
    near = "n0 aS aA aB aQ o1 o2 o3 w0".split()
    far = "n12 bS bA bB bQ e2 e3 e4 w6".split()
    cols = {
        "p": [(-6.6, 149.8, -6.0), (-10.5, 145.6, -7.6), (-9.8, 141, -9.4), (-9.6, 136, -10.0), (-9.8, 131, -9.6), (-9.6, 122.5, -7.4), (-8.6, 117.5, -4.8), (-8.0, 114.2, -3.4), (-8.0, 111, -3.4)],
        "q": [(0, 150.4, -7.6), (0, 147, -8.8), (0, 141.8, -9.2), (0, 136, -9.0), (0, 130.5, -8.2), (0, 122.5, -6.0), (0, 117.5, -4.9), (0, 114.2, -4.8), (0, 111, -5.4)],
    }
    cols["r"] = [(-x, y, z) for x, y, z in cols["p"]]
    ids = [[P.key[k] for k in near]] + [[P.add(q, f"{c}{i}") for i, q in enumerate(cols[c])] for c in "pqr"] + [[P.key[k] for k in far]]
    for u, v in zip(ids, ids[1:]):
        P.strip(u, v, "tunic")
    # sleeves run on from the armhole loops: outer, crest, front inner, inner, back inner, back, back outer
    y = lambda py: row_y(py, 2)
    rows = [
        dict(o=(297, 373, 0), c=(336, 373, 3.6), f=(375, 449, 5.6), i=(381, 470, 2.4), z=(-3.4, -6.0, -4.2)),
        dict(o=(270, 490, -2), c=(305, 490, 2.4), f=(345, 520, 4.6), i=(355, 533, 1.4), z=(-4.0, -6.6, -5.6)),
        dict(o=(225, 589, -3), c=(265, 590, 3.6), f=(327, 612, 5.4), i=(335, 626, 2.0), z=(-4.6, -7.8, -7.0)),
    ]
    # visible far-side pixels: outer edge, painted crest
    vis = [((662, 392), (634, 418)), ((681, 496), (644, 508)), ((723, 591), (667, 610))]
    prev = {t: [P.key[k] for k in ARMHOLE[t]] for t in ("", "'")}
    for n, (r_, (fo, ff)) in enumerate(zip(rows, vis)):
        o, c, f, i = [at_z(*r_[k]) for k in "ocfi"]
        zq, zb, za = r_["z"]
        drop = 0.0 if n < 2 else 1.0
        q = np.array([i[0] - 1.0, i[1] - 0.6 * drop, zq])
        b_ = np.array([(o[0] + i[0]) / 2, (o[1] + i[1]) / 2 - 1.3 * drop, zb])
        a_ = np.array([o[0] + 1.6, o[1] - 1.6 * drop - 0.6, za])
        row = [o, c, f, i, q, b_, a_]
        for t in ("", "'"):
            pts = [p * [1 if t == "" else -1, 1, 1] for p in row]
            if t:
                pts[0], pts[2] = at_z(*fo, o[2]), at_z(*ff, f[2])
            cur = [P.add(p, f"r{n}{k}{t}") for p, k in zip(pts, "ocfiqba")]
            P.strip(prev[t], cur, "tunic", True)
            prev[t] = cur
    for t, a in (("", "a"), ("'", "b")):
        for n, (u, w) in enumerate(((f"{a}S {a}C {a}F {a}I", "r0"), ("r0", "r1"), ("r1", "r2"))):
            ring_ = lambda q, ks: [f"{q}{k}{t}" for k in ks] if q[0] == "r" else [k for k in q.split() if k[1] in ks.replace("o", "S").replace("c", "C").replace("f", "F").replace("i", "I")]
            for m_, ks in (("outer", "oc"), ("front", "cf"), ("inner", "fi")):
                P.tags.append((f"{m_}{min(n, 1) if m_ != 'inner' else 0}{t}", {P.key[k] for q in (u, w) for k in ring_(q, ks)}))
    for t in ("", "'"):
        c0 = np.mean([P.v[k] for k in prev[t]], 0)
        inn = [P.add(c0 + (P.v[k] - c0) * [0.9, 1, 0.9], f"r3{n}{t}") for k, n in zip(prev[t], "ocfiqba")]
        deep = [P.add(P.v[k] * [1, 1, 1] + (c0 - P.v[k]) * [0.12, 0, 0.12] + [0, 2.6, 0], f"r4{n}{t}") for k, n in zip(inn, "ocfiqba")]
        P.strip(prev[t], inn, "tunic_in", True); P.strip(inn, deep, "tunic_in", True); P.fan(deep, "tunic_in")
    P.fan([P.key[k] for k in "w0 w1 w2 w3 w4 w5 w6 r8 q8 p8".split()], "tunic_in")
    # rolled neck edge, capped out of sight under the skin
    ring = [P.key[f"n{i}"] for i in range(13)] + [P.key[k] for k in ("r0", "q0", "p0")]
    c0 = np.array([0, 0, 2.0])
    inn = []
    for i in ring:
        p = P.v[i]; d = (c0 - p) * [1, 0, 1]; d /= np.linalg.norm(d)
        inn.append(P.add(p + d * 0.35 + [0, -1.6, 0]))
    P.strip(ring, inn, "tunic_in", True); P.fan(inn, "tunic_in", (0, -1.5, 0))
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


def bell(T):
    """Small faceted bell hung from the neck cord, tipped forward with the chest."""
    P = Part("Bell")
    right, up, near = R[:, 0], np.array([0, 1.0, 0]), R[:, 2]
    a = -up + 0.17 * right + 0.34 * near; a /= np.linalg.norm(a)
    u = right - a * (right @ a); u /= np.linalg.norm(u)
    w = np.cross(a, u)
    top = surface(T, T.front, 539.5, 354.0, 1.05)
    n = 8
    ang = 2 * np.pi * (np.arange(n) + 0.35) / n
    ring = lambda h, r_: [top + a * h + r_ * (np.cos(q) * u + np.sin(q) * w) for q in ang]
    rows = [(-0.12, 0.45), (0.1, 0.8), (0.55, 1.12), (1.9, 1.52), (2.75, 1.95), (3.2, 2.15), (3.2, 1.9), (2.5, 1.45)]
    P.loft([ring(*q) for q in rows], "brass", mats=["brass"] * 6 + ["bell_in"])
    P.loft([[top + a * h + 0.36 * (np.cos(q) * u + np.sin(q) * w) for q in np.radians(range(0, 360, 90))] for h in (2.3, 3.3)], "bell_in")
    strap = [surface(T, T.front, 535, 356, 0.1), at_depth(535.6, 346, project(top)[2] + 0.1), at_depth(538.6, 350.5, project(top)[2] + 0.55), top + a * 0.05]
    tube(P, strap, [0.25, 0.33, 0.33, 0.3], "brass", 5)
    Q = Part("Cord")
    path = [surface(T, T.front, x, y, 0.06) for x, y in ((503.5, 332), (508, 340), (514, 346.5), (523, 350), (535, 352.8), (543, 352.5), (549, 349.5), (553, 342), (554, 332.5))]
    tube(Q, path, [0.08, 0.13, 0.15, 0.16, 0.16, 0.16, 0.15, 0.14, 0.09], "cord", 4)
    return P, Q


def tracetube(P, rows, center, depth, mat, offs=(-0.12, 0.74, 1.0, 0.7, 0.0), caps=(True, True), mats=None, columns=False):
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
    ids = P.loft(rings, mat, caps=caps, mats=mats)
    if columns:
        n = len(ids[0]); u = len(getattr(P, "tags", []))
        P.tags = getattr(P, "tags", []) + [(f"col{u + j}", {r_[k % n] for r_ in ids for k in (j, j + 1)}) for j in range(n)]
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
    P = Part("Arms")
    near = [
        [(262, 556), (270, 558), (285, 563), (302, 570), (312, 576)],
        [(239.5, 600), (252, 602), (275, 608), (301, 620), (319, 628)],
        [(234.5, 660), (247, 662), (268, 668), (286, 676), (301, 682)],
        [(229, 740), (239, 742), (254, 742), (267, 742), (277, 747)],
        [(227.5, 750), (238, 752), (255, 752), (269, 752), (279, 752)],
    ]
    far = [
        [(668, 572), (676, 568), (688, 563), (697, 559), (702, 557)],
        [(650, 619), (668, 627), (690, 612), (704, 606), (711, 604)],
        [(671, 670), (685, 672), (704, 669), (718, 667), (727, 666)],
        [(703, 749), (712, 740), (724, 740), (735, 737), (742, 735)],
        [(701, 757), (709, 752), (724, 751), (737, 750), (746, 750)],
    ]
    d = (2.2, 3.7, 3.9, 2.9, 2.5)
    tracetube(P, near, (9.2, 10.2, 11.8, 14.6, 15.4), d, "skin", (0.0, 0.72, 1.0, 0.92, 0.1), columns=True)
    tracetube(P, far, (-14.0, -13.2, -12.2, -10.9, -10.4), d, "skin", (0.1, 0.86, 1.0, 0.72, 0.0), columns=True)
    return P


def hands():
    """Relaxed closed hands: one traced block of fingers and a separate thumb, as painted."""
    P = Part("Hands")
    near = [
        [(229, 742), (239, 742), (254, 742), (267, 742), (277, 748)],
        [(222, 778), (234, 778), (253, 779), (272, 780), (288, 773)],
        [(218, 802), (230, 802), (250, 802), (266, 802), (275, 805)],
        [(215, 820), (226, 822), (245, 823), (264, 822), (271, 828)],
        [(224, 859), (232, 860), (250, 865), (264, 862), (269, 857)],
        [(251, 885), (255, 885), (262, 881), (271, 878), (276, 880)],
        [(262, 891), (265, 892), (269, 893), (274, 893), (278, 888)],
    ]
    tracetube(P, near, (15.5, 16.4, 16.8, 16.9, 16.6, 15.0, 14.2), (2.4, 2.4, 2.3, 2.3, 2.2, 1.9, 1.2), "skin", (0.0, 0.8, 1.0, 0.9, 0.1))
    digit(P, [((268, 770), (287, 770), 17.9, 2.0, 0.2), ((271, 786), (293.4, 784), 18.9, 2.3, 0.2), ((274.6, 806), (294, 806), 19.3, 2.2, 0.2), ((278, 832), (295, 831), 19.2, 2.0, 0.16), ((280, 849), (292.4, 852), 18.7, 1.7, 0.2), ((284, 856.5), (290, 855.5), 18.2, 1.0, 0.2)])
    far = [
        [(702, 750), (711, 745), (724, 742), (737, 740), (744, 742)],
        [(699.5, 780), (704.5, 779), (722, 780), (742, 779), (752, 777)],
        [(706, 802), (730, 798), (742, 800), (754, 800), (757.5, 800)],
        [(711, 824), (734, 822), (744, 820), (756.5, 815), (760, 813)],
        [(709.5, 847), (733, 847), (741, 850), (749, 853), (752, 854)],
        [(713, 872), (723, 876), (729, 873), (735, 869), (738, 870)],
        [(716, 880), (719.5, 883), (721.5, 884.5), (725, 883.5), (727, 882)],
    ]
    tracetube(P, far, (-10.3, -10.0, -9.8, -9.7, -9.9, -10.8, -11.2), (2.4, 2.4, 2.3, 2.3, 2.2, 1.9, 1.2), "skin", [(0.1, 0.9, 1.0, 0.8, 0.0)] * 2 + [(-0.3, 0.8, 1.0, 0.75, 0.0)] * 5)
    digit(P, [((700, 768), (722, 766), -7.9, 2.0, 0.2), ((700.5, 782), (727, 781), -7.0, 2.3, 0.2), ((705, 801), (729.6, 800), -6.7, 2.3, 0.2), ((709.4, 820), (728, 822), -6.8, 2.1, 0.2), ((711.5, 839), (725.5, 841), -7.2, 1.8, 0.2), ((715, 847), (722, 847.5), -7.8, 1.0, 0.2)])
    return P


SK_L = [(392, 562), (386, 578), (350, 632), (313, 690), (285, 775), (260, 890), (247, 955), (236, 1011)]
SK_R = [(620, 569), (626, 587), (651, 635), (675.5, 690), (693.5, 775), (714, 890), (725, 955), (735, 1011)]


def skirt_r(py):
    """Half width, half depth and depth centre of the skirt at an image row."""
    py = np.clip(py, 565, 1011)
    l = np.interp(py, [p[1] for p in SK_L], [p[0] for p in SK_L]); r = np.interp(py, [p[1] for p in SK_R], [p[0] for p in SK_R])
    k = np.interp(py, [570, 690, 1011], [0.85, 0.72, 0.64])
    rx = (r - l) / 2 / 7.97 / np.hypot(C, k * S)
    return rx, k * rx, ((l + r) / 2 - 482.8) / 3.34


def skirt():
    P = Part("Skirt")
    pts = {}
    for i, (a, b) in enumerate(zip(SK_L, SK_R)):
        rx, rz, zc = skirt_r(a[1]); e = np.hypot(rx * C, rz * S)
        pts[f"l{i}"] = (*a, zc - rz * rz * S / e); pts[f"r{i}"] = (*b, zc + rz * rz * S / e)
    for n, x, y in (
        ("a0", 411, 566), ("a1", 457, 573), ("a2", 503, 578), ("a3", 572, 582), ("a4", 601, 578),
        ("d0", 399, 582), ("d1", 338, 672), ("d2", 313, 770), ("d3", 311.4, 808), ("d4", 308, 890), ("d5", 293, 1038),
        ("p0", 432, 701), ("x0", 398, 960), ("y0", 570, 726), ("g0", 605, 604), ("g1", 636, 760),
        ("h1", 368, 1057), ("h2", 442, 1058.5), ("h3", 538, 1061), ("h4", 600, 1049), ("h5", 665, 1036.5), ("h6", 700, 1029), ("m0", 505, 600), ("y1", 568, 780),
    ):
        rx, rz, zc = skirt_r(y)
        k = 0.97 if n[0] == "a" else 1.0
        pts[n] = (x, y, ellipse_z(x, y, rx * k, rz * k, zc))
    loop = [f"l{i}" for i in range(8)] + "d5 h1 h2 h3 h4 h5 h6".split() + [f"r{i}" for i in range(7, -1, -1)] + "a4 a3 a2 a1 a0".split()
    br = "a0 d0 d1 d2 d3 d4 d5|p0 d3|p0 x0 h1|y0 x0|y0 h2|a4 g0 g1 h5|g1 r3|m0 p0|m0 y0|y0 y1 h3|l1 d0".split("|")
    tris = sheet(pts, loop, [b.split() for b in br])
    sig = {"*": 1.2, **{k: 0.4 for k in loop}}
    fix = [k for k in pts if k[0] in "alr"] + ["d0", "m0", "g0"]
    pos = solve(pts, tris, OCH, OCHRE, sig, dark=["l1", "l2", "l3", "l4", "l5", "d3"], fixed=fix)
    for n, p in pos.items():
        P.add(p, n)
    P.front = tris
    P.tags = [(n, {P.key[k] for k in q.split()}) for n, q in (
        ("near", "l1 l2 l3 l4 l5 l6 l7 d1 d2 d3 d4 d5"), ("lit", "a0 a1 a2 d0 d1 d2 d3 p0 m0"), ("low", "p0 d3 d4 d5 h1 x0"), ("mid", "a1 a2 a3 m0 p0 y0 x0"),
        ("fold", "y0 x0 h1 h2"), ("right", "y0 y1 h2 h3"), ("far", "a3 a4 m0 g0 g1 h3 h4 h5 y1 y0"), ("side", "a4 g0 g1 h5 h6 r0 r1 r2 r3 r4 r5 r6 r7"),
    )]
    outer = [[P.key[k] for k in t] for t in tris]
    cols = 9
    rows = []
    for i, a in enumerate(SK_L):
        rx, rz, zc = skirt_r(a[1])
        u, v = pos[f"l{i}"], pos[f"r{i}"]
        t0, t1 = np.arctan2(u[0] / rx, (u[2] - zc) / rz), np.arctan2(v[0] / rx, (v[2] - zc) / rz)
        t0 += 2 * np.pi if t0 < 0 else 0
        row = [P.key[f"r{i}"]]
        for c in range(1, cols):
            t = t1 + (t0 - t1) * c / cols
            k = 1 + (0.03 if c % 2 else -0.03) * min(1, max(0, (i - 1) / 5)) + (0.05 if 1 < i < 5 and 2 < c < 7 else 0)
            row.append(P.add([rx * k * np.sin(t), (u[1] * c + v[1] * (cols - c)) / cols - 2.6 * np.sin(np.pi * c / cols) * (i == 7), zc + rz * k * np.cos(t)]))
        row.append(P.key[f"l{i}"])
        rows.append(row)
    for a, b in zip(rows, rows[1:]):
        for i in range(cols):
            outer.append([a[i], a[i + 1], b[i + 1], b[i]])
    for f in outer:
        P.face(f, "tunic")
    n = len(P.v)
    v = np.array(P.v)
    zc = np.array([skirt_r(project(p)[1])[2] for p in v])
    d = v[:, [0, 2]] - np.c_[np.zeros(n), zc]
    d /= np.linalg.norm(d, axis=1, keepdims=True)
    P.v += list(v - 0.8 * np.c_[d[:, 0], np.zeros(n), d[:, 1]])
    for f in outer:
        P.face([i + n for i in f], "tunic_in")
    hem = [P.key[k] for k in "l7 d5 h1 h2 h3 h4 h5 h6 r7".split()] + rows[7][1:]
    top = [P.key[k] for k in "l0 a0 a1 a2 a3 a4 r0".split()] + rows[0][1:]
    for line in (hem, top):
        for a, b in zip(line, line[1:]):
            P.face([a, b, b + n, a + n], "tunic")
    return P


BELT = (15.2, 13.2, 7.0)


def belt(K):
    P = Part("Belt")
    n = 22
    rings = []
    for i in range(n):
        a = 2 * np.pi * i / n
        r_ = []
        for s, h in ((1.0, 0), (1.01, 0.5), (1.0, 1), (0.94, 0.96), (0.94, 0.04)):
            x, z = BELT[0] * s * np.sin(a), BELT[1] * s * np.cos(a) + BELT[2]
            r_.append([x, row_y(549.4 + 0.96 * z + 27 * h, z), z])
        rings.append(r_)
    ids = [[P.add(p) for p in r_] for r_ in rings]
    for i in range(n):
        P.strip(ids[i], ids[(i + 1) % n], "belt", True)
    B = Part("Keeper")
    z = lambda px: ellipse_z(px, 582, *BELT)
    out = [(571.5, 567), (575, 564.6), (596.5, 563.6), (600, 569), (602.4, 590), (600, 598.5), (577, 600), (575, 578)]
    c = np.mean(out, 0)
    loops = []
    for k, lift in ((0.97, -0.5), (1.0, 0.35), (0.9, 0.75)):
        loops.append([at_z(*(c + (np.array(q) - c) * k), z(q[0]) + lift) for q in out])
    B.loft(loops, "belt")
    T = Part("Belt tail")
    left = [(577, 592), (579.5, 640), (583.5, 700), (587.5, 770), (590, 830)]
    right = [(600.5, 591), (605.5, 640), (612.5, 700), (618, 770), (621, 829.5)]
    rows = []
    for l, r_ in zip(left, right):
        dl, dr = [project(surface(K, K.front, q[0], max(q[1], 606), 0))[2] for q in (l, r_)]
        if l[1] < 600:
            dl, dr = [project(at_z(*q, z(q[0])))[2] for q in (l, r_)]
        m_ = max(dl, dr)
        dl, dr = (dl + m_) / 2, (dr + m_) / 2
        rows.append([at_depth(*l, dl + 0.72), at_depth(*r_, dr + 0.72), at_depth(*r_, dr + 0.2), at_depth(*l, dl + 0.2)])
    ids = [[T.add(p) for p in q] for q in rows]
    for a, b in zip(ids, ids[1:]):
        T.strip(a, b, "belt", True)
    T.face(ids[0], "belt")
    d = project(surface(K, K.front, 607, 849, 0))[2]
    e = ids[-1]
    tf, tb = T.add(at_depth(607, 849, d + 0.72)), T.add(at_depth(607, 849, d + 0.2))
    T.face([e[0], e[1], tf], "belt"); T.face([e[3], e[2], tb], "belt"); T.face([e[0], tf, tb, e[3]], "belt"); T.face([e[1], tf, tb, e[2]], "belt")
    return P, B, T


def legs():
    P, Q = Part("Breeches"), Part("Shins")
    near = [
        [(335, 760), (350, 760), (400, 762), (430, 762), (466, 760)],
        [(312, 900), (331, 900), (412, 902), (440, 902), (470, 900)],
        [(296, 1040), (331, 1045), (424, 1045), (450, 1050), (472, 1045)],
        [(290.5, 1096), (330, 1096), (420, 1096), (441, 1100), (457, 1098)],
        [(283, 1140), (308, 1160), (392, 1155), (424, 1152), (441.5, 1147)],
        [(293, 1215), (303, 1222), (361, 1222), (404, 1220), (430, 1212)],
        [(292, 1257), (311, 1268), (336, 1277), (378, 1279), (420, 1266)],
        [(307, 1262), (317, 1268), (334, 1272), (372, 1274), (400, 1267)],
        [(309, 1279.5), (318, 1285), (329, 1290), (373, 1292), (396.5, 1286)],
        [(316, 1278), (322, 1281), (332, 1284), (370, 1285), (389, 1280)],
    ]
    far = [
        [(494, 760), (520, 760), (565, 762), (610, 762), (636, 760)],
        [(496, 900), (530, 900), (580, 902), (630, 902), (660, 900)],
        [(500, 1045), (542, 1045), (600, 1045), (642, 1040), (672, 1036)],
        [(501.5, 1096), (554, 1089), (594, 1097), (635, 1106), (660, 1095)],
        [(499, 1145), (536, 1160), (584, 1160), (632, 1156), (661, 1150)],
        [(511, 1212), (543, 1218), (582, 1221), (620, 1219), (647, 1212)],
        [(520, 1260), (550, 1272), (582, 1276), (602, 1277), (639, 1263)],
        [(534, 1260), (552, 1267), (580, 1271), (600, 1271), (625, 1264)],
        [(537, 1279), (560, 1288), (580, 1289), (600, 1288), (624, 1281)],
        [(543, 1277), (562, 1282), (580, 1283), (598, 1282), (618, 1278)],
    ]
    d = (8.0, 9.0, 9.8, 9.9, 9.9, 9.0, 8.4, 6.2, 6.0, 5.0)
    cz = np.array((-0.6, -1.2, -2.8, -3.4, -3.6, -4.2, -4.8, -5.2, -5.4, -5.4))
    tracetube(P, near, 14.8 * S + cz * C, d, "breeches", (0.0, 0.82, 1.0, 0.62, 0.0))
    tracetube(P, far, -14.8 * S + cz * C, d, "breeches", (0.0, 0.82, 1.0, 0.82, 0.0))
    near = [
        [(326, 1258), (337, 1260), (352, 1261), (368, 1261), (380, 1258)],
        [(309.6, 1284), (326, 1289), (348, 1297), (372, 1305), (394, 1290)],
        [(311.5, 1318), (321, 1322), (346, 1325), (369, 1326), (389, 1321)],
        [(314, 1348), (320, 1350), (345, 1352), (366, 1352), (383, 1350)],
        [(328, 1376), (336, 1378), (347, 1379), (358, 1379), (368, 1376)],
    ]
    far = [
        [(553, 1257), (565, 1260), (582, 1261), (596, 1260), (607, 1257)],
        [(538, 1283), (561, 1289), (586, 1294), (612, 1299), (621, 1287)],
        [(542.5, 1315), (565, 1318), (588, 1320), (611, 1320), (620.5, 1315)],
        [(546, 1342), (568, 1345), (590, 1346), (610, 1345), (618, 1342)],
        [(560, 1370), (572, 1373), (584, 1374), (594, 1373), (602, 1370)],
    ]
    d = (2.6, 4.2, 3.8, 3.3, 2.2)
    cz = np.array((-5.4, -5.4, -5.4, -5.3, -5.3))
    tracetube(Q, near, 15.8 * S + cz * C, d, "skin", (0.0, 0.85, 1.0, 0.9, 0.0), columns=True)
    tracetube(Q, far, -15.8 * S + cz * C, d, "skin", [(0.0, 0.85, 1.0, 0.9, 0.0)] * 2 + [(0.0, 0.85, 1.0, 0.7, -0.1), (0.0, 0.85, 1.0, 0.5, -0.2), (0.0, 0.85, 1.0, 0.4, -0.2)], columns=True)
    return P, Q


def boots(cfg=((-1, 16.3, -5.2, 24.0), (1, 16.1, -5.2, 19.0))):
    """Plain ankle boots: straight shaft, long instep plane, squared toe wall and a notched heel."""
    P = Part("Boots")
    for s, x0, z0, turn in cfg:
        a = np.radians(turn)

        def put(half, hs):
            hs = np.broadcast_to(hs, len(half))
            r_ = [(f, w, h) for (f, w), h in zip(half, hs)] + [(f, -w, h) for (f, w), h in list(zip(half, hs))[::-1]]
            return [P.add([s * (x0 + f * np.sin(a) + w * np.cos(a)), h, z0 + f * np.cos(a) - w * np.sin(a)]) for f, w, h in r_]

        inner = put([(-4.4, 2.0), (-2.4, 4.7), (2.2, 4.7), (4.4, 2.0)], 16.0)
        lip = put([(-4.7, 2.1), (-2.6, 4.9), (2.3, 4.9), (4.7, 2.2)], [19.3, 19.2, 18.7, 18.4])
        top = put([(-5.4, 2.5), (-2.9, 5.6), (2.6, 5.6), (5.4, 2.6)], [19.2, 19.0, 18.5, 18.2])
        ank = put([(-4.9, 2.4), (-2.6, 5.05), (2.9, 5.05), (6.0, 2.6)], [12.6, 12.4, 12.4, 12.8])
        mid_ = put([(-5.9, 2.8), (-3.0, 5.7), (5.0, 5.9), (10.4, 3.6)], [7.6, 7.6, 7.8, 8.4])
        edge = put([(-6.2, 3.0), (-3.0, 6.0), (10.8, 7.2), (16.6, 4.6)], [4.6, 4.6, 5.0, 3.8])
        base = put([(-6.2, 3.0), (-3.0, 6.0), (10.9, 7.3), (17.0, 4.7)], 1.9)
        P.fan(inner, "boot")
        for u, v in ((inner, lip), (lip, top), (top, ank), (ank, mid_), (mid_, edge), (edge, base)):
            P.strip(u, v, "boot", True)
        P.fan(base, "sole")
        for half in ([(-6.3, 3.05), (-3.05, 6.05), (-0.4, 6.15)], [(3.6, 6.45), (10.9, 7.35), (17.05, 4.75)]):
            u, v = put(half, 2.3), put([(f, w * 0.99) for f, w in half], 0.0)
            P.fan(u, "boot"); P.strip(u, v, "boot", True); P.fan(v, "sole")
    return P


def parts():
    T = tunic_top()
    K = skirt()
    B, U, L = belt(K)
    bl, cd = bell(T)
    br, sh = legs()
    return [T, K, B, U, L, bl, cd, arms(), hands(), br, sh, boots()]
