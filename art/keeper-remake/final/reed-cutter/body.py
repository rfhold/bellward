"""Clothing, limbs and leather traced from the painting; hidden sides authored to match."""
import numpy as np
from kit import C, PX, R, S, Part, at_depth, at_z, fit_light, mid, normals, project, relief, sheet, tones

W = np.array([0.35, 0.5, 0.15])
OCHRE = np.array([196, 132, 38]) @ W
OCH = lambda c: (c[:, 0] - c[:, 2] > 60)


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


TOP = dict(
    nb0=(394, 291, -2.5), nb1=(410, 303, 1.2), nb2=(432, 318, 5.6), nb3=(462, 328, 9.2), nb4=(495, 334.5, 12), nb5=(505, 360, 13.8), nb6=(516, 366, 14.4), nb7=(530, 360, 14.2), nb8=(532, 334.5, 12.2),
    nb9=(552, 330, 10), nb10=(567, 321, 6.6), nb11=(574, 308, 2.6), nb12=(567, 293.5, -1.8),
    SL=(345, 313, -2), al1=(366, 331, 3.4), al2=(382, 368, 6.8), al3=(388.5, 400, 6.8), t1=(385, 440, 3.5), t2=(378, 476, 1), t3=(392, 520, 1.5), t4=(388, 547, 1.5),
    SR=(616, 321, -2.5), ar1=(620.5, 345, 0.8), ar2=(613, 375, 5.6), ar3=(613.5, 402, 6.4), u1=(612, 436, 6.5), u15=(601, 478, 6), u2=(590, 518, 5), u3=(594, 547, 4),
    cx=(420, 345, 9.5), c1=(403, 383, 9.5), b0=(393, 437, 7), c2=(458, 439.5, 16.4), c3=(527, 439.5, 18), c4=(588, 433, 14.8),
    d1=(413, 519, 6.2), d2=(432, 517, 9.6), d3=(407, 550, 5.8), d4=(466, 546.5, 12.6), d5=(530, 557, 13.4), d6=(553, 552, 12.4), d7=(564, 513, 12.4),
    w0=(400, 564, 0), w1=(430, 566, 0), w2=(480, 567, 0), w3=(530, 567, 0), w4=(580, 564, 0),
)
TOP_LOOP = "nb0 nb1 nb2 nb3 nb4 nb5 nb6 nb7 nb8 nb9 nb10 nb11 nb12 SR ar1 ar2 ar3 u1 u15 u2 u3 w4 w3 w2 w1 w0 t4 t3 t2 t1 al3 al2 al1 SL".split()
TOP_BREAKS = [b.split() for b in (
    "nb2 cx c1 b0 d1 d3", "al2 c1", "c1 c2", "b0 c2 c3 c4 u1", "b0 al3", "b0 t2", "d1 t3", "d3 t4", "c2 d2", "c3 d2 d3", "d1 d2", "c4 d4", "d3 d4 d5 d6 u3", "c4 d7 d6", "ar2 c4", "d7 u2", "nb11 SR",
    "nb6 c3", "nb9 ar2", "d4 w2", "d5 w3",
)]


def tunic_top():
    P = Part("Tunic")
    for n in "w0 w1 w2 w3 w4".split():
        TOP[n] = (*TOP[n][:2], ellipse_z(*TOP[n][:2], 10.5, 8.5, 3.1))
    tris = sheet(TOP, TOP_LOOP, TOP_BREAKS)
    hid = "w0 w1 w2 w3 w4 SL al1 al2 al3 t1 t2 SR ar1 ar2 ar3 nb5 nb6 nb7".split()
    sig = {"*": 1.8, **{k: 0.5 for k in TOP_LOOP}}
    pos = solve(TOP, tris, OCH, OCHRE, sig, dark=hid + ["b0"], fixed=hid)
    for n, p in pos.items():
        P.add(p, n)
    for t in tris:
        P.face(t, "tunic")
    P.front = tris
    # back: rows from her left edge round to her right edge; every row shares its ends with the front
    rows = [
        ("nb12", "nb0", [(6.6, 288, -5.6), (0, 286, -7.0), (-6.6, 288, -5.6)]),
        ("SR", "SL", [(17.4, 323, -4.6), (11.5, 318, -8.0), (0, 316, -8.6), (-11.5, 318, -8.0), (-17.0, 321, -4.6)]),
        ("ar3", "al3", [(16.2, 402, -4.6), (12.0, 400, -8.4), (0, 400, -9.0), (-12.0, 400, -8.4), (-16.0, 402, -4.6)]),
        ("u1", "t1", [(15.2, 438, -3.6), (10.8, 440, -8.4), (0, 440, -8.4), (-10.8, 440, -8.4), (-15.0, 438, -3.6)]),
        ("u15", "t2", [(13.6, 478, -0.8), (10.0, 480, -7.4), (0, 480, -7.4), (-10.0, 480, -7.4), (-13.8, 478, -0.8)]),
        ("u2", "t3", [(12.6, 520, -0.6), (9.2, 520, -6.6), (0, 520, -6.8), (-9.2, 520, -6.6), (-12.4, 520, -0.6)]),
        ("u3", "t4", [(13.0, 547, -0.8), (9.4, 549, -7.4), (0, 550, -7.8), (-9.4, 549, -7.4), (-12.8, 547, -0.8)]),
        ("w4", "w0", [(10.3, 566, -0.8), (7.2, 566, -4.4), (0, 566, -6.0), (-7.2, 566, -4.4), (-10.3, 566, -0.8)]),
    ]
    ids = []
    for i, (a, b, q) in enumerate(rows):
        ids.append([P.key[a]] + [P.add([x, row_y(py, z), z], f"k{i}{j}") for j, (x, py, z) in enumerate(q)] + [P.key[b]])
    a, b = ids[0], ids[1]
    for f in ([a[0], b[0], b[1], b[2], a[1]], [a[1], b[2], b[3], a[2]], [a[2], b[3], b[4], a[3]], [a[3], b[4], b[5], b[6], a[4]]):
        P.face(f, "tunic")
    a, b = ids[1], ids[2]
    P.strip(a[1:6], b[1:6], "tunic")
    P.face([a[0], P.key["ar1"], P.key["ar2"], b[0], b[1], a[1]], "tunic"); P.face([a[6], P.key["al1"], P.key["al2"], b[6], b[5], a[5]], "tunic")
    for a, b in zip(ids[2:], ids[3:]):
        P.strip(a, b, "tunic")
    P.fan([P.key[k] for k in "w0 w1 w2 w3".split()] + ids[-1][:-1], "tunic_in")
    P.fan([P.key[f"nb{i}"] for i in range(13)] + ids[0][1:-1], "tunic_in", (0, -1.5, 0))
    return P


def collar(T):
    P = Part("Collar")
    low = [T.v[T.key[f"nb{i}"]] for i in range(13)] + [T.v[T.key[f"k0{j}"]] for j in range(3)]
    top = [at_z(*q) for q in ((410, 284.5, -2.2), (430, 302, 2.2), (448, 312, 6.0), (474, 319.5, 9.2), (502, 323.5, 11.6), (513, 349, 13.4), (516.5, 355, 13.9), (520, 349, 13.6), (521, 323.5, 11.8), (540, 321, 9.6), (553, 315, 6.6), (562.5, 304, 2.8), (560, 291, -1.6))]
    top += [np.array([x, row_y(py, z), z]) for x, py, z in ((5.8, 279, -4.6), (0, 277, -5.8), (-5.8, 279, -4.6))]
    for i in range(13):
        q = project(top[i]); top[i] = at_z(q[0], q[1], top[i][2] + 0.8 * (low[i][2] - TOP[f"nb{i}"][2]))
    ids = []
    for i, (l, t) in enumerate(zip(low, top)):
        a = l * [1, 0, 1] - [0, 0, 1.0]; out = a / np.linalg.norm(a)
        front = 3 <= i <= 9
        out = np.array([0, 0.1, 1.0]) if front else out * 0.75 + [0, 0.65, 0]
        inn = -out if not front else np.array([0, 0, -1.0])
        ids.append([P.add(q) for q in (l + out * 0.30, t + out * 0.26, t + inn * 0.30 + [0, -0.1, 0], l + inn * 0.9 + [0, 0.2, 0])])
    n = len(ids)
    for i in range(n):
        a, b = ids[i], ids[(i + 1) % n]
        for k, m in ((0, "trim"), (1, "trim"), (2, "tunic_in"), (3, "tunic_in")):
            P.face([a[k], b[k], b[(k + 1) % 4], a[(k + 1) % 4]], m)
    return P


def sleeves():
    P = Part("Sleeves")
    near = [
        [(352, 324), (356, 321), (361, 322), (366, 327), (371, 335)],
        [(334, 321), (343, 317.5), (353, 319.5), (363, 326), (371, 337)],
        [(321, 348), (355, 344), (366, 349), (377, 357), (383, 364)],
        [(301, 410), (330, 410), (355, 404), (376, 400), (390, 398)],
        [(290, 460), (311, 460), (335, 462), (361, 468), (379, 473)],
        [(281, 500), (296, 500), (320, 505), (347, 511), (370, 514)],
        [(267, 533), (284, 533), (310, 537), (334, 542), (360, 557)],
        [(252, 596), (272, 593), (300, 596), (323, 600), (349, 612)],
        [(265, 605), (280, 602), (300, 605), (321, 609), (337, 617.5)],
        [(269, 588), (281, 585), (299, 587), (318, 590), (332, 598)],
    ]
    far = [
        [(602, 338), (605, 332), (608, 328), (612, 327), (616, 331)],
        [(603, 340), (609, 331), (615, 325.5), (621, 327.5), (626, 335)],
        [(600, 366), (617, 352), (622, 346), (629, 341), (633, 344)],
        [(596, 418), (610, 408), (619, 402), (636, 398), (647, 400)],
        [(594, 470), (612, 466), (627, 464), (645, 462), (658, 464)],
        [(590, 520), (612, 512), (632, 508), (652, 506), (666, 510)],
        [(590, 556), (610, 552), (628, 549), (655, 541), (677, 539)],
        [(604, 616), (622, 610), (641, 604), (668, 598), (692, 593)],
        [(616, 619.5), (632, 613), (648, 608), (668, 603), (680, 602)],
        [(620, 600), (634, 596), (650, 591), (666, 587), (676, 586)],
    ]
    dep = (2.6, 4.0, 5.0, 5.5, 5.4, 5.3, 5.4, 5.8, 4.9, 4.5)
    m = ["tunic"] * 7 + ["tunic_in"] * 2
    cn, cf = (-0.2, -0.1, 0.1, 0.5, 0.8), (0.8, 0.5, 0.1, -0.1, -0.2)
    tracetube(P, near, (3.8, 4.2, 5.0, 5.6, 6.2, 6.6, 6.9, 7.2, 7.2, 7.2), dep, "tunic", [cn] * 2 + [(-0.1, 0.74, 1.0, 0.66, 0.05)] * 8, mats=m)
    tracetube(P, far, (-6.4, -6.6, -6.6, -6.8, -7.0, -7.2, -7.4, -7.6, -7.6, -7.6), dep, "tunic", [cf] * 2 + [(0.05, 0.62, 1.0, 0.78, -0.05)] * 8, mats=m)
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


def digit(P, st):
    """Finger from traced edges: (left px, right px, front depth, thickness, front break fraction)."""
    rings = []
    for l, r_, d, h, f in st:
        l, r_ = np.array(l, float), np.array(r_, float)
        at = lambda t, o: at_depth(*(l + (r_ - l) * t), d - h * o)
        rings.append([at(0, 0.42), at(f, 0), at(0.86, 0), at(1, 0.38), at(0.8, 1), at(0.2, 1)])
    P.loft(rings, "skin")


def bell(T):
    """Tilted so the dark mouth shows to the viewer, as painted."""
    P = Part("Bell")
    z = surface(T, T.front, 522, 386, 0)[2] + 1.9
    a, b = at_z(520, 357.5, z - 1.4), at_z(523.5, 387.5, z + 0.05)
    ax = (b - a) / np.linalg.norm(b - a)
    u = np.cross(ax, [0, 0, 1.0]); u /= np.linalg.norm(u); v = np.cross(u, ax)
    n, k = 10, 1 / PX
    ring = lambda c, r: [c + r * k * (np.cos(t) * u + np.sin(t) * v) for t in 2 * np.pi * np.arange(n) / n]
    rows = [(0.0, 5.5), (0.05, 8), (0.35, 10), (0.70, 13), (0.78, 14.6), (1.0, 17.2), (1.03, 16.0), (0.80, 12)]
    P.loft([ring(a + (b - a) * t, r) for t, r in rows], "brass", mats=["brass"] * 6 + ["bell_in"])
    P.m = [("bell_in" if min(f) >= 7 * n else m) for f, m in zip(P.f, P.m)]
    s = lambda c, r: [c + r * k * (np.cos(t) * u + np.sin(t) * v) for t in np.radians(np.arange(0, 360, 60))]
    P.loft([s(a + (b - a) * 0.75, 2.6), s(a + (b - a) * 1.02, 3.4)], "brass")
    c = at_z(518, 352, z - 1.5); loop = []
    for t in np.radians(np.arange(0, 360, 45)):
        o = np.array([np.cos(t) * 0.45, np.sin(t) * 0.8, np.cos(t) * 0.35])
        loop.append([c + o * 1.3 + [0, 0, 0.1], c + o + [-0.15, 0, 0.22], c + o * 0.7, c + o + [0.15, 0, -0.22]])
    ids = [[P.add(p) for p in r] for r in loop]
    for i in range(8):
        P.strip(ids[i], ids[(i + 1) % 8], "brass", True)
    Q = Part("Cord")
    tube(Q, [at_z(509, 343, 13.7), at_z(513, 349.5, 14.6), at_z(518, 351, z - 1.4), at_z(523, 349.5, 14.8), at_z(526, 343, 14.1)], [0.18, 0.26, 0.26, 0.26, 0.18], "cord", 5)
    return P, Q


def arms():
    P = Part("Arms")
    near = [
        [(271, 582), (285, 580), (300, 582), (317, 586), (330, 594)],
        [(265.5, 608), (280, 607), (300, 610), (319, 616), (334.5, 613)],
        [(263, 650), (275, 650), (292, 652), (312, 652), (326, 650)],
        [(262.5, 700), (272, 700), (288, 700), (300.5, 700), (313, 700)],
        [(260.5, 745), (268, 745), (280, 745), (293, 745), (303.5, 745)],
        [(260, 762), (270, 766), (280, 764), (291, 760), (303, 764)],
        [(257.5, 795), (268, 795), (285, 796), (305, 796), (320, 795)],
        [(256, 818), (268, 819), (284, 820), (303, 816), (324, 815)],
        [(255, 834.5), (270, 836), (281, 836), (290, 832), (298, 828)],
    ]
    far = [
        [(621, 590), (638, 586), (655, 582), (669, 578), (677, 576)],
        [(616.5, 616), (641, 614), (656, 608), (674, 604), (681, 606)],
        [(630, 655), (647, 655), (663, 652), (680, 650), (688, 652)],
        [(647, 700), (660, 700), (675, 700), (687, 700), (694, 700)],
        [(660, 740), (671, 742), (680, 742), (693, 740), (699, 740)],
        [(664, 764), (673, 757), (682, 757), (696, 758), (701.5, 760)],
        [(657.5, 790), (666, 790), (690, 792), (701, 795), (706.5, 792)],
        [(658, 812), (663, 813), (688, 810), (703, 818), (711, 815)],
        [(686, 828), (691, 832), (699, 834), (708, 833), (715, 829)],
    ]
    d = (4.0, 4.3, 4.2, 3.6, 2.7, 2.3, 2.3, 2.2, 1.9)
    w = (-0.1, 0.74, 1.0, 0.62, 0.05); h = (-0.1, 0.8, 1.0, 0.95, 0.4)
    tracetube(P, near, (7.0, 7.0, 7.1, 7.4, 7.9, 8.2, 8.6, 8.9, 8.9), d, "skin", [w] * 5 + [h] * 4)
    tracetube(P, far, (-7.4, -7.4, -7.3, -7.0, -6.7, -6.5, -6.3, -6.2, -6.2), d, "skin", [(0.05, 0.62, 1.0, 0.8, 0.0)] * 5 + [(0.4, 0.95, 1.0, 0.8, -0.1)] * 4)
    return P


def hands():
    """Fingers and thumbs; each side is traced from its own view in the painting."""
    P = Part("Hands")
    digit(P, [((270, 826), (296, 826), 10.7, 2.0, 0.1), ((271, 836), (297.5, 836), 11.0, 2.1, 0.06), ((284, 881), (300.5, 873), 10.9, 2.0, 0.06), ((303, 902), (316, 892.5), 10.2, 1.7, 0.1), ((309.5, 907), (317, 901), 9.8, 1.2, 0.2)])
    out, inn = np.array([(255, 829), (255.5, 836), (270, 879), (298.5, 904), (308, 907.5)], float), np.array([(270, 829), (271, 836), (284, 881), (302, 902), (309, 907)], float)
    wid = np.array([(20, 0), (21, 0), (15, -5), (11, -7), (6, -5)], float)
    for k in (1, 2, 3):
        e = inn + (out - inn) * k / 3
        digit(P, [(p, p + q, 10.9 - 1.45 * k + dz, h, 0.3) for p, q, dz, h in zip(e, wid, (-0.5, 0, -0.1, -0.7, -1.0), (1.9, 2.0, 1.8, 1.6, 1.1))])
    digit(P, [((304, 806), (322.5, 806), 10.9, 2.3, 0.2), ((305, 817), (324.5, 816), 11.3, 2.4, 0.15), ((308, 851), (324.3, 850), 11.3, 2.2, 0.15), ((309.5, 868), (321.5, 870), 11.0, 1.9, 0.25), ((312.5, 874.5), (318.5, 873.5), 10.6, 1.2, 0.3)])
    digit(P, [((689, 820), (712, 820), -4.6, 2.0, 0.3), ((688.5, 840), (712, 837), -4.2, 2.1, 0.3), ((685, 868), (700.5, 877), -4.2, 2.0, 0.3), ((668, 891), (678.5, 898), -4.5, 1.7, 0.2), ((666, 899), (671, 904), -4.9, 1.2, 0.3)])
    digit(P, [((687, 822), (710, 822), -6.2, 1.9, 0.2), ((685, 842), (709, 838), -5.9, 2.0, 0.2), ((678, 872), (696, 879), -5.9, 1.9, 0.2), ((659, 890), (671, 901), -6.1, 1.7, 0.2), ((657.2, 896), (662, 902.5), -6.4, 1.2, 0.3)])
    digit(P, [((687, 822), (708, 822), -7.7, 1.8, 0.2), ((683, 842), (706, 839), -7.4, 1.9, 0.2), ((672, 864), (692, 878), -7.4, 1.8, 0.2), ((660, 873), (668, 890), -7.6, 1.6, 0.2), ((658.2, 879), (661.5, 886), -7.8, 1.2, 0.3)])
    digit(P, [((689, 822), (706, 822), -9.1, 1.6, 0.2), ((687, 840), (704, 838), -8.8, 1.7, 0.2), ((676, 860), (690, 874), -8.8, 1.6, 0.2), ((665, 870), (672, 886), -9.0, 1.4, 0.2), ((662, 876), (666, 884), -9.2, 1.0, 0.3)])
    digit(P, [((660, 804), (686, 804), -4.3, 2.2, 0.2), ((660, 815), (685, 816), -3.8, 2.4, 0.16), ((661, 848), (681.5, 848), -3.7, 2.2, 0.2), ((663.5, 864), (680, 864), -3.9, 1.9, 0.25), ((668, 870.5), (676, 871), -4.4, 1.2, 0.3)])
    return P


def ellipse_z(px, py, rx, rz, zc=0.0):
    """Front intersection of a pixel ray with an upright elliptic cylinder centred at depth zc."""
    a, b = at_depth(px, py, -60.0), at_depth(px, py, 60.0)
    d = b - a; a = a - [0, 0, zc]
    q = np.array([1 / rx**2, 0, 1 / rz**2])
    A, B, K = (d * d * q).sum(), 2 * (a * d * q).sum(), (a * a * q).sum() - 1
    D = max(B * B - 4 * A * K, 0)
    return (a + d * (-B + np.sqrt(D)) / (2 * A))[2] + zc


SK_L = [(403, 572), (390, 591), (369, 625), (351, 680), (341, 722), (328, 800), (310, 925), (294.5, 1040)]
SK_R = [(579, 572), (592, 591), (606, 625), (623, 680), (632, 725), (643.5, 800), (658.5, 925), (669.5, 1037)]


def skirt_r(py):
    l = np.interp(py, [p[1] for p in SK_L], [p[0] for p in SK_L]); r = np.interp(py, [p[1] for p in SK_R], [p[0] for p in SK_R])
    rx = (r - l) / 2 / PX / np.hypot(C, 0.78 * S)
    y = row_y(py)
    zc = 0.0
    for _ in range(4):
        zc += ((l + r) / 2 - project([0, y, zc])[0]) / (PX * S)
    return rx, 0.78 * rx, zc


def skirt():
    P = Part("Skirt")
    pts = {}
    for i, (a, b) in enumerate(zip(SK_L, SK_R)):
        rx, rz, zc = skirt_r(a[1]); e = np.hypot(rx * C, rz * S)
        pts[f"l{i}"] = (*a, zc - rz * rz * S / e); pts[f"r{i}"] = (*b, zc + rz * rz * S / e)
    for n, x, y in (
        ("a0", 407, 575), ("a1", 440, 577), ("a2", 490, 578), ("a3", 549, 577), ("a4", 572, 575), ("b0", 402, 593), ("b2", 480, 595), ("b3", 549, 595), ("b4", 580, 593),
        ("d1", 380, 625), ("d2", 355, 700), ("d3", 349, 745), ("d4", 343, 830), ("d5", 337, 925), ("d6", 337.5, 1053),
        ("e1", 396, 640), ("e2", 398, 697), ("e3", 391, 762), ("k0", 494, 735), ("k1", 387, 848), ("k2", 366, 965), ("k3", 341, 1044),
        ("m1", 530, 700), ("m2", 508, 820), ("p1", 612, 700), ("p2", 618, 900), ("s0", 450, 860), ("s1", 560, 860),
        ("h0", 301, 1045), ("h2", 390, 1057), ("h3", 474, 1058), ("h4", 570, 1051), ("h5", 620, 1048), ("h6", 662, 1041),
    ):
        pts[n] = (x, y, ellipse_z(x, y, *skirt_r(min(y, 1040))))
    loop = [f"l{i}" for i in range(8)] + "h0 d6 h2 h3 h4 h5 h6".split() + [f"r{i}" for i in range(7, -1, -1)] + "a4 a3 a2 a1 a0".split()
    br = "l1 b0 b2 b3 b4 r1|a0 b0|a2 b2|a3 b3|a4 b4|b0 d1 d2 d3 d4 d5 d6|b0 e1 e2 e3 k1|b2 e2|k0 k1 k2 k3 k0|k3 d6|b3 m1 m2 h3|b4 p1 p2 h5|k0 m1|e2 k0|d4 k1".split("|")
    tris = sheet(pts, loop, [b.split() for b in br])
    fix = "a0 a1 a2 a3 a4 l0 l1 r0 r1 b0 b2 b3 b4 l2 l3 l4 l5".split()
    pos = solve(pts, tris, OCH, OCHRE, {"*": 1.3, **{k: 0.5 for k in loop}}, dark=["d3", "d4", "d5", "l4", "l5", "l6", "l0", "r0"], fixed=fix)
    for n, p in pos.items():
        P.add(p, n)
    P.front = tris
    outer = [[P.key[k] for k in t] for t in tris]
    cols, rows = 9, []
    for i, (a, b) in enumerate(zip(SK_L, SK_R)):
        rx, rz, zc = skirt_r(a[1])
        u, v = pos[f"l{i}"], pos[f"r{i}"]
        t0, t1 = np.arctan2(u[0] / rx, (u[2] - zc) / rz), np.arctan2(v[0] / rx, (v[2] - zc) / rz)
        t0 += 2 * np.pi if t0 < 0 else 0
        row = [P.key[f"r{i}"]]
        for c in range(1, cols):
            t = t1 + (t0 - t1) * c / cols
            k = 1 + (0.035 if c % 2 else -0.03) * min(1, max(0, (i - 1) / 5)) + (0.03 if 2 < i < 6 and 2 < c < 7 else 0)
            row.append(P.add([rx * k * np.sin(t), (u[1] * c + v[1] * (cols - c)) / cols - 0.8 * np.sin(np.pi * c / cols) * (i == 7), zc + rz * k * np.cos(t)], f"q{i}{c}"))
        rows.append(row + [P.key[f"l{i}"]])
    for a, b in zip(rows, rows[1:]):
        for i in range(cols):
            outer.append([a[i], a[i + 1], b[i + 1], b[i]])
    for f in outer:
        P.face(f, "tunic")
    n = len(P.v); v = np.array(P.v)
    cz = np.interp(-v[:, 1], [-row_y(q) for q in range(570, 1041, 47)], [skirt_r(q)[2] for q in range(570, 1041, 47)])
    q = np.c_[v[:, 0], v[:, 2] - cz]; k = 1 - 0.9 / np.linalg.norm(q, axis=1)
    P.v += list(np.c_[q[:, 0] * k, v[:, 1], q[:, 1] * k + cz])
    for f in outer:
        P.face([i + n for i in f], "tunic_in")
    hem = [P.key[k] for k in "l7 h0 d6 h2 h3 h4 h5 h6 r7".split()] + rows[7][1:]
    top = [P.key[k] for k in "l0 a0 a1 a2 a3 a4 r0".split()] + rows[0][1:]
    for line in (hem, top):
        for a, b in zip(line, line[1:]):
            P.face([a, b, b + n, a + n], "tunic")
    return P


BELT = (12.3, 10.25, 3.1)


def belt(K):
    P = Part("Belt")
    rx, rz, zc = BELT
    n, ids = 22, []
    for i in range(n):
        a = 2 * np.pi * i / n; x, z = rx * np.sin(a), rz * np.cos(a)
        t = 558.5 + 0.34 * z; r = []
        for s, py in ((0.97, t), (1.0, t + 12), (1.005, t + 25), (0.90, t + 24), (0.90, t + 1)):
            r.append(P.add([x * s, row_y(py, z * s + zc), z * s + zc]))
        ids.append(r)
    for i in range(n):
        P.strip(ids[i], ids[(i + 1) % n], "belt", True)
    z = lambda px, py: ellipse_z(px, py, rx, rz, zc)
    B = Part("Keeper")
    rings = []
    for py, l, r, up in ((561.5, 551, 570, 0.05), (562.5, 551.5, 570.5, 0.55), (574, 553, 571, 0.62), (586, 552.5, 571.5, 0.55), (588, 552.5, 571.5, 0.05)):
        q = [at_z(x, py, z(x, py) + o) for x, o in ((l, -0.35), (l + 0.6, up), (r - 0.6, up), (r, -0.35))]
        rings.append(q)
    B.loft(rings, "belt")
    T = Part("Belt tail")
    L = [(551.5, 583), (551, 592), (553, 615), (557.5, 680), (560, 760), (561.5, 840.5)]
    Q = [(571, 583), (573, 592), (577, 615), (584.5, 680), (588, 760), (590, 838.5)]
    ids = []
    for i, (l, r) in enumerate(zip(L, Q)):
        d = [project(at_z(*q, z(*q)))[2] + 0.12 if i == 0 else project(surface(K, K.front, *q))[2] for q in (l, r)]
        m = max(d); d0, d1 = (d[0] + m) / 2, (d[1] + m) / 2
        ids.append([T.add(at_depth(*l, d0 + 0.62)), T.add(at_depth(*r, d1 + 0.62)), T.add(at_depth(*r, d1 + 0.15)), T.add(at_depth(*l, d0 + 0.15))])
    for a, b in zip(ids, ids[1:]):
        T.strip(a, b, "belt", True)
    T.face(ids[0], "belt"); T.face(ids[-1], "belt")
    return P, B, T


def legs():
    P, Q = Part("Breeches"), Part("Shins")
    D = lambda x, z: -np.array(x) * S + np.array(z) * C
    near = [
        [(347, 765), (372, 765), (410, 767), (450, 767), (483, 765)],
        [(338, 920), (362, 920), (405, 922), (450, 922), (474, 920)],
        [(332, 1050), (350, 1052), (382, 1054), (410, 1052), (466, 1050)],
        [(331, 1085), (345, 1086), (364, 1099), (408, 1087), (461, 1088)],
        [(329.5, 1122), (340, 1135), (364, 1140), (404, 1130), (455, 1125)],
        [(318.5, 1205), (335, 1216), (390, 1223), (425, 1224), (443, 1221)],
        [(331, 1230), (345, 1236), (388, 1240), (410, 1240), (425.5, 1238)],
        [(331.5, 1242), (352, 1249), (388, 1252.5), (410, 1251.5), (421.5, 1249)],
        [(340, 1236), (355, 1241), (386, 1244), (405, 1243), (414, 1240)],
    ]
    far = [
        [(486, 765), (512, 765), (555, 767), (590, 767), (618, 765)],
        [(495, 920), (520, 920), (560, 922), (596, 922), (624, 920)],
        [(501, 1050), (525, 1052), (560, 1052), (595, 1050), (629.5, 1047)],
        [(502, 1085), (526, 1093), (556, 1099), (588, 1081), (628, 1082)],
        [(502.5, 1122), (538, 1126), (565, 1124), (597, 1118), (625.5, 1122)],
        [(503, 1160), (521, 1160), (555, 1160), (598, 1158), (626, 1160)],
        [(503, 1218), (528, 1224), (560, 1223), (596, 1216), (626.5, 1208)],
        [(517.5, 1234), (540, 1239), (565, 1239), (590, 1235), (611.5, 1230)],
        [(520, 1246), (538, 1249.5), (565, 1250), (592, 1247), (610, 1242)],
        [(527, 1240), (542, 1243), (565, 1243), (590, 1240), (603, 1236)],
    ]
    tracetube(P, near, D((-8.5, -9, -9.9, -9.9, -10, -10.6, -10.7, -10.8, -10.8), (0, -1.5, -3, -3.4, -3.8, -7.0, -8.4, -8.8, -8.8)), (8, 8.6, 8.8, 8.8, 8.8, 8.6, 6.4, 6.0, 5.0), "breeches", (-0.1, 0.62, 1.0, 0.72, 0.05))
    tracetube(P, far, D((8.5, 9.6, 11.4, 11.4, 11.6, 12.0, 12.6, 12.9, 13, 13), (0, -1.2, -2.5, -2.8, -3.2, -4.2, -6.0, -7.0, -7.4, -7.4)), (8, 8.6, 8.8, 8.8, 8.8, 8.8, 8.6, 6.4, 6.0, 5.0), "breeches", (0.0, 0.7, 1.0, 0.7, 0.0))
    near = [
        [(340, 1215), (352, 1216), (378, 1217), (402, 1216), (414, 1215)],
        [(338, 1250), (350, 1253), (381, 1258), (406, 1257), (417, 1252)],
        [(340.5, 1290), (350, 1291), (379, 1292), (398, 1292), (409, 1290)],
        [(343, 1335), (352, 1336), (375, 1337), (392, 1337), (400.5, 1333)],
        [(346, 1365), (354, 1366), (374, 1367), (389, 1367), (397, 1365)],
    ]
    far = [
        [(530, 1215), (542, 1216), (572, 1217), (591, 1216), (602, 1215)],
        [(526.5, 1250), (540, 1254), (580, 1254), (594, 1254), (604, 1250)],
        [(532, 1290), (544, 1291), (581.5, 1292), (594, 1292), (601.5, 1290)],
        [(539, 1330), (549, 1333), (582, 1334), (592, 1333), (598.5, 1328)],
        [(543, 1365), (551, 1366), (580, 1367), (589, 1366), (595, 1365)],
    ]
    d = (4.4, 4.7, 4.3, 3.6, 3.2)
    tracetube(Q, near, D((-10.8,) * 5, (-9.0, -9.6, -10.6, -11.8, -12.0)), d, "skin", (-0.1, 0.78, 0.95, 0.55, 0.0))
    tracetube(Q, far, D((13.4,) * 5, (-7.6, -7.9, -8.6, -9.6, -9.7)), d, "skin", (0.0, 0.62, 1.0, 0.72, 0.0))
    return P, Q


def boots():
    P = Part("Boots")

    def ring(h, pts):
        """pts: half outline from heel to toe as (forward, half width); h scalar or per point."""
        hs = np.broadcast_to(h, len(pts))
        return [(f * (0.93 if f < 6 else 0.93), w * 0.83, y) for (f, w), y in zip(pts, hs)] + [(f * (0.93 if f < 6 else 0.93), -w * 0.83, y) for (f, w), y in list(zip(pts, hs))[::-1]]

    for s, x0, z0, turn in ((-1, 10.9, -11.8, 25.0), (1, 14.2, -9.6, 27.0)):
        a = np.radians(turn)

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
        r4 = [P.add(p) for p in place(ring([3.6, 3.4, 3.4, 3.6], [(-6.8, 3.4), (-3.2, 6.3), (12.4, 6.9), (17.9, 3.6)]))]
        r5 = [P.add(p) for p in place(ring([2.6, 2.6, 2.6, 2.6], [(-6.0, 3.0), (-3.2, 5.6), (12.2, 6.2), (17.4, 3.0)]))]
        for u, v in ((top, r2), (r2, r3), (r3, r4), (r4, r5)):
            P.strip(u, v, "boot", True)
        P.fan(r5, "sole")
        heel = [(-6.9, 3.4), (-3.3, 6.35), (-1.0, 6.3)]
        P.loft([place(ring(h, [(f * k, w * k) for f, w in heel])) for h, k in ((3.9, 0.98), (3.3, 1.0), (0.0, 0.985))], "sole")
        fore = [(2.6, 6.25), (6.8, 6.7), (12.4, 6.95), (16.6, 5.6), (18.4, 3.3)]
        low = [(4.6, 6.1), (6.8, 6.5), (12.2, 6.7), (16.2, 5.3), (17.9, 3.0)]
        P.loft([place(ring(3.7, [(f - 0.2, w * 0.98) for f, w in fore])), place(ring(3.2, fore)), place(ring(0.0, low))], "sole")
    return P


def parts():
    T = tunic_top()
    K = skirt()
    B, U, L = belt(K)
    bl, cd = bell(T)
    br, sh = legs()
    return [T, collar(T), sleeves(), K, B, U, L, bl, cd, arms(), hands(), br, sh, boots()]
