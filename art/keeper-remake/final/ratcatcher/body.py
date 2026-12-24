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
    nb0=(421, 247, -2), nb1=(425, 252, 1.5), nb2=(439, 265, 5.2), nb3=(456, 276, 7.6), nb4=(504, 288, 9.4), nb5=(524, 322, 10.8), nb6=(529.5, 290, 9.4), nb7=(558, 281, 7.2), nb8=(561, 268, 4.4), nb9=(553, 252, -1.5),
    sh=(363, 291, 3.6), l1=(338, 294, -1), l2=(309, 336, -3.8), s3=(333, 338, 2.5), ap=(409.5, 333, 8.8), sf=(369, 384, 5.2), t0=(396, 386, 3.6), s1=(380, 446, 1.4),
    l3=(275.5, 488, -4.4), l4=(277, 508, -4.6), s7=(329, 478, 1.8), s8=(341, 524, 0.2), ax=(372, 478, 0.6), i2=(364.5, 510, -0.8), c0=(277, 521, -4.6), c1=(297, 523, -0.8), c2=(326, 535, -0.6), c3=(351, 545, -1.2),
    p1=(420, 391, 9.8), p2=(394, 423, 4.8), t1=(387, 462, 3.2), t2=(400, 519, 3.0), t6=(379, 500, -1.6), t3=(385, 527, -2.4), t4=(378, 558, -2.2), t5=(390, 580, -1.4),
    v1=(429, 448, 10.4), v2=(436.5, 505, 10.8), f1=(437, 555, 12.0), f2=(416, 568, 9.6), f3=(388, 561.5, 1.6), f4=(434, 564, 12.0), f5=(508, 580.5, 13.8), f6=(576, 572, 12.4),
    g1=(480, 519, 13.0), g2=(527, 484, 13.9), g3=(569, 412, 12.2), g4=(523, 522, 13.1), g5=(545, 470, 12.7), d5=(505, 318, 10.8), d6=(536, 318, 10.6),
    u1=(609, 382, 9.4), u2=(600.5, 460, 9.0), u3=(597.5, 504, 8.8), u4=(607, 556, 7.6), u5=(599, 574, 7.6),
    w0=(398, 592, -0.6), w1=(411, 593, 7.2), w2=(460, 595, 12.6), w3=(530, 596, 13.6), w4=(575, 593, 11.4), w5=(594, 590, 6.6),
    r0=(632, 305, 3.4), r1=(620.5, 340, 7.6), e2=(646.5, 349, 0.0), e3=(650, 392, -1.0), e4=(666, 488, -2.2), r2=(635.5, 388, 4.8), r3=(621, 436, 3.4), r4=(619, 504, 1.0), r5=(634, 530, 0.8),
    d0=(663, 540, -2.8), d1=(646, 547, 0.6), d2=(626, 557, 0.2), d3=(613, 563, -1.8), q1=(604.5, 461, 1.4), q2=(602, 505, 0.0), q3=(612, 551, -1.4),
)
# The far sleeve's inner edge runs behind the torso, so its real pixels differ from the layout above.
BEHIND = dict(q1=(597, 461), q2=(594, 505), q3=(603, 555))
TOP_LOOP = "nb0 nb1 nb2 nb3 nb4 nb5 nb6 nb7 nb8 nb9 r0 e2 e3 e4 d0 d1 d2 d3 q3 q2 q1 u1 u2 u3 u4 u5 w5 w4 w3 w2 w1 w0 t5 t4 t3 t6 ax i2 c3 c2 c1 c0 l4 l3 l2 l1".split()
TOP_BREAKS = [b.split() for b in (
    "sh nb0", "l1 sh ap", "sh s3 l2", "s3 sf s7", "sf ap", "ap t0 s1 ax", "sf s1", "l3 s7 s8", "s7 i2", "s8 c3", "s8 c2", "ap p1 p2 t0", "p2 t1 s1", "p1 v1 v2 f1", "t1 t6", "t1 t2 t3", "t2 t4", "ap nb2",
    "t4 f3 f2 f4 f5 f6 u4", "f4 f1 g1 g2 g3 u1", "f1 g4 g5 g3", "f3 t5", "f2 w1", "f5 w3", "f6 w4", "r1 u1", "r0 r1 r2 r3 r4 r5 d1", "r3 q1", "r2 u1", "r2 e3", "r4 q2", "e4 r5", "r5 d2", "r1 g3", "nb4 d5 nb5 d6 nb6", "ap d5",
)]
WAIST = (0.55, 1.9)


def tunic_top():
    P = Part("Tunic")
    for n in "w0 w1 w2 w3 w4 w5".split():
        TOP[n] = (*TOP[n][:2], ellipse_z(*TOP[n][:2], 11.7, 11.4, WAIST))
    tris = sheet(TOP, TOP_LOOP, TOP_BREAKS)
    hid = "c0 c1 c2 c3 d0 d1 d2 d3 w0 w1 w2 w3 w4 w5 q1 q2 q3 t5 t4 u5".split()
    edge = {k: 0.35 for k in "l1 l2 l3 l4 e2 e3 e4 t3 t6 u1 u2 u3 u4 ax i2 s1 t0".split()}
    pos = solve(TOP, tris, OCH, OCHRE, {"*": 0.8, **edge, **{f"nb{i}": 0.25 for i in range(10)}, "d5": 0.3, "d6": 0.3, "r0": 0.8}, dark=hid + ["ax", "s1", "t0"], fixed=hid)
    for n, p in BEHIND.items():
        pos[n] = at_z(*p, TOP[n][2])
    for n, p in pos.items():
        P.add(p, n)
    broad = [(n, [TOP[k][:2] for k in q.split()]) for n, q in (
        ("fold", "f1 g1 g2 g3 g5 g4"), ("slope", "f1 g4 g5 g3 u1 u2 u3 u4 f6 f5 f4"), ("chest", "ap p1 v1 v2 f1 g1 g2 g3 u1 r1 r0 nb9 nb8 nb7 nb6 d6 nb5 d5 nb4 nb3 nb2"))]
    for t in tris:
        c = np.mean([TOP[k][:2] for k in t], 0)
        P.face(t, next((f"tunic|{n}" for n, q in broad if inside(c, q)), "tunic"))
    P.front = tris
    back, flat = {}, {}

    def b(n, x, py, z, real=None):
        flat[n] = (x, row_y(py, z))
        back[n] = np.array([x if real is None else real, row_y(py, z), z])

    b("n1", -4.6, 247, -6.0); b("n2", 0.4, 246, -7.2); b("n3", 5.6, 247, -5.8)
    for s, t in ((-1, "l"), (1, "r")):
        b("A" + t, s * 7.5, 285, -10.4); b("B" + t, s * 15.0, 303, -8.2); b("C" + t, s * 8.6, 372, -12.7); b("D" + t, s * 14.2, 378, -9.4)
        b("E" + t, s * 7.8, 450, -12.0); b("F" + t, s * 10.9, 446, -5.6, s * 12.4); b("G" + t, s * 8.0, 525, -10.9); b("H" + t, s * 10.6, 528, -5.6, s * 12.0)
        b("I" + t, s * 8.6, 568, -11.0); b("J" + t, s * 11.4, 565, -5.2, s * 12.9); b("K" + t, s * 7.8, 592, -7.9); b("L" + t, s * 10.2, 592, -3.6, s * 11.2)
        o = 0.0 if s < 0 else 1.9
        b("a" + t, s * (19.6 - o / 4), 345, -8.4); b("b" + t, s * (21.5 - o / 4), 410, -9.2); b("c" + t, s * 19.4, 415, -10.2); b("d" + t, s * 16.4, 428, -7.0, s * 15.4)
        b("e" + t, s * (23.2 - o / 4), 472, -9.0); b("f" + t, s * (21.0 - o / 2), 475, -10.4); b("g" + t, s * 17.4, 480, -7.0, s * 16.4)
        e = 26 if s > 0 else 0  # the far cuff sits lower at the back
        b("h" + t, s * (24.4 - o), 538 + e, -8.6); b("i" + t, s * (21.4 - o / 2), 541 + e, -9.6); b("j" + t, s * 18.8, 544 + e, -6.6)
    b("A0", 0, 288, -11.0); b("C0", 0, 374, -12.2); b("E0", 0, 450, -11.2); b("G0", 0, 526, -10.2); b("I0", 0, 570, -10.6); b("K0", 0, 592, -8.9)
    at = TOP_LOOP.index
    loop = ["nb0", "n1", "n2", "n3"] + TOP_LOOP[at("nb9") : at("d0") + 1] + ["hr", "ir", "jr"] + TOP_LOOP[at("d3") : at("w5") + 1]
    loop += ["Lr", "Kr", "K0", "Kl", "Ll"] + TOP_LOOP[at("w0") : at("c3") + 1] + ["jl", "il", "hl"] + TOP_LOOP[at("c0") :]
    uv = {n: (pos[n][0], pos[n][1]) if n in pos else flat[n] for n in loop}
    uv.update({n: p for n, p in flat.items() if n not in uv})
    br = ["n2 A0 C0 E0 G0 I0 K0", "Al A0 Ar", "Cl C0 Cr", "El E0 Er", "Gl G0 Gr", "Il I0 Ir"]
    for t in "lr":
        br += [x.replace("*", t) for x in ("n%s A* C* E* G* I* K*" % (1 if t == "l" else 3), "A* B* D* %s" % ("ax" if t == "l" else "u1"), "%s F* H* J* L*" % ("ax" if t == "l" else "u1"), "C* D*", "E* F*", "G* H*", "I* J*", "B* a* c* f* i*", "a* b* e* h*", "D* c* b*", "d* g* j*", "D* d* c*", "g* f* e*")]
    tb = sheet(uv, loop, [x.split() for x in br])
    for n, p in back.items():
        P.add(p, n)
    for t in tb:
        P.face(t, "tunic")
    ring = lambda ns: [P.key[n] for n in ns.split()]
    P.fan(ring("c0 c1 c2 c3 jl il hl"), "tunic_in"); P.fan(ring("d0 d1 d2 d3 jr ir hr"), "tunic_in")
    P.fan(ring("w0 w1 w2 w3 w4 w5 Lr Kr K0 Kl Ll"), "tunic_in")
    # rolled neck edge: a short inner wall, then a cap hidden inside the chest
    edge = ring("nb0 nb1 nb2 nb3 nb4 nb5 nb6 nb7 nb8 nb9 n3 n2 n1")
    c = np.array([0.6, 0, 1.0])
    wall = []
    for i in edge:
        p = P.v[i]; d = (p - c) * [1, 0, 1]
        wall.append(P.add(p - d / np.linalg.norm(d) * 0.35 - [0, 1.8, 0]))
    P.strip(edge, wall, "tunic_in", True)
    P.fan(wall, "tunic_in", (0, -2.0, 0))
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
    c = surface(T, T.front, 526.5, 350, 0)
    axis = c + [0, 0, 1.3]
    k = 1 / 8.118
    n = 10
    y = lambda py: row_y(py, axis[2])
    circ = lambda r, py: [[axis[0] + r * k * np.cos(a), y(py), axis[2] + 0.72 * r * k * np.sin(a)] for a in 2 * np.pi * (np.arange(n) + 0.5) / n]
    rows = [(331.5, 3.2), (334, 5.6), (337.5, 7.8), (346, 9.4), (353, 10.6), (357, 13.0), (359.5, 13.6)]
    P.loft([circ(r, py) for py, r in rows] + [circ(12.2, 359.2), circ(8.5, 350)], "brass", mats=["brass"] * 6 + ["brass", "bell_in", "bell_in"])
    P.loft([[[axis[0] + 2.4 * k * np.cos(a), y(py), axis[2] + 2.4 * k * np.sin(a)] for a in np.radians([0, 60, 120, 180, 240, 300])] for py in (352, 363)], "brass")
    # split ring through the neck notch
    for cx, w in ((519.8, 4.0), (527.0, 3.8)):
        o = at_z(cx, 327.5, axis[2] - 0.35)
        ids = []
        for a in np.radians(np.arange(0, 360, 45)):
            u = np.array([np.cos(a), np.sin(a), 0.25 * np.cos(a)])
            m = o + u * w * k
            ids.append([P.add(q) for q in (m + u * 0.13, m + [0, 0, 0.13], m - u * 0.13, m - [0, 0, 0.13])])
        for i in range(8):
            P.strip(ids[i], ids[(i + 1) % 8], "brass", True)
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
        [(271, 516), (289, 511), (317, 519), (347, 538), (352, 544)],
        [(267, 511), (288, 506), (318, 514), (351, 533.5), (356, 540)],
        [(256, 520), (284, 511), (316, 519.5), (352, 538), (359.5, 551)],
        [(252.3, 569), (258, 559.5), (305, 558), (341, 579), (350, 577)],
        [(263, 581.5), (268, 571.5), (302, 570.5), (331, 588), (345, 594)],
        [(268, 574), (278, 567), (302, 567), (324, 581), (330, 588)],
    ]
    far = [
        [(618, 562), (630, 556), (650, 547), (664, 541), (672, 543)],
        [(607.5, 555), (623, 545), (650, 535), (665, 530), (681, 531.5)],
        [(601, 568), (620, 559), (650, 544.5), (674, 534), (683, 535)],
        [(594.5, 584), (629, 595), (654, 585), (676, 576), (690.5, 582)],
        [(604, 612), (616, 616), (648, 603), (668, 590.5), (680, 596)],
        [(612, 606), (625, 605), (648, 597), (665, 588), (674, 590)],
    ]
    dep = (5.3, 5.7, 6.3, 6.5, 5.8, 5.0)
    m = ["tunic"] * 4 + ["tunic_in"]
    tracetube(P, near, (5.2,) * 6, dep, "tunic", (-0.1, 0.72, 1.0, 0.62, 0.0), mats=m)
    tracetube(P, far, (-10.2,) * 6, dep, "tunic", (0.0, 0.7, 1.0, 0.75, -0.05), mats=m)
    return P


def arms():
    P = Part("Arms")
    near = [
        [(272, 555), (282, 552), (302, 553), (320, 562), (326, 570)],
        [(263, 590), (279, 588), (301.5, 592), (320, 596), (331, 598)],
        [(257, 625), (274, 625), (299.5, 627), (315, 627), (326.5, 625)],
        [(258, 680), (272, 680), (294.5, 680), (304, 680), (310, 678)],
        [(257.5, 716), (270, 716), (290, 717), (296, 717), (299.5, 716)],
        [(252.7, 741), (266, 742), (287.5, 742), (293, 742), (297, 744)],
        [(252.7, 765), (267, 765), (289, 766), (302, 764), (308.5, 767)],
        [(249, 792), (264, 794), (284, 795), (296, 793), (301, 792)],
        [(246, 821), (256, 826), (271, 825.5), (289, 822), (294, 813)],
    ]
    far = [
        [(628, 580), (640, 577), (656, 572), (668, 568), (676, 572)],
        [(616, 604), (631, 604), (655, 596), (672, 590), (680, 594)],
        [(620, 630), (633.5, 630), (655, 628), (675, 624), (686, 624)],
        [(637, 672), (648.5, 672), (665, 671), (682.5, 670), (690, 670)],
        [(654, 706), (662, 706), (676, 706), (688, 706), (695, 706)],
        [(666.5, 746), (669.5, 744), (682, 742), (693, 742), (702.5, 740)],
        [(659, 766), (665, 764), (682, 760), (692, 762), (703, 760)],
        [(676, 792), (683, 791), (690, 792), (698, 794), (707, 792)],
        [(684, 814), (690, 817), (698, 819), (706, 821), (712, 820)],
    ]
    d = (4.2, 4.5, 4.5, 3.5, 2.8, 2.6, 2.4, 2.0, 2.0)
    tracetube(P, near, (6.6, 6.7, 7.0, 8.9, 10.0, 10.5, 11.2, 12.2, 12.8), d, "skin", [(-0.1, 0.8, 1.0, 0.66, 0.0)] * 6 + [(-0.1, 0.85, 1.0, 0.95, 0.4), (-0.15, 0.85, 1.0, 1.0, 0.7), (-0.2, 0.8, 1.0, 0.95, 0.5)])
    tracetube(P, far, (-10.4, -10.4, -10.4, -9.6, -8.9, -7.9, -7.2, -6.4, -6.5), d, "skin", [(0.05, 0.66, 1.0, 0.85, 0.0)] * 6 + [(0.7, 1.15, 1.1, 0.9, 0.0), (1.0, 1.2, 1.1, 0.9, 0.0), (0.6, 1.0, 1.1, 0.95, 0.0)])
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
    """Fingers and thumbs traced from the painting."""
    P = Part("Hands")
    digit(P, [((271, 808), (291, 808), 14.4, 1.9, 0.1), ((270.5, 825.5), (294, 820), 15.0, 2.2, 0.75), ((282, 866), (298, 859), 14.1, 2.0, 0.8), ((298, 884), (309.5, 876), 12.6, 1.8, 0.8), ((302, 887), (308.5, 884.5), 12.0, 1.2, 0.5)])
    digit(P, [((256, 808), (271, 808), 14.2, 1.9, 0.1), ((256, 826), (271.5, 825.5), 14.7, 2.2, 0.1), ((268.5, 868), (282.5, 866), 13.6, 2.0, 0.1), ((288, 883), (301, 885), 12.0, 1.7, 0.1), ((294, 885.5), (302, 887), 11.4, 1.2, 0.2)])
    digit(P, [((249, 808), (257, 808), 12.8, 1.9, 0.2), ((246, 821.5), (256.5, 826), 13.2, 2.1, 0.3), ((260, 863), (269.5, 868.5), 12.1, 1.9, 0.3), ((276, 877), (290, 883.5), 10.6, 1.6, 0.2), ((282, 880), (292, 884.5), 10.0, 1.1, 0.2)])
    digit(P, [((248, 806), (258, 808), 11.0, 1.8, 0.3), ((248, 820), (260, 824), 11.2, 2.0, 0.3), ((262, 858), (272, 864), 10.3, 1.8, 0.3), ((275, 871), (286, 878), 9.0, 1.5, 0.3), ((280, 874), (288, 879), 8.5, 1.1, 0.3)])
    digit(P, [((284, 756), (302, 755), 12.9, 1.6, 0.2), ((292, 776), (312, 775), 14.3, 2.1, 0.2), ((297, 796), (317.3, 792), 15.0, 2.3, 0.2), ((303, 836), (322, 826), 14.6, 2.2, 0.25), ((307, 845), (322, 844), 14.2, 1.8, 0.3), ((312, 851), (319.5, 850), 13.8, 1.2, 0.3)])
    digit(P, [((684, 800), (706, 802), -5.0, 1.9, 0.1), ((683.5, 819), (712, 820.5), -4.3, 2.3, 0.8), ((681, 850), (698.5, 864), -4.4, 2.0, 0.8), ((665.5, 871), (680, 879.5), -5.0, 1.8, 0.8), ((666, 878), (671.5, 885), -5.4, 1.2, 0.7)])
    for d, (a, c, e) in enumerate(((0, 0, 0), (2, 1.5, -2), (4, 3, -5))):
        digit(P, [((684 + a, 800), (706, 802), -6.9 - 1.9 * d, 1.7, 0.2), ((680 + a, 818), (709, 820), -6.4 - 1.9 * d, 2.0, 0.2), ((676 + c, 846), (694, 860), -6.4 - 1.9 * d, 1.8, 0.2), ((658.5 + c, 868 + e), (672, 880 + e), -6.8 - 1.8 * d, 1.7, 0.2), ((657.5 + c, 875 + e), (662 + c, 882.5 + e), -7.1 - 1.8 * d, 1.1, 0.3)])
    digit(P, [((668, 764), (686, 764), -5.0, 1.8, 0.2), ((658.5, 787), (682, 791), -3.5, 2.2, 0.15), ((657.5, 824), (678, 822), -3.2, 2.2, 0.15), ((658, 839), (674, 838), -3.4, 1.8, 0.2), ((661.5, 845), (669, 845), -3.8, 1.2, 0.3)])
    return P


def ellipse_z(px, py, rx, rz, c=(0.0, 0.0)):
    """Front intersection of a pixel ray with an upright elliptic cylinder centred at (x, z)."""
    a, b = at_depth(px, py, -60.0) - [c[0], 0, c[1]], at_depth(px, py, 60.0) - [c[0], 0, c[1]]
    d = b - a
    q = np.array([1 / rx**2, 0, 1 / rz**2])
    A, B, K = (d * d * q).sum(), 2 * (a * d * q).sum(), (a * a * q).sum() - 1
    D = max(B * B - 4 * A * K, 0)
    return (a + d * (-B + np.sqrt(D)) / (2 * A))[2] + c[1]


ROWS = (608, 622, 650, 682, 760, 840, 905, 959)
SK_L = [(np.interp(y, (608, 620, 680, 959), (396.5, 388, 365, 314)) - 0.8 * (682 < y < 959), y) for y in ROWS]
SK_R = [(np.interp(y, (608, 628, 684, 960), (592.5, 602, 621, 653.5)), y) for y in ROWS]


def skirt_r(py):
    """Half widths and centre of the skirt section that fills the painted silhouette on this row."""
    py = np.clip(py, ROWS[0], ROWS[-1])
    l, r = (np.interp(py, ROWS, [p[0] for p in q]) for q in (SK_L, SK_R))
    k = np.interp(py, (608, 760, 959), (0.94, 0.84, 0.82))
    rx = (r - l) / 2 / 8.118 / np.hypot(C, k * S) * np.interp(py, (608, 622), (0.955, 1))
    z0 = np.interp(py, (608, 959), (1.9, 0.4))
    x0 = at_z((l + r) / 2, py, z0)[0]
    return rx, k * rx, (x0, z0)


def skirt():
    P = Part("Skirt")
    pts = {}

    def add(n, px, py, z=None):
        rx, rz, c = skirt_r(py)
        pts[n] = (px, py, ellipse_z(px, py, rx, rz, c) if z is None else z)

    for i, (a, b) in enumerate(zip(SK_L, SK_R)):
        rx, rz, c = skirt_r(a[1]); e = np.hypot(rx * C, rz * S)
        add(f"l{i}", *a, c[1] - rz * rz * S / e); add(f"r{i}", *b, c[1] + rz * rz * S / e)
    for n, x, y in (
        ("a0", 415, 606), ("a1", 443, 607), ("a2", 473, 608), ("a3", 515, 608), ("a4", 578, 606),
        ("d1", 406, 630), ("d2", 386, 695), ("d3", 366, 820), ("d5", 347, 963.5),
        ("e1", 436, 700), ("k0", 494.5, 655), ("k1", 458, 742), ("k2", 406.5, 886), ("k3", 447, 815), ("k4", 476.5, 757), ("k5", 482, 712),
        ("g1", 382, 969), ("g2", 450, 980.5), ("g3", 553, 977), ("h3", 620, 966), ("m0", 597, 720), ("m1", 611, 880), ("m2", 551, 800),
    ):
        add(n, x, y)
    loop = [f"l{i}" for i in range(8)] + "d5 g1 g2 g3 h3".split() + [f"r{i}" for i in range(7, -1, -1)] + "a4 a3 a2 a1 a0".split()
    br = "a0 d1 d2 d3 d5|a1 e1|a2 e1|k0 k1 k2 k3 k4 k5 k0|k2 g1|k4 g2|a4 m0 m1 h3|k0 a3|m2 g3|k1 k4|k1 k3".split("|")
    tris = sheet(pts, loop, [b.split() for b in br])
    fix = ["a0", "a1", "a2", "a3", "a4", "l0", "r0", "l1", "r1", "d1"]
    pos = solve(pts, tris, OCH, OCHRE, {"*": 1.1, **{k: 0.4 for k in loop}}, dark=[], fixed=fix)
    for n, p in pos.items():
        P.add(p, n)
    P.front = tris
    outer = [[P.key[k] for k in t] for t in tris]
    cols = 9
    rows = []
    for i, (a, b) in enumerate(zip(SK_L, SK_R)):
        rx, rz, (cx, cz) = skirt_r(a[1])
        u, v = pos[f"l{i}"], pos[f"r{i}"]
        t0, t1 = np.arctan2((u[0] - cx) / rx, (u[2] - cz) / rz), np.arctan2((v[0] - cx) / rx, (v[2] - cz) / rz)
        t0 += 2 * np.pi if t0 < 0 else 0
        row = [P.key[f"r{i}"]]
        for c in range(1, cols):
            t = t1 + (t0 - t1) * c / cols
            k = 1 + (0.035 if c % 2 else -0.03) * min(1, max(0, (i - 1) / 5)) + (0.03 if 2 < i < 6 and 2 < c < 7 else 0)
            row.append(P.add([cx + rx * k * np.sin(t), (u[1] * c + v[1] * (cols - c)) / cols - 0.8 * np.sin(np.pi * c / cols) * (i == 7), cz + rz * k * np.cos(t)]))
        row.append(P.key[f"l{i}"])
        rows.append(row)
    for a, b in zip(rows, rows[1:]):
        for i in range(cols):
            outer.append([a[i], a[i + 1], b[i + 1], b[i]])
    for f in outer:
        P.face(f, "tunic")
    n = len(P.v)
    v = np.array(P.v)
    r = np.linalg.norm(v[:, [0, 2]], axis=1)
    k = 1 - 0.8 / r
    P.v += list(v * np.c_[k, np.ones(n), k])
    for f in outer:
        P.face([i + n for i in f], "tunic_in")
    hem = [P.key[k] for k in "l7 d5 g1 g2 g3 h3 r7".split()] + rows[7][1:]
    top = [P.key[k] for k in "l0 a0 a1 a2 a3 a4 r0".split()] + rows[0][1:]
    for line in (hem, top):
        for a, b in zip(line, line[1:]):
            P.face([a, b, b + n, a + n], "tunic")
    return P


def belt(K):
    P = Part("Belt")
    n = 20
    rx, rz, (cx, cz) = 12.55, 12.5, WAIST
    rings = []
    for i in range(n):
        a = 2 * np.pi * (i + 0.5) / n
        x, z = np.sin(a), np.cos(a)
        t = 585.6 + 0.16 * rz * z; b = t + 26.2
        rings.append([[cx + rx * s * x, row_y(py, cz + rz * s * z), cz + rz * s * z] for s, py in ((1.0, t), (1.015, (t + b) / 2), (1.0, b), (0.91, b - 1), (0.91, t + 1))])
    ids = [[P.add(p) for p in r] for r in rings]
    for i in range(n):
        P.strip(ids[i], ids[(i + 1) % n], "belt", True)
    B = Part("Buckle")
    z = lambda px: ellipse_z(px, 600, rx * 1.015, rz * 1.015, WAIST)
    out = [(524, 586.5), (551, 586.5), (551, 617.5), (524, 617.5)]
    inn = [(530, 591.5), (545.8, 591.5), (545.8, 612.5), (530, 612.5)]
    loops = []
    mixq = lambda k: [(o[0] * (1 - k) + i[0] * k, o[1] * (1 - k) + i[1] * k) for o, i in zip(out, inn)]
    for lp, lift in ((out, 0.15), (mixq(0.25), 0.6), (mixq(0.72), 0.6), (inn, 0.1)):
        loops.append([B.add(at_z(x, y, z(x) + lift)) for x, y in lp])
    lo = [B.add(at_z(x, y, z(x) - 0.4)) for x, y in inn]; lp = [B.add(at_z(x, y, z(x) - 0.4)) for x, y in out]
    seq = loops + [lo, lp]
    for a, b in zip(seq, seq[1:] + seq[:1]):
        B.strip(a, b, "brass", True)
    T = Part("Belt tail")
    left = [(556, 606), (558, 622), (561.5, 645), (565, 730), (568, 809)]
    right = [(578, 605), (581, 622), (585.5, 645), (590, 730), (593.3, 804.5)]
    rows = []
    for l, r in zip(left, right):
        sec = []
        for q in (l, r):
            d = project(at_z(*q, ellipse_z(q[0], 610, rx, rz, WAIST)))[2] - 0.3 if q[1] < 612 else project(surface(K, K.front, *q, 0))[2]
            sec.append(d)
        d = max(sec); d0, d1 = (sec[0] + d) / 2, (sec[1] + d) / 2
        rows.append([at_depth(*l, d0 + 0.7), at_depth(*r, d1 + 0.7), at_depth(*r, d1 + 0.2), at_depth(*l, d0 + 0.2)])
    d = project(surface(K, K.front, 580, 816, 0))[2]
    ids = [[T.add(p) for p in r] for r in rows]
    for a, b in zip(ids, ids[1:]):
        T.strip(a, b, "belt", True)
    T.face(ids[0], "belt")
    e = ids[-1]
    tf, tb = T.add(at_depth(580.5, 816.5, d + 0.75)), T.add(at_depth(580.5, 816.5, d + 0.2))
    T.face([e[0], e[1], tf], "belt"); T.face([e[3], e[2], tb], "belt"); T.face([e[0], tf, tb, e[3]], "belt"); T.face([e[1], tf, tb, e[2]], "belt")
    return P, B, T


def legs():
    P, Q = Part("Breeches"), Part("Shins")
    near = [
        [(362, 780), (382, 780), (405, 780), (440, 780), (462, 780)],
        [(347, 930), (366, 930), (402, 930), (440, 930), (474, 930)],
        [(341, 990), (356, 989), (398, 992), (432, 1007), (462, 1002)],
        [(341, 1037), (358, 1037), (388, 1037), (433, 1037), (456.5, 1037)],
        [(318, 1111), (342, 1108), (369, 1104), (412, 1127), (436, 1140)],
        [(320.5, 1186), (354, 1188), (396, 1196), (410, 1190), (421, 1182)],
        [(318, 1229.5), (343, 1240.5), (391, 1243.5), (403, 1240), (413, 1236)],
        [(324, 1224), (345, 1233), (388, 1236), (398, 1232), (406, 1228)],
    ]
    far = [
        [(512, 780), (532, 780), (568, 780), (588, 780), (600, 780)],
        [(504, 930), (530, 930), (575, 930), (602, 930), (615, 930)],
        [(503.5, 990), (529, 992), (590, 993), (606, 994), (621, 992)],
        [(505, 1030), (537, 1043), (575, 1036), (605, 1034), (618.5, 1030)],
        [(511, 1080), (532, 1080), (572, 1084), (607, 1078), (614, 1075)],
        [(505, 1124), (529, 1132), (570, 1155), (609, 1129), (620.5, 1133)],
        [(511, 1186), (539, 1182), (572, 1187), (591, 1187), (607.5, 1176)],
        [(513, 1226), (537, 1237), (588, 1236), (597, 1231), (605, 1224)],
        [(520, 1220), (540, 1229), (585, 1228), (592, 1224), (598, 1218)],
    ]
    cz = np.array((0.6, -1.0, -2.0, -3.0, -4.6, -6.2, -7.0, -7.2)); d = (6.6, 7.8, 7.8, 7.4, 7.2, 6.0, 5.8, 4.8)
    tracetube(P, near, 11.4 * S + cz * C, d, "breeches", (-0.1, 0.68, 1.0, 0.68, 0.05))
    cz = np.array((1.2, -0.2, -1.1, -2.6, -3.9, -4.8, -6.2, -7.0, -7.2)); d = (5.4, 6.4, 6.6, 7.0, 7.0, 7.2, 6.0, 5.8, 4.8)
    tracetube(P, far, -11.8 * S + cz * C, d, "breeches", (0.0, 0.66, 1.0, 0.72, 0.0))
    near = [
        [(331, 1218), (347, 1218), (376, 1218), (390, 1218), (399, 1218)],
        [(327.6, 1256), (345, 1257), (377.5, 1258), (390, 1257), (397.5, 1256)],
        [(331, 1300), (347, 1301), (374, 1301), (381, 1301), (386, 1300)],
        [(334, 1354), (348, 1355), (368, 1355), (374, 1355), (379.5, 1354)],
    ]
    far = [
        [(525, 1214), (541, 1214), (579, 1214), (588, 1214), (594, 1214)],
        [(525, 1256), (541, 1257), (579, 1258), (586, 1257), (592.5, 1256)],
        [(530, 1300), (545, 1301), (577, 1301), (581, 1301), (585.5, 1300)],
        [(532, 1350), (546, 1351), (574, 1351), (577, 1351), (580, 1350)],
    ]
    d = (3.9, 4.3, 3.6, 2.9)
    cz = np.array((-6.8, -7.1, -7.6, -8.2))
    tracetube(Q, near, 12.6 * S + cz * C, d, "skin", (-0.1, 0.8, 0.95, 0.5, 0.0))
    tracetube(Q, far, -13.2 * S + cz * C, d, "skin", (0.0, 0.66, 1.0, 0.7, 0.0))
    return P, Q


def boots(cfg=(13.2, -8.4, 27.0), kw=0.73, kf=0.88, kh=0.9):
    P = Part("Boots")
    x0, z0, turn = cfg
    a = np.radians(turn)

    def ring(h, pts):
        """pts: half outline from heel to toe as (forward, half width); h scalar or per point."""
        hs = np.broadcast_to(h, len(pts))
        return [(f, w, y) for (f, w), y in zip(pts, hs)] + [(f, -w, y) for (f, w), y in list(zip(pts, hs))[::-1]]

    for s in (-1, 1):
        def place(r):
            return [np.array([s * (x0 + f * kf * np.sin(a) + w * kw * np.cos(a)), h * kh, z0 + f * kf * np.cos(a) - w * kw * np.sin(a)]) for f, w, h in r]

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
    br, sh = legs()
    return [T, cuffs(), K, B, U, L, bell(T), arms(), hands(), br, sh, boots()]
