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
    # height, half width, front, back: the Drover's chest and waist sit forward of the bones
    o = lambda y, sx, f, b, **k: oval(n, y, sx, (f - b) / 2, (f - b) / 2, cz=(f + b) / 2, **k)
    rings = [
        o(101.8, 16.6, 18.4, -10.4, fold=0.2, tilt=-0.2),  # tucked tail covers the skirt's top edge
        o(104.4, 15.7, 18.1, -8.6, fold=0.3, tilt=-0.4),
        o(106.8, 13.9, 17.7, -6.3, tilt=-0.5),
        o(109.8, 13.8, 17.6, -5.7, fold=0.4, tilt=-0.4),
        o(114.6, 14.2, 17.7, -6.3, fold=0.45, tilt=-0.6, side=0.2),
        o(121.2, 14.4, 18.2, -6.9, fold=0.45, phase=1, tilt=0.4, side=-0.2),
        o(128.8, 15.0, 18.4, -8.4, fold=0.5, phase=2, side=0.8),
        o(135.5, 16.2, 17.2, -9.2, fold=0.2, phase=3),
        o(140.3, 17.0, 16.6, -9.2, tilt=-0.8),
        o(144.2, 15.8, 15.6, -8.9, cx=0.4, tilt=-2.2),
        o(146.9, 13.4, 14.4, -8.3, cx=0.8, tilt=-3.0),
        o(148.5, 12.0, 13.3, -7.6, cx=1.0, tilt=-3.2),  # collar covers the bare neck base on both sides
    ]
    m = ["tunic", "tunic", "belt"] + ["tunic"] * 8
    rings_to(P, rings, m, ("tunic_in", "tunic_in"))
    B = Part("Fit cinch")  # flat ties instead of the belt loop
    for s in (-1, 1):
        x = 1.2 * s
        r = [[(x - 1.0, 108.2, 17.0), (x + 1.0, 108.2, 17.0), (x + 1.0, 108.2, 18.1), (x - 1.0, 108.2, 18.1)],
             [(x * 1.3 - 0.9, 105.4, 17.6), (x * 1.3 + 0.9, 105.4, 17.6), (x * 1.3 + 0.9, 105.6, 18.6), (x * 1.3 - 0.9, 105.6, 18.6)],
             [(x * 1.9 - 0.9, 102.8 + s * 0.8, 18.1), (x * 1.9 + 0.9, 103.0 + s * 0.8, 18.1), (x * 1.9 + 0.9, 103.0 + s * 0.8, 18.8), (x * 1.9 - 0.9, 102.8 + s * 0.8, 18.8)]]
        rings_to(B, [[np.array(p, float) for p in q] for q in r], "belt", ("belt", "belt"))
    return [P, B]


def sleeves():
    P = Part("Fit sleeves")
    n = 10
    # height, centre x, centre z, half width, half depth, turn of the ring from level (90 faces the torso), fold
    prof = [(138.6, 12.4, 0.2, 4.2, 5.6, 84, 0), (138.8, 16.6, 0.0, 5.3, 5.9, 70, 0), (137.8, 20.0, -0.2, 5.7, 6.0, 44, 0.2), (133.2, 22.2, -0.3, 5.3, 5.7, 24, 0.25), (127.4, 23.5, -0.3, 4.6, 5.1, 14, 0.25),
            (122.4, 24.5, -0.2, 4.7, 4.9, 6, 0.2), (118.6, 25.3, -0.1, 4.6, 4.6, 12, 0.2), (115.8, 26.0, -0.1, 4.8, 4.7, 10, 0.15), (111.0, 27.2, 0.1, 5.1, 4.8, 10, 0.05), (108.8, 27.6, 0.4, 5.25, 4.9, 10, 0)]
    for s in (-1, 1):
        rings = []
        for k, (y, x, z, w, d, turn, g) in enumerate(prof):
            c, u = np.cos(np.radians(turn)), np.sin(np.radians(turn))
            r = oval(n, 0, w, d, d, fold=g, phase=k % 2)
            rings.append([np.array([x + p[0] * c, y + p[0] * u, z + p[2]]) * [s, 1, 1] for p in r])
        rings_to(P, rings, "tunic", ("tunic", "tunic_in"))
    return P


def skirt():
    P = Part("Fit skirt")
    # squarer than an oval: the hem has to go round the loose trousers' tops as well as the fitted ones
    o = lambda y, sx, f, b, **k: oval(16, y, sx, (f - b) / 2, (f - b) / 2, cz=(f + b) / 2, square=0.84, **k)
    rings = [
        o(118.0, 11.6, 16.0, -3.9), o(110.0, 12.4, 16.4, -4.6, tilt=-0.4), o(107.0, 12.8, 16.8, -5.0, tilt=-0.4),   # runs up inside either tunic
        o(103.6, 13.8, 17.0, -7.6, tilt=-0.4),
        o(100.6, 16.0, 17.6, -10.0, fold=0.2, tilt=-0.4),
        o(96.0, 19.4, 17.4, -12.0, fold=0.5),
        o(91.6, 21.6, 16.6, -12.8, fold=0.5, phase=1, tilt=0.4),
        o(84.5, 23.2, 15.4, -13.0, fold=0.7, phase=1, tilt=0.8),
        o(80.0, 23.0, 14.4, -12.2, fold=0.5, phase=2, tilt=1.0),
    ]
    rings_to(P, rings, "tunic", ("tunic_in", "tunic_in"))
    return P


def tucked():
    """Tunic tail stuffed inside trousers: narrow enough for any waistband, closed between the legs."""
    P = Part("Tucked skirt")
    o = lambda y, sx, f, b, **k: oval(12, y, sx, (f - b) / 2, (f - b) / 2, cz=(f + b) / 2, **k)
    rings_to(P, [o(118.0, 11.6, 16.0, -3.9), o(110.0, 12.4, 16.4, -4.6, tilt=-0.4), o(107.0, 12.8, 16.8, -5.0, tilt=-0.4), o(103.6, 13.8, 17.0, -7.6, tilt=-0.4), o(98.0, 15.4, 16.2, -10.0, fold=0.4), o(90.0, 16.2, 12.8, -10.4, fold=0.4, phase=1), o(82.0, 14.0, 9.4, -8.8), o(78.5, 8.6, 6.4, -6.2)], "tunic", ("tunic_in", "tunic"))
    return P


# height, centre x, centre z, half width, front, back
LEG = [
    (91.0, 11.2, 0.6, 7.6, 7.6, 8.2), (79.0, 12.2, 0.8, 7.6, 7.6, 8.0), (68.0, 13.2, 0.4, 7.2, 7.2, 7.6), (59.0, 13.9, -0.4, 6.4, 6.2, 7.2),
    (52.5, 14.4, -1.2, 5.8, 5.4, 6.6), (47.0, 14.7, -1.6, 5.8, 5.6, 6.4), (41.0, 14.9, -2.0, 5.6, 5.4, 6.0), (36.6, 15.1, -2.5, 5.4, 5.0, 5.7),
    (32.0, 15.4, -2.9, 5.0, 4.6, 5.3), (27.0, 15.6, -3.3, 4.5, 4.1, 4.8), (22.5, 15.8, -3.7, 3.9, 3.6, 4.0), (18.0, 16.0, -4.3, 3.5, 3.4, 3.6), (13.0, 16.2, -4.9, 3.2, 3.2, 3.4),
]


def legs():
    P = Part("Fit legs")
    n = 10
    for s in (-1, 1):
        rings = []
        for k, (y, x, z, w, f, b) in enumerate(LEG):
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
    """Give the strip below the forearm's last visible ring to the hands region and close the forearm there."""
    a = np.where(b.part == "Arms")[0]
    assert len(a) == 84  # per arm five rings of eight, then the two cap centres after both lofts
    slot = {}
    for s, first in enumerate((0, 42)):
        for r in range(5):
            for i in range(8):
                slot[a[first + 8 * r + i]] = r
        slot[a[first + 40]], slot[a[first + 41]] = 0, 4
    ring = np.array([slot.get(i, -1) for i in range(len(b.v))])
    low = (b.fpart == "Arms") & (ring[b.f] >= 3).all(1)
    b.fpart = b.fpart.astype("<U12"); b.part = b.part.astype("<U12"); b.fpart[low] = "Wrist"
    src = np.where(low)[0][0]
    for first in (0, 42):
        r = a[first + 24 : first + 32]; c = b.v[r].mean(0); n = len(b.v)
        up = b.v[a[first + 16 : first + 24]].mean(0) - c; up /= np.linalg.norm(up)
        near = r[np.argmin(np.linalg.norm(b.v[r] - c, axis=1))]
        b.v = np.r_[b.v, [c]]; b.part = np.r_[b.part, ["Arms"]]; b.j = np.r_[b.j, b.j[[near]]]; b.w = np.r_[b.w, b.w[[near]]]
        f = np.array([[r[i], r[(i + 1) % 8], n] for i in range(8)])
        q = np.cross(b.v[f[:, 1]] - b.v[f[:, 0]], b.v[f[:, 2]] - b.v[f[:, 0]])
        if (q @ up).sum() > 0:
            f, q = f[:, ::-1], -q
        b.f = np.r_[b.f, f]; b.mat = np.r_[b.mat, ["skin"] * 8]; b.fpart = np.r_[b.fpart, ["Wrist cap"] * 8]; b.nrm = np.r_[b.nrm, q / np.linalg.norm(q, axis=1, keepdims=True)]
        b.base = np.r_[b.base, np.repeat(b.base[[src]], 8, 0)]; b.tint = np.r_[b.tint, np.ones(8)]; b.given = np.r_[b.given, [""] * 8]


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
        half, fr = sk * mix(-11, 11, x * s), mix(-11, 6, z)
        W["Apron" + t][cloth] = (half * fr)[cloth]; W["Skirt" + t][cloth] = (half * (1 - fr))[cloth]
    arm = part == "Fit sleeves"
    ax = abs(x)
    up = mix(13.5, 21.5, ax + np.clip(139 - y, 0, 20) * 0.5) * arm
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
