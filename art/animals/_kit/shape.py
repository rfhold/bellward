"""Closed shells of large facets, with bone weights per ring and one color per facet.
Metres, as in glTF: +X the animal's left, +Y up, +Z forward."""
import math

import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

# half outline of a body ring: share of the way from back to belly, share of the half width
ROUND = ((0, 0), (.05, .46), (.24, .87), (.5, 1), (.76, .84), (.95, .42), (1, 0))


def color(r, g, b):
    """sRGB 0..255 to linear."""
    c = np.array([r, g, b]) / 255
    return np.where(c <= .04045, c / 12.92, ((c + .055) / 1.055) ** 2.4)


def ring(back, belly, width, outline=ROUND):
    """Ring across the midline from (z, y) of the back to (z, y) of the belly."""
    (z0, y0), (z1, y1) = back, belly
    half = [(width * k, y0 + (y1 - y0) * t, z0 + (z1 - z0) * t) for t, k in outline]
    return np.array(half + [(-x, y, z) for x, y, z in half[-2:0:-1]])


def oval(x, y, z, rx, rz, n=6, tilt=0, turn=0):
    """Level ring with a corner to the front; tilt lowers the front, in degrees."""
    a = np.arange(n) / n * 2 * math.pi + math.radians(turn); t = math.radians(tilt)
    s, c = rx * np.sin(a), rz * np.cos(a)
    return np.stack([x + s, y - c * math.sin(t), z + c * math.cos(t)], 1)


def tube(path, radii, n=5, tip=True, up=(0, 0, 1), flat=1.):
    """Rings along a path; with tip the last point closes to one corner."""
    p = np.array(path, float); out = []; u = np.array(up, float)
    for i in range(len(p) - bool(tip)):
        d = p[min(i + 1, len(p) - 1)] - p[max(i - 1, 0)]; d /= np.linalg.norm(d)
        u = u - d * (u @ d); u /= np.linalg.norm(u); s = np.cross(d, u)
        a = np.arange(n) / n * 2 * math.pi
        out.append(p[i] + radii[i] * (np.cos(a)[:, None] * u + flat * np.sin(a)[:, None] * s))
    return out + ([p[-1:]] if tip else [])


def side(name, s):
    return name[:-2] + s if name[-2:] in ('.L', '.R') else name


class Model:
    tones = (.90, .96, 1., 1.05)   # how much the planes of a part differ in light

    def __init__(self, seed):
        self.rng = np.random.default_rng(seed); self.parts = {}

    def shell(self, part, rings, weights, paint, rough=0., mirror=False, caps=(0., 0.), hold=()):
        """Loft rings into a closed shell. weights: one dict per ring (or a list with one per corner), or one for all.
        paint(center, normal, ring) gives (color, tint). rough moves corners at random, not those of the rings in hold.
        caps pushes the end centers out. mirror adds the other side."""
        for flip in (False, True) if mirror else (False,):
            v, w, idx = [], [], []
            for i, r in enumerate(rings):
                r = np.array(r, float); q = weights[i] if isinstance(weights, (list, tuple)) else weights
                if rough and i not in hold: r = r + self.rng.uniform(-rough, rough, r.shape)
                if flip: r[:, 0] *= -1
                idx.append(list(range(len(v), len(v) + len(r)))); v += list(r)
                for k in range(len(r)):
                    one = q[k] if isinstance(q, list) else q
                    w.append({side(b, '.R') if flip else b: x for b, x in one.items()})
            f, level, plane = [], [], 0
            def put(t, i, p): f.append(t); level.append((i, p))
            for i, (a, b) in enumerate(zip(idx, idx[1:])):
                n = max(len(a), len(b))
                for k in range(n):
                    m = (k + 1) % n; plane += 1
                    if len(b) == 1: put([a[k], a[m], b[0]], i, plane)
                    elif len(a) == 1: put([a[0], b[m], b[k]], i, plane)
                    else:
                        p, q, r, s = a[k], a[m], b[m], b[k]
                        P, Q, R, S = (np.array(v[j]) for j in (p, q, r, s))
                        out = np.cross(R - P, S - Q); bulge = ((P + R) - (Q + S)) @ out  # keep the convex diagonal
                        if bulge >= 0: put([p, q, r], i, plane); put([p, r, s], i, plane)
                        else: put([p, q, s], i, plane); put([q, r, s], i, plane)
            for end, push in ((0, caps[0]), (-1, caps[1])):
                r = idx[end]
                if len(r) == 1: continue
                c = np.mean([v[j] for j in r], 0); near = np.mean([v[j] for j in idx[1 if end == 0 else -2]], 0)
                d = c - near; c = c + d / (np.linalg.norm(d) or 1) * push
                v.append(c); w.append(w[r[0]] if not isinstance(weights, (list, tuple)) or not isinstance(weights[end], list) else mean(w[r[0]:r[-1] + 1]))
                plane += 1
                for k in range(len(r)):
                    a, b = r[k], r[(k + 1) % len(r)]
                    put([b, a, len(v) - 1] if end == 0 else [a, b, len(v) - 1], len(rings) - 2 if end else 0, plane)
            self.add(part, v, f, w, level, paint)

    def add(self, part, v, f, w, level, paint):
        v = np.array(v); f = np.array(f)
        if np.einsum('ij,ij->', v[f[:, 0]], np.cross(v[f[:, 1]], v[f[:, 2]])) < 0: f = f[:, ::-1]
        c = v[f].mean(1); n = np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]]); n /= np.linalg.norm(n, axis=1, keepdims=True)
        shade = {p: self.rng.choice(self.tones) for p in sorted({p for _, p in level})}
        col = []
        for i in range(len(f)):
            rgb, tint = paint(c[i], n[i], level[i][0]); col.append([*(np.array(rgb) * shade[level[i][1]] * self.rng.choice([.98, 1.02])), tint])
        self.parts.setdefault(part, []).append(dict(v=v, f=f, w=w, c=np.array(col)))

    def join(self, names, deepest=.6, reach=.2, bare=()):
        """One set of arrays per part, darkened where little sky reaches the facet. bare: parts that do not shade the others."""
        def tree(skip):
            v, f, n = [], [], 0
            for k, ss in self.parts.items():
                if k in skip: continue
                for s in ss: v += s['v'].tolist(); f += (s['f'] + n).tolist(); n += len(s['v'])
            return BVHTree.FromPolygons(v, f)
        whole, thin = tree(()), tree(bare)
        g = np.arange(40) + .5; z = 1 - g / 40; a = g * 2.399963; r = np.sqrt(1 - z * z); dirs = np.stack([r * np.cos(a), r * np.sin(a), z], 1)
        out = {}
        for part, ss in self.parts.items():
            V, F, W, C, n = [], [], [], [], 0; t = whole if part in bare else thin
            for s in ss:
                for f, c in zip(s['f'], s['c']):
                    P = s['v'][f]; m = np.cross(P[1] - P[0], P[2] - P[0]); m /= np.linalg.norm(m)
                    x = np.cross(m, [0, 1, 0] if abs(m[1]) < .9 else [1, 0, 0]); x /= np.linalg.norm(x); D = dirs @ np.array([x, np.cross(m, x), m])
                    seen = []
                    for b in ((1/3, 1/3, 1/3), (.7, .15, .15), (.15, .7, .15), (.15, .15, .7)):
                        o = Vector(np.array(b) @ P + m * 1e-4)
                        seen.append(np.mean([t.ray_cast(o, Vector(d), reach)[0] is None and not (d[1] < 0 and o.y < reach * .5 and o.y + d[1] * reach < 0) for d in D]))
                    free = [x for x in seen if x > .12] or [0]
                    C.append([*(c[:3] * (deepest + (1 - deepest) * np.mean(free) ** .8)), c[3]])
                V.append(s['v']); F.append(s['f'] + n); W += s['w']; n += len(s['v'])
            ids = {k: i for i, k in enumerate(names)}; J = np.zeros((n, 4), int); X = np.zeros((n, 4))
            for i, w in enumerate(W):
                top = sorted(((b, x) for b, x in w.items() if x > 0), key=lambda q: (-q[1], q[0]))[:4]; total = sum(x for _, x in top)
                for k, (b, x) in enumerate(top): J[i, k], X[i, k] = ids[b], x / total
            out[part] = dict(v=np.concatenate(V), f=np.concatenate(F), j=J, w=X, c=np.array(C))
        return out


def mean(ws):
    out = {}
    for w in ws:
        for b, x in w.items(): out[b] = out.get(b, 0) + x / len(ws)
    return out


def mix(a, b, t):
    """Weights between two bones."""
    return {a: 1 - t, b: t} if 0 < t < 1 else {b if t >= 1 else a: 1.}
