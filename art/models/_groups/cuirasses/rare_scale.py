"""Overlapping hide scales for the rare cuirass. Each scale is one closed, keeled slab laid on a surface at(u, v, lift)."""
from cuir import *
from mathutils.bvhtree import BVHTree
def tile(P, at, us, vs, lifts, t, mats, keel=0, bow=0):
    """us: columns; vs: rows from the root to the free end; lifts: height of each row off the surface. The end is bowed out by bow
    at the middle; keel raises the middle columns. mats: (left, right, wall, under). Returns False where the surface has a hole."""
    n = len(us); mid = (n - 1) / 2; O, I = [], []
    for v, l in zip(vs, lifts):
        e = (v - vs[0]) / (vs[-1] - vs[0]); a, b = [], []
        for i, u in enumerate(us):
            c = 1 - abs(i - mid) / mid; w = v + bow * e * e * (c - 1); a.append(at(u, w, l + keel * c * (.45 + .55 * e))); b.append(at(u, w, l - t))
        O.append(a); I.append(b)
    if any(p is None for r in O + I for p in r): return False
    tri = lambda a, b, c, d, m, s: [P.face(q, m) for q in (((a, b, c), (a, c, d)) if s else ((a, b, d), (b, c, d)))]
    for j in range(len(vs) - 1):
        for i in range(n - 1):
            s = i >= mid; tri(O[j][i], O[j][i+1], O[j+1][i+1], O[j+1][i], mats[1 if s else 0], s); tri(I[j][i+1], I[j][i], I[j+1][i], I[j+1][i+1], mats[3], s)
        for i in (0, n - 1): tri(O[j][i], O[j+1][i], I[j+1][i], I[j][i], mats[2], True)
    for j in (0, -1):
        for i in range(n - 1): tri(O[j][i], O[j][i+1], I[j][i+1], I[j][i], mats[2], True)
    return True
def around(S, obs, y=540, far=700, hem=1e9):
    """Surface over finished parts: u = degrees from the front, v = pixel row, seen from outside towards the axis.
    Below row hem a point hangs straight down from the last surface above it."""
    T = []
    for o in obs: b = bmesh.new(); b.from_mesh(o.data); T.append(BVHTree.FromBMesh(b)); b.free()
    def at(u, v, lift):
        r = math.radians(u); d = Vector((math.sin(r), -math.cos(r), 0)); q = []
        for du, dv in ((0, 0), (.4, .7), (-.4, -.7)):   # a ray along a seam can slip through
            e = math.radians(u + du); e = Vector((math.sin(e), -math.cos(e), 0)); o = Vector((e.x * far * S.U, (y + e.y * far - S.y0) * S.U, (S.z0 - v - dv) * S.U))
            q += [far - h[3] / S.U for t in T if (h := t.ray_cast(o, -e))[0] is not None]
            if max(q, default=0) > 90: break
        k = max(q, default=0)
        if k <= 90: return (*p[:2], v) if v > hem and (p := at(u, v - 8, lift)) else None
        return (d.x * (k + lift), y + d.y * (k + lift), v)
    return at
def dome(rx, ry, rz, drop, lean=0, cx=0, cy=0, top=0):
    """Shoulder cap in limb millimetres: u = degrees about the limb (0 front, 90 out), v = 0 top to 1 rim, then a skirt of drop."""
    def at(u, v, lift):
        a = math.radians(u); f = min(v, 1) * math.pi / 2; s, c = math.sin(f), math.cos(f); z = -c * (rz + lift) + max(v - 1, 0) * drop
        return (cx + lean * c + (rx + lift) * s * math.sin(a), cy - (ry + lift) * s * math.cos(a), top + z)
    return at
class Rec:
    """Stands in for a part: keeps the faces of one scale."""
    def __init__(self): self.F = []
    def face(self, p, m): self.F.append((p, m))
    def tree(self):
        V, ix, T = [], {}, []
        for p, _ in self.F:
            T.append([ix.setdefault(tuple(round(c, 2) for c in q), len(ix)) for q in p]); V += [q for q in p]
        return BVHTree.FromPolygons([Vector(k) for k in ix], T, epsilon=.05), T
def smooth(at, r):
    """The same surface, lifted over steps shorter than r rows."""
    def f(u, v, lift):
        q = [p for d in (-r, -r / 2, 0, r / 2, r) if (p := at(u, v + d, lift))]
        return (*max(q, key=lambda p: math.hypot(p[0], p[1] - 540))[:2], v) if at(u, v, lift) and q else None
    return f
def lay(at, tries, *a, **k):
    """First of the placements (us, vs) that meets no hole and does not cut itself."""
    for us, vs in tries:
        for r in (0, 14, 28):
            R = Rec()
            if not tile(R, smooth(at, r) if r else at, us, vs, *a, **k): break
            t, T = R.tree()
            if not any(not set(T[i]) & set(T[j]) for i, j in t.overlap(t)): R.t = t; return R
def groups(S, name, tiles):
    """Parts in which no two scales touch."""
    G = []
    for R in tiles:
        g = next((g for g in G if not any(R.t.overlap(q.t) for q in g)), None)
        if g is None: g = []; G.append(g)
        g.append(R)
    for i, g in enumerate(G, 1):
        P = S.part(f'{name} {i}', False)
        for R in g:
            for p, m in R.F: P.face(p, m)
        P.done()
    return len(G)
