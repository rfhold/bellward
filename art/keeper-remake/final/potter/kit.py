"""Camera match and mesh helpers. Lengths are centimetres; +X character left, +Y up, +Z forward."""
import numpy as np

YAW = np.radians(17.45861418)
C, S = np.cos(YAW), np.sin(YAW)
R = np.array([[C, 0, -S], [0, 1, 0], [S, 0, C]])
CENTER = np.array([-0.000439477764, -0.440917969, 0.00695336584])
RATIO = 204.345898
INVD = 2 * np.tan(np.radians(7))
SIZE, OX, OY = 1634, 334, 52  # square cutout to 1024x1536 painting offset


def project(v):
    """World cm to painting pixels plus camera-space depth in cm (larger is nearer)."""
    p = (np.asarray(v, float) / RATIO + CENTER) @ R
    w = 1 - p[..., 2] * INVD
    return np.stack(
        [(p[..., 0] / w + 0.5) * SIZE - OX, (-p[..., 1] / w + 0.5) * SIZE - OY, p[..., 2] * RATIO], -1
    )


def at_depth(px, py, d):
    """Unproject a pixel at camera depth d (cm)."""
    pz = np.asarray(d, float) / RATIO
    w = 1 - pz * INVD
    x = ((np.asarray(px, float) + OX) / SIZE - 0.5) * w
    y = -((np.asarray(py, float) + OY) / SIZE - 0.5) * w
    p = np.stack(np.broadcast_arrays(x, y, pz), -1)
    return (p @ R.T - CENTER) * RATIO


def at_z(px, py, z):
    """Unproject a pixel onto the plane of model depth z (cm)."""
    a, b = at_depth(px, py, -40.0), at_depth(px, py, 40.0)
    return a + (b - a) * (z - a[2]) / (b[2] - a[2])


def at_x(px, py, x):
    a, b = at_depth(px, py, -40.0), at_depth(px, py, 40.0)
    return a + (b - a) * (x - a[0]) / (b[0] - a[0])


def mid(py, z):
    """Point on the midline x=0 at model depth z whose image row is py."""
    y = 0.0
    for _ in range(6):
        y += (project([0, y, z])[1] - py) / 7.97
    return np.array([0, y, z])


def inside(p, poly):
    x, y = p
    poly = np.asarray(poly)
    a, b = poly, np.roll(poly, -1, 0)
    hit = ((a[:, 1] > y) != (b[:, 1] > y)) & (
        x < (b[:, 0] - a[:, 0]) * (y - a[:, 1]) / np.where(b[:, 1] == a[:, 1], 1e-9, b[:, 1] - a[:, 1]) + a[:, 0]
    )
    return bool(hit.sum() % 2)


def sheet(uv, loop, breaks=(), holes=()):
    """Triangulate named 2D points inside loop, keeping every break polyline as mesh edges."""
    from mathutils import Vector
    from mathutils.geometry import delaunay_2d_cdt

    names = list(uv)
    ix = {n: i for i, n in enumerate(names)}
    pts = [Vector(uv[n][:2]) for n in names]
    edges = set()
    for line in [list(loop) + [loop[0]], *breaks, *[list(h) + [h[0]] for h in holes]]:
        for a, b in zip(line, line[1:]):
            edges.add(tuple(sorted((ix[a], ix[b]))))
    v, _, f, ov, _, _ = delaunay_2d_cdt(pts, sorted(edges), [], 0, 1e-5)
    if len(v) != len(pts):
        extra = [(tuple(round(c, 1) for c in p)) for p, o in zip(v, ov) if not o]
        raise ValueError(f"crossing breaks or duplicate points near {extra}, {[ [names[i] for i in o] for o in ov if len(o)>1]}")
    back = [o[0] for o in ov]
    P = [uv[n][:2] for n in loop]
    H = [[uv[n][:2] for n in h] for h in holes]
    out = []
    for t in f:
        c = np.mean([uv[names[back[i]]][:2] for i in t], 0)
        if inside(c, P) and not any(inside(c, h) for h in H):
            out.append([names[back[i]] for i in t])
    return out


class Part:
    def __init__(self, name):
        self.name, self.v, self.f, self.m, self.key = name, [], [], [], {}

    def add(self, p, key=None):
        self.v.append(np.asarray(p, float))
        if key is not None:
            assert key not in self.key, key
            self.key[key] = len(self.v) - 1
        return len(self.v) - 1

    def face(self, idx, mat):
        idx = [self.key[i] if isinstance(i, (str, tuple)) else i for i in idx]
        keep = [i for n, i in enumerate(idx) if i != idx[n - 1]]
        if len(set(keep)) >= 3:
            self.f.append(keep)
            self.m.append(mat)

    def strip(self, a, b, mat, closed=False):
        n = len(a)
        for i in range(n if closed else n - 1):
            j = (i + 1) % n
            self.face([a[i], a[j], b[j], b[i]], mat)

    def loft(self, rings, mat, closed=True, caps=(True, True), mats=None):
        ids = [[self.add(p) for p in r] for r in rings]
        for k, (a, b) in enumerate(zip(ids, ids[1:])):
            self.strip(a, b, mats[k] if mats else mat, closed)
        for on, r, m in ((caps[0], ids[0], mats[0] if mats else mat), (caps[1], ids[-1], mats[-1] if mats else mat)):
            if on:
                self.fan(r, m)
        return ids

    def fan(self, ring, mat, lift=(0, 0, 0)):
        c = self.add(np.mean([self.v[i] for i in ring], 0) + np.array(lift))
        for a, b in zip(ring, ring[1:] + ring[:1]):
            self.face([a, b, c], mat)

    def triangulate(self):
        """Split polygons on their shorter or convex diagonal."""
        f, m = [], []
        v = np.array(self.v)
        for p, k in zip(self.f, self.m):
            if len(p) == 3:
                f.append(p); m.append(k)
            elif len(p) == 4:
                a, b, c, d = p
                f += [[a, b, c], [a, c, d]] if np.linalg.norm(v[a] - v[c]) <= np.linalg.norm(v[b] - v[d]) else [[a, b, d], [b, c, d]]
                m += [k, k]
            else:
                for i in range(1, len(p) - 1):
                    f.append([p[0], p[i], p[i + 1]]); m.append(k)
        self.f, self.m = f, m

    def orient(self, outward=True):
        """Make winding consistent per connected shell, then point it outward by signed volume."""
        edge = {}
        for i, p in enumerate(self.f):
            for a, b in zip(p, p[1:] + p[:1]):
                edge.setdefault(frozenset((a, b)), []).append((i, a))
        seen = [False] * len(self.f)
        v = np.array(self.v)
        self.shell = np.zeros(len(self.f), int)
        shells = 0
        for s in range(len(self.f)):
            if seen[s]:
                continue
            seen[s] = True
            stack, group = [s], [s]
            while stack:
                i = stack.pop()
                p = self.f[i]
                for a, b in zip(p, p[1:] + p[:1]):
                    for j, _ in edge[frozenset((a, b))]:
                        if seen[j]:
                            continue
                        q = self.f[j]
                        if any(x == a and y == b for x, y in zip(q, q[1:] + q[:1])):
                            self.f[j] = q[::-1]
                        seen[j] = True
                        stack.append(j); group.append(j)
            c = v[[i for g in group for i in self.f[g]]].mean(0)
            vol = sum(np.dot(v[p[0]] - c, np.cross(v[p[1]] - c, v[p[2]] - c)) for p in (self.f[g] for g in group))
            if vol < 0:
                for g in group:
                    self.f[g] = self.f[g][::-1]
            self.shell[group] = shells
            shells += 1
        self.open = sum(len(e) == 1 for e in edge.values())
        self.gaps = [k for k, e in edge.items() if len(e) != 2]
        self.bad = sum(len(e) > 2 for e in edge.values())


PAINT = None


def painting():
    """Concept pixels as float sRGB, row 0 at the top."""
    global PAINT
    if PAINT is None:
        import bpy
        from pathlib import Path

        im = bpy.data.images.load(str(Path(__file__).resolve().parents[3] / "media/keeper-2-revised-01.png"))
        im.colorspace_settings.name = "Non-Color"
        a = np.empty(len(im.pixels), "f4")
        im.pixels.foreach_get(a)
        PAINT = a.reshape(im.size[1], im.size[0], -1)[::-1, :, :3] * 255.0
        bpy.data.images.remove(im)
    return PAINT


def tones(uv, faces, accept):
    """Median painted colour inside each projected triangle, plus the usable pixel count."""
    im = painting()
    out, cnt = np.zeros((len(faces), 3)), np.zeros(len(faces))
    for i, t in enumerate(faces):
        p = np.array([uv[k][:2] for k in t], float)
        c = p.mean(0)
        p = c + (p - c) * 0.82
        x0, y0 = np.floor(p.min(0)).astype(int); x1, y1 = np.ceil(p.max(0)).astype(int)
        X, Y = np.meshgrid(np.arange(x0, x1 + 1), np.arange(y0, y1 + 1))
        d = np.cross(p[1] - p[0], p[2] - p[0]) if False else (p[1, 0] - p[0, 0]) * (p[2, 1] - p[0, 1]) - (p[2, 0] - p[0, 0]) * (p[1, 1] - p[0, 1])
        if abs(d) < 1e-6:
            continue
        a = ((X + 0.5 - p[0, 0]) * (p[2, 1] - p[0, 1]) - (p[2, 0] - p[0, 0]) * (Y + 0.5 - p[0, 1])) / d
        b = ((p[1, 0] - p[0, 0]) * (Y + 0.5 - p[0, 1]) - (X + 0.5 - p[0, 0]) * (p[1, 1] - p[0, 1])) / d
        px = im[Y, X][(a >= 0) & (b >= 0) & (a + b <= 1)]
        if len(px):
            ok = accept(px)
            if ok.sum() >= max(1, 0.6 * len(px)):
                out[i], cnt[i] = np.median(px[ok], 0), ok.sum()
    return out, cnt


def normals(v, f):
    n = np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]])
    return n / (np.linalg.norm(n, axis=1, keepdims=True) + 1e-12)


# Painted key light in camera space, shared by the solver and the comparison renders.
KEY = np.array([-0.42, 0.78, 0.46]) / np.linalg.norm([-0.42, 0.78, 0.46])


def lit(n):
    m = n @ R
    return 0.64 + 0.46 * np.clip(m @ KEY, 0, None) + 0.02 * m[:, 1]


def relief(position, z0, faces, target, weight, sigma, steps=14, pin=None):
    """Slide vertices along their pixels until facet shading matches the painted tone.

    position(z) gives every vertex for depths z; target is tone / albedo per face.
    """
    z = z0.copy()
    free = np.ones(len(z0), bool) if pin is None else ~pin
    sw = np.sqrt(weight)
    gain = 1.0

    def res(z, g):
        return sw * (lit(normals(position(z), faces)) * g - target) * 8.0

    lam = 1.0
    r = res(z, gain)
    cost = (r**2).sum() + (((z - z0) / sigma) ** 2).sum()
    first = cost
    for _ in range(steps):
        s = lit(normals(position(z), faces))
        gain = float((weight * s * target).sum() / (weight * s * s).sum())
        r = res(z, gain)
        cost = (r**2).sum() + (((z - z0) / sigma) ** 2).sum()
        J = np.zeros((len(r), len(z)))
        for j in np.where(free)[0]:
            q = z.copy(); q[j] += 0.01
            J[:, j] = (res(q, gain) - r) / 0.01
        A = J.T @ J + np.diag(1 / sigma**2)
        b = J.T @ r + (z - z0) / sigma**2
        for _ in range(6):
            dz = -np.linalg.solve(A + lam * np.diag(np.diag(A)), b)
            dz[~free] = 0
            q = z + np.clip(dz, -0.6, 0.6)
            r2 = res(q, gain)
            c2 = (r2**2).sum() + (((q - z0) / sigma) ** 2).sum()
            if c2 < cost:
                z, lam = q, lam * 0.4
                break
            lam *= 3
    err = np.abs(res(z, gain)) / 8 / np.maximum(sw, 1e-9)
    print(f"  relief cost {first:.1f} -> {c2:.1f} gain {gain:.3f} mean tone error {np.average(err, weights=weight):.3f} max move {np.abs(z - z0).max():.2f}")
    return z, gain


def fit_light(n, target, weight):
    """Report the key direction and ambient that best explain the painted tones."""
    m = n @ R
    best = None
    for az in np.arange(-80, 41, 5):
        for el in np.arange(0, 86, 5):
            a, e = np.radians([az, el])
            d = np.array([np.sin(a) * np.cos(e), np.sin(e), np.cos(a) * np.cos(e)])
            A = np.c_[np.ones(len(m)), np.clip(m @ d, 0, None), m[:, 1]]
            sw = np.sqrt(weight)[:, None]
            x, *_ = np.linalg.lstsq(A * sw, target * sw[:, 0], rcond=None)
            c = (weight * (A @ x - target) ** 2).sum()
            if best is None or c < best[0]:
                best = (c, az, el, d.round(2), x.round(3))
    print("  light", best)


def pair(near, far):
    """Depth z at which a near pixel and a far pixel are mirror images across x = 0."""
    f = [at_z(*near, z)[0] + at_z(*far, z)[0] for z in (0.0, 20.0)]
    return -20.0 * f[0] / (f[1] - f[0])


def ellipse_z(px, py, rx, rz, cx=0.0, cz=0.0):
    """Front intersection of a pixel ray with an upright elliptic cylinder; the tangent point if it misses."""
    a, b = at_depth(px, py, -60.0), at_depth(px, py, 60.0)
    d = b - a
    q = np.array([1 / rx**2, 0, 1 / rz**2])
    a = a - [cx, 0, cz]
    A, B, K = (d * d * q).sum(), 2 * (a * d * q).sum(), (a * a * q).sum() - 1
    D = max(B * B - 4 * A * K, 0)
    return (a + d * (-B + np.sqrt(D)) / (2 * A))[2] + cz
