"""Head, ears, hair, brows and eyes traced from the painting. Skin faces carry a named painted plane."""
import numpy as np
from kit import Part, at_x, at_z, inside, mid, project, sheet

# Near half of the face: pixel column, pixel row, model depth z.
NEAR = dict(
    C1=(490, 37, 9.4), C2=(477, 40, 7.9), C3=(461, 48, 5.8), C4=(450, 78, 6.0), C5=(461, 99, 7.8), C6=(457, 116, 7.4), C7=(456.5, 131, 7.6), C8=(461, 149, 7.4), C9=(467, 162, 7.8), C10=(470, 185, 8.6),
    F0=(490, 45, 10.4), F1=(471, 60, 9.2), F2=(481, 80, 11.6), F3=(486, 98, 12.8), T1=(466, 99, 9.7), T2=(463, 116, 9.6),
    R1=(520, 104.5, 14.6), R2=(489, 106.5, 13.2), R3=(476, 109.5, 11.3), U1=(519, 111.5, 13.7), I2=(511.5, 117.5, 13.0), T0=(473.5, 118, 10.9),
    # crease, lash top, opening
    k1=(489, 112, 12.95), k2=(496, 109.8, 13.3), k3=(503, 110.2, 13.4), k4=(508, 114.2, 13.2),
    a0=(484, 117.8, 12.2), a1=(489.6, 113.8, 13.0), a2=(496, 112.1, 13.4), a3=(502.4, 112.2, 13.5), a4=(506.5, 114.8, 13.3), a5=(509.5, 119.6, 13.0),
    e0=(485.8, 117.7, 12.25), e1=(490.2, 114.7, 12.95), e2=(496.2, 113.1, 13.3), e3=(502, 113.2, 13.4), e4=(505.7, 115.6, 13.25), e5=(508.6, 119.3, 13.0),
    e6=(503.5, 121.1, 13.15), e7=(497.5, 121.8, 13.05), e8=(491, 120.3, 12.65),
    B1=(485.5, 121.5, 12.1), B2=(491, 126, 12.5), B3=(500, 128, 13.0), B4=(507.5, 125.3, 13.2), B5=(511.5, 121, 13.1),
    # nose
    N1=(520.5, 112.5, 14.7), n2=(521.5, 130, 15.5), n3=(523, 145, 16.4), n4=(522.5, 150, 16.2),
    g0=(514.5, 133, 14.1), g1=(514, 143, 14.6), g2=(512.6, 150.5, 14.6), g3=(515, 155, 14.5), g4=(521.5, 158, 14.8),
    # cheek planes: bone, hollow, jaw side
    K1=(477.5, 141, 11.7), K2=(484.5, 151, 12.1), K3=(486, 157, 11.9), K4=(500, 146, 13.4), K5=(502, 165, 13.95), K6=(494, 176, 12.3), K7=(481, 180, 10.8), Kc=(486, 134, 12.6),
    # mouth
    M0=(503, 174.7, 13.35), M1=(512, 173.6, 14.1), M2=(520.5, 171.7, 14.5), M3=(512, 174.0, 14.08), M4=(520.5, 173.8, 14.47), M5=(512, 175.1, 14.02), M6=(520.5, 175.2, 14.46), M7=(512.5, 178.2, 14.05), M8=(519, 180.0, 14.42),
    s1=(517.3, 181.3, 14.46), s2=(520, 186.3, 14.4), h1=(512, 191.5, 14.38), P1=(519, 166, 14.4),
    J1=(474, 187, 9.7), J2=(491, 198, 12.1), J3=(509, 208, 14.0), J0=(458, 180, 5.4),
    W1=(510, 212.3, 12.2), W2=(488, 203.5, 9.2), W3=(463, 189, 5.4),
)
MID = dict(
    Cm=(46.5, 11.4), Dm=(66, 13.4), Em=(88, 14.2), Fm=(103.5, 14.8), Nm=(112.5, 14.95), n2m=(130, 15.8), n3m=(145.5, 16.9), n4m=(151.5, 16.7),
    p0=(158.6, 15.4), P1m=(166, 14.8), M2m=(172.7, 14.75), M4m=(174.0, 14.66), M6m=(175.3, 14.66), M8m=(180.4, 14.66), s1m=(181.7, 14.67), s2m=(187, 14.6), h1m=(189, 14.6), J3m=(208.6, 14.6), W1m=(212.8, 12.8),
)
HEM = "Z0 Z1 Z1b Z2 Z3 Z4 Z5 Z6 Z7 Z8 Z9 Z10"  # hairline; the hair shares these points with the skin
LOOP = "Cm C1 C2 C3 C4 C5 C6 C7 C8 C9 C10 J1 J2 J3 J3m h1m s2m s1m M8m M6m M4m M2m P1m p0 n4m n3m n2m Nm Fm Em Dm Z0".split()
EYE = [f"e{i}" for i in range(9)]
BREAKS = [b.split() for b in (
    HEM, "C3 Z2 F1 F2 F3 R3", "C2 Z1b F1", "F1 F0 Z0", "F3 R1 Fm", "F2 Em", "F2 T1 Z4 C5", "T1 R3", "R3 R2 R1 N1 Nm", "R1 U1 N1", "U1 I2 a5", "R3 T0 a0", "T1 T2 Z5 C6", "T0 T2",
    "a0 k1 k2 k3 k4 a5", "a0 a1 a2 a3 a4 a5", "a0 e0", "a5 e5", "a0 B1 B2 B3 B4 B5 a5", "B5 I2", "T0 B1",
    "C7 Z6 K1 K2 K3 Z8 C9", "K1 Kc B2", "T0 K1", "Kc K4 g1", "K2 K4", "K3 K5 g3", "K4 K5",
    "N1 n2 n3 n4 n4m", "n3 n3m", "n2 n2m", "I2 g0 g1 g2 n4", "g2 g3 g4 p0", "g1 n3", "g4 P1 P1m", "I2 N1",
    "M0 M1 M2 M2m", "M0 M3 M4 M4m", "M0 M5 M6 M6m", "M0 M7 M8 M8m", "s1 s1m", "s1 s2 s2m", "h1 h1m", "h1 J3", "P1 M2", "K5 M0", "K6 M0", "K3 K6 J2", "K3 K7 Z10 J1", "K7 K6",
)]
# Painted planes, first match wins. Those marked * span the midline as one plane.
PLANES = [
    ("lash", "a0 a1 a2 a3 a4 a5 e5 e4 e3 e2 e1 e0"), ("lid", "a0 k1 k2 k3 k4 a5 a4 a3 a2 a1"),
    ("temple", "C3 F1 F2 F3 R3 T0 T2 C6 C5 C4"), ("*fore", "Cm C1 C2 C3 F1 F2 F3 R1 Fm Em Dm"), ("*glabella", "Fm R1 N1 Nm"),
    ("socket", "R3 R2 R1 N1 U1 I2 a5 k4 k3 k2 k1 a0 T0"), ("bag", "a0 e0 e8 e7 e6 e5 a5 B5 B4 B3 B2 B1"),
    ("*bridge", "Nm N1 n2 n3 n4 n4m n3m n2m"), ("*under", "n4m n4 g2 g3 g4 p0"), ("nose", "N1 I2 g0 g1 g2 n4 n3 n2"),
    ("*lipline", "M0 M3 M4 M4m M6m M6 M5"), ("*upperlip", "M0 M1 M2 M2m M4m M4 M3"), ("*lowerlip", "M0 M5 M6 M6m M8m M8 M7"),
    ("*lipshade", "M7 M8 M8m s1m s2m s2 s1"), ("*ball", "h1 s2 s2m h1m J3m J3"), ("*philtrum", "p0 g4 P1 M2 M2m P1m"),
    ("hollow", "C7 K1 K2 K3 C9 C8"), ("hollow", "C6 T2 T0 K1 C7"), ("cheek", "T0 B1 B2 B3 B4 B5 I2 g0 g1 K4 K2 K1"), ("muzzle", "K2 K4 g1 g2 g3 K5 K3"),
    ("jaw", "C9 K3 K7 K6 J2 J1 C10"), ("muzzle", "K3 K5 g3 g4 P1 M2 M1 M0 M7 M8 s1 s2 h1 J3 J2 K6"),
]
# Far-side pixels seen in the painting; the rest is the mirrored near side.
FAR = dict(
    C1=(527.5, 42), C2=(534, 45), C3=(546, 56), C4=(557, 78),
    e0=(554.6, 117.7), e1=(551.5, 114.8), e2=(547, 113.2), e3=(542, 113.3), e4=(538.8, 115.3), e5=(536.6, 117.6), e6=(540.5, 120.8), e7=(545.5, 121.8), e8=(551, 120.2),
    a0=(556, 118.2), a1=(552.1, 113.9), a2=(547.2, 112.1), a3=(541.6, 112.2), a4=(537.8, 114.9), a5=(535.6, 118),
    k1=(552.8, 112), k2=(547.5, 110), k3=(541, 110.3), k4=(536.5, 113.6), B1=(554.5, 121.5), B2=(551, 126.2), B3=(545, 127.8), B4=(538.8, 125), B5=(535.8, 121), I2=(534.8, 116),
    N1=(532.4, 112.6), n2=(535.6, 130), n3=(540, 145), n4=(539.4, 149.8), g1=(541.6, 143), g2=(541.8, 149.5), g3=(539.6, 153.2), g4=(534, 157.6), R1=(535.6, 104.5), U1=(532.2, 111.5),
    M0=(543.6, 174.8), M1=(538.5, 173.2), M2=(533.6, 171.5), M7=(539.5, 177.8), M8=(536, 179.9), s1=(537, 181), s2=(535.5, 186.3), h1=(537, 191.5), J3=(541, 207.6),
)


def eyes(P, F):
    """Closed almond eyeballs just behind the lids; shade.py paints the iris."""
    for t in ("", "'"):
        rim = np.array([F.v[F.key[k + t]] for k in EYE])
        c = rim.mean(0)
        plane = np.linalg.lstsq(np.c_[rim[:, :2], np.ones(9)], rim[:, 2], rcond=None)[0]

        def surf(x, y, lift=0.0):
            q = ((x - c[0]) / 1.9) ** 2 + ((y - c[1]) / 1.5) ** 2
            return np.array([x, y, plane @ [x, y, 1] - 0.20 + 0.10 * max(0, 1 - q) + lift])

        def disc(ring, lift, depth, mat):
            top = [P.add(surf(x, y, lift)) for x, y in ring]
            low = [P.add(surf(x, y, -depth)) for x, y in ring]
            P.fan(top, mat); P.strip(top, low, mat, True); P.fan(low, mat)

        disc(c[:2] + (rim[:, :2] - c[:2]) * [1.0, 1.3], -0.05, 0.5, "sclera")


def face():
    P = Part("Head")
    pos, uv, far = {}, {}, {}
    for n, (px, py, z) in NEAR.items():
        pos[n], uv[n] = at_z(px, py, z), (px, py)
        far[n] = at_z(*FAR[n], z) if n in FAR else pos[n] * [-1, 1, 1]
    for n, (py, z) in MID.items():
        pos[n] = far[n] = mid(py, z)
        uv[n] = tuple(project(pos[n])[:2])
    names = [n for n in NEAR if n[0] != "W" and n != "J0"] + list(MID)[:-1]
    surface = sheet({n: uv[n] for n in names}, [k for k in LOOP if k != "Z0"], [[k for k in b if k[0] != "Z"] for b in BREAKS if b[0] != "Z0"], [EYE])
    for k in HEM.split():  # drop each hairline point onto the skin, on both sides with the same weights
        h = "h" + k[1:]
        if k == "Z0":
            a, b = pos["Cm"], pos["Dm"]; w = (48.2 - MID["Cm"][0]) / (MID["Dm"][0] - MID["Cm"][0])
            pos[k] = far[k] = a + (b - a) * w; uv[k] = tuple(project(pos[k])[:2])
            continue
        p = np.array(HAIR[h][:2]); uv[k] = tuple(p)
        for t in surface:
            A = np.c_[[[*uv[n], 1] for n in t]].T
            w = np.linalg.solve(A, [*p, 1])
            if w.min() > -1e-6:
                pos[k], far[k] = (sum(c * d[n] for c, n in zip(w, t)) for d in (pos, far))
                break
        else:
            raise ValueError(k)
    for k, p in dict(C1=(2.6, 177.0, 8.2), C2=(3.7, 176.6, 7.0), C3=(5.3, 175.5, 5.2), C4=(6.7, 172.6, 5.4), C5=(6.0, 169.9, 7.2), C6=(6.1, 167.9, 7.0)).items():
        pos[k], far[k] = np.array(p) * [-1, 1, 1], np.array(p)  # scalp behind the hairline stays under the hair
    names += HEM.split()
    tris = sheet({n: uv[n] for n in names}, LOOP, BREAKS, [EYE])
    polys = [(n, [uv[k] for k in p.split()]) for n, p in PLANES]

    def mat(t, s):
        c = np.mean([uv[k] for k in t], 0)
        for n, p in polys:
            if inside(c, p):
                base = n if n in ("lash",) else "skin"
                return f"{base}|{n}" + ("" if n[0] == "*" else s)
        return "skin|rest" + s

    for n in pos:
        P.add(pos[n], n)
        if n in MID or n == "Z0":
            P.key[n + "'"] = P.key[n]
        else:
            P.add(far[n], n + "'")
    for t in tris:
        for s in ("", "'"):
            P.face([k + s for k in t], mat(t, s))
    # skull under the hair, then jaw underside and neck
    for tag, s in (("", -1), ("'", 1)):
        for n, x, y, z in (
            ("xA1", 3.0, 176.6, 5.6), ("xA2", 3.8, 177.0, 0.3), ("xB2", 6.0, 174.9, 2.2), ("xB3", 4.6, 174.2, -4.0), ("xC2", 7.3, 170.4, 1.0), ("xC3", 5.3, 170, -6.0),
            ("xD1", 7.0, 166.5, 3.5), ("xD2", 6.9, 166, -0.5), ("xD3", 4.9, 165.5, -6.0), ("xE1", 6.1, 162, 2.6), ("xE2", 4.9, 161, -0.4), ("xE3", 3.3, 160.5, -2.9),
        ):
            P.add([s * x, y, z], n + tag)
    for n, y, z in (("xAm", 177.6, 6.0), ("xAn", 178.0, 0.6), ("xBn", 175.0, -5.4), ("xCn", 170, -7.8), ("xDn", 165.5, -7.8), ("xEn", 160.5, -4.2)):
        P.add([0, y, z], n); P.key[n + "'"] = P.key[n]
    for t in ("", "'"):
        for f in (
            "Cm C1 xA1 xAm", "C1 C2 xA1", "C2 C3 xB2 xA1", "xAm xA1 xA2 xAn", "xA1 xB2 xA2", "xA2 xB2 xB3", "xA2 xB3 xBn xAn", "C3 C4 xB2", "C4 xC2 xB2", "xB2 xC2 xC3 xB3", "xB3 xC3 xCn xBn",
            "C4 C5 xD1 xC2", "C5 C6 xD1", "C6 C7 xD1", "xC2 xD1 xD2", "xC2 xD2 xD3 xC3", "xC3 xD3 xDn xCn", "C7 C8 xE1 xD1", "C8 C9 xE1", "C9 C10 J0 xE1", "xD1 xE1 xE2 xD2", "xD2 xE2 xE3 xD3", "xD3 xE3 xEn xDn",
        ):
            P.face([k + t for k in f.split()], "skin")
        for f in ("C10 J1 J0", "J0 J1 W3", "J1 J2 W2 W3", "J2 J3 W1 W2", "J3 J3m W1m W1"):
            P.face([k + t for k in f.split()], "skin|underjaw" + t)
    # rings: row, centre z, half width, front, back; columns front to back
    rings = []
    for y, zc, rx, zf, zb in ((155.9, 2.4, 5.1, 7.6, -3.0), (153.6, 2.0, 5.5, 7.2, -3.6), (151.7, 1.6, 7.9, 7.3, -5.2), (149.6, 0.8, 9.6, 7.6, -6.8), (146.0, 0.2, 10.4, 8.6, -7.6), (140.5, 0.2, 9.0, 10.4, -8.0)):
        a = np.radians((0, 36, 68, 100, 140, 180))
        rings.append([np.array([-rx * np.sin(q), y, zc + ((zf - zc) if np.cos(q) > 0 else (zc - zb)) * np.cos(q)]) for q in a])
    prev = {t: [k + t for k in ("W1m", "W1", "W2", "W3", "J0", "xE1", "xE2", "xE3", "xEn")] for t in ("", "'")}
    for i, row in enumerate(rings):
        cur = {"": [], "'": []}
        for j, p in enumerate(row):
            a = P.add(p); b = a if j in (0, 5) else P.add(p * [-1, 1, 1])
            cur[""].append(a); cur["'"].append(b)
        for t in cur:
            q, r = prev[t], cur[t]
            A, B, D = ("skin|neck" + k + t for k in ("near", "side", "back"))
            N, U = "skin|neckfront", "skin|throat" + t
            if i == 0:
                for f, m in (((q[0], q[1], r[0]), U), ((q[1], r[1], r[0]), U), ((q[1], q[2], r[1]), U), ((q[2], q[3], r[2], r[1]), A), ((q[3], q[4], r[2]), B), ((q[4], q[5], r[3], r[2]), B), ((q[5], q[6], r[3]), B), ((q[6], q[7], r[4], r[3]), D), ((q[7], q[8], r[5], r[4]), D)):
                    P.face(list(f), m)
            else:
                for j in range(5):
                    P.face([q[j], q[j + 1], r[j + 1], r[j]], (N, A, B, D, D)[j])
        prev = cur
    P.fan(prev[""] + prev["'"][-2:0:-1], "skin|neckend")
    return P


def brows():
    P = Part("Brows")
    near = [  # inner to outer: top, middle ridge, bottom with skin depth
        [(519.7, 102.4), (519.8, 104.6), (516.5, 107.6), 14.6], [(505, 100.2), (505, 104), (505, 107.3), 14.0], [(489.5, 99), (489, 103.8), (489, 107.2), 13.1], [(482.5, 103.6), (482, 106.6), (482, 108.4), 12.2], [(476.8, 109), (476.6, 109.4), (477.6, 109.7), 11.3],
    ]
    far = [
        [(536, 102.6), (535.7, 104.8), (536.2, 107.8), 14.6], [(546, 101), (546, 104.2), (546, 107.4), 14.0], [(558, 100), (558, 104), (558.5, 107.8), 13.0], [(560.2, 103), (560, 106), (560.4, 108.4), 12.2], [(561.8, 107.6), (561.7, 108.2), (561.6, 108.8), 11.6],
    ]
    for s in (near, far):
        rings = []
        for i, (t, m, b, z) in enumerate(s):
            k = 0.4 if i == 4 else 1
            rings.append([at_z(*t, z + 0.22 * k), at_z(*m, z + 0.42 * k), at_z(*b, z + 0.16 * k), at_z(*b, z - 0.6), at_z(*t, z - 0.6)])
        P.loft(rings, "brow", mats=None)
        n = len(P.m)
    return P


EAR = dict(  # pixel column, row, model x
    o0=(452.9, 150, -6.5), o1=(449, 133.6, -6.75), o2=(447.9, 125.4, -6.95), o3=(436.6, 117.6, -7.9), o4=(429.6, 115.8, -8.4), o5=(422.4, 121, -8.9), o6=(421, 128, -9.1), o7=(420.4, 135, -9.1), o8=(421.9, 141, -9.0), o9=(426.4, 151, -8.6), o10=(433.6, 157.5, -8.0), o11=(441.4, 164, -7.3), o12=(449.5, 164.6, -6.5), o13=(454.3, 161, -6.3),
    f0=(424.8, 137, -8.9), f1=(424.2, 126.6, -8.9), f2=(426.8, 122.9, -8.75), f3=(431.6, 122.9, -8.4), f4=(436, 125.6, -8.1), f5=(443.3, 136, -7.25), f6=(439.2, 131.4, -7.75), f7=(434, 128.9, -8.15), f8=(428.7, 127, -8.5), f9=(426.6, 133.5, -8.65),
    b1=(442.8, 140.5, -7.2), b2=(444.3, 145, -7.1), b3=(447.5, 151, -6.95), b4=(442, 151, -7.5), b5=(437, 147.9, -7.9), b6=(434.3, 141.4, -8.05), b7=(435, 136.4, -8.0), bc=(440, 142.5, -7.45), r0=(439.5, 122.5, -7.65),
)
EARPLANES = [(n, p.split()) for n, p in (
    ("earfold", "f0 f1 f2 f3 f4 f5 f6 f7 f8 f9"), ("earbowltop", "f6 f5 b1 bc b6 b7"), ("earbowl", "b1 b2 b3 b4 b5 b6 bc"), ("earroot", "f4 r0 o2 o1 f5"),
    ("eartragus", "f5 o1 o0 b3 b2 b1"), ("earrim", "o2 o3 o4 o5 o6 o7 o8 f0 f1 f2 f3 f4 r0"), ("earbody", "f0 f9 f8 f7 f6 b7 b6 b5 b4 b3 o0 o13 o12 o11 o10 o9 o8"),
)]


def ears():
    P = Part("Ears")
    loop = [f"o{i}" for i in range(14)]
    uv = {k: v[:2] for k, v in EAR.items()}
    tris = sheet(uv, loop, [p + p[:1] for _, p in EARPLANES])
    for t, s in (("", 1), ("'", -1)):
        for k, v in EAR.items():
            P.add(at_x(*v) * [s, 1, 1], k + t)
        for f in tris:
            c = np.mean([uv[k] for k in f], 0)
            n = next(n for n, p in EARPLANES if inside(c, [uv[k] for k in p]))
            P.face([k + t for k in f], f"skin|{n}{t}")
        a = [P.key[k + t] for k in loop]
        e = [P.add(P.v[i] + np.array([0.9 * s, 0, -1.0])) for i in a]
        g = [P.add([-5.6 * s, 0.75 * P.v[i][1] + 0.25 * 164.5, 1.6 + 0.7 * (P.v[i][2] - 1.6)]) for i in a]
        n0 = len(P.f)
        P.strip(a, e, "skin", True); P.strip(e, g, "skin", True); P.fan(g, "skin")
        for i in range(n0, len(P.f)):  # one plane each: a shared normal would face the skull and shade the rim dark
            P.m[i] = f"skin|earback{i}"
    return P


HAIR = dict(
    h1=(490, 39, 10.4), h1b=(480, 41, 9.4), h2=(463, 50.5, 7.5), h3=(453, 78.5, 7.0), h4=(464, 99, 9.2), h5=(461, 112, 9.0), h6=(460, 130, 9.0), h7=(464.5, 148, 9.1), h8=(470, 163.5, 9.5), h9=(472.8, 164.3, 9.8), h10=(474, 186.3, 10.05),
    h11=(458, 180, 7.4), h12=(454.5, 162, 6.6), h13=(451, 143, 6.2), h14=(448, 126, 5.8), h15=(441, 119, 4.8), h16=(430, 114.8, 3.2), h17=(422, 120, 1.4), h18=(419.6, 138, 0.2), h19=(426, 151, -0.6), h20=(437, 162.5, -1.4), h21=(449.3, 166, -1.6), h22=(450.6, 188, -2.0),
    s1=(404.5, 98, -4), s2=(410.6, 104, -3.8), s3=(409.6, 127, -4), s4=(417, 136, -4.2), s5=(419.5, 148, -4.2), s6=(425.5, 151, -4.4), s7=(430, 164, -4.2), s8=(436, 165, -4), s9=(440, 180.5, -3.6), s10=(444.5, 181.2, -3.2),
    t1=(410, 87, -3.4), t2=(419, 74, -2.6), t3=(420.5, 65, -2.2), t4=(441, 46.5, -0.6), t5=(443, 41, -0.8), t6=(460, 33, 0.8), t7=(468.5, 26.6, 2), t8=(487, 23.5, 3.6),
    q1=(448, 79, 6.3), q2=(421, 89.8, -0.2), q3=(436, 102.3, 5.0), q4=(425, 103, 2.4), q5=(446, 112, 6.8), q6=(441, 58, 3.4), q7=(460, 53, 5.9), q8=(470, 41, 7.4), q9=(488, 30.5, 7.8), q10=(454, 146.5, 7.6), q11=(414, 117, -0.6),
    q12=(467, 176, 9.7), q13=(452, 116, 8.3), q14=(430, 72, 2.2),
)
HLOOP = "h0 h1 h1b h2 h3 h4 h5 h6 h7 h8 h9 h10 h11 h12 h13 h14 h15 h16 h17 h18 h19 h20 h21 h22 s10 s9 s8 s7 s6 s5 s4 s3 s2 s1 t1 t2 t3 t4 t5 t6 t7 t8 m1 m0".split()
HBREAK = [b.split() for b in (
    "h4 q3 s1", "q1 q2 s1", "h3 q1 q3", "q3 q4 s2", "q3 q5 h14", "q4 q11 s3", "q4 h16", "h2 q7 q6 t2", "t2 q14 q1", "q6 q14", "h1b q8 t4", "t7 q9 h0", "q9 h1", "h5 q13 h14", "q13 h13 q10", "h7 q10 h12", "h10 q12 h11", "h8 q12", "q10 q12", "q9 t8", "q7 h3",
)]
# Far-side silhouette of the hair in the painting.
HFAR = dict(
    h1=(529, 40.5, 11.0), h1b=(536, 44, 10.6), h2=(549, 56.5, 9.2), h3=(559.5, 77, 8.3), h4=(561.5, 99, 9.3), h5=(561.8, 111, 9.4), h6=(560.6, 130, 9.5), h7=(558.5, 148, 9.6), h8=(554, 163.5, 9.9), h9=(553, 164.5, 10.2), h10=(550.4, 184, 10.1),
    t8=(512, 24.6, 4.8), t7=(526, 31, 4.6), t6=(531, 38.5, 4.4), t5=(540, 43.5, 3.8), t4=(553, 50, 3.4), t3=(558.6, 63.5, 3.0), t2=(566, 74, 3.0), t1=(570.5, 80, 3.2), s1=(573, 84, 3.4), s2=(569, 91, 4.2), q11=(569.6, 109, 3.8),
    q9=(518, 37, 8.6), q8=(538, 41.5, 7.6), q7=(552, 54, 6.0), q6=(556, 60, 5.4), q14=(561, 73, 5.0), q1=(562.5, 79, 6.4), q2=(569, 86, 4.0), q3=(566.5, 101, 6.6), q4=(568.6, 101, 5.0), q13=(564, 114, 7.8), q5=(567.5, 110, 5.8), q10=(559, 150, 8.6), q12=(554.6, 176, 9.7),
)


def hair(F):
    """Closed shell over the whole scalp: traced near side, traced far silhouette, authored crown and back."""
    P = Part("Hair")
    pos = {k: at_z(*v) for k, v in HAIR.items()}
    M = dict(h0=mid(48.2, 12.4), m0=mid(33, 10.2), m1=mid(19.6, 6.2))
    uv = {**{k: v[:2] for k, v in HAIR.items()}, **{k: tuple(project(v)[:2]) for k, v in M.items()}}
    tris = sheet(uv, HLOOP, [*HBREAK, ["q9", "m0"]])
    hem = {k: "Z" + k[1:] for k in HAIR if k[0] == "h" and "Z" + k[1:] in F.key}
    M["h0"] = F.v[F.key["Z0"]]
    for k, v in pos.items():
        if k in hem:
            P.add(F.v[F.key[hem[k]]], k); P.add(F.v[F.key[hem[k] + "'"]], k + "'")
        else:
            P.add(v, k); P.add(at_z(*HFAR[k]) if k in HFAR else v * [-1, 1, 1] + [0.45 * (k in ("h12", "h13", "h14")), 0, 0], k + "'")
    for k, v in M.items():
        P.add(v, k); P.key[k + "'"] = P.key[k]
    for t in tris:
        for s in ("", "'"):
            P.face([k + s for k in t], "hair")
    # back: half columns and midline
    for n, x, y, z in (("b1", 4.8, 177.4, -1.6), ("b2", 5.0, 174.6, -6.2), ("b3", 5.4, 170.2, -8.6), ("b4", 5.2, 165.6, -8.4), ("b5", 3.7, 161.6, -5.8), ("b6", 3.2, 158.7, -4.0)):
        for t, s in (("", -1), ("'", 1)):
            P.add([s * x, y, z], n + t)
    for n, y, z in (("c1", 179.0, -0.4), ("c2", 175.8, -6.4), ("c3", 170.8, -9.6), ("c4", 165.8, -9.7), ("c5", 161.2, -7.6), ("c6", 158.3, -5.0)):
        P.add([0, y, z], n); P.key[n + "'"] = P.key[n]
    back = "m1 t8 b1 c1|t8 t7 b1|t7 t6 t5 b1|t5 t4 b2 b1|t4 t3 b2|t3 t2 b3 b2|t2 t1 b3|t1 s1 b3|s1 s2 b3|s2 s3 b4 b3|s3 s4 b4|s4 s5 b5 b4|s5 s6 b5|s6 s7 b5|s7 s8 b6 b5|s8 s9 b6|s9 s10 b6|s10 h22 b6|c1 b1 b2 c2|c2 b2 b3 c3|c3 b3 b4 c4|c4 b4 b5 c5|c5 b5 b6 c6".split("|")
    for f in back:
        for s in ("", "'"):
            P.face([k + s for k in f.split()], "hair")
    # inner copy inside the skull closes the shell
    outer, n = list(P.f), len(P.v)
    keys = {i: k for k, i in P.key.items()}
    for i in range(n):
        p = P.v[i]
        k = keys[i].rstrip("'")
        c = np.array([0, min(p[1], 171.5), 0.8])
        d = p - c
        deep = 1.5 if k[0] in "htq" or k == "m0" else 2.0
        if k in ("h11", "h12", "h13", "h14", "q10", "q12", "h7", "h8", "h9", "h10", "h6", "q13"):
            d = d * [1, 0, 0.35]; deep = 1.3
        P.add(p - d / np.linalg.norm(d) * deep)
    for f in outer:
        P.face([i + n for i in f], "hair")
    for s in ("", "'"):
        rim = [P.key[k + s] for k in HLOOP[: HLOOP.index("h22") + 1] + ["b6", "c6"]]
        for a, b in zip(rim, rim[1:]):
            P.face([a, b, b + n, a + n], "hair")
    return P


def parts():
    F = face()
    E = Part("Eyes")
    eyes(E, F)
    return [F, E, brows(), ears(), hair(F)]
