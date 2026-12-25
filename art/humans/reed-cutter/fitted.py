"""Close-fitting clothes: gathered tunic, tied skirt, wrapped trousers. Centimetres, glTF axes.

Every shape is a loft of measured rings, closed at both ends, and overlaps its neighbours in both
the loose and the fitted version so any mix of regions stays shut.
"""
import numpy as np

from kit import Part

TAU = 2 * np.pi
PULL = (1.0, -0.9, 0.5, -0.2, 0.9, -1.0, 0.2, -0.5)  # uneven gathers


def rings_to(P, rings, mat, caps=(None, None)):
    """Loft rings (bottom to top or top to bottom); caps name a material per end."""
    mats = mat if isinstance(mat, list) else [mat] * (len(rings) - 1)
    ids = [[P.add(p) for p in r] for r in rings]
    for k, (a, b) in enumerate(zip(ids, ids[1:])):
        P.strip(a, b, mats[k], True)
    for r, m in ((ids[0], caps[0]), (ids[-1], caps[1])):
        if m:
            P.fan(r, m)
    return ids


def oval(n, y, sx, front, back, cx=0.0, cz=0.0, fold=0.0, phase=0, tilt=0.0, side=0.0, point=0.0, square=1.0):
    """Ring from the front round to character left. fold pushes alternate points out; tilt lifts the front, side the left."""
    out = []
    for i in range(n):
        a = TAU * i / n
        s, c = np.sin(a), np.cos(a)
        x, z = sx * np.sign(s) * abs(s) ** square, (front if c > 0 else back) * np.sign(c) * abs(c) ** square
        r = np.hypot(x, z)
        g = fold * PULL[(i + phase) % len(PULL)] * (0.45 + 0.55 * abs(c))  # flatter at the sides, where plates sit closest
        x, z = x * (1 + g / r), z * (1 + g / r)
        if point and i in (1, n - 1):
            x, z = x * (1 - point), z * (1 - point)
        out.append(np.array([cx + x, y + tilt * c + side * s, cz + z]))
    return out


def torso():
    P = Part("Fit torso")
    n = 16
    o = lambda y, sx, f, b, **k: oval(n, y, sx, f, b, **k)
    rings = [
        o(110.0, 14.4, 14.0, 8.6),  # closes over the skirt's top edge
        o(111.2, 13.0, 13.8, 8.0),
        o(115.6, 12.7, 13.6, 7.8),
        o(116.3, 12.5, 12.9, 7.4, fold=0.2),
        o(120.4, 12.7, 13.8, 7.4, fold=0.5, side=0.4),
        o(126.4, 13.7, 16.2, 7.9, fold=0.5, phase=1, side=-0.5),
        o(131.4, 14.8, 16.5, 8.5, fold=0.3, phase=2, side=0.4),
        o(136.6, 16.0, 15.1, 8.9, fold=0.15, phase=3),
        o(141.4, 16.7, 13.1, 8.9),
        o(144.8, 15.4, 11.6, 8.7, tilt=-0.6),
        o(147.6, 12.0, 10.7, 8.5, tilt=-1.2),
        o(149.8, 9.7, 10.1, 7.9, tilt=-2.0),
    ]
    m = ["tunic", "belt"] + ["tunic"] * 9
    rings_to(P, rings, m, ("tunic_in", "tunic_in"))
    B = Part("Fit cinch")  # flat ties instead of the belt loop
    for s in (-1, 1):
        x = 1.0 * s
        r = [[(x - 0.8, 113.8, 13.0), (x + 0.8, 113.8, 13.0), (x + 0.8, 113.8, 14.15), (x - 0.8, 113.8, 14.15)],
             [(x * 1.3 - 0.75, 110.4, 13.5), (x * 1.3 + 0.75, 110.4, 13.5), (x * 1.3 + 0.75, 110.5, 14.45), (x * 1.3 - 0.75, 110.5, 14.45)],
             [(x * 1.9 - 0.75, 106.4 + s * 0.7, 13.5), (x * 1.9 + 0.75, 106.6 + s * 0.7, 13.5), (x * 1.9 + 0.75, 106.6 + s * 0.7, 14.1), (x * 1.9 - 0.75, 106.4 + s * 0.7, 14.1)]]
        rings_to(B, [[np.array(p, float) for p in q] for q in r], "belt", ("belt", "belt"))
    return [P, B]


# height, centre x left and right, half width, half depth, turn of the ring from level (90 faces the torso), fold
SLEEVE = [(137.8, 12.6, 12.4, 3.8, 4.4, 84, 0), (138.7, 15.6, 15.4, 4.4, 4.9, 62, 0), (137.0, 17.9, 17.8, 4.4, 4.9, 38, 0.1), (132.6, 18.6, 18.6, 4.2, 4.7, 20, 0.2), (126.8, 19.2, 19.5, 4.1, 4.6, 10, 0.25),
          (121.2, 20.1, 20.8, 4.2, 4.7, 2, 0.2), (116.2, 21.1, 22.3, 4.6, 5.0, 0, 0.15), (111.6, 22.0, 23.7, 5.0, 5.2, -3, 0.1), (108.4, 22.2, 24.0, 5.0, 5.2, -3, 0)]


def sleeves():
    P = Part("Fit sleeves")
    for s in (-1, 1):
        rings = []
        for k, (y, xl, xr, w, d, turn, g) in enumerate(SLEEVE):
            c, u = np.cos(np.radians(turn)), np.sin(np.radians(turn))
            r = oval(10, 0, w, d, d, fold=g, phase=k % 2)
            rings.append([np.array([((xl if s > 0 else xr) + p[0] * c) * s, y + p[0] * u, p[2] + (-0.9 if s > 0 else 0.7)]) for p in r])
        rings_to(P, rings, "tunic", ("tunic", "tunic_in"))
    return P


def skirt():
    P = Part("Fit skirt")
    # squarer than an oval: the hem has to go round the loose trousers' tops as well as the fitted ones
    o = lambda y, sx, f, b, **k: oval(16, y, sx, f, b, square=0.84, **k)
    rings = [
        o(113.0, 11.3, 12.0, 6.3),
        o(110.8, 12.3, 12.8, 7.2),
        o(105.0, 15.0, 13.4, 9.6, fold=0.3),
        o(98.0, 16.9, 13.2, 11.2, fold=0.5),
        o(91.0, 18.0, 12.4, 11.4, fold=0.5, phase=1, tilt=0.4),
        o(85.0, 18.7, 11.8, 11.4, fold=0.5, phase=1, tilt=0.6),
        o(80.0, 18.6, 11.0, 11.0, fold=0.4, phase=2, tilt=0.8),
    ]
    rings_to(P, rings, "tunic", ("tunic_in", "tunic_in"))
    return P


def tucked():
    """Tunic tail stuffed inside trousers: narrow enough for any waistband, closed between the legs."""
    P = Part("Tucked skirt")
    o = lambda y, sx, f, b, **k: oval(12, y, sx, f, b, **k)
    rings_to(P, [o(113.0, 11.3, 12.0, 6.3), o(108.0, 12.4, 12.4, 7.8, fold=0.2), o(100.0, 13.6, 11.8, 9.8, fold=0.4), o(91.0, 14.4, 10.6, 10.4, fold=0.4, phase=1), o(83.0, 12.4, 8.2, 9.2), o(79.0, 7.4, 5.4, 6.6)], "tunic", ("tunic_in", "tunic"))
    return P


# height, centre x and z of the left leg, of the right leg, half width, front, back; she stands with uneven legs
LEG = [
    (91.0, 8.4, -0.2, 8.1, -0.3, 7.0, 7.2, 7.6), (79.0, 9.2, -0.3, 8.7, -0.7, 6.8, 7.0, 7.4), (68.0, 10.1, -0.9, 9.2, -1.5, 6.3, 6.4, 7.0), (59.0, 10.9, -1.7, 9.6, -2.5, 5.6, 5.2, 6.4),
    (52.5, 11.4, -2.3, 9.9, -3.2, 4.9, 4.5, 5.7), (47.0, 11.7, -2.8, 10.2, -3.9, 4.8, 4.8, 5.4), (41.0, 12.1, -3.8, 10.4, -5.2, 4.6, 4.5, 5.0), (36.6, 12.5, -4.9, 10.6, -6.5, 4.5, 4.2, 4.9),
    (32.0, 12.9, -6.1, 10.7, -7.8, 4.3, 4.1, 4.7), (27.0, 13.3, -7.2, 10.8, -9.2, 4.0, 3.8, 4.3), (22.5, 13.7, -7.9, 10.85, -10.3, 3.5, 3.4, 3.8), (18.0, 13.95, -8.5, 10.85, -11.2, 3.3, 3.3, 3.0), (13.0, 14.1, -9.1, 10.85, -11.9, 3.0, 3.1, 2.6),
]


def legs():
    P = Part("Fit legs")
    n = 10
    for s in (-1, 1):
        rings = []
        for k, (y, xl, zl, xr, zr, w, f, b) in enumerate(LEG):
            x, z = (xl, zl) if s > 0 else (xr, zr)
            wrap = y < 45
            r = oval(n, y, w, f, b, cx=x, cz=z, fold=0.0 if wrap else 0.35 * (52 < y < 80), phase=k % 2, side=(1.0 if k % 2 else -1.0) * (1.1 if wrap and y > 12 else 0.6 * (45 < y < 80)), point=0.06)
            rings.append([p * [s, 1, 1] for p in r])
            if wrap and y > 14:  # each turn of the wrap overlaps the one below
                r = [np.array([x + (p[0] - x) * 0.92, p[1] - 0.5, z + (p[2] - z) * 0.92]) for p in r]
                rings.append([p * [s, 1, 1] for p in r])
        rings_to(P, rings, "breeches", ("breeches", "breeches"))
    return P


def gather(v, f, own):
    """Tone per polygon from how far its corners sit in or out of their neighbours."""
    near = [set() for _ in v]
    for t in f:
        for a in t:
            near[a].update(t)
    mean = np.array([v[list(k)].mean(0) if k else p for k, p in zip(near, v)])
    out = np.zeros((len(v), 3)); raw = np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]])
    for k in range(3):
        np.add.at(out, f[:, k], raw)
    out /= np.linalg.norm(out, axis=1, keepdims=True) + 1e-9
    h = ((v - mean) * out).sum(1)
    h = h[f].mean(1)
    s, c = np.zeros(own.max() + 1), np.zeros(own.max() + 1)
    np.add.at(s, own, h); np.add.at(c, own, 1)
    h = (s / np.maximum(c, 1))[own]
    return np.clip(1 + 0.11 * (h - np.median(h)), 0.90, 1.04)


REGION = {"Fit torso": "torso", "Fit cinch": "torso", "Fit sleeves": "torso", "Fit skirt": "skirt", "Fit legs": "legs"}
THIRD = {"Tucked skirt": ("skirt", "tucked")}


def build():
    """Triangulated, outward-facing arrays: vertices, faces, material, part, painted-plane normals, tone."""
    V, F, M, N, Q, T, n = [], [], [], [], [], [], 0
    for p in [*torso(), sleeves(), skirt(), legs(), tucked()]:
        v = np.array(p.v)
        poly = {}
        for i, f in enumerate(p.f):
            for k in f:
                poly.setdefault(k, set()).add(i)
        polys = [set(f) for f in p.f]
        p.triangulate(); p.orient()
        assert p.open == p.bad == 0, (p.name, p.open, p.bad)
        f = np.array(p.f)
        own = np.array([next(i for i in poly[t[0]] if set(t) <= polys[i]) for t in p.f])
        raw = np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]])
        s = np.zeros((len(polys), 3)); np.add.at(s, own, raw)
        nrm = (s / np.linalg.norm(s, axis=1, keepdims=True))[own]
        flat = raw / np.linalg.norm(raw, axis=1, keepdims=True)
        bent = (nrm * flat).sum(1) < 0.94
        nrm[bent] = flat[bent]
        V.append(v); F.append(f + n); M += p.m; N += [p.name] * len(f); Q.append(nrm); n += len(v)
        T.append(gather(v, f, own))  # hollows between gathers are a shade darker, crests a shade lighter
        print(f"{p.name:12} verts {len(v):4} tris {len(f):4} shells {p.shell.max() + 1}")
    return np.concatenate(V), np.concatenate(F), np.array(M), np.array(N), np.concatenate(Q), np.concatenate(T)


def wrist(b):
    """Give the hand below the wrist ring to the hands region and close the forearm behind it."""
    a = np.where(b.part == "Arms")[0]
    assert len(a) == 148
    k = np.full(len(b.v), -1); k[a] = np.arange(148) % 74
    ring = np.where(k == 73, 8, np.where(k == 72, 0, k // 8)); ring[k < 0] = -1
    low = (b.fpart == "Arms") & (ring[b.f] >= 5).all(1)
    b.fpart = b.fpart.astype("<U12"); b.part = b.part.astype("<U12"); b.fpart[low] = "Wrist"
    src = np.where(low)[0][0]
    for s in (0, 1):
        r = a[s * 74 + 40 : s * 74 + 48]; c = b.v[r].mean(0); n = len(b.v)
        up = b.v[a[s * 74 + 32 : s * 74 + 40]].mean(0) - c; up /= np.linalg.norm(up)
        near = r[np.argmin(np.linalg.norm(b.v[r] - c, axis=1))]
        b.v = np.r_[b.v, [c]]; b.part = np.r_[b.part, ["Arms"]]; b.j = np.r_[b.j, b.j[[near]]]; b.w = np.r_[b.w, b.w[[near]]]
        f = np.array([[r[i], r[(i + 1) % 8], n] for i in range(8)])
        q = np.cross(b.v[f[:, 1]] - b.v[f[:, 0]], b.v[f[:, 2]] - b.v[f[:, 0]])
        if (q @ up).sum() > 0:
            f, q = f[:, ::-1], -q
        b.f = np.r_[b.f, f]; b.mat = np.r_[b.mat, ["skin"] * 8]; b.fpart = np.r_[b.fpart, ["Wrist cap"] * 8]; b.nrm = np.r_[b.nrm, q / np.linalg.norm(q, axis=1, keepdims=True)]
        b.base = np.r_[b.base, np.repeat(b.base[[src]], 8, 0)]; b.tint = np.r_[b.tint, np.ones(8)]


def weights(b, v, part):
    """Skin weights on the same height fields rig.py uses for the loose clothes."""
    from rig import mix

    x, y, z = v.T
    side = np.where(x >= 0, 1, -1)
    W = {k: np.zeros(len(v)) for k in b.joints}
    tag = {-1: ".R", 1: ".L"}
    leg = np.isin(part, ["Fit legs"])
    a, f, w = mix(57, 35, y), mix(17, 7, y), mix(89, 76, y)
    for s, t in tag.items():
        q = leg & (side == s)
        W["Thigh" + t][q] = ((1 - a) * w)[q]; W["Shin" + t][q] = (a - f)[q]; W["Foot" + t][q] = f[q]
        W["Hips"][q] = ((1 - a) * (1 - w))[q]
    cloth = np.isin(part, ["Fit torso", "Fit cinch", "Fit skirt", "Tucked skirt"])
    sk = mix(102, 77, y); spin, chest = mix(91, 111, y), mix(111, 124, y)
    W["Hips"][cloth] = ((1 - spin) * (1 - sk))[cloth]; W["Spine"][cloth] = ((1 - sk) * spin * (1 - chest))[cloth]; W["Chest"][cloth] = ((1 - sk) * chest)[cloth]
    for s, t in tag.items():
        half, fr = sk * mix(-11, 11, x * s), mix(-11, 6, z)
        W["Apron" + t][cloth] = (half * fr)[cloth]; W["Skirt" + t][cloth] = (half * (1 - fr))[cloth]
    arm = part == "Fit sleeves"
    ax = abs(x)
    up = mix(11.0, 18.5, ax + np.clip(139 - y, 0, 20) * 0.5) * arm
    fore = mix(118, 104, y)
    W["Chest"][arm] = (1 - up)[arm]
    for s, t in tag.items():
        q = up * (side == s)
        W["UpperArm" + t] += q * (1 - fore); W["Forearm" + t] += q * fore
    w = np.stack([W[k] for k in b.joints], 1)
    assert np.allclose(w.sum(1), 1)
    i = np.argsort(-w, axis=1, kind="stable")[:, :4]
    w = np.take_along_axis(w, i, 1); w[w < 0.004] = 0; w /= w.sum(1, keepdims=True); i[w == 0] = 0
    return i.astype("<u2"), w.astype("<f4")
