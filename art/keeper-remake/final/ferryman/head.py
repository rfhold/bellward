"""Head, ear, hair, brow, moustache and eye parts traced from the painting."""
import numpy as np
from kit import R, Part, at_depth, at_x, at_z, mid, normals, project, fit_light, relief, sheet, tones

# Near half of the face: pixel column, pixel row, model depth z. "m" rows lie on the midline.
NEAR = dict(
    C1=(473, 68, 7.8), D1=(480, 91, 10.9),
    H1=(453, 71, 5.5), H2=(449, 88, 5.4), H3=(459.5, 106, 7.6), H4=(452, 133, 7.2), H5=(453, 150, 7.6),
    # brow shelf skin
    R1=(524, 95, 14.2), R1b=(525.5, 105, 14.6), R2=(488, 98, 12.2), R3=(474, 108, 10.6),
    N1=(526, 113.3, 14.7), U1=(523.5, 109.5, 13.0), U2=(489, 108.5, 11.7), U3=(476, 113.5, 10.7), Uc=(507, 108.5, 12.5),
    I=(514.5, 123.5, 13.1), I2=(523.5, 116, 13.3), O=(471, 122, 10.3),
    # eyelid crease, lash line, opening
    k0=(481, 121.2, 11.5), k1=(489, 117.4, 12.3), k2=(497, 115.1, 12.8), k3=(506, 115.1, 13.0), k4=(511.3, 118.5, 12.9), k5=(513.3, 122.6, 12.75),
    e1=(490, 119.0, 12.15), e2=(497, 117.0, 12.6), e3=(505.5, 117.0, 12.8), e4=(510, 119.8, 12.75),
    e0=(482.8, 122.2, 11.5), e5=(511.8, 122.8, 12.65), e6=(506, 125.1, 12.75), e7=(496, 125.4, 12.6), e8=(488, 124.3, 12.1),
    B0=(478.5, 124.6, 11.0), B1=(488, 131.5, 12.1), B2=(499.5, 134.6, 13.1), B3=(508.5, 131, 13.5),
    # nose
    n2=(530.8, 130, 16.5), n3=(535.3, 149.6, 18.2),
    a0=(515.8, 133, 14.2), a1=(517.6, 141.5, 15.3), a2=(518.2, 150.6, 16.5), a3=(514, 148.5, 14.6), a4=(515.4, 155.2, 14.7),
    p1=(521, 154.8, 15.9), p2=(526.5, 153.6, 16.6), p3=(531, 157, 16.6), p4=(526, 158.5, 15.5),
    # cheek and jaw
    K0=(453, 137, 7.4), K1=(465.5, 138.2, 10.4), K1b=(473.5, 141.5, 11.5), K2=(485, 154, 12.1), K3=(477.5, 170, 11.3), K4=(455, 150.5, 8.0),
    K5=(494, 143.5, 13.0), K6=(500, 161, 13.6),
    M1=(488, 180, 13.6), M2=(471, 186, 11.3), L1=(516, 178, 15.1),
    m1=(516, 190.5, 15.0), m2=(499, 196.5, 13.9), l1=(521.5, 192.5, 15.2), s1=(515, 201.5, 14.7), w1=(497, 205, 13.7),
    t1=(513, 212, 14.7), c1=(505.5, 226, 14.6),
    j0=(445, 176, 4.6), j1=(446, 196, 4.4), G=(448.5, 206.3, 4.7), j2=(467, 200, 10.0), j3=(480, 218.8, 10.9),
    X1=(430, 128, 0.0), X2=(428, 178, 0.0), X3=(440, 208, 1.0),
    u1=(503, 236.5, 9.9), u2=(474, 225, 7.0),
)
MID = dict(
    Cm=(64.5, 10.6), Dm=(82, 13.0), Em=(94, 13.8), Fm=(104.8, 15.0), Nm=(113, 14.9), n2m=(130, 16.9), n3m=(149.8, 18.5),
    p0=(161, 16.6), L0=(174, 15.9), q0=(184.5, 15.5), l0=(187.5, 15.6), l0b=(192, 15.6), s0=(200.3, 15.1), t0=(212, 15.1), c0=(226.6, 15.0),
    u0=(237.6, 10.4),
)
LOOP = ["Cm", "C1", "H1", "H2", "H3", "H4", "K0", "H5", "X1", "X2", "X3", "u2", "u1", "u0", "c0", "t0", "s0", "l0b", "l0", "q0", "L0", "p0", "n3m", "n2m", "Nm", "Fm", "Em", "Dm"]
EYE = ["e0", "e1", "e2", "e3", "e4", "e5", "e6", "e7", "e8"]
BREAKS = [
    ["C1", "D1", "R2"], ["D1", "R1", "Em"], ["D1", "R3", "O"], ["H3", "R3"], ["R3", "R2", "R1", "R1b", "Fm"],
    ["R3", "U3", "U2", "Uc", "U1", "R1b"], ["R1b", "N1", "Nm"], ["N1", "n2", "n3", "n3m"], ["U1", "N1"], ["U1", "I2", "I"], ["I2", "N1"],
    ["O", "B0", "B1", "B2", "B3", "I"], ["O", "K1"], ["H4", "K1"],
    ["k0", "k1", "k2", "k3", "k4", "k5"], ["e0", "k0"], ["e5", "k5"], ["O", "k0"], ["U3", "O"],
    ["I", "a0", "a1", "a3", "a4"], ["a1", "a2", "n3"], ["a2", "a4", "p1"], ["p1", "p2", "p3", "p0"], ["p1", "p4", "p3"], ["a4", "p4", "p0"],
    ["K0", "K1", "K1b", "K2", "K3", "K4", "K0"], ["K1b", "K5", "a1"], ["K5", "K2"], ["K2", "K6", "a4"],
    ["K3", "M2", "j2"], ["M2", "M1", "K6"], ["M1", "L1", "L0"], ["m2", "m1", "q0"], ["m1", "l1", "l0b"], ["m2", "w1", "c1"], ["m1", "s1", "s0"], ["w1", "s1", "t1"],
    ["G", "j3", "c1", "c0"], ["j2", "j3"], ["j2", "w1"], ["j0", "j1", "G", "X3"], ["H5", "j0", "X2"], ["K4", "H5"], ["c1", "t1", "t0"], ["K4", "j2"], ["M2", "m2"],
]
# Far-side pixels that are visible in the painting, used to nudge the mirrored half in x and y.
FAR = dict(
    D1=(563, 88), R1=(541, 95), R1b=(541, 106), N1=(539, 112.8), O=(570, 121), K1=(574.6, 140.5), K2=(563.5, 150.5), K3=(570, 169),
    I=(543.5, 123), n2=(546, 130), n3=(549.3, 149.3), a0=(547.5, 133), a1=(551, 142), a3=(552, 149), a4=(551.5, 154.5), a2=(549.8, 150.4), p1=(549.6, 154.6), p2=(546.8, 154.2), p3=(543.5, 158.3), p4=(546.5, 158.8),
    e0=(564, 124), e1=(560, 120.4), e2=(555.5, 118.7), e3=(549.5, 118.8), e4=(545, 121.0), e5=(542.7, 122), e6=(546.5, 126.2), e7=(552, 127.5), e8=(559, 126.5),
    k0=(565.2, 123), k1=(561, 118.9), k2=(556, 116.9), k3=(549, 116.9), k4=(543.8, 119.2), k5=(541.8, 121.5),
    B0=(567, 126.5), B1=(563, 131.5), B2=(554.5, 135.3), B3=(547, 131.5),
    j2=(568.3, 201), j3=(568.5, 216.5), c1=(561.5, 227), w1=(558, 203),
)


def eyes(P, F):
    """Closed almond eyeballs just behind the lids, with modelled iris and pupil."""
    for t, (cx, cy) in (("", (500.8, 119.9)), ("'", (553.2, 121.6))):
        rim = np.array([F.v[F.key[k + t]] for k in EYE])
        mid_ = rim.mean(0)
        A = np.c_[rim[:, :2], np.ones(len(rim))]
        plane = np.linalg.lstsq(A, rim[:, 2], rcond=None)[0]

        def surf(x, y, lift=0.0):
            q2 = ((x - mid_[0]) / 2.0) ** 2 + ((y - mid_[1]) / 1.6) ** 2
            return np.array([x, y, plane @ [x, y, 1] - 0.32 + 0.16 * max(0, 1 - q2) + lift])

        def disc(ring, lift, depth, mat):
            top = [P.add(surf(x, y, lift)) for x, y in ring]
            low = [P.add(surf(x, y, -depth)) for x, y in ring]
            P.fan(top, mat); P.strip(top, low, mat, True); P.fan(low, mat)
            return top

        out = mid_[:2] + (rim[:, :2] - mid_[:2]) * [1.04, 1.4]
        inner = mid_[:2] + (rim[:, :2] - mid_[:2]) * 0.55
        a = [P.add(surf(*q, -0.12)) for q in out]
        b = [P.add(surf(*q)) for q in inner]
        P.strip(a, b, "sclera", True); P.fan(b, "sclera")
        c = [P.add(surf(*q, -0.6)) for q in out]
        P.strip(a, c, "sclera", True); P.fan(c, "sclera")
        o = at_z(cx, cy, mid_[2])[:2]
        octo = np.array([(1, 0.62), (0.68, 1), (-0.68, 1), (-1, 0.62), (-1, -0.62), (-0.68, -1), (0.68, -1), (1, -0.62)])  # painted irises are squared off
        disc(o + octo * [0.80, 0.72], 0.04, 0.1, "limbus")
        disc(o + octo * [0.68, 0.61], 0.07, 0.03, "iris")
        disc(o + np.array([[np.cos(u), np.sin(u)] for u in np.radians(np.arange(22.5, 360, 45))]) * [0.36, 0.36], 0.10, 0.03, "pupil")


def face():
    P = Part("Head")
    pos, uv = {}, {}
    for n, (px, py, z) in NEAR.items():
        pos[n], uv[n] = at_z(px, py, z), (px, py)
    for n, (py, z) in MID.items():
        pos[n] = mid(py, z)
        uv[n] = tuple(project(pos[n])[:2])
    # hidden attachment line under the hair and ear
    pos["X1"], pos["X2"], pos["X3"] = np.array([-7.6, pos["X1"][1], 1.0]), np.array([-7.7, pos["X2"][1], 1.0]), np.array([-7.2, pos["X3"][1], 1.5])
    for n in ("H1", "H2"):
        assert -8.3 < pos[n][0] < -5, (n, pos[n])
    tris = [t for t in sheet(uv, LOOP, BREAKS, [EYE]) if not all(k in MID for k in t)]
    zone = [uv[k] for k in ("e0", "k0", "k1", "k2", "k3", "k4", "k5", "e5", "e4", "e3", "e2", "e1")]
    from kit import inside

    def mat(t):
        c = np.mean([uv[k] for k in t], 0)
        if inside(c, zone):
            return "lash"
        if inside(c, [uv[k] for k in ("p1", "p2", "p3", "p4")]):
            return "nostril"
        if inside(c, [uv[k] for k in ("K0", "K1", "K1b", "K2", "K3", "K4")]):
            return "skin_cheek"
        if inside(c, [uv[k] for k in ("O", "B0", "B1", "B2", "B3", "I", "e5", "e6", "e7", "e8", "e0")]):
            return "skin_bag"
        if inside(c, [uv[k] for k in ("G", "j3", "c1", "c0", "u0", "u1", "u2", "X3")]):
            return "skin_under"
        if inside(c, [uv[k] for k in ("U3", "U2", "Uc", "U1", "I2", "I", "k5", "k4", "k3", "k2", "k1", "k0", "O")]):
            return "skin_lid"
        if "I2" in t:
            return "skin_bag"  # inner eye corner
        return "skin"

    names = list(pos)
    base = np.array([pos[n] for n in names])
    near_px = np.array([uv[n] for n in names])
    is_mid = np.array([n in MID for n in names])
    fixed = np.array([n[0] in "Xeku" or n in ("I", "I2", "M1", "M2", "m1", "m2", "l1", "l0", "l0b", "s1", "s0", "w1", "t1", "t0", "c1", "c0", "j2", "j3") for n in names])
    has = np.array([n in FAR for n in names])
    far_px = np.array([FAR.get(n, (0, 0)) for n in names], float)

    def both(z):
        a, b = at_depth(*near_px.T, -40.0), at_depth(*near_px.T, 40.0)
        v = a + (b - a) * ((z - a[:, 2]) / (b[:, 2] - a[:, 2]))[:, None]
        v[is_mid] = np.c_[np.zeros(is_mid.sum()), base[is_mid, 1], z[is_mid]]
        v[fixed] = base[fixed]
        w = v * [-1, 1, 1]
        a, b = at_depth(*far_px.T, -40.0), at_depth(*far_px.T, 40.0)
        q = a + (b - a) * ((z - a[:, 2]) / (b[:, 2] - a[:, 2]))[:, None]
        w[has] = q[has]
        w[is_mid] = v[is_mid]
        return np.r_[v, w]

    ix = {n: i for i, n in enumerate(names)}
    n0 = len(names)
    T = np.array([[ix[k] for k in t] for t in tris])
    v0 = both(base[:, 2])
    s = normals(v0, T) @ R
    T[s[:, 2] < 0] = T[s[:, 2] < 0][:, ::-1]
    faces = np.r_[T, T[:, ::-1] + n0]
    px = project(v0)
    skin = lambda c: (c[:, 0] - c[:, 2] > 45)
    col, cnt = tones({i: p for i, p in enumerate(px)}, faces, skin)
    shadow = {"U1", "U2", "U3", "Uc", "I2", "L1", "L0", "M1", "M2", "m1", "m2", "l1", "l0", "l0b", "q0", "p0", "p1", "p2", "p3", "p4", "a4", "u0", "u1", "u2", "k0", "k1", "k2", "k3", "k4", "k5"}
    dark = np.array([any(names[i % n0] in shadow for i in t) for t in faces])
    target = col @ [0.35, 0.5, 0.15] / (np.array([222, 150, 112]) @ [0.35, 0.5, 0.15])
    vis = (normals(v0, faces) @ R)[:, 2] > 0.08
    w = np.sqrt(np.minimum(cnt, 400) / 60) * ~dark * vis
    sig = np.full(n0, 0.7)
    z, _ = relief(both, base[:, 2], faces, target, w, sig, pin=fixed)
    fit_light(normals(both(z), faces), target, w)
    for a, b in (("Nm", "N1"), ("n2m", "n2"), ("n3m", "n3")):
        z[ix[a]] = z[ix[b]] + 0.04
    v = both(z)
    pos = {n: v[i] for n, i in ix.items()}
    far = {n: v[i + n0] for n, i in ix.items()}
    for n in pos:
        P.add(pos[n], n)
        P.key[n + "'"] = P.key[n] if n in MID else None
        if n not in MID:
            del P.key[n + "'"]
            P.add(far[n], n + "'")
    for t in tris:
        P.face(t, mat(t))
        P.face([k + "'" for k in t][::-1], mat(t))
    # bald crown and back of the skull
    crown = {}
    y = lambda py: mid(py, 3)[1]
    for tag, s in (("", -1), ("'", 1)):
        for n, x, py, z in (
            ("xA1", 2.6, 46.8, 5.0), ("xA2", 3.4, 48.8, 1.0), ("xB1", 3.7, 51.6, 6.2), ("xB2", 4.7, 57.5, 2.6), ("xB3", 3.8, 54.6, -2.6),
            ("xC2", 6.55, 74, 0.5), ("xC3", 5.0, 66, -4.4), ("xD2", 7.5, 100, 1.5), ("xD3", 5.3, 100, -6.4), ("xE3", 5.2, 150, -6.2), ("xF3", 5.9, 205, -5.9),
        ):
            P.add([s * x, y(py), z], n + tag)
    for n, py, z in (("xAm", 43.2, 5.2), ("xAn", 43.0, 1.0), ("xBm", 51.5, 8.2), ("xBn", 51.5, -3.4), ("xCn", 65, -6.6), ("xDn", 100, -8.8), ("xEn", 150, -8.6), ("xFn", 205, -6.9)):
        P.add([0, y(py), z], n)
        P.key[n + "'"] = P.key[n]
    for t in ("", "'"):
        for f in (
            "Cm C1 xB1 xBm", "xBm xB1 xA1 xAm", "xAm xA1 xA2 xAn", "xA1 xB1 xB2 xA2", "xA2 xB2 xB3 xBn xAn", "C1 H1 xB2 xB1", "H1 xC2 xB2", "H1 H2 xC2", "xC2 xC3 xB3 xB2", "xB3 xC3 xCn xBn",
            "H2 xD2 xC2", "H2 H3 xD2", "H3 H4 K0 X1 xD2", "xC2 xD2 xD3 xC3", "xC3 xD3 xDn xCn", "xD2 X1 xE3 xD3", "xD3 xE3 xEn xDn", "X1 X2 xE3", "X2 X3 xF3 xE3", "xE3 xF3 xFn xEn",
        ):
            P.face([k + t for k in f.split()], "skin")
        P.face([k + t for k in ("H5", "X1", "K0")], "skin")
    # neck, continuing down inside the collar
    rings = []
    under = ["u0", "u1", "u2", "X3", "xF3", "xFn"]
    for py, zc, rx, rz in ((236, 0.3, 8.5, 9.4), (270, -0.2, 9.3, 9.9), (302, -0.8, 9.6, 12.2), (352, -0.8, 8.0, 14.8)):
        row = []
        for a in (0, 32, 62, 96, 140, 180):
            a = np.radians(a)
            row.append(np.array([-rx * np.sin(a), y(py), zc + (rz if a < 1.6 else min(rz, 9.8)) * np.cos(a)]))
        if rings:
            row[1][2] *= 0.92; row[2][2] *= 0.95
        rings.append(row)
    rings[0][0][2], rings[0][1][2] = 10.5, 9.0
    rings[0][0][1] -= 1.0
    prev = {t: [k + t for k in under] for t in ("", "'")}
    for i, row in enumerate(rings):
        cur = {"": [], "'": []}
        for j, p in enumerate(row):
            a = P.add(p)
            b = a if j in (0, 5) else P.add(p * [-1, 1, 1])
            cur[""].append(a); cur["'"].append(b)
        for t in cur:
            P.strip(prev[t], cur[t], "skin_neck")
        prev = cur
    P.fan(prev[""] + prev["'"][-2:0:-1], "skin")
    P.neck = prev
    return P


def sweep(P, stations, mat, under=None, tip=True):
    """Loft stations of (px, py, z) section points; under marks the strip kept darker by shape only."""
    rings = [[at_z(*q) for q in s] for s in stations]
    return P.loft(rings, mat)


def brows():
    P = Part("Brows")
    # inner to outer: top back, top front, bottom front, bottom back
    near = [
        [(523.8, 94.2, 13.2), (524, 93.8, 14.9), (526.2, 105.6, 15.9), (525.6, 107.4, 13.2)],
        [(505, 90.2, 12.0), (505.5, 90.8, 14.2), (506, 104.2, 15.2), (506, 107, 12.6)],
        [(488.5, 88.8, 11.0), (489, 89.6, 12.9), (489, 103.9, 13.9), (490, 107.2, 11.6)],
        [(479, 93, 9.8), (480, 93.6, 11.6), (481, 107.7, 12.5), (482, 110.5, 10.4)],
        [(472.5, 101, 9.4), (473, 101.8, 10.6), (471, 112.8, 11.4), (474, 113.6, 10.0)],
    ]
    far = [
        [(539.6, 95, 13.2), (540, 94.6, 14.9), (541.2, 106.2, 15.9), (540.8, 109, 13.2)],
        [(551, 92.5, 12.0), (551.5, 93, 14.2), (553, 106, 15.2), (553, 108.4, 12.6)],
        [(563, 90.7, 11.0), (563.5, 91.2, 12.9), (565.5, 105.4, 13.9), (565, 109, 11.6)],
        [(569, 94, 9.8), (570, 94.6, 11.6), (571, 106.3, 12.5), (569, 112, 10.4)],
        [(574.6, 102, 9.4), (575.8, 103, 10.6), (575.4, 111.2, 11.4), (570.5, 118.5, 9.6)],
    ]
    for s in (near, far):
        P.loft([[at_z(*q) for q in st] for st in s], "hair")
    return P


Z = [  # top, upper face, ridge, lower front, underside back, back
    (16.6, 17.2, 17.5, 17.2, 15.4, 14.6), (16.3, 17.3, 17.9, 17.5, 15.2, 14.4), (15.7, 17.0, 17.9, 17.5, 14.8, 14.0), (14.9, 16.4, 17.4, 16.9, 14.2, 13.2),
    (13.9, 15.4, 16.4, 15.9, 13.2, 12.2), (13.0, 14.3, 15.2, 14.6, 12.0, 11.2), (12.4, 13.2, 13.9, 13.3, 11.3, 10.6), (12.1, 12.3, 12.6, 12.3, 11.4, 11.4),
]


def moustache():
    P = Part("Moustache")
    near = [
        [(538.4, 164.8), (538.6, 171), (538.2, 176.2), (538, 181)],
        [(527, 160.8), (529.5, 166), (532, 179.6), (532, 183.8)],
        [(515.3, 155), (520.5, 165.6), (520, 185.3), (520, 189.2)],
        [(504.5, 159.2), (510, 173), (505.5, 192), (506, 195.8)],
        [(490, 170), (500, 180), (492, 196.6), (492.5, 199.7)],
        [(481.5, 177.4), (489, 185.7), (479.5, 197.4), (480.5, 200.4)],
        [(473.5, 181.8), (478, 187), (471.8, 193.4), (473.5, 196)],
        [(466.8, 177.6), (466.2, 181), (466.4, 185.6), (467.4, 188)],
    ]
    far = [
        near[0],
        [(545.5, 164.8), (549, 165), (545.5, 182), (545.5, 187)],
        [(554.5, 158), (556, 170), (553, 186.5), (553, 192.3)],
        [(561, 160), (563, 178), (560, 191.2), (560, 197.2)],
        [(567, 165), (568.3, 183), (566, 195.2), (566, 200.4)],
        [(572.2, 173.2), (573, 187.6), (571, 198.2), (571, 202.8)],
        [(578.2, 184), (579.2, 189.5), (577.3, 199.4), (577, 204.2)],
        [(585.6, 190.8), (585.2, 192.6), (583.4, 197.6), (581.6, 202)],
    ]
    for side in (near, far):
        rings = []
        for st, z in zip(side, Z):
            t, r, l, u = st
            zt, zu, zr, zl, zb, zz = z
            h = ((t[0] + r[0]) / 2, (t[1] + r[1]) / 2)
            pts = [at_z(*t, zt), at_z(*h, (zt + zr) / 2 + 0.35), at_z(*r, zr), at_z(*l, zl), at_z(*u, zb), at_z((t[0] + u[0]) / 2, (t[1] + u[1]) / 2, zz)]
            if side is near and st is near[0]:
                pts = [p * [0, 1, 1] for p in pts]
            if side is far and st is near[0]:
                pts = [p * [0, 1, 1] for p in pts]
            rings.append(pts)
        P.loft(rings, "hair", caps=(False, True))
    # weld the two wings on the midline section
    v = np.array(P.v)
    n = len(v)
    remap = list(range(n))
    seen = {}
    for i, p in enumerate(v):
        if abs(p[0]) < 1e-9:
            k = tuple(p.round(5))
            remap[i] = seen.setdefault(k, i)
    P.f = [[remap[i] for i in f] for f in P.f]
    return P


def ears():
    P = Part("Ears")
    out = [(446, 156, 3.6), (441, 129, 3.2), (429, 119.8, 0.6), (414, 124, -2.0), (410, 133, -3.0), (408.8, 143, -3.0), (411.5, 154, -2.6), (421, 171, -0.6), (428, 178.8, 0.8), (440, 179, 3.0), (445, 171, 3.8)]
    rim = [(441, 152, 3.4), (437.5, 143, 2.6), (427.5, 131.5, 0.2), (417.5, 128.3, -1.6), (416.3, 134, -2.0), (416, 143, -2.0), (418, 152, -1.6), (424, 164, 0.0), (430.5, 169, 1.2), (438, 169, 2.6), (441, 164, 3.4)]
    con = [(440, 162.5, 3.4), (435, 153.5, 2.6), (437.3, 144.3, 2.7), (433, 140, 1.8), (427.6, 146, 0.8), (427, 154, 0.8), (431, 160.8, 1.8)]
    for s in (1, -1):
        a = [P.add(at_x(px, py, x) * [s, 1, 1]) for (px, py, _), x in zip(out, (-8.1, -8.5, -9.2, -9.9, -10.1, -10.1, -9.9, -9.2, -8.7, -8.2, -8.0))]
        b = [P.add(at_x(px, py, x - 0.25) * [s, 1, 1]) for (px, py, _), x in zip(rim, (-8.4, -8.6, -9.1, -9.6, -9.7, -9.7, -9.5, -9.0, -8.7, -8.4, -8.3))]
        P.strip(a, b, "skin", True)
        # bowl
        c = [P.add(at_x(px, py, x + 0.35) * [s, 1, 1]) for (px, py), x in zip([(437.5, 153), (436, 146), (427.5, 137), (419.5, 134.5), (418.5, 138), (418.5, 145), (421, 152), (426, 160), (431, 164.5), (437, 165), (439, 162)], (-8.2, -8.3, -8.8, -9.2, -9.3, -9.3, -9.1, -8.7, -8.4, -8.2, -8.1))]
        for i in range(11):
            P.face([b[i], b[(i + 1) % 11], c[(i + 1) % 11], c[i]], "skin_deep" if i in (0, 1, 2, 3) else "skin")
        d = [P.add(at_x(px, py, -8.0) * [s, 1, 1]) for px, py in [(433, 154), (434, 148), (429, 146), (428, 153), (431, 159), (436, 160)]]
        order = [(0, 0), (1, 1), (2, 1), (3, 2), (4, 2), (5, 3), (6, 3), (7, 4), (8, 4), (9, 5), (10, 5)]
        for i in range(11):
            j = (i + 1) % 11
            m = "skin_deep" if i in (0, 1, 9, 10) else "skin"
            P.face([c[i], c[j], d[order[j][1]], d[order[i][1]]], m)
        P.fan(d, "skin_deep")
        # back of the ear, tucked into the skull
        e = [P.add(np.array(P.v[i]) * [1, 1, 1] + np.array([0.35 * s, 0, -0.9])) for i in a]
        g = [P.add([-7.0 * s, P.v[i][1] * 0.75 + 0.25 * P.v[a[0]][1], 0.2 + (P.v[i][2] - 0.2) * 0.85]) for i in a]
        P.strip(a, e, "skin", True)
        P.strip(e, g, "skin", True)
        P.fan(g, "skin")
    return P


def hair():
    """One closed swept shell: outer facets traced on the near side, mirrored, joined round the nape."""
    P = Part("Hair")
    # name: px, py, x
    near = dict(
        a=(442, 65.3, -6.1), b=(453, 70.8, -6.9), c=(449, 88, -7.5), d=(459.5, 106, -7.75), e=(452, 133, -8.1), f=(453, 150, -8.15), g=(445.5, 153, -8.5),
        h=(441, 129, -8.9), i=(429, 119.5, -9.6), j=(425, 68.5, -7.3), k=(416, 91, -8.6), l=(396.5, 116.5, -10.2), m=(405, 133, -9.0), p=(430, 95, -9.7),
        q=(418, 130, -8.9), r=(404, 161, -8.2), s=(413, 179, -7.7), t=(417, 195.3, -6.9), u=(425, 199, -6.3), v=(431.5, 207, -5.6), w=(436, 183, -7.4), y=(423, 176, -8.1), o=(414, 156, -8.6),
        b2=(438, 82, -8.4),
    )
    loop = "a b c d e f g h i q o y w v u t s r m l k j".split()
    br = ["a p b2 b", "j p", "k p", "p c", "p d", "l p", "l i", "i d", "h d", "m q", "m o", "o r", "o s", "y s", "y t", "w t", "h e", "b2 c"]
    br = [b.split() for b in br]
    br[0] = ["a", "b2", "b"]
    br.append(["b2", "p"])
    uv = {k: v[:2] for k, v in near.items()}
    tris = sheet(uv, loop, br)
    pos = {k: at_x(*v) for k, v in near.items()}
    for n, q in pos.items():
        P.add(q, n)
        P.add(q * [-dict(b=1.14, c=1.09, b2=1.09, e=0.975, f=0.975, g=0.975, h=0.975).get(n, 1.0), 1, 1], n + "'")
    for t in tris:
        P.face(t, "hair"); P.face([k + "'" for k in t], "hair")
    y = lambda k: pos[k][1]
    # nape column pairs and midline
    for n, x, yy, z in (("A", 3.2, y("a") - 0.1, -6.3), ("J", 3.7, y("j") - 0.6, -8.6), ("K", 4.0, y("k") - 0.4, -10.2), ("L", 4.4, y("l") - 0.8, -11.6), ("M", 4.0, y("m") + 0.2, -10.4), ("R", 3.9, y("r"), -11.0), ("T", 3.0, y("t") + 0.6, -10.2), ("V", 2.6, y("v") - 0.3, -9.0)):
        P.add([-x, yy, z], n); P.add([x, yy, z], n + "'")
    for n, yy, z in (("A0", y("a") - 0.3, -6.9), ("J0", y("j") - 0.4, -9.4), ("K0", y("k") + 0.1, -11.2), ("L0", y("l") + 0.6, -12.2), ("M0", y("m") - 0.5, -11.2), ("R0", y("r") + 0.8, -11.7), ("T0", y("t") + 0.2, -10.6), ("V0", y("v") - 0.9, -9.2)):
        P.add([0, yy, z], n); P.key[n + "'"] = P.key[n]
    for t in ("", "'"):
        for f in ("a j J A", "j k K J", "k l L K", "l m M L", "m r R M", "r s R", "s t T R", "t u T", "u v V T", "A J J0 A0", "J K K0 J0", "K L L0 K0", "L M M0 L0", "M R R0 M0", "R T T0 R0", "T V V0 T0"):
            P.face([k + t for k in f.split()], "hair")
    # inner surface buried in the skull
    inner = "a b c d e f g h i q o y w v V V0".split()
    for t in ("", "'"):
        for k in inner + ["A", "A0"]:
            if k + t + "_" in P.key:
                continue
            q = P.v[P.key[k + t]].copy()
            c = np.array([0, q[1], 1.0])
            q = c + (q - c) * (0.80 if k not in ("V", "V0", "v") else 0.72)
            if k in "bcdef":
                q = P.v[P.key[k + t]] + np.array([-0.8 * np.sign(q[0]), 0, -1.6])
            if k == "V0" or k == "A0":
                if t == "":
                    P.add(q, k + "_"); P.key[k + "'_"] = P.key[k + "_"]
            else:
                P.add(q, k + t + "_")
        seq = ["A0", "A"] + inner
        for a, b in zip(seq, seq[1:]):
            P.face([a + t, b + t, b + t + "_", a + t + "_"], "hair")
        for f in ("A0 A V V0", "A a v V", "a b w v", "b c y w", "c d i q o y", "d e h i", "e f g h"):
            P.face([k + t + "_" for k in f.split()], "hair")
    return P


def parts():
    F = face()
    E = Part("Eyes")
    eyes(E, F)
    return [F, E, brows(), moustache(), ears(), hair()]
