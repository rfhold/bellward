"""Head, ear, eye and hair parts traced from the painting.

Features painted on both sides of the face give their own depth: a mirrored pair has one z at which
both pixels sit the same distance from the midline. Those depths are used directly.
"""
import numpy as np
from kit import Part, at_x, at_z, inside, mid, project, sheet

# name: near px, near py, z, far px, far py
PAIR = dict(
    h1=(520, 70, 16.5, 555, 72), h2=(488, 94, 14.1, 570, 92), h3=(461, 122, 11.2, 577, 114), h4=(455, 143, 9.7, 576.3, 140), h5=(450, 160, 9.6, 578, 156),
    # forehead
    f1=(509, 92, 16.4, 560, 92),
    # eyebrow outline
    b0=(475, 120, 13.0, 578, 121.5), b1=(483, 113, 14.2, 576.6, 112), b2=(495, 106, 15.4, 571, 108), b3=(508, 107.5, 16.3, 562, 109.6), b4=(526, 111, 17.0, 551.5, 112.5),
    b5=(529, 120.5, 17.0, 548, 123), b6=(519.5, 120.5, 16.7, 554, 121.5), b7=(495, 117, 15.3, 571, 118.3),
    # socket, set back under the brow
    u0=(480, 121.6, 12.6, 576, 123.4), u1=(495, 118.9, 14.2, 571, 120.2), u2=(518, 122.4, 15.1, 554.5, 123.4), u3=(527, 122.6, 15.9, 548.4, 125),
    s0=(482, 131, 13.0, 575.6, 132), s1=(521, 139.6, 15.5, 546.3, 140.6),
    # lash band
    k0=(483, 135.5, 13.8, 573.6, 135.6), k1=(489.5, 130.2, 14.45, 569, 130.8), k2=(497, 127.5, 15.0, 565, 128.9), k3=(504, 126.8, 15.25, 561, 128.1), k4=(511, 127.6, 15.4, 555.8, 129), k5=(516, 132, 15.45, 550.8, 133), k6=(519.2, 138, 15.3, 547.2, 138.6),
    e0=(485.6, 137, 13.8, 572, 137.8), e1=(491, 134.2, 14.4, 569, 135), e2=(496.5, 132, 14.8, 566.3, 133), e3=(504.5, 131.2, 15.05, 560, 132), e4=(512.5, 132.6, 15.2, 553.5, 133.6), e5=(518.2, 138, 15.25, 548, 138.4),
    e6=(518.6, 139.6, 15.2, 547.4, 139.8), e7=(511, 143.8, 15.0, 553, 143.8), e8=(504, 145, 14.8, 559.8, 145.7), e9=(497, 144, 14.5, 564.5, 145.4), e10=(490, 140.6, 14.05, 569.6, 141),
    # lower lid fold
    g0=(480.5, 138.5, 13.0, 575.4, 140), g1=(490, 147.5, 14.0, 570, 147.8), g2=(503, 151, 14.7, 562, 151.6), g3=(515, 148, 15.1, 552.6, 149.6),
    # nose
    n0=(532, 119.5, 17.05, 546.6, 121), n1=(531, 133, 16.75, 545, 134), n2=(535.7, 150, 17.85, 549, 150), n3=(540.4, 166, 19.4, 553.8, 168.6), n4=(541, 173, 18.9, 550.4, 173.6),
    a1=(524.5, 150, 15.8, 551, 157), a2=(525, 164.5, 16.5, 554.4, 164.5), w0=(525.5, 176, 17.0, 554.9, 173.2), w1=(534.4, 180.6, 17.0, 550.4, 180),
    # cheek planes
    K0=(471, 157, 12.0, 575, 160), K1=(500, 166, 14.8, 563, 164), K2=(500, 186, 14.6, 560.4, 185), K3=(482, 190, 12.5, 566, 190), K4=(492, 212, 12.9, 558.8, 212),
    F1=(455.5, 165, 10.3, 579, 165), F2=(457, 184, 9.7, 574.3, 185), F3=(466, 205, 10.0, 567.2, 208), F4=(489.8, 224.8, 12.5, 560, 222),
    # mouth
    m0=(513, 199.6, 15.7, 556.3, 200.4), m1=(524, 195.6, 16.7, 551.6, 196.4), m2=(533, 193, 17.4, 546.8, 193), m3=(525, 200.7, 16.4, 551.6, 200.8), m4=(533, 200.8, 17.05, 547, 200.8),
    l1=(519.5, 204, 16.2, 553.4, 203.4), l2=(529, 207.6, 16.9, 548.4, 207.8), c1=(531, 213.5, 16.2, 546.6, 213.6), c2=(513, 214, 15.0, 549.6, 214),
    G=(460, 210.4, 7.2, 556, 211),
    J=(516, 236, 15.4, 551.6, 235.4), U1=(515, 240.4, 13.2, 537, 241),
)
MID = dict(
    Cm=(536, 62, 16.7), Fm=(536, 92, 17.2), Gm=(538.6, 110, 17.5), Nm=(539.4, 120, 17.25), n1m=(538.6, 133.6, 17.1), n2m=(542.6, 150, 18.2), n3m=(547.4, 167.4, 19.75), n4m=(545.8, 173.4, 19.3),
    bm=(543, 182.8, 17.3), pm=(542.6, 189, 17.35), m2m=(541, 194.1, 17.35), m4m=(540, 201, 17.2), l2m=(538.8, 208, 17.15), c1m=(538.6, 213.6, 16.45), dm=(538.4, 224, 16.85), Jm=(534.5, 236, 15.85), Um=(526.5, 240.8, 13.4),
)
SIDE = dict(U2=(480, 228.6, 9.6), G2=(447.6, 183.6, 6.0))
HALF = {"u0", "u1", "u2", "s0", "g0", "w1", "a1"}  # partly hidden on the far side, so averaged with the mirror
# Vertices that share one painted plane; a pair on the midline counts for both halves.
# A leading * means the plane runs across the midline as one facet.
SHARED = [p.split() for p in (  # shading only: the painting barely separates these
    "g0 g1 g2 K0 K1 K2 K3 K4 c2 m0 J F4", "h4 h5 F1 F2 F3 F4 G K0 K3 K4 g0", "* w0 w1 bm pm",
)]
PLANES = [p.split() for p in (
    "* Cm h1 h2 f1 Fm b2 b3 b4 Gm", "h2 h3 b0 b1 b2", "h3 h4 s0 u0 b0 k0 g0", "u0 u1 s0 k0 k1 k2 b0 b7", "u1 u2 k2 k3 k4 b7 b6", "u2 u3 s1 k4 k5 k6 b6 b5", "u3 s1 n1 b5 n0",
    "* b4 b5 n0 Gm Nm n1 n1m", "g0 g1 g2 g3 k0 e0 e6 e7 e8 e9 e10 s0 s1",
    "g0 g1 K0 K1 g2", "g2 g3 s1 a1 a2 K1", "a2 K1 K2 w0 m0", "K0 K1 K2 K3", "h4 h5 F1 K0 g0", "F1 F2 K0 K3", "F2 F3 G K3", "G F3 F4 K4 K3", "K3 K2 K4 c2 m0", "K4 F4 J c2",
    "* c1 c2 J dm c1m Jm", "n1 n2 n3 a1 a2 s1", "* n1 n2 n3 n4 n1m n2m n3m n4m", "n3 n4 a2 w0", "w0 m0 m1 m2 m2m pm", "* m0 m1 m2 m3 m4 m2m m4m",
    "* m0 l1 l2 l2m m3 m4 m4m", "* l1 l2 l2m c1 c1m", "m0 l1 c1 c2", "* J Jm U1 Um", "J F4 U1 U2 G", "F2 G G2",
)]
LOOP = "Cm h1 h2 h3 h4 h5 F1 F2 G F4 J Jm dm c1m l2m m4m m2m pm bm n4m n3m n2m n1m Nm Gm Fm".split()
EYE = [f"e{i}" for i in range(11)]
BROW = "b0 b1 b2 b3 b4 b5 b6 b7".split()
LASH = "k0 k1 k2 k3 k4 k5 k6 e5 e4 e3 e2 e1 e0".split()
BREAKS = [b.split() for b in (
    "b0 b1 b2 b3 b4 b5 b6 b7 b0", "f1 b2", "f1 h1", "f1 Fm", "f1 b4", "h3 b0", "h2 b2",
    "b0 u0 u1 u2 u3 b5", "b7 u1", "b6 u2", "u0 s0 k0", "u3 s1 k6", "u3 n1 s1", "b5 n0 n1", "b4 n0", "n0 Nm", "n1 n1m",
    "k0 k1 k2 k3 k4 k5 k6", "k0 e0", "k6 e5", "u1 k2", "u2 k4", "s1 e6",
    "s0 g0 g1 g2 g3 s1", "g0 k0", "h4 s0", "h4 g0",
    "n1 n2 n3 n4", "n2 n2m", "n3 n3m", "n4 n4m", "s1 a1 a2 w0", "w0 n4", "w0 w1 bm", "w0 pm", "n3 a2", "w1 n4", "n3 w0",
    "g0 K0 K1 a2", "g2 K1", "K0 F1", "K0 K3 K4 J", "K1 K2 m0", "K2 w0", "K3 F2", "K4 F4", "K4 F3 G", "F3 K3", "F3 F2", "F3 F4", "K2 K3",
    "m0 m1 m2 m2m", "m0 m3 m4 m4m", "m0 l1 l2 l2m", "l2 c1 c1m", "l1 c1", "c1 c2 J", "m0 c2", "c2 K4", "m1 w0", "c1 dm", "h5 K0",
)]


def eyes(P, F):
    """Closed almond eyeballs just behind the lids. The dark iris runs up under the lash band, as painted."""
    for t, (cx, cy), half in (("", (504.2, 136.2), (1.05, 1.03)), ("'", (560.2, 137.0), (1.12, 1.05))):
        rim = np.array([F.v[F.key[k + t]] for k in EYE])
        c0 = rim.mean(0)
        plane = np.linalg.lstsq(np.c_[rim[:, :2], np.ones(len(rim))], rim[:, 2], rcond=None)[0]

        def surf(x, y, lift=0.0):
            q2 = ((x - c0[0]) / 2.4) ** 2 + ((y - c0[1]) / 1.6) ** 2
            return np.array([x, y, plane @ [x, y, 1] - 0.18 + 0.05 * max(0, 1 - q2) + lift])

        def disc(ring, lift, depth, mat):
            top = [P.add(surf(x, y, lift)) for x, y in ring]
            low = [P.add(surf(x, y, -depth)) for x, y in ring]
            P.fan(top, mat); P.strip(top, low, mat, True); P.fan(low, mat)

        out = c0[:2] + (rim[:, :2] - c0[:2]) * [1.10, 1.35]
        inner = c0[:2] + (rim[:, :2] - c0[:2]) * 0.55
        a = [P.add([*q, r_[2] - 0.40]) for q, r_ in zip(out, rim)]
        b = [P.add(surf(*q)) for q in inner]
        P.strip(a, b, "sclera", True); P.fan(b, "sclera")
        c = [P.add([*q, r_[2] - 0.95]) for q, r_ in zip(out, rim)]
        P.strip(a, c, "sclera", True); P.fan(c, "sclera")
        o = at_z(cx, cy, c0[2] - 0.1)[:2]
        ring = np.array([[np.cos(u), np.sin(u)] for u in np.radians(np.arange(15, 375, 30))])
        ring /= np.abs(ring).max(1, keepdims=True) ** 0.45  # slightly squared, like the painted iris
        disc(o + ring * half, 0.12, 0.1, "iris")


def flatten(keep=0.35, steps=60):
    """Slide points along their pixel rays until each painted plane is close to flat."""
    z0 = {n: q[2] for n, q in {**PAIR, **MID}.items()}
    z = dict(z0)
    for _ in range(steps):
        want = {n: [] for n in z}
        for p in PLANES:
            p = [n for n in p if n in z]
            q = np.array([at_z(*{**PAIR, **MID}[n][:2], z[n]) for n in p])
            for n, v in zip(p, q):
                if n in MID:
                    v[0] = 0
            c = q.mean(0)
            n_ = np.linalg.svd(q - c)[2][-1]
            if abs(n_[2]) < 0.25:
                continue
            for n, v in zip(p, q):
                want[n].append(v[2] - np.dot(v - c, n_) / n_[2])
        for n, w in want.items():
            if w:
                t = (np.sum(w) + keep * z0[n]) / (len(w) + keep)
                z[n] += 0.5 * (np.clip(t, z0[n] - 1.0, z0[n] + 1.0) - z[n])
    far = sorted(((abs(z[n] - z0[n]), n) for n in z), reverse=True)[:6]
    print("  flattened, largest moves (cm):", [(n, round(float(d), 2)) for d, n in far])
    return z


def face():
    P = Part("Head")
    pos, uv = {}, {}
    drift = []
    deep = flatten()
    for n, (px, py, _, fx, fy) in PAIR.items():
        z = deep[n]
        a, b = at_z(px, py, z), at_z(fx, fy, z)
        if n in HALF:
            b = (b + a * [-1, 1, 1]) / 2
        drift.append((abs(a[0] + b[0]), n))
        pos[n], pos[n + "'"], uv[n] = a, b, (px, py)
    print("  widest left/right drift (cm):", [(n, round(float(d), 2)) for d, n in sorted(drift)[::-1][:8]])
    for n, q in MID.items():
        pos[n] = at_z(q[0], q[1], deep[n]); uv[n] = q[:2]
    for n, q in SIDE.items():
        pos[n] = at_z(*q); pos[n + "'"] = pos[n] * [-1, 1, 1]
    # far temple: slide f1' along its sight line into the plane of its neighbours, so no edge shows at the hairline
    o, e, g = (pos[k] for k in ("h2'", "h1'", "b2'")); q = np.cross(e - o, g - o); fx, fy = PAIR["f1"][3:]; z = deep["f1"]
    ray = at_z(fx, fy, z + 1) - at_z(fx, fy, z); p0 = at_z(fx, fy, z); pos["f1'"] = p0 + ray * ((o - p0) @ q) / (ray @ q)
    print("  far temple point moved (cm)", round(float(np.linalg.norm(pos["f1'"] - p0)), 3))
    y = lambda py, z=3: mid(py, z)[1]
    # hidden wall behind the ear and the complete scalp under the hair
    for n, q in dict(
        X1=(-7.9, y(140), 5.0), X2=(-7.5, y(160), 2.5), X3=(-6.0, y(182), 1.0),
        sb1=(-3.6, 176.3, 11.2), sa1=(-3.6, 177.1, 5.0), sa2=(-3.7, 175.9, -0.8), sb3=(-3.8, 173.0, -5.0), sc3=(-4.3, 169.4, -7.4), sd3=(-4.4, 165.2, -7.8), se3=(-3.4, 161.6, -5.4),
        sc1=(-6.7, 173.0, 8.6), sc2=(-7.0, 172.2, 3.2), sc4=(-6.5, 171.0, -2.4), sd1=(-7.7, 168.2, 6.6), sd2=(-7.8, 167.4, 1.6), sd4=(-6.9, 165.8, -3.8), se4=(-5.2, 161.4, -2.0),
    ).items():
        pos[n] = np.array(q, float); pos[n + "'"] = pos[n] * [-1, 1, 1]
    for n, q in dict(sBm=(177.1, 11.6), sAm=(178.0, 5.4), sAn=(176.8, -1.0), sBn=(173.8, -6.0), sCn=(169.6, -8.6), sDn=(165.2, -9.0), sEn=(161.4, -6.2)).items():
        pos[n] = np.array([0, *q], float)
    tris = sheet(uv, LOOP, BREAKS, [EYE])
    poly = {k: [uv[n] for n in v] for k, v in dict(lash=LASH, brow=BROW, nostril="w0 n4 n4m bm w1".split(), lip="m0 m1 m2 m2m m4m m4 m3".split(), lip_low="m0 m3 m4 m4m l2m l2 l1".split()).items()}

    def mat(t):
        c = np.mean([uv[k] for k in t], 0)
        return next((k for k, p in poly.items() if inside(c, p)), "skin")

    single = set(MID) | {k for k in pos if k[0] == "s" and k[-1] in "mn"}
    for n, p in pos.items():
        P.add(p, n)
    for n in single:
        P.key[n + "'"] = P.key[n]
    for t in tris:
        P.face(t, mat(t)); P.face([k + "'" for k in t][::-1], mat(t))
    def plane(t):
        return next((i for i, p in enumerate(SHARED + PLANES) if all(k in p for k in t)), None)

    P.group = {}

    def tag(t, half):
        i = plane(t)
        if i is not None:
            if (SHARED + PLANES)[i][0] != "*" and set((SHARED + PLANES)[i]) <= {"J", "F4", "U1", "U2", "G", "G2", "F2"} and "F2" not in t:
                return
            P.group[frozenset(P.key[k + half] for k in t)] = f"{i}" if (SHARED + PLANES)[i][0] == "*" else f"{i}{half}"

    for t in tris:
        tag(t, ""); tag(t, "'")
    for t in ("", "'"):
        for f in (
            "Jm J U1 Um", "J F4 U2 U1", "F4 G U2", "F2 G2 G", "F2 F1 G2", "F1 h5 G2", "h5 h4 X1", "h5 X1 X2", "h5 X2 X3 G2",
            "Cm h1 sb1 sBm", "sBm sb1 sa1 sAm", "sAm sa1 sa2 sAn", "sAn sa2 sb3 sBn", "sBn sb3 sc3 sCn", "sCn sc3 sd3 sDn", "sDn sd3 se3 sEn",
            "h1 h2 sb1", "h2 sc1 sb1", "sb1 sc1 sc2 sa1", "sa1 sc2 sc4 sa2", "sa2 sc4 sb3", "sb3 sc4 sc3", "h2 h3 sc1", "h3 sd1 sc1", "sc1 sd1 sd2 sc2", "sc2 sd2 sd4 sc4", "sc4 sd4 sd3 sc3",
            "h3 h4 sd1", "h4 X1 sd1", "sd1 X1 sd2", "X1 X2 sd2", "sd2 X2 sd4", "X2 X3 se4 sd4", "sd4 se4 se3 sd3",
        ):
            P.face([k + t for k in f.split()], "skin")
    # neck from the jaw underside to a hidden skirt inside the tunic
    prev = {t: [k + t for k in "Um U1 U2 G G2 X3 se4 se3 sEn".split()] for t in ("", "'")}
    ang = np.radians([0, 22, 45, 68, 90, 112, 138, 160, 180])
    for i, (ys, rx, rz, zc) in enumerate((
        ((155.3, 155.4, 155.8, 156.4, 157.0, 157.4, 157.6, 157.8, 157.8), 5.3, 5.5, 3.0),
        ((149.2, 149.3, 149.6, 150.0, 150.4, 150.8, 151.4, 152.0, 152.2), 5.8, 6.0, 2.1),
    )):
        row = [np.array([-rx * np.sin(a), h, zc + rz * np.cos(a)]) for a, h in zip(ang, ys)]
        prev = ring(P, prev, row, f"N{i}")
    # throat and shoulder line, just under the traced neckline
    base = [at_z(*q) * [i > 0, 1, 1] for i, q in enumerate(((536, 351, 14.8), (506, 330, 12.7), (478, 324, 10.2), (448, 316, 6.2), (423, 302, 1.6), (404, 287.5, -2.0)))] + [(-7.6, 148.2, -4.0), (-4.6, 148.8, -5.2), (0, 149.2, -6.2)]
    far = [None] + [at_z(*q) for q in ((542.5, 332, 13.0), (554, 323, 11.6), (566, 314.5, 8.8), (573, 300, 4.4), (565, 290, 0.0))] + [None] * 3
    prev = ring(P, prev, [np.array(q) for q in base], "N2", far)
    low = [(0, 136, 11.5), (-2.6, 136.5, 10), (-5, 137, 8), (-7.5, 138, 5), (-9, 139, 2), (-9.5, 141, -1), (-8, 143, -4), (-4.5, 144, -6), (0, 144, -6.4)]
    prev = ring(P, prev, [np.array(q, float) for q in low], "N3")
    P.fan(prev[""] + prev["'"][-2:0:-1], "skin")
    K = lambda s: {P.key[k] for k in s}
    P.tags = [("neck", K(f"N{r}_{i}{t}" for r in (0, 1) for i in range(3) for t in ("", "'") if i or not t))]
    P.tags += [("under", {P.key[k + t] for k in "J Jm F4 G G2 U1 U2 Um".split() for t in ("", "'")}), ("throat", {P.key[k + t] for k in "G U1 U2 Um".split() for t in ("", "'")} | K(f"N0_{i}{t}" for i in range(1, 4) for t in ("", "'")) | K(["N0_0"]))]
    P.tags += [(f"neck{n}{t}", K(f"N{r}_{i}{t if i not in (0, 8) else ''}" for r in rs for i in range(a, b))) for t in ("", "'") for n, rs, a, b in (("s", (0, 1), 2, 6), ("c", (1, 2), 0, 4), ("d", (1, 2), 3, 7))]
    return P


def ring(P, prev, row, name, far=()):
    cur = {"": [], "'": []}
    for j, p in enumerate(row):
        a = P.add(p, f"{name}_{j}")
        b = a if j in (0, len(row) - 1) else P.add(far[j] if j < len(far) and far[j] is not None else p * [-1, 1, 1], f"{name}_{j}'")
        cur[""].append(a); cur["'"].append(b)
    for t in cur:
        P.strip(prev[t], cur[t], "skin")
    return cur


def ears():
    """Complete ear in its few painted facets; the top tucks under the hair."""
    P = Part("Ears")
    out = [(449, 163, -8.2), (446, 146, -8.0), (439, 138.5, -8.4), (427, 142, -8.9), (418.0, 146.5, -9.4), (416.8, 149, -9.8), (420, 164, -9.4), (433, 181, -8.6), (436.5, 183, -8.4), (447, 183.3, -7.9), (450, 172, -8.0)]
    pts = {f"o{i}": q for i, q in enumerate(out)}
    pts.update(i0=(421.5, 152.5, -9.75), i1=(440, 153.6, -8.95), i2=(442, 170.4, -8.6), c0=(436.6, 157.6, -8.75), t0=(436, 144.5, -8.75))
    loop = [f"o{i}" for i in range(11)]
    tris = sheet(pts, loop, [b.split() for b in ("o5 i0 i1 o0", "i0 i2 i1", "c0 i0", "c0 i1", "c0 i2", "t0 i1", "t0 i0", "i2 o7", "i2 o10", "i1 o10", "i0 o6")])
    for s in (1, -1):
        f = np.array([s, 1, 1])
        a = {n: P.add(at_x(*q) * f) for n, q in pts.items()}
        for t in tris:
            c = np.mean([pts[k][:2] for k in t], 0)
            P.face([a[k] for k in t], "skin")
        rim = [a[k] for k in loop]
        c0 = np.mean([P.v[i] for i in rim], 0)
        e = [P.add(c0 + (np.array(P.v[i]) - c0) * [1, 0.95, 0.95] + np.array([0.6 * s, 0, -0.1])) for i in rim]
        g = [P.add([-6.9 * s, c0[1] + (P.v[i][1] - c0[1]) * 0.7, c0[2] + (P.v[i][2] - c0[2]) * 0.7]) for i in rim]
        P.strip(rim, e, "skin", True); P.strip(e, g, "skin", True); P.fan(g, "skin")
    return P


# Swept-back cap. name: near px, near py, z, then the far pixel where the painting shows one.
CAP = dict(
    r1=(520, 70.4, 16.72, 555, 72.4), r2=(488, 94.4, 14.32, 570.2, 92), r3=(461, 122.4, 11.42, 576.8, 112), r4=(455, 143, 10.4, 575.6, 137), r5=(450, 160.4, 9.9, 578.2, 156.4),
    r6=(444, 151, 8.3, 582, 151), r7=(438.5, 141.5, 7.5, 584.5, 142), r8=(417.5, 149, 2.2), r9=(420, 164, 0.4), r10=(433, 181, 0.6), r11=(449, 186, 1.6), r12=(450.6, 203, -0.6),
    p1=(520, 59.6, 16.3, 553, 60.5), p2=(460, 88, 11.6, 580, 84), p3=(432, 118, 8.2, 592, 105), p4=(441, 134, 8.2, 587, 134),
    q1=(486, 40, 12.0, 545, 43.4), q2=(465, 55, 9.4, 563, 53), q3=(447, 75, 6.6, 578, 80),
    t1=(467, 33.6, 6.0), t2=(440, 51, -3.0), t3=(419, 66, -4.8), t4=(407, 103, -4.6), t5=(392, 130, -6.0), t6=(406, 163, -8.6), t7=(420, 184, -7.4),
)


def hair():
    """One closed swept shell with a parting, plus the low bun; both hide together."""
    P = Part("Hair")
    pos = {}
    deep = flatten()
    rim_z = {"r1": deep["h1"] + 0.12, "r2": deep["h2"] + 0.12, "r3": deep["h3"] + 0.15, "r4": deep["h4"] + 0.25}
    for n, q in CAP.items():
        q = (q[0], q[1], rim_z.get(n, q[2]), *q[3:])  # the hair edge lies just proud of the skin
        a = at_z(*q[:3])
        pos[n], pos[n + "'"] = a, at_z(q[3], q[4], q[2]) if len(q) > 3 else a * [-1, 1, 1]
    pos["r0"] = at_z(535, 62.4, deep["Cm"] + 0.15)
    pos["o1"], pos["o2"], pos["o3"] = at_z(536.6, 55.4, 16.8), at_z(523, 37.0, 13.6), at_z(508, 30.6, 11.0)
    top = 179.471
    pos["o3"][1] = top
    # far lip of the parting, slightly lower than the near lock
    pos["o1'"], pos["o2'"] = pos["o1"] + [0.35, -0.55, 0.0], pos["o2"] + [0.8, -0.35, 0.0]
    for n, q in dict(z1=(178.9, 2.0), z2=(176.6, -4.8), z3=(173.4, -8.8), z4=(169.2, -11.2), z5=(165.0, -12.8), z6=(161.0, -11.6), z7=(156.6, -6.4)).items():
        pos[n] = np.array([0, *q], float)
    one = {"r0", "o3"} | {f"z{i}" for i in range(1, 8)}
    for n, p in pos.items():
        P.add(p, n)
    for n in one:
        P.key[n + "'"] = P.key[n]
    quads = [f.split() for f in (
        "r0 r1 p1 o1", "r1 r2 p2 p1", "r2 r3 p3 p2", "r3 r4 p4 p3", "r4 r5 r6", "r4 r6 r7 p4", "p4 r7 p3", "p3 r7 r8 t5",
        "o1 p1 q1 o2", "p1 p2 q2 q1", "p2 q3 q2", "p2 p3 q3", "o2 q1 o3", "o3 q1 t1", "q1 q2 t1", "q2 t2 t1", "q2 q3 t3 t2", "q3 p3 t4 t3", "p3 t5 t4",
        "o3 t1 z1", "t1 t2 z2 z1", "t2 t3 z3 z2", "t3 t4 z4 z3", "t4 t5 z5 z4", "t5 t6 z6 z5", "t6 t7 z7 z6",
        "t5 r8 r9 t6", "t6 r9 r10 t7", "t7 r10 r11 r12", "t7 r12 z7",
    )]
    for t in ("", "'"):
        for f in quads:
            P.face([k + t for k in f], "hair")
    P.face(["r0", "o1", "o1'"], "hair"); P.face(["o1", "o2", "o2'", "o1'"], "hair"); P.face(["o2", "o3", "o2'"], "hair")
    # inner wall buried in the scalp
    rim = [f"r{i}" for i in range(13)] + ["z7"]
    for t in ("", "'"):
        for k in rim:
            if k in one and t:
                P.key[k + "'_"] = P.key[k + "_"]
                continue
            q = P.v[P.key[k + t]].copy()
            i = int(k[1:]) if k[0] == "r" else 13
            if i <= 2:
                q += np.array([-0.10 * q[0], -0.2, -1.7])
            elif i <= 6:
                q += np.array([-1.5 * np.sign(q[0]), 0.1, -1.0])
            else:
                q = np.array([q[0] * 0.70, q[1] + 0.9, 1.5 + (q[2] - 1.5) * 0.55])
            P.add(q, k + t + "_")
        for a, b in zip(rim, rim[1:]):
            P.face([a + t, b + t, b + t + "_", a + t + "_"], "hair")
        for f in ("r4 r5 r6", "r3 r4 r6 r7", "r2 r3 r7 r8"):
            P.face([k + t + "_" for k in f.split()], "hair")
    core = P.add([0, 168, 3.0])
    for t in ("", "'"):
        seq = ["r0", "r1", "r2", "r8", "r9", "r10", "r11", "r12", "z7"]
        for a, b in zip(seq, seq[1:]):
            P.face([a + t + "_", b + t + "_", core], "hair")
    bun(P)
    return P


def bun(P):
    """Closed knot. Rings run left silhouette, front, right, back as (px, py, z)."""
    rows = [
        [(400, 168, -14.5), (416, 172, -11.4), (426, 171, -11.8), (424, 165, -16), (410, 162.5, -18)],
        [(386, 178, -15.8), (418, 185, -10.6), (440, 183, -11.0), (446, 180, -15.5), (414, 175, -21.0)],
        [(375, 211, -16.6), (399, 214, -11.8), (432, 211, -9.8), (452, 211, -14.6), (414, 209, -22.6)],
        [(394, 246, -16.4), (410, 243, -12.4), (431, 233, -10.4), (447, 244, -14.8), (420, 243, -21.0)],
        [(410, 252.5, -16.0), (418, 252, -13.8), (430, 250, -12.6), (440, 252.5, -15.2), (424, 252.5, -18.8)],
    ]
    ids = P.loft([[at_z(x, y, z + 1.3) for x, y, z in r] for r in rows], "hair", caps=(True, False))
    c = P.add(at_z(424, 258.5, -14.1))
    for a, b in zip(ids[-1], ids[-1][1:] + ids[-1][:1]):
        P.face([a, b, c], "hair")


def parts():
    F = face()
    E = Part("Eyes")
    eyes(E, F)
    return [F, E, ears(), hair()]
