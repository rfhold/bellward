"""Head, neck, ears, brows and eyes. Both halves of the face are traced; mirrored pixel pairs give the depth."""
import numpy as np
from kit import Part, at_depth, at_x, at_z, ellipse_z, inside, mid, pair, project, sheet

# name: near pixel, far pixel. Depth is where the two are mirror images across the midline.
PAIR = dict(
    A1=((458, 46), (561, 44)), A2=((463, 64), (567, 61)), A3=((466.5, 82), (571, 84)), B5=((446, 60), (571, 57)), B3=((443, 88), (583.5, 90)),
    B4=((456, 115), (588, 115)), B10=((434, 192), (582, 196)), J0=((439, 217), (581.5, 219)),
    C0=((452, 130.5), (587, 130.5)), C1=((448, 150), (590, 150)), C2=((463, 160), (584, 161)), C3=((471, 189), (575, 186)),
    R1=((514, 98), (545, 99)), R2=((477, 95), (578, 97.5)), U1=((515.5, 109), (543.5, 109)), U2=((478, 106), (577, 107.5)),
    N1=((520, 121), (537, 121)), I1=((511, 127), (540, 131)), N2=((524.5, 162), (546, 162)), N3=((503.5, 165.5), (555.5, 165)), N4=((507, 153), (550, 152)),
    N5=((505.5, 171.5), (553, 169.5)), N6=((518, 175), (547, 174)), L2=((499, 163), (557, 164)), L3=((484, 189), (566, 188)),
    D1=((481, 195), (570, 195)), D2=((479, 219), (569, 219)), J1=((476.5, 240), (568, 237)), D4=((490, 187), (563, 184.5)), D5=((504, 181), (556, 182)),
    D7=((489, 197.5), (566, 198)), D8=((505, 185), (556, 186)), D9=((504, 194.5), (556, 194.5)), P1=((524, 188.3), (542, 188.3)), P2=((494, 199), (563, 199.5)),
    Q1=((501, 203.5), (555.5, 203.5)), Q2=((517, 209), (546, 209)), G2=((489, 211), (563, 210)), G3=((489, 224), (562, 224)), G4=((508, 233), (552, 231)), G5=((517, 229.5), (543, 230)),
    G6=((521, 219.5), (540, 219.5)), X1=((499, 228.7), (557, 227.7)), H1=((485, 226), (565, 228)), H2=((496, 248), (553, 251)), H4=((505, 253.8), (550, 254)),
    H5=((505, 256.6), (550, 256)), J2=((479, 243.2), (566, 239.5)),
)
# name: near pixel, far pixel, depth
BOTH = dict(
    e0=((468.5, 129.6), (577, 131), 14.9), e1=((476, 125), (571, 127), 15.5), e2=((482.5, 122.6), (567, 124.2), 16.1), e3=((495, 122.4), (556, 123.4), 16.6), e4=((500.5, 126), (550.5, 126.7), 16.5),
    e5=((504.5, 130.5), (545.5, 131.5), 16.1), e6=((498, 133.8), (553, 135), 16.3), e7=((488, 135.2), (562, 136.2), 16.1), e8=((478, 133.4), (570, 135), 15.6),
    k0=((466.5, 129.3), (578.5, 131.3), 14.85), k1=((475, 122.9), (572.5, 125), 15.7), k2=((482, 120.2), (567.5, 122), 16.3), k3=((495.5, 120), (556, 121.3), 16.8), k4=((501.5, 123.6), (549.3, 124.8), 16.7), k5=((506, 130.8), (544.2, 131.7), 16.2),
    c1=((471, 124.5), (575.5, 127), 15.3), c2=((478, 117.5), (571.5, 119.5), 16.2), c3=((489, 115.5), (563, 116.5), 16.8), c4=((498, 117), (556, 118), 17.0), c5=((502.5, 122), (549, 123), 16.85),
    g1=((468, 133), (577.5, 134.5), 15.1), g2=((477, 142.5), (573, 142), 15.9), g3=((489, 145), (564, 146), 16.4), g4=((498, 142), (553, 142), 16.7), g5=((507, 133.5), (545, 135), 16.5),
    Oa=((518, 197.2), (548, 197.3), 19.0), Ob=((518, 200), (548, 200.2), 19.0), D6=((516, 176.3), (545, 177), 18.7),
)
# near pixel and depth, mirrored
SIDE = dict(
    B00=(480, 30, 6.5), B0=(450, 42, 5.5), B1=(430, 59, 4.6), B2=(432, 83, 6.8), B6=(414, 98, 4.3), B7=(415.5, 128, 4.6), B8=(432, 137, 9.0), B9=(432, 150, 9.0),
)
MID = dict(M0=(511, 28), M1=(523, 53), M2=(528, 81), M3=(528.5, 104), M4=(528.7, 121), Mn=(535.3, 162), Mb=(533.5, 176.5), Ml=(533, 190.8), Mma=(533, 197.9), Mmb=(533, 200.6), Mll=(532, 209), Ms=(530.5, 219.5), Mt=(529.5, 239), Mc=(528, 254.5), Mu=(527.3, 257.6))
MID_LINE = ["M0", "M1", "M2", "M3", "M4", "Mn", "Mb", "Ml", "Mma", "Mmb", "Mll", "Ms", "Mt", "Mc", "Mu"]
LOOP = ["M0", "B00", "B0", "B1", "B6", "B7", "B8", "B9", "B10", "J0", "J2", "H5"] + MID_LINE[:0:-1]
EYE = ["e0", "e1", "e2", "e3", "e4", "e5", "e6", "e7", "e8"]
NOSTRIL = [(508.5, 170.2), (513, 167.3), (521, 167.6), (526, 171.8), (518, 173.9)]
NOSTRIL_FAR = [(552.3, 168.8), (549, 167.2), (543.5, 168), (540.5, 171.4), (547, 172.8)]
BREAKS = [b.split() for b in (
    "B00 A1 A2 A3 R2", "M0 A1", "A2 M1", "A3 M2", "B5 A2", "A1 B0", "B0 B5 B3", "B1 B2 B3 B4", "B6 B2", "B1 B5", "B7 B3", "B4 B8", "A3 B3", "B4 R2 R1 M3", "R1 U1 M3", "B4 U2 U1", "U1 I1 N1", "U1 N1 M4",
    "B4 C0 k0", "B4 c1", "U2 c2", "U1 c4", "k0 c1 c2 c3 c4 c5 k5", "k0 k1 k2 k3 k4 k5", "e0 k0", "e5 k5", "c5 I1 k5", "k0 g1 g2 g3 g4 g5 k5", "C0 B8", "C0 C1 B9", "C1 C2 L2", "C0 g1", "C2 g2", "C2 C3 D1", "C2 g3", "L2 g4", "g5 I1",
    "N1 N2 Mn", "I1 N4 N3", "N4 g5", "N4 L2 L3 N3", "N4 g4", "N3 N2", "N3 N5 N6 Mb", "L3 D4", "C3 L3", "N5 D5", "N6 D6", "D1 D4 D5 D6 Mb", "D1 D7 D8 D6", "D4 D7", "D7 D9 D8", "D8 P1", "D7 P2 D9 P1 Ml",
    "P2 Oa Mma", "P2 Ob Mmb", "P2 Q1 Q2 Mll", "P2 G2 G3 X1 G4 G5 G6 Q2", "G6 Ms", "D7 G2", "D1 D2 J1 J2", "D2 G2", "D2 H1 G3", "J1 H1 H2 H4", "H1 J1", "J1 H4 Mc", "H4 H5", "G4 H2", "G5 Mt H4", "J0 J1", "J0 C3", "B10 C1", "X1 G6", "D2 J0", "X1 H2",
)]


def face():
    P = Part("Head")
    near, far, uv, sides = {}, {}, {}, {}
    for n, (a, b) in PAIR.items():
        z = pair(a, b)
        near[n], far[n], uv[n] = at_z(*a, z), at_z(*b, z), a
    for n, (a, b, z) in BOTH.items():
        z += (0.05 if n[1] == "5" else 0.35) if n[0] in "ekc" else 0.15 if n[0] == "g" else 0.0
        near[n], far[n], uv[n] = at_z(*a, z), at_z(*b, z), a
    for n, (x, y, z) in SIDE.items():
        near[n], uv[n] = at_z(x, y, z), (x, y)
        far[n] = near[n] * [-1, 1, 1]
    for n, q in MID.items():
        near[n], uv[n] = at_x(*q, 0.0), q
    # nostrils lie in the painted plane of the nose base, slightly sunk
    for tag, src, pts in (("", near, NOSTRIL), ("'", far, NOSTRIL_FAR)):
        tri = [near["Mn"], src["N3"], src["N6"]]
        q = np.array([project(p) for p in tri]); A = np.c_[q[:, :2], np.ones(3)]
        k = np.linalg.solve(A, q[:, 2])
        for i, p in enumerate(pts):
            src[f"q{i}"] = at_depth(*p, k @ [*p, 1] - (0.18 if i in (1, 2) else 0.0))
            if not tag:
                uv[f"q{i}"] = p
    ring = [f"q{i}" for i in range(5)]
    tris = [t for t in sheet(uv, LOOP, BREAKS + [ring + ring[:1]], [EYE]) if not all(k in MID for k in t)]
    U = lambda s: [uv[k] for k in s.split()]
    lash = U("e0 k0 k1 k2 k3 k4 k5 e5 e4 e3 e2 e1")
    beard = U("D1 D4 D5 D6 Mb Ml P1 D9 P2 G2 G3 X1 G4 G5 G6 Q2 Mll Ms Mt Mc Mu H5 J2 J1 D2")
    lips = U("P2 D9 P1 Ml Mma Mmb Mll Q2 Q1"); mouth = U("P2 Oa Mma Mmb Ob"); lid = U("k0 c1 c2 c3 c4 c5 k5 k4 k3 k2 k1")

    def mat(t):
        c = np.mean([uv[k] for k in t], 0)
        for m, z in (("lash", lash), ("nostril", [uv[k] for k in ring]), ("mouth", mouth), ("lip", lips), ("beard", beard), ("lid", lid)):
            if inside(c, z):
                if m == "nostril" and "q4" in t:
                    return "nostril_rim"
                return "beard_in" if m == "beard" and set(t) <= {"J1", "J2", "H4", "H5", "Mc", "Mu"} else m
        return "skin"

    for n in near:
        P.add(near[n], n)
        if n in MID:
            P.key[n + "'"] = P.key[n]
        else:
            P.add(far[n], n + "'")
    for t in tris:
        P.face(t, mat(t)); P.face([k + "'" for k in t][::-1], mat(t))
    y = lambda py: mid(py, 3)[1]
    P.add(at_x(506, 23.5, 0.0), "K0"); P.key["K0'"] = P.key["K0"]
    for n, py, z in (("Kb1", 30, 1.0), ("Kb2", 46, -3.4), ("Kb3", 74, -6.4), ("Kb4", 112, -7.2), ("Kb5", 150, -6.2), ("Kb6", 184, -4.4), ("Kb7", 212, 1.0), ("Ua", 249, 11.6)):
        P.add([0, y(py), z], n); P.key[n + "'"] = P.key[n]
    for tag, s in (("", -1), ("'", 1)):
        for n, x, py, z in (("S1", 4.4, 44, 0.6), ("S2", 6.9, 56, -0.6), ("S3", 8.4, 82, -2.4), ("S4", 8.9, 114, -2.8), ("S5", 8.5, 150, -2.0), ("S6", 7.6, 186, -0.6), ("S7", 7.4, 212, 3.2), ("Ub", 5.4, 238, 10.4)):
            P.add([s * x, y(py), z], n + tag)
    for t in ("", "'"):
        for f in ("K0 M0 B00", "K0 B00 S1 Kb1", "B00 B0 S1", "B0 B1 S2 S1", "Kb1 S1 S2 Kb2", "B1 B6 S3 S2", "Kb2 S2 S3 Kb3", "B6 B7 S4 S3", "S3 S4 Kb4 Kb3", "B7 B8 B9 S5 S4", "S4 S5 Kb5 Kb4", "B9 B10 S6 S5",
                  "S5 S6 Kb6 Kb5", "B10 J0 S7 S6", "S6 S7 Kb7 Kb6", "Mu H5 Ub Ua", "H5 J2 Ub", "J2 J0 S7 Ub", "Ua Ub S7 Kb7"):
            m = "beard_in" if f in ("Mu H5 Ub Ua", "H5 J2 Ub") else "skin"
            P.face([k + t for k in f.split()], m)
    return P


def on_face(F, x, y, lift):
    """Point over the visible face surface under a painted pixel."""
    best = None
    for f in F.f:
        q = project(np.array([F.v[i] for i in f[:3]]))
        A = np.c_[q[:, :2], np.ones(3)].T
        if abs(np.linalg.det(A)) < 1e-3:
            continue
        w = np.linalg.solve(A, [x, y, 1])
        if (w >= -0.02).all() and (best is None or w @ q[:, 2] > best):
            best = w @ q[:, 2]
    assert best is not None, (x, y)
    return at_depth(x, y, best + lift)


COLLAR = (11.45, 13.0, 0.0, 4.0)  # half width, half depth, centre x and z of the neckline


def neck():
    P = Part("Neck")
    c = lambda x, y, k=1.0: ellipse_z(x, y, COLLAR[0] * k, COLLAR[1] * k, 0, COLLAR[3])
    n = lambda x, y: ellipse_z(x, y, 8.6, 8.6, 0, 4.8)
    pts = dict(
        a0=(431, 196, 2.2), a1=(430.5, 222, 2.2), a2=(428, 253, 2.2), a3=(419, 260.5, 0.6), a4=(404, 266, 0.0), a5=(411, 283, 3.2),
        b5=(436, 301, c(436, 301, .985)), b6=(470, 314, c(470, 314, .985)), b7=(508, 321, 16.7), b8=(520, 368, 18.0), b9=(543, 370, 18.0), b10=(543, 319, 16.3), b11=(572, 314.6, c(572, 314.6, .985) - 0.4), b12=(583, 307, c(583, 307, .95)),
        b13=(586, 292, 6.4), b14=(583, 277, 2.8), c1=(574, 270.5, 4.6), c2=(566, 266, 7.0), c3=(566, 240, 7.2), c4=(565, 200, 7.2),
        t1=(530, 200, 13), t2=(490, 200, 12.4), t3=(452, 200, 8.6),
        d1=(441, 220, n(441, 220)), d2=(471, 257, n(471, 257)), d3=(503, 284, 14.6), d4=(530, 285, 15.0), d5=(555, 256, n(555, 256)), e1=(531, 307, 16.0), e2=(538, 306, 16.1), e3=(546, 284, 14.4), f1=(446, 282, 8.6), f2=(430, 262, 5.0),
        o1=(508, 257, n(508, 257)), o2=(530, 257, n(530, 257)),
    )
    loop = "a0 a1 a2 a3 a4 a5 b5 b6 b7 b8 b9 b10 b11 b12 b13 b14 c1 c2 c3 c4 t1 t2 t3".split()
    br = [b.split() for b in ("a1 d1 d2 d3 d4 d5 c3", "d3 e1 e2 d4", "e2 e3 d5", "a2 f2 f1 b6", "d2 f1", "d1 f2", "a2 d1", "e3 c2", "e1 b7", "e2 b10", "e1 b8", "e2 b9", "t2 o1 o2 t1", "o1 d3", "o2 d4", "t3 d1")]
    tris = sheet(pts, loop, br)
    for k, q in pts.items():
        P.add(at_z(*q), k)
    shade = [pts[k][:2] for k in "d1 d2 d3 d4 d5 c3 c4 t1 t2 t3".split()]  # painted under-jaw shadow, one clean diagonal
    for t in tris:
        c = np.mean([pts[k][:2] for k in t], 0)
        P.face(t, "skin_shade" if inside(c, shade) else "skin")
    # hidden back, top and the part inside the collar
    back = []
    for k, x, py, z in (("h", 5.0, 186, -1.4), ("i", 5.6, 226, -2.0), ("j", 5.8, 252, -2.6), ("l", 7.0, 268, -6.4)):
        row = [[-x, mid(py, 0)[1], z], [0, mid(py, 0)[1], z - 1.6], [x, mid(py, 0)[1], z]]
        back.append([P.add(p) for p in row])
    L, Rr = ["a0", "a1", "a2", "a4"], ["c4", "c3", "c2", "b14"]
    rows = [[P.key[l], *r, P.key[q]] for l, r, q in zip(L, back, Rr)]
    for a, b in zip(rows, rows[1:]):
        P.strip(a, b, "skin")
    P.face(["a2", "a3", "a4"], "skin"); P.face(["c2", "c1", "b14"], "skin")
    P.fan([P.key[k] for k in ("t1", "t2", "t3")] + rows[0], "skin")
    P.fan([P.key[k] for k in "a5 b5 b6 b7 b8 b9 b10 b11 b12 b13".split()] + rows[-1][::-1], "skin", (0, -1.5, 0))
    return P


def brows(F):
    """Flat angular slabs, lit upper facet over a darker lower one."""
    P = Part("Brows")
    near = dict(t0=(456, 114.8, 15.0), t1=(465, 102.3, 16.0), t2=(477, 95, 17.2), t3=(514, 98.3, 17.9), b3=(515.6, 109, 17.9), b2=(479, 106, 17.2), b1=(466, 111, 16.0), m1=(468, 107, 16.4), m2=(480, 103.6, 17.6), m3=(500, 101.5, 18.0))
    far = dict(t0=(588.6, 115.3, 15.0), t1=(583.5, 105, 16.0), t2=(578, 97.7, 17.2), t3=(545, 99, 17.9), b3=(543.5, 109.2, 17.9), b2=(576.5, 107.4, 17.2), b1=(582, 111, 16.0), m1=(581.5, 107.8, 16.4), m2=(576, 104.5, 17.6), m3=(557, 103, 18.0))
    loop = "t0 t1 t2 t3 b3 b2 b1".split()
    for S in (near, far):
        tris = sheet(S, loop, ["t0 m1 m2 m3 t3".split(), ["t1", "m1", "b1"], ["m3", "b3"], ["m2", "b2"], ["t2", "m2"]])
        top = {}
        for k, (x, y, z) in S.items():
            try:
                top[k] = on_face(F, x, y, 0.50 if k[0] == "m" else 0.38)
            except AssertionError:  # the far tail ends on the silhouette
                top[k] = at_z(x, y, z)
        if S is near:
            tail = {k: top[k] * [-1, 1, 1] + [-0.3 if k == "t0" else 0.1, 0.45 if k == "t0" else 0.1, 0.12 if k != "t0" else 0.5] for k in ("t0", "t1", "b1", "m1")}
        else:  # beyond the visible edge the tail wraps the temple like its twin
            top.update(tail)
        f = {k: P.add(q) for k, q in top.items()}; back = at_depth(0, 0, 1.0) - at_depth(0, 0, 0.0)
        b = {k: P.add(q - back) for k, q in top.items()}
        for t in tris:
            P.face([f[k] for k in t], "brow"); P.face([b[k] for k in t], "brow")
        for u, v in zip(loop, loop[1:] + loop[:1]):
            P.face([f[u], f[v], b[v], b[u]], "brow")
    return P


def eyes(F):
    """Closed almond eyeballs behind the lids; the upper lid covers the top of the iris."""
    P = Part("Eyes")
    for t, (cx, cy), (gx, gy) in (("", (488.8, 127.2), (483.3, 126.4)), ("'", (561.5, 128.6), (556.4, 127.2))):
        rim = np.array([F.v[F.key[k + t]] for k in EYE])
        c = rim.mean(0)
        plane = np.linalg.lstsq(np.c_[rim[:, :2], np.ones(len(rim))], rim[:, 2], rcond=None)[0]

        def surf(x, y, lift=0.0):
            q2 = ((x - c[0]) / 2.4) ** 2 + ((y - c[1]) / 1.8) ** 2
            return np.array([x, y, plane @ [x, y, 1] - 0.27 + 0.2 * max(0, 1 - q2) + lift])

        def disc(ring, lift, depth, mat):
            top = [P.add(surf(x, y, lift)) for x, y in ring]; low = [P.add(surf(x, y, -depth)) for x, y in ring]
            P.fan(top, mat); P.strip(top, low, mat, True); P.fan(low, mat)

        out = c[:2] + (rim[:, :2] - c[:2]) * [1.10, 1.45]; inner = c[:2] + (rim[:, :2] - c[:2]) * 0.62
        a = [P.add(surf(*q, -0.22 if i in (6, 7, 8) else -0.38)) for i, q in enumerate(out)]; b = [P.add(surf(*q)) for q in inner]
        for i in range(9):
            P.face([a[i], a[(i + 1) % 9], b[(i + 1) % 9], b[i]], "sclera_top" if i in (0, 1, 2, 3, 4) else "sclera")
        P.fan(b, "sclera")
        d = [P.add(surf(*q, -0.6)) for q in out]
        P.strip(a, d, "sclera", True); P.fan(d, "sclera")
        o = at_z(cx, cy, c[2])[:2]; g = at_z(gx, gy, c[2])[:2]
        ring = np.array([[np.cos(u), np.sin(u)] for u in np.radians(np.arange(15, 375, 30))])
        disc(o + ring * [1.05, 1.03], 0.04, 0.1, "limbus")
        disc(o + ring * [0.93, 0.92], 0.07, 0.03, "iris")
        disc(o + [0.02, 0.24] + ring * [0.40, 0.46], 0.10, 0.03, "pupil")
        disc(g + np.array([[-0.17, -0.06], [0.13, -0.05], [0.17, 0.08], [-0.10, 0.07]]), 0.13, 0.03, "glint")
    return P


def ears(F):
    P = Part("Ears")
    pts = dict(
        o0=(433.5, 139, 9.3), o1=(427, 134, 8.6), o2=(415, 127, 6.8), o3=(408, 126.5, 5.8), o4=(401, 131.5, 5.0), o5=(396.5, 140, 4.5), o6=(395, 151, 4.5), o7=(398, 165, 4.8), o8=(402.5, 177, 5.4), o9=(416, 192, 7.2), o10=(429, 194.5, 8.9), o11=(435.5, 189, 9.4),
        r1=(402, 136, 5.2), r2=(415, 135.5, 7.0), h1=(404, 138.3, 5.4), h2=(412, 138, 6.4), h3=(420.5, 147.5, 8.0), h4=(425.5, 154, 9.0), h5=(422, 163, 8.8), h6=(428, 175.5, 9.2), h7=(420, 175.5, 8.0), h8=(413.5, 166, 7.2), h9=(412, 157, 7.0),
        s1=(408, 142.6, 6.2), s2=(402, 156.5, 5.4), s3=(400.8, 148, 5.2), d1=(418, 155, 7.8), d2=(418, 166, 7.9), y1=(405, 173, 5.8), y2=(418, 181, 7.4), v1=(419, 149.5, 7.8),
    )
    sunk = dict(h1=.25, h2=.25, h3=.35, s1=.3, s3=.2, d1=0.8, d2=0.6, h9=.35, h8=.35, h7=.3)
    loop = [f"o{i}" for i in range(12)]
    br = [b.split() for b in ("o4 r1 r2 o1", "h1 h2 h3 v1 s1 s2 s3 h1", "v1 h3 h4 h5 h6 h7 h8 h9 v1", "h9 d1 h4", "h8 d2 h5", "v1 d1 d2 h7", "o0 h4", "o11 h6", "s2 h9", "s2 y1 y2 h6", "y2 o9", "y1 o8", "h7 y2", "r2 h2", "r2 o0", "r1 h1", "o6 s3")]
    tris = sheet(pts, loop, br)
    deep = ([pts[k][:2] for k in "h1 h2 h3 v1 s1 s2 s3".split()], [pts[k][:2] for k in "v1 h3 h4 h5 h6 h7 h8 h9".split()])
    W = {}
    for k, (x, y, z) in pts.items():
        q = at_z(x, y, z)
        W[k] = on_face(F, x, y, 0.06) if k in ("o0", "o11") else at_depth(x, y, project(q)[2] - sunk.get(k, 0))
    for s in (-1, 1):
        f, b, g = {}, {}, {}
        for k, q in W.items():
            q = q * [-s, 1, 1]
            if s > 0:
                q = q + [0.75 * max(0, q[0] - 10) / 3, 0, 0]
            f[k] = P.add(q)
        for k in loop:
            q = np.array(P.v[f[k]])
            b[k] = P.add(q + [-0.35 * s, 0, -1.3]); g[k] = P.add([8.0 * s, 0.75 * q[1] + 0.25 * P.v[f["o0"]][1], 3.5 + 0.6 * (q[2] - 5)])
        for t in tris:
            c = np.mean([pts[k][:2] for k in t], 0)
            P.face([f[k] for k in t], "skin_deep" if any(inside(c, d) for d in deep) else "skin")
        L = lambda d: [d[k] for k in loop]
        P.strip(L(f), L(b), "skin", True); P.strip(L(b), L(g), "skin", True); P.fan(L(g), "skin")
    return P


def parts():
    F = face()
    return [F, neck(), eyes(F), brows(F), ears(F)]
