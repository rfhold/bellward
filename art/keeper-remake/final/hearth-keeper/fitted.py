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


MID = 0.8  # she stands with her middle a little to her left


def girth(n, y, sx, front, back, cx=MID, **k):
    """Oval given by its front and back z. Her belly and bust sit well forward of the spine."""
    c, h = (front + back) / 2, (front - back) / 2
    return oval(n, y, sx, h, h, cx=cx, cz=c, **k)


def torso():
    P = Part("Fit torso")
    o = lambda *a, **k: girth(16, *a, **k)
    rings = [
        o(101.5, 18.8, 20.6, -12.2, fold=0.2),  # tail over the fitted skirt's top edge
        o(105.0, 17.4, 20.6, -11.0, fold=0.3, tilt=-0.4),
        o(108.2, 15.5, 20.5, -9.4, tilt=-1.2),
        o(111.2, 15.5, 20.5, -9.5, fold=0.5, tilt=-1.2),
        o(115.4, 16.4, 21.0, -10.2, fold=0.6, tilt=-0.8, side=0.8),
        o(121.4, 17.2, 21.3, -10.9, fold=1.0, phase=1, tilt=0.6, side=-1.0),
        o(127.4, 17.7, 20.4, -11.3, 0.6, fold=0.6, phase=2, side=0.6),
        o(133.0, 17.6, 17.4, -11.2, 0.4, fold=0.2, phase=3),
        o(137.6, 16.6, 14.9, -10.6, 0.2),
        o(141.2, 14.8, 13.7, -9.6, 0.0, tilt=-1.6),
        o(142.6, 12.9, 13.4, -8.6, 0.0, tilt=-3.0),
        o(143.4, 12.2, 13.0, -8.0, 0.0, tilt=-3.4),
    ]
    rings_to(P, rings, ["tunic", "tunic", "belt"] + ["tunic"] * 8, ("tunic_in", "tunic_in"))
    B = Part("Fit cinch")  # flat ties instead of the keeper loop
    for s in (-1, 1):
        q = []
        for x, y, a, b in ((1.2, 108.0, 19.6, 21.1), (1.6, 104.2, 20.0, 21.3), (2.2, 99.8 + 0.8 * s, 20.0, 21.3)):
            q.append([np.array([MID + s * x + dx, y, z]) for dx, z in ((-0.95, a), (0.95, a), (0.95, b), (-0.95, b))])
        rings_to(B, q, "belt", ("belt", "belt"))
    return [P, B]


def sleeves():
    P = Part("Fit sleeves")
    n = 10
    # height, centre x, centre z, half width, half depth, turn of the ring from level (90 faces the torso), fold
    prof = [(134.6, 12.5, -0.6, 4.4, 5.8, 84, 0), (134.6, 17.0, -1.2, 5.6, 6.2, 70, 0), (133.4, 20.7, -1.5, 5.8, 6.2, 42, 0.2), (128.8, 23.1, -1.4, 5.4, 5.8, 20, 0.25), (123.6, 25.0, -1.2, 5.2, 5.6, 10, 0.3),
            (118.6, 26.5, -0.9, 5.2, 5.6, -8, 0.3), (113.6, 27.7, -0.7, 5.1, 5.5, 6, 0.25), (109.0, 28.6, -0.4, 5.2, 5.7, 0, 0.15), (103.0, 29.6, -0.2, 5.4, 5.9, -4, 0.1), (99.4, 30.1, 0.0, 5.5, 6.1, -4, 0)]
    for s in (-1, 1):
        rings = []
        for k, (y, x, z, w, d, turn, g) in enumerate(prof):
            c, u = np.cos(np.radians(turn)), np.sin(np.radians(turn))
            if s > 0:  # her left arm hangs wider and further back
                x, z = x + np.interp(y, (99, 112, 137), (2.2, 1.6, 1.0)), z + np.interp(y, (99, 118), (-2.2, 0))
            else:  # room for the outer back corner of her right forearm
                x, z = x + np.interp(y, (99, 105, 112), (0.1, 0.5, 0)), z + np.interp(y, (99, 105, 112), (0.2, -0.4, 0))
            r = oval(n, 0, w, d, d, fold=g, phase=k % 2)
            rings.append([np.array([x + p[0] * c, y + p[0] * u, z + p[2]]) * [s, 1, 1] for p in r])
        rings_to(P, rings, "tunic", ("tunic", "tunic_in"))
    return P


def skirt():
    P = Part("Fit skirt")
    # squarer than an oval: the hem has to go round the loose trousers' tops as well as the fitted ones
    o = lambda *a, **k: girth(16, *a, square=0.84, **k)
    rings = [
        o(109.4, 14.0, 19.2, -8.2, tilt=-1.2),
        o(105.0, 15.8, 19.8, -9.8, tilt=-0.5),
        o(101.0, 18.0, 20.0, -11.6, fold=0.2),
        o(96.0, 20.4, 20.2, -13.0, fold=0.6),
        o(91.0, 22.0, 19.6, -13.6, fold=0.6, phase=1, tilt=0.4),
        o(84.5, 23.0, 18.6, -13.8, fold=0.8, phase=1, tilt=0.8),
        o(80.0, 22.6, 17.4, -13.0, fold=0.6, phase=2, tilt=1.0),
    ]
    rings_to(P, rings, "tunic", ("tunic_in", "tunic_in"))
    return P


def tucked():
    """Tunic tail stuffed inside trousers: narrow enough for any waistband, closed between the legs."""
    P = Part("Tucked skirt")
    o = lambda *a, **k: girth(12, *a, **k)
    rings_to(P, [o(109.4, 14.0, 19.2, -8.2, tilt=-1.2), o(104.0, 15.6, 19.0, -9.8), o(98.0, 17.0, 17.8, -11.0, fold=0.5), o(90.0, 17.2, 15.6, -11.8, fold=0.5, phase=1), o(82.0, 14.8, 11.6, -10.0), o(78.5, 9.0, 8.0, -6.6)], "tunic", ("tunic_in", "tunic"))
    return P


# height, right and left centre x, centre z, half width, front, back
LEG = [
    (91.0, 10.0, 12.6, 0.2, 8.4, 8.2, 8.8), (79.0, 10.6, 12.9, 0.1, 8.4, 8.5, 9.0), (68.0, 11.1, 13.3, -0.3, 7.9, 8.0, 8.5), (59.0, 11.5, 13.6, -1.0, 7.0, 6.5, 7.6),
    (52.5, 11.8, 13.9, -2.1, 6.0, 5.3, 6.9), (47.0, 12.0, 14.2, -2.8, 5.9, 5.5, 6.6), (41.0, 12.3, 15.0, -3.5, 5.6, 5.2, 6.0), (36.6, 12.6, 15.5, -4.0, 5.4, 4.9, 5.8),
    (32.0, 12.9, 16.0, -4.5, 5.0, 4.6, 5.5), (27.0, 13.1, 16.4, -4.9, 4.5, 4.1, 4.9), (22.5, 13.25, 16.6, -5.3, 3.9, 3.6, 4.2), (18.0, 13.3, 16.75, -5.7, 3.5, 3.5, 3.7), (13.0, 13.3, 16.8, -6.1, 3.2, 3.4, 3.4),
]


def legs():
    P = Part("Fit legs")
    n = 10
    for s in (-1, 1):
        rings = []
        for k, (y, xr, xl, z, w, f, b) in enumerate(LEG):
            x = xl if s > 0 else xr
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
        V.append(v); F.append(f + n); M += [k.split("|")[0] for k in p.m]; N += [p.name] * len(f); Q.append(nrm); n += len(v)
        T.append(gather(v, f, own))  # hollows between gathers are a shade darker, crests a shade lighter
        print(f"{p.name:12} verts {len(v):4} tris {len(f):4} shells {p.shell.max() + 1}")
    return np.concatenate(V), np.concatenate(F), np.array(M), np.array(N), np.concatenate(Q), np.concatenate(T)


RINGS, CUT = 10, 3  # the arm is ten rings of eight corners and two end centres; it splits at ring CUT, 91 cm up


def wrist(b):
    """Give the hand below the wrist ring to the hands region and close the forearm behind it."""
    a = np.where(b.part == "Arms")[0]; m = RINGS * 8 + 2
    assert len(a) == 2 * m
    k = np.full(len(b.v), -1); k[a] = np.arange(2 * m) % m
    ring = np.where(k == m - 1, RINGS - 1, np.where(k == m - 2, 0, k // 8)); ring[k < 0] = -1
    low = (b.fpart == "Arms") & (ring[b.f] >= CUT).all(1)
    b.fpart = b.fpart.astype("<U12"); b.part = b.part.astype("<U12"); b.fpart[low] = "Wrist"
    src = np.where(low)[0][0]
    for s in (0, 1):
        r = a[s * m + CUT * 8 : s * m + CUT * 8 + 8]; c = b.v[r].mean(0); n = len(b.v)
        up = b.v[a[s * m + CUT * 8 - 8 : s * m + CUT * 8]].mean(0) - c; up /= np.linalg.norm(up)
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
    sk = mix(101, 77, y); spin, chest = mix(91, 111, y), mix(110, 124, y)
    W["Hips"][cloth] = ((1 - spin) * (1 - sk))[cloth]; W["Spine"][cloth] = ((1 - sk) * spin * (1 - chest))[cloth]; W["Chest"][cloth] = ((1 - sk) * chest)[cloth]
    for s, t in tag.items():
        half, fr = sk * mix(-11, 11, x * s), mix(-11, 6, z)
        W["Apron" + t][cloth] = (half * fr)[cloth]; W["Skirt" + t][cloth] = (half * (1 - fr))[cloth]
    arm = part == "Fit sleeves"
    ax = abs(x)
    up = mix(13.0, 21.5, ax + np.clip(134.5 - y, 0, 20) * 0.5) * arm
    fore = mix(119, 103, y)
    W["Chest"][arm] = (1 - up)[arm]
    for s, t in tag.items():
        q = up * (side == s)
        W["UpperArm" + t] += q * (1 - fore); W["Forearm" + t] += q * fore
    w = np.stack([W[k] for k in b.joints], 1)
    assert np.allclose(w.sum(1), 1)
    i = np.argsort(-w, axis=1, kind="stable")[:, :4]
    w = np.take_along_axis(w, i, 1); w[w < 0.004] = 0; w /= w.sum(1, keepdims=True); i[w == 0] = 0
    return i.astype("<u2"), w.astype("<f4")
