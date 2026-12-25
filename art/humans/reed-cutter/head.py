"""Face, scalp, ears, eyes, brows, neck and the bob, traced from the painting."""
import numpy as np
from kit import PX, R, Part, at_depth, at_x, at_z, inside, mid, normals, project, sheet

# Near half of the face: pixel column, pixel row, model depth z. MID rows lie on the midline.
NEAR = dict(
    D1=(493, 68, 13.4), D2=(473, 92, 12.3), D3=(461.5, 116, 11.2), E1=(456, 130, 10.9), S1=(458, 85, 8.5), S2=(450, 116, 7.5), S3=(447, 135, 7.0), H1=(449, 145, 9.4),
    r1=(511, 108, 15.5), r2=(489, 103.5, 14.9), r3=(476, 104.5, 13.7), b1=(512.5, 115.5, 15.4), b2=(498, 113.5, 15.3), b3=(484, 112.8, 14.5),
    # eyelid crease, upper lash edge, opening
    k0=(469, 127.4, 12.9), k1=(475, 122, 13.6), k2=(480.5, 118.6, 14.0), k3=(487.5, 117.4, 14.3), k4=(495.5, 118, 14.35), k5=(501.3, 122, 14.2), k6=(506, 131, 14.1),
    l1=(475, 125.3, 13.75), l2=(481.3, 121.9, 14.25), l4=(488.3, 121, 14.65), l5=(495.3, 121.3, 14.65), l6=(499.8, 124.6, 14.45), e0=(470.3, 129.4, 12.95), e5=(504.2, 131.3, 14.1),
    o1=(476, 127, 13.65), o2=(482, 124.6, 14.2), o3=(489, 124.3, 14.6), o4=(496, 124.6, 14.55), o5=(500, 127.8, 14.35), w1=(495.5, 133.7, 14.46), w2=(489, 134, 14.5), w3=(483, 133.6, 14.18), w4=(476.5, 131.5, 13.62),
    B1=(477, 138.6, 13.5), B2=(489, 144.3, 14.2), B3=(500.5, 139, 14.5),
    # nose
    n0=(516.7, 125.3, 15.9), n1=(520.5, 145, 17.4), n3=(524.3, 166.6, 18.7), a0=(509.5, 133, 14.9), a1=(506.5, 151, 15.4), a2=(507.6, 167.5, 16.2), a4=(510.3, 171, 16.75),
    p2=(519.6, 171.2, 17.6), p3=(521, 173.2, 17.6), p4=(515.4, 172.8, 17.1),
    # cheek and jaw
    K1=(461, 156, 11.6), K2=(487, 158, 14.2), K3=(474, 178, 12.8), M1=(497, 181, 15.05), M2=(479, 203, 12.4),
    J0=(450.5, 165, 8.4), J1=(452.5, 185, 7.6), J2=(455, 204, 7.3), j2=(469, 212, 9.7), j3=(483, 219, 11.9), c1=(504, 229.3, 14.6), tc=(498, 214, 15.1), jw=(494, 205, 14.95),
    X1=(441, 140, 2), X2=(437, 185, 1), X3=(446, 209, 1), g2=(462, 217, 6.5), g3=(487, 229, 9.5),
    # mouth
    m2=(494.3, 194, 14.6), q1=(503, 191.4, 15.6), q2=(511, 189, 16.5), q3=(518, 187.8, 17.0), v1=(504, 193.7, 15.45), v2=(514, 193.4, 16.4), y1=(504, 194.7, 15.4), y2=(514, 194.5, 16.3),
    z1=(503, 198, 15.5), z2=(513, 201, 16.3), g1=(516, 206.5, 16.05), t1=(509.5, 210.5, 16.0), cp=(510, 226.5, 15.7),
    p5=(514.6, 170.9, 17.1),
)
MID = dict(
    D0=(68, 14.0), Em=(96, 15.1), Fm=(110, 15.8), Nm=(125, 16.1), n1m=(145, 17.6), n3m=(166.4, 18.95), p0=(174.2, 18.0), L0=(182, 17.2), q0=(189, 17.1), v0=(194, 16.8), y0=(195.1, 16.7),
    z0=(201.2, 16.6), g0=(207, 16.2), t0=(209.6, 16.35), cpm=(225.6, 16.1), c0=(231, 14.9), u0=(234, 11.0),
)
LOOP = "D0 D1 S1 S2 S3 X1 X2 X3 g2 g3 u0 c0 cpm t0 g0 z0 y0 v0 q0 L0 p0 n3m n1m Nm Fm Em".split()
EYE = "e0 o1 o2 o3 o4 o5 e5 w1 w2 w3 w4".split()
LASH = "e0 l1 l2 l4 l5 l6 e5".split()
BREAKS = [b.split() for b in (
    "D1 D2 D3 E1 H1", "S1 D2", "S2 D3", "S3 H1", "D2 r3 r2 r1 Fm", "D3 r3", "D3 b3 b2 b1 r1", "b1 n0 Nm", "n0 n1 n3 n3m", "n1 n1m", "D3 k0", "b3 k1", "b1 k6",
    "k0 k1 k2 k3 k4 k5 k6", "e0 k0", "e5 k6", "e0 l1 l2 l4 l5 l6 e5", "E1 e0", "E1 k0", "b1 k5", "b1 a0", "k6 a0 n0", "a0 a1 a2 a4", "e0 B1 B2 B3 k6", "B3 a0", "B3 a1",
    "E1 K1", "H1 K1 K3 M2", "K1 B1", "K1 K2 a1", "K2 B2", "K2 K3", "a2 M1 m2", "K2 M1", "K3 M1", "M2 m2", "a2 n3", "a4 p5 p2 p3 p4 a4", "p3 p0", "p2 n3", "a4 L0", "a4 m2",
    "m2 q1 q2 q3 q0", "m2 v1 v2 v0", "m2 y1 y2 y0", "m2 z1 z2 z0", "z2 g1 g0", "z1 g1", "jw g1 t1 t0", "m2 jw M2", "jw tc t1", "tc c1", "tc j3", "t1 cp cpm", "cp c1 c0", "c1 j3 j2 J2",
    "J2 J1 J0 H1", "M2 j3", "M2 j2", "M2 J2", "K3 J1", "J2 X3", "J2 g2", "j2 g2", "j3 g3", "K1 J0", "X2 J1", "X1 H1",
)]
# Far-side pixels visible in the painting; hidden ones mirror.
FAR = dict(
    D1=(541, 68), D2=(552, 88), D3=(562.6, 115), E1=(561, 130), r1=(535, 108.5), r2=(551, 105), r3=(558, 106.5), b1=(532, 115.8), b2=(543, 114.5), b3=(553, 113.9),
    k0=(559.3, 128), k1=(556, 123.2), k2=(551.5, 120), k3=(546, 118.9), k4=(540, 119.6), k5=(535.4, 123.4), k6=(530.7, 130.3),
    l1=(554.3, 125.6), l2=(549.7, 122.8), l4=(545, 122.3), l5=(540.6, 123), l6=(536.5, 126), e0=(557.4, 130.7), e5=(531.9, 130.5), o1=(553.8, 128.2), o2=(550.2, 126.2), o3=(545.3, 126.3), o4=(540.5, 126.4), o5=(536.6, 128.6),
    w1=(539.5, 134.6), w2=(545, 135.7), w3=(550, 135.2), w4=(554.3, 133), B1=(554.5, 140), B2=(546, 145.8), B3=(537, 140),
    n0=(528, 125), n1=(531.7, 145), n3=(535.2, 165.6), a0=(531.7, 133), a1=(536.5, 150), a2=(538, 167.3), a4=(537.3, 169.8), p2=(532, 170.8), p3=(529.6, 172.9), p4=(533.4, 171.7),
    K1=(563, 153), K2=(548, 159), K3=(556, 178), M1=(543, 182), M2=(549.5, 203), j2=(545.5, 212), j3=(542.5, 218.5), c1=(533.7, 228.8), tc=(538.5, 213.5), jw=(541.5, 205),
    m2=(541.2, 195), q1=(538, 192.6), q2=(534, 190), q3=(530, 188), v1=(537.3, 194.4), v2=(531, 194.2), y1=(537.3, 195.5), y2=(531, 195.8), z1=(536.5, 197.8), z2=(530.5, 200.9), g1=(528.8, 206.3), t1=(530, 210), cp=(531.5, 226.5),
    p5=(535, 169),
)
REGION = [
    ("jaw", ["J2", "j2", "j3", "c1", "c0", "u0", "g3", "g2", "X3"]),
    ("lash", LASH + ["o5", "o4", "o3", "o2", "o1"]), ("nostril", ["a4", "p5", "p2", "p3", "p4"]), ("lip_up", ["m2", "q1", "q2", "q3", "q0", "v0", "v2", "v1"]),
    ("mouth", ["m2", "v1", "v2", "v0", "y0", "y2", "y1"]), ("lip_low", ["m2", "y1", "y2", "y0", "z0", "z2", "z1"]),
    ("lid", ["k0", "k1", "k2", "k3", "k4", "k5", "k6", "e5", "l6", "l5", "l4", "l2", "l1", "e0"]),
    ("socket", ["D3", "b3", "b2", "b1", "k6", "k5", "k4", "k3", "k2", "k1", "k0"]), ("bag", ["e0", "w4", "w3", "w2", "w1", "e5", "B3", "B2", "B1"]),
]
# Painted planes: every triangle inside one outline shares a normal and a tone. Order matters: first hit wins.
PLANE = [
    ("nostril", "a4 p5 p2 p3 p4"),     ("under", "a2 n3 n3m p0 p3 p4 a4"), ("bridge", "n0 n1 n3 n3m n1m Nm"), ("nose", "k6 a0 n0 n1 n3 a2 a1"), ("glabella", "r1 b1 n0 Nm Fm"),
    ("lip_up", "m2 q1 q2 q3 q0 v0 v2 v1"), ("lip_low", "m2 y1 y2 y0 z0 z2 z1"), ("underlip", "z2 z0 g0 g1"), ("ledge", "cp cpm c0 c1"), ("chin", "g1 g0 t0 cpm cp c1 t1"),
    ("lash", "e0 l1 l2 l4 l5 l6 e5 o5 o4 o3 o2 o1"), ("lid", "k0 k1 k2 k3 k4 k5 k6 e5 l6 l5 l4 l2 l1 e0"), ("socket_in", "b3 b2 b1 k6 k5 k4 k3 k2 k1"), ("socket_out", "D3 b3 k1 k0 e0 E1"),
    ("bag", "e0 w4 w3 w2 w1 e5 B3 B2 B1"), ("root", "b1 n0 a0 k6"), ("fore_edge", "D1 D2 D3 b3 r3 r2"), ("forehead", "D0 D1 r2 r3 b3 b2 b1 r1 Fm Em"),
    ("temple", "D1 D2 D3 E1 H1 S3 S2 S1"), ("muzzle", "a2 a4 p4 p3 p0 L0 q0 q3 q2 q1 m2 M1"), ("side", "H1 K1 K3 M2 J2 J1 J0"), ("jaw", "J2 j2 j3 c1 c0 u0 g3 g2 X3"),
    ("low", "m2 z1 z2 g1 t1 c1 j3 j2 J2 M2"), ("cheek", "E1 e0 B1 B2 B3 e5 k6 a0 a1 a2 M1 m2 M2 K3 K1 H1"),
]
WHOLE = "under bridge glabella lip_up lip_low underlip ledge chin forehead".split()


def yy(py, z=3):
    return mid(py, z)[1]


def face():
    P = Part("Head")
    pos, uv = {}, {}
    for n, (px, py, z) in NEAR.items():
        pos[n], uv[n] = at_z(px, py, z), (px, py)
    for n, (py, z) in MID.items():
        pos[n] = mid(py, z); uv[n] = tuple(project(pos[n])[:2])
    for n, x, z in (("X1", -7.1, 2.4), ("X2", -6.5, 1.4), ("X3", -5.6, 1.4)):
        pos[n] = np.array([x, pos[n][1], z])
    far = {n: at_z(*FAR[n], pos[n][2]) if n in FAR else pos[n] * [-1, 1, 1] for n in pos}
    for n in pos:
        P.add(pos[n], n)
        if n in MID:
            P.key[n + "'"] = P.key[n]
        else:
            P.add(far[n], n + "'")
    polys = [(m, [uv[k] for k in ks]) for m, ks in REGION]
    planes = [(m, [uv[k] for k in ks.split()]) for m, ks in PLANE]

    def mat(t):
        c = np.mean([uv[k] for k in t], 0)
        return next((m for m, q in polys if inside(c, q)), "skin"), next((m for m, q in planes if inside(c, q)), "")

    for t in sheet(uv, LOOP, BREAKS, [EYE]):
        if all(k in MID for k in t):
            continue
        m, k0 = mat(t)
        near = "forehead" if k0 == "fore_edge" else k0  # the far edge of the forehead turns away
        P.face(t, f"{m}|{near}" if near else m)
        P.face([k + "'" for k in t][::-1], f"{m}|{k0 if k0 in WHOLE else k0 + chr(39)}" if k0 else m)
    # complete scalp and back of the skull under the hair
    for tag, s in (("", -1), ("'", 1)):
        for n, x, py, z in (
            ("xA1", 3.4, 51, 4.0), ("xA2", 4.0, 44.5, 0.5), ("xB1", 4.0, 60.5, 8.2), ("xB2", 6.3, 63, 3.4), ("xB3", 3.7, 53, -4.0), ("xC2", 7.0, 88, 1.8), ("xC3", 5.3, 72, -7.0),
            ("xD2", 7.3, 122, 1.0), ("xD3", 5.5, 115, -8.0), ("xE3", 4.9, 165, -6.8), ("xF3", 4.4, 209, -3.6),
        ):
            P.add([s * x, yy(py), z], n + tag)
    for n, py, z in (("xAm", 48.5, 4.6), ("xAn", 42.5, 0.5), ("xBm", 57.5, 9.2), ("xBn", 50, -4.6), ("xCn", 70, -8.4), ("xDn", 115, -9.8), ("xEn", 165, -8.6), ("xFn", 209, -5.0)):
        P.add([0, yy(py), z], n); P.key[n + "'"] = P.key[n]
    for t in ("", "'"):
        for f in (
            "D0 D1 xB1 xBm", "xBm xB1 xA1 xAm", "xAm xA1 xA2 xAn", "xA1 xB1 xB2 xA2", "xA2 xB2 xB3 xBn xAn", "D1 S1 xB2 xB1", "S1 xC2 xB2", "S1 S2 xC2", "xC2 xC3 xB3 xB2", "xB3 xC3 xCn xBn",
            "S2 xD2 xC2", "S2 S3 X1 xD2", "xC2 xD2 xD3 xC3", "xC3 xD3 xDn xCn", "xD2 X1 xE3 xD3", "xD3 xE3 xEn xDn", "X1 X2 xE3", "X2 X3 xF3 xE3", "xE3 xF3 xFn xEn",
        ):
            P.face([k + t for k in f.split()], "skin")
    P.fan([P.key[k] for k in "u0 g3 g2 X3 xF3 xFn xF3' X3' g2' g3'".split()], "skin")
    return P


def neck():
    """Throat and upper chest: traced across the front, authored behind."""
    P = Part("Neck")
    rows = [
        [(454, 195, 1.6), (457, 195, 3.2), (460, 195, 4.4), (486, 195, 6.2), (511, 195, 5.8), (521, 195, 1.6)],
        [(450, 238, 1.4), (457, 238, 4.0), (479, 238, 6.6), (498, 238, 7.1), (514, 238, 6.6), (527, 238, 1.6)],
        [(442, 263, 0), (456, 260, 2.1), (502, 261, 7.5), (511, 265, 7.8), (518, 268, 7.5), (527, 270.5, 1)],
        [(409, 285.5, -1), (442, 289.5, 2.9), (488, 292, 7.6), (505, 309, 9.8), (518, 301, 9.2), (552, 288.5, 0)],
        [(402, 303, -1), (440, 322, 4.0), (486, 334, 8.4), (508, 356, 11.6), (524, 352, 11.6), (566, 306, 0)],
    ]
    back = [(-3.6, 195, -2.6), (-4.0, 238, -3.4), (-4.8, 256, -4.4), (-7.0, 276, -6.0), (-7.0, 300, -6.0)]
    rings = []
    for r, (x, py, z) in zip(rows, back):
        q = [at_z(*p) for p in r]
        rings.append(q + [np.array([-x, yy(py), z]), np.array([0, yy(py), z - 1.3]), np.array([x, yy(py), z])])
    P.loft(rings, "skin")
    front = lambda f: np.mean([P.v[i] for i in f], 0)
    P.m = ["skin|throat" if front(f)[2] > -0.5 else "skin" for f in P.f]
    return P


def eyes(P, F):
    """Closed eyeballs behind the lids. The iris is one dark rounded block cut off by the upper lid, as painted."""
    for t, (cx, cy) in (("", (489.2, 127.6)), ("'", (545.0, 129.2))):
        rim = np.array([F.v[F.key[k + t]] for k in EYE])
        m = rim.mean(0)
        plane = np.linalg.lstsq(np.c_[rim[:, :2], np.ones(len(rim))], rim[:, 2], rcond=None)[0]

        def surf(x, y, lift=0.0):
            q2 = ((x - m[0]) / 2.2) ** 2 + ((y - m[1]) / 1.6) ** 2
            return np.array([x, y, plane @ [x, y, 1] - 0.42 + 0.16 * max(0, 1 - q2) + lift])

        def disc(ring, lift, depth, mat):
            top = [P.add(surf(x, y, lift)) for x, y in ring]; low = [P.add(surf(x, y, -depth)) for x, y in ring]
            P.fan(top, mat); P.strip(top, low, mat, True); P.fan(low, mat)

        sc = "sclera|white" if not t else "sclera_far|white'"
        out = m[:2] + (rim[:, :2] - m[:2]) * np.c_[np.full(len(rim), 1.0), np.where(rim[:, 1] < m[1], 1.0, 1.1)]
        a = [P.add(surf(*q, -0.32)) for q in out]; b = [P.add(surf(*q)) for q in m[:2] + (rim[:, :2] - m[:2]) * 0.55]
        P.strip(a, b, sc, True); P.fan(b, sc)
        c = [P.add(surf(*q, -0.9)) for q in out]
        P.strip(a, c, sc, True); P.fan(c, sc)
        o = at_z(cx, cy, m[2])[:2]
        w = 0.90 if not t else 0.78
        shape = np.array([(-1, 0.6), (-1, -0.35), (-0.82, -0.78), (-0.55, -0.95), (0.55, -0.95), (0.82, -0.78), (1, -0.35), (1, 0.6), (0.6, 0.98), (-0.6, 0.98)])
        disc(o + shape * [w, 0.80], 0.05, 0.1, "iris|iris" + t)
        disc(o + shape * [w * 0.5, 0.42] + [0, 0.04], 0.08, 0.03, "pupil|iris" + t)


def on_skin(F, px, py):
    """Nearest model depth z of the face under a pixel, or None off its edge."""
    best = None
    v = [project(q) for q in F.v]
    for t in F.f:
        for tri in ([t[0], t[i], t[i + 1]] for i in range(1, len(t) - 1)):
            q = np.array([v[i] for i in tri]); A = np.c_[q[:, :2], np.ones(3)].T
            if abs(np.linalg.det(A)) < 1e-6:
                continue
            w = np.linalg.solve(A, [px, py, 1])
            if (w >= -1e-6).all():
                d = float(w @ q[:, 2]); best = d if best is None else max(best, d)
    return None if best is None else at_depth(px, py, best)[2]


def brows(F):
    P = Part("Brows")
    near = [((462.2, 115.4), (462.8, 116.4), 11.4), ((469.5, 109.8), (470.5, 113.9), 12.9), ((477, 104.4), (481, 112.2), 14.0), ((489, 104.2), (491, 112.2), 14.8), ((500, 106), (501, 113.2), 15.3), ((511, 109), (513.4, 115.2), 15.6)]
    far = [((563.6, 111.6), (564, 116.4), 11.8), ((558.5, 107), (559, 114.4), 13.7), ((555.5, 105.8), (555.5, 113.9), 14.0), ((550.5, 106.3), (550.5, 113.7), 14.4), ((545, 107.4), (545, 114.2), 14.9), ((534.6, 109), (532.2, 115.6), 15.7)]
    for st in (near, far):
        rings = []
        for i, (t, b, z) in enumerate(st):
            e = 0.10 if i == 0 else 0.16
            zt, zb = (on_skin(F, *q) or z for q in (t, b))
            zm = on_skin(F, (t[0] + b[0]) / 2, (t[1] + b[1]) / 2) or z
            up = max(e + (0.22 if i else 0.06) * (st is far), zm + 0.14 - (zt + zb) / 2)
            rings.append([at_z(*t, zt - 0.8), at_z(*t, zt + up), at_z(*b, zb + up), at_z(*b, zb - 0.8)])
        P.loft(rings, "brow")
    return P


def ears():
    P = Part("Ears")
    out = [(2.2, 150, 7.0), (2.1, 134, 7.2), (1.3, 123, 7.7), (-0.4, 119.5, 8.1), (-1.8, 124, 8.4), (-2.2, 134, 8.4), (-1.8, 146, 8.2), (-0.7, 158, 7.8), (0.5, 167, 7.4), (1.7, 166, 7.1), (2.2, 158, 7.0)]
    c = np.array([0.2, 142, 0])
    for s in (1, -1):
        def ring(k, dx):
            return [P.add([s * (x * 0.94 + dx), yy(c[1] + (py - c[1]) * k), c[0] + (z - c[0]) * k]) for z, py, x in out]
        a, b, d, e = ring(1, 0), ring(0.74, -0.08), ring(0.62, -0.5), ring(0.34, -0.75)
        P.strip(a, b, "skin", True); P.strip(b, d, "skin_deep", True); P.strip(d, e, "skin_deep", True); P.fan(e, "skin_deep")
        g, h = ring(0.98, -0.45), ring(0.8, -2.2)
        P.strip(a, g, "skin", True); P.strip(g, h, "skin", True); P.fan(h, "skin")
    return P


def hair():
    """Bob: outer facets by row from the near front edge round the back to the far front edge, then an inner wall."""
    P = Part("Hair")
    Z = lambda *q: at_z(*q)
    A = lambda x, py, z: np.array([x, yy(py, z), z])
    # columns: near front edge, near front plane, near corner, near side, back corner, back centre, far back corner, far side, far corner, far front edge
    rows = dict(
        a=[Z(478, 57, 9.8), Z(464, 57, 7.6), Z(436, 66, 3.8), Z(420, 57, -2.5), A(-5.8, 58, -8.0), A(0, 55, -9.4), A(5.9, 58, -7.8), Z(557, 58, 1.0), Z(546, 54.5, 7.6), Z(530, 52, 9.5)],
        b=[Z(477, 80, 12.6), Z(455, 78, 8.4), Z(431, 84, 4.4), Z(403.5, 77, -2.0), A(-7.6, 80, -9.8), A(0, 78, -11.6), A(7.8, 80, -9.4), Z(567.5, 78, 2.0), Z(557, 77, 7.6), Z(547.5, 73, 12.9)],
        c=[Z(455, 105, 11.2), Z(440, 104, 8.0), Z(416.5, 108, 5.2), Z(394.5, 106, -1.8), A(-8.9, 110, -10.6), A(0, 110, -12.6), A(9.0, 110, -10.2), Z(575, 108, 2.4), Z(568.5, 108, 7.0), Z(560.5, 101, 12.0)],
        d=[Z(447.8, 128, 9.8), Z(441, 137, 8.8), Z(411.5, 130, 6.4), Z(387.5, 131, -2.2), A(-9.8, 135, -11.0), A(0, 135, -13.0), A(9.8, 135, -10.6), Z(579.5, 134, 2.5), Z(571, 134, 7.2), Z(566, 131, 11.0)],
        e=[Z(446.5, 163, 9.4), Z(438, 165, 8.2), Z(406, 160, 7.2), Z(379, 165, -3.0), A(-10.6, 168, -11.0), A(0, 168, -13.0), A(10.6, 168, -10.6), Z(584.3, 167, 2.5), Z(574, 168, 7.4), Z(570, 167, 10.4)],
        f=[Z(449.5, 206, 9.2), Z(433.5, 212, 7.8), Z(398.5, 211, 6.8), Z(367, 208, -4.0), A(-11.2, 210, -11.2), A(0, 210, -13.2), A(11.0, 210, -10.8), Z(589, 213, 2.5), Z(577, 214, 6.6), Z(571, 211, 9.0)],
        g=[Z(450, 240, 5.6), Z(442, 240.5, 4.4), Z(414, 241, 2.4), Z(389, 238.5, -4.4), A(-8.8, 238, -8.8), A(0, 238, -10.4), A(8.6, 238, -8.6), Z(574.5, 239, 1.6), Z(566, 241, 4.8), Z(560, 240, 6.6)],
    )
    names = list(rows)
    n = 10
    for r, q in rows.items():
        for i, p in enumerate(q):
            P.add(p, f"{r}{i}")
    P.add(Z(478.5, 28, -2.0), "top"); P.add(Z(503, 45, 8.6), "part")
    ring1 = [Z(484, 41, 6.0), Z(458, 40, 3.4), Z(440, 40, -2.4), A(-3.4, 40, -6.4), A(0, 37, -7.4), A(3.6, 40, -6.2), Z(530, 40, 1.4), Z(515, 37, 5.0)]
    for i, p in enumerate(ring1):
        P.add(p, f"t{i}")
    f = lambda s, m="hair": P.face(s.split(), m)
    for i in range(8):
        f(f"top t{i} t{(i + 1) % 8}")
    f("part t0 a1"); f("part a1 a0"); f("t0 t1 a2 a1"); f("t1 t2 a3 a2"); f("t2 t3 a4 a3"); f("t3 t4 a5 a4"); f("t4 t5 a6 a5"); f("t5 t6 a7 a6"); f("t6 t7 a8 a7"); f("t7 part a9 a8"); f("t0 part t7")
    for u, v in zip(names, names[1:]):
        for i in range(n - 1):
            f(f"{u}{i} {u}{i + 1} {v}{i + 1} {v}{i}")
    # fringe: front plane from the parting to a straight hairline
    for k, q in dict(h0=(489, 66.8, 13.6), h1=(518, 66, 14.25), h2=(542, 67.6, 13.7)).items():
        P.add(Z(*q), k); P.add(Z(q[0], q[1] - 0.5, q[2] - 2.6), k + "_")
    f("part a0 h0"); f("part h0 h1"); f("part h1 a9"); f("a9 h1 h2"); f("a0 b0 h0"); f("a9 h2 b9")
    # inner wall
    inner = dict(b=(6.0, -7.2, 80), c=(7.6, -8.6, 108), d=(8.7, -8.8, 132), e=(8.8, -8.6, 166), f=(8.2, -8.0, 209), g=(6.7, -6.8, 246))
    for r, (x, zb, py) in inner.items():
        o = [P.v[P.key[f"{r}{i}"]] for i in (0, 9)]
        fx, bk = 0.5, 0.55
        P.add(o[0] + [0.55, 0, -0.9], f"{r}i0"); P.add(A(-x, py, 3.0), f"{r}i1"); P.add(A(-x * 0.93, py, -3.6), f"{r}i2"); P.add(A(-x * 0.5, py, zb), f"{r}i3")
        P.add(A(x * 0.5, py, zb), f"{r}i4"); P.add(A(x * 0.93, py, -3.6), f"{r}i5"); P.add(A(x, py, 3.0), f"{r}i6"); P.add(o[1] + [-0.35, 0, -0.9], f"{r}i7")
    P.v[P.key["gi0"]][1] = yy(246, 6); P.v[P.key["gi7"]][1] = yy(246, 5)
    seq = list(inner)
    for u, v in zip(seq, seq[1:]):
        for i in range(7):
            f(f"{u}i{i} {u}i{i + 1} {v}i{i + 1} {v}i{i}", "hair_in")
        f(f"{u}0 {v}0 {v}i0 {u}i0"); f(f"{u}9 {v}9 {v}i7 {u}i7")
    # underside
    for a, b in ((0, 0), (1, 0), (2, 1), (3, 2), (4, 3), (5, 3), (6, 4), (7, 5), (8, 6)):
        nx = {0: 0, 1: 1, 2: 2, 3: 3, 4: 3, 5: 4, 6: 5, 7: 6, 8: 7}[a]
        f(f"g{a} g{a + 1} gi{nx} gi{b}", "hair")
    # close over the skull behind the fringe
    f("h0 h1 h1_ h0_", "hair_in"); f("h1 h2 h2_ h1_", "hair_in")
    f("h0 b0 bi0 h0_", "hair_in"); f("h2 b9 bi7 h2_", "hair_in")
    P.fan([P.key[k] for k in "h1_ h0_ bi0 bi1 bi2 bi3 bi4 bi5 bi6 bi7 h2_".split()], "hair_in", (0, 1.0, 0))
    # grey streak: its own closed blade lying on the near sweep
    up = [(503.2, 45, 10.0), (478, 57.3, 10.6), (450, 78.8, 9.4), (435, 93.5, 8.2), (421, 108.3, 6.2), (415.5, 133, 6.6), (410, 158, 6.2)]
    ri = [(502, 48, 11.2), (487, 67, 13.2), (468, 87, 12.0), (453, 102, 10.9), (433, 119, 8.9), (421, 139, 7.8), (410.6, 157, 6.4)]
    lo = [(502.5, 50, 11.4), (493, 66.5, 13.9), (471, 92, 12.8), (459, 107, 12.3), (448, 121.5, 10.9), (426, 143, 8.2), (410.8, 157.6, 6.2)]
    rings = []
    body_ = Part("tmp"); body_.v, body_.f = P.v, P.f
    st = np.linspace(0, 6, 13)
    up, ri, lo = (np.array([[np.interp(k, range(7), [p[j] for p in e]) for j in range(3)] for k in st]) for e in (up, ri, lo))
    for u, r, l, th in zip(up, ri, lo, np.interp(st, [0, 1, 3, 5, 6], [0.12, 0.5, 0.65, 0.5, 0.12])):
        zs = [on_skin(body_, *q[:2]) for q in (u, r, l)]
        zu = u[2] if zs[0] is None else zs[0] + 0.2
        zr = max(zu, r[2] if zs[1] is None else zs[1] + th)
        zl = l[2] if zs[2] is None else max(l[2], zs[2] + 0.1)
        b = [at_z(q[0], q[1], z - th) for q, z in ((l, zl), (u, zu))]
        rings.append([at_z(*u[:2], zu), at_z(*r[:2], zr), at_z(*l[:2], zl), *b])
    n0 = len(P.v)
    P.loft(rings, "streak")
    P.m = ["streak_low" if min(f) >= n0 and {(i - n0) % 5 for i in f} == {1, 2} else m for f, m in zip(P.f, P.m)]
    return P


def parts():
    F = face(); E = Part("Eyes"); eyes(E, F)
    return [F, neck(), E, brows(F), ears(), hair()]
