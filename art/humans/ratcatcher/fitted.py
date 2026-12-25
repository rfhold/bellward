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
    # the lower rings follow the loose skirt, which sits 1 to 2 cm forward and to character left
    rings = [
        o(103.2, 14.7, 14.8, 12.0, cx=1.0, fold=0.1),  # closes over the skirt's top edge
        o(105.2, 13.8, 14.3, 11.2, cx=0.9),
        o(106.8, 12.8, 13.9, 10.4, cx=0.8),
        o(110.9, 12.3, 13.6, 9.4, cx=0.5, fold=0.2),
        o(115.4, 12.5, 13.6, 8.9, cx=0.3, fold=0.5, side=0.4),
        o(122.0, 13.2, 13.9, 8.7, fold=0.5, phase=1, side=-0.5),
        o(129.4, 14.4, 13.8, 8.8, fold=0.3, phase=2, side=0.4),
        o(136.8, 15.5, 13.0, 9.1, fold=0.15, phase=3),
        o(143.0, 15.4, 11.8, 9.1),
        o(147.4, 13.2, 10.6, 8.7),
        o(150.2, 10.9, 9.5, 8.2, tilt=-0.6),
        o(151.9, 8.9, 8.6, 7.2, tilt=-1.0),
    ]
    m = ["tunic", "tunic", "belt"] + ["tunic"] * 8
    rings_to(P, rings, m, ("tunic_in", "tunic_in"))
    B = Part("Fit cinch")  # flat ties instead of the buckle
    for s in (-1, 1):
        x = 1.0 * s
        r = [[(x - 0.8, 109.0, 13.2), (x + 0.8, 109.0, 13.2), (x + 0.8, 109.0, 14.4), (x - 0.8, 109.0, 14.4)],
             [(x * 1.3 - 0.75, 105.4, 13.9), (x * 1.3 + 0.75, 105.4, 13.9), (x * 1.3 + 0.75, 105.5, 14.95), (x * 1.3 - 0.75, 105.5, 14.95)],
             [(x * 1.9 - 0.75, 101.2 + s * 0.7, 14.2), (x * 1.9 + 0.75, 101.4 + s * 0.7, 14.2), (x * 1.9 + 0.75, 101.4 + s * 0.7, 14.9), (x * 1.9 - 0.75, 101.2 + s * 0.7, 14.9)]]
        rings_to(B, [[np.array(p, float) for p in q] for q in r], "belt", ("belt", "belt"))
    return [P, B]


# height, centre x left and right, centre z left and right, half width, half depth, turn of the ring from level (90 faces the torso), fold
SLEEVE = [(141.0, 12.4, 12.2, -1.8, -1.8, 3.6, 4.6, 84, 0), (141.3, 15.8, 15.6, -2.0, -2.0, 4.2, 4.9, 66, 0), (139.6, 18.3, 18.1, -2.3, -2.2, 4.3, 4.9, 40, 0.1), (135.6, 19.6, 19.4, -2.7, -2.5, 4.4, 5.0, 20, 0.2), (129.4, 20.4, 20.2, -3.0, -2.8, 4.3, 4.9, 10, 0.25),
          (123.2, 21.4, 21.1, -3.4, -3.1, 4.4, 5.0, 2, 0.2), (117.6, 22.6, 22.0, -3.8, -3.4, 4.6, 5.1, 0, 0.15), (112.8, 23.4, 22.6, -4.1, -3.6, 4.7, 5.2, -3, 0.1), (109.0, 23.7, 23.0, -4.2, -3.6, 4.6, 5.1, -3, 0)]


def sleeves():
    P = Part("Fit sleeves")
    for s in (-1, 1):
        rings = []
        for k, (y, xl, xr, zl, zr, w, d, turn, g) in enumerate(SLEEVE):
            c, u = np.cos(np.radians(turn)), np.sin(np.radians(turn))
            r = oval(10, 0, w, d, d, fold=g, phase=k % 2)
            rings.append([np.array([((xl if s > 0 else xr) + p[0] * c) * s, y + p[0] * u, p[2] + (zl if s > 0 else zr)]) for p in r])
        rings_to(P, rings, "tunic", ("tunic", "tunic_in"))
    return P


def skirt():
    P = Part("Fit skirt")
    # squarer than an oval: the hem has to go round the loose trousers' tops as well as the fitted ones
    o = lambda y, sx, f, b, **k: oval(16, y, sx, f, b, square=0.84, **k)
    rings = [
        o(108.6, 11.2, 12.2, 8.8, cx=0.6),
        o(106.0, 12.4, 13.0, 10.0, cx=0.8),
        o(102.6, 14.0, 13.6, 11.2, cx=0.9, fold=0.2),
        o(97.0, 16.4, 13.4, 12.6, cx=0.8, fold=0.5),
        o(91.0, 17.8, 12.8, 13.0, cx=0.6, fold=0.5, phase=1, tilt=0.4),
        o(85.0, 18.6, 12.2, 13.2, cx=0.4, fold=0.5, phase=1, tilt=0.6),
        o(80.0, 18.6, 11.4, 12.8, cx=0.3, fold=0.4, phase=2, tilt=0.8),
    ]
    rings_to(P, rings, "tunic", ("tunic_in", "tunic_in"))
    return P


def tucked():
    """Tunic tail stuffed inside trousers: narrow enough for any waistband, closed between the legs."""
    P = Part("Tucked skirt")
    o = lambda y, sx, f, b, **k: oval(12, y, sx, f, b, **k)
    rings_to(P, [o(108.6, 11.2, 12.2, 8.8, cx=0.6), o(104.0, 12.6, 12.4, 9.8, cx=0.6, fold=0.2), o(98.0, 13.6, 11.8, 10.6, cx=0.3, fold=0.4), o(91.0, 14.2, 10.6, 10.8, fold=0.4, phase=1), o(83.0, 12.4, 8.2, 9.6), o(79.0, 7.4, 5.4, 6.8)], "tunic", ("tunic_in", "tunic"))
    return P


# height, centre x and z of the left leg, of the right leg, half width, front, back; one leg stands slightly forward
LEG = [
    (91.0, 8.4, -0.8, 8.0, -0.6, 7.0, 7.2, 7.8), (79.0, 9.6, -1.5, 8.7, -1.4, 6.8, 7.0, 7.6), (68.0, 10.6, -2.4, 9.2, -2.4, 6.3, 6.4, 7.0), (59.0, 11.7, -3.6, 10.0, -3.8, 5.6, 5.2, 6.4),
    (52.5, 12.3, -4.8, 10.6, -5.0, 5.0, 4.6, 5.7), (47.0, 12.7, -5.6, 11.2, -6.0, 4.8, 4.8, 5.3), (41.0, 13.0, -6.6, 11.7, -7.1, 4.6, 4.5, 5.0), (36.6, 13.2, -7.4, 12.1, -7.8, 4.4, 4.2, 4.8),
    (32.0, 13.3, -8.2, 12.3, -8.5, 4.2, 4.0, 4.6), (27.0, 13.4, -8.8, 12.5, -9.0, 3.8, 3.7, 4.2), (22.5, 13.4, -9.0, 12.7, -9.3, 3.4, 3.4, 3.7), (18.0, 13.3, -9.1, 12.9, -9.2, 3.1, 3.2, 3.4), (13.0, 13.2, -8.9, 13.1, -9.0, 3.0, 3.2, 3.2),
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
        b.base = np.r_[b.base, np.repeat(b.base[[src]], 8, 0)]; b.tint = np.r_[b.tint, np.repeat(b.tint[[src]], 8, 0)]; b.reg = np.r_[b.reg, np.full(8, "", b.reg.dtype)]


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
    sk = mix(102, 77, y); spin, chest = mix(91, 111, y), mix(110, 124, y)
    W["Hips"][cloth] = ((1 - spin) * (1 - sk))[cloth]; W["Spine"][cloth] = ((1 - sk) * spin * (1 - chest))[cloth]; W["Chest"][cloth] = ((1 - sk) * chest)[cloth]
    for s, t in tag.items():
        half, fr = sk * mix(-8, 8, x * s), mix(-8, 7, z)
        W["Apron" + t][cloth] = (half * fr)[cloth]; W["Skirt" + t][cloth] = (half * (1 - fr))[cloth]
    arm = part == "Fit sleeves"
    ax = abs(x)
    up = mix(11.4, 18.9, ax + np.clip(142.5 - y, 0, 20) * 0.5) * arm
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
