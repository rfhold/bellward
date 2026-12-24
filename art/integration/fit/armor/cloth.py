"""Cloth shells: which lining corner sits under which outer corner, and a lining that cannot come through.
Every garment is a closed shell. Its lining is a copy of the outside, 2 to 9 mm further in. Three things let it cross the outside
when the cloth bends: weights that differ, quads split along the other diagonal, and too little room. pair() finds the twins; line() removes all three."""
import sys; sys.path.insert(0, __file__.rsplit('/', 1)[0])
from lib import *
def weld(V, tol=2e-4):
    k = np.round(V / tol).astype(np.int64); _, i, inv = np.unique(k, axis=0, return_index=True, return_inverse=True); return V[i], inv.ravel()
def pair(V, F, inner):
    """V corners, F triangles, inner mask per triangle. Welded points P, corner to point map, twin outer point per lining point, rim points."""
    P, q = weld(V); T = q[F]; a, b = np.unique(T[~inner]), np.unique(T[inner]); rim = np.zeros(len(P), bool); only = np.setdiff1d(b, a)
    # each lining point's outer twin: nearest in place among points whose outward side faces it
    n = np.zeros_like(P); f = T[~inner]; c = np.cross(P[f[:, 1]] - P[f[:, 0]], P[f[:, 2]] - P[f[:, 0]])
    for i in range(3): np.add.at(n, f[:, i], c)
    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-12); tw = np.full(len(P), -1); E = {}
    for t in T[~inner]:
        for i in range(3): E.setdefault((t[i], t[(i + 1) % 3]), 0)
    # rim: outer triangles that touch lining points; their edges join a point to its twin or to the next one
    inn = np.zeros(len(P), bool); inn[b] = True; out = np.setdiff1d(a, b)
    for i in b:
        d = P[out] - P[i]; l = np.linalg.norm(d, axis=1); s = l - .6 * np.einsum('ij,ij->i', d, n[out]); tw[i] = out[np.argmin(np.where(l < .03, s, 9))]
    # two lining points on one twin: move the one whose neighbours point elsewhere
    nb, on = {}, {}
    for D, S_ in ((nb, T[inner]), (on, T[~inner])):
        for t in S_:
            for i in range(3): D.setdefault(t[i], set()).update((t[i - 1], t[(i + 1) % 3]))
    for _ in range(3):
        for i in b:
            if (tw[b] == tw[i]).sum() < 2: continue
            near = [j for j in out if np.linalg.norm(P[j] - P[i]) < .03]; score = lambda j: (sum(tw[m] in on.get(j, ()) for m in nb[i]) - 3 * ((tw[b] == j).sum() - (tw[i] == j)), -np.linalg.norm(P[j] - P[i])); tw[i] = max(near, key=score)
    # neighbours that hold each other's twin: swap while more lining edges land on outer edges
    good = lambda i: sum(tw[m] in on.get(tw[i], ()) for m in nb[i]); moved = True
    while moved:
        moved = False
        for i in b:
            for k in b:
                if k <= i or np.linalg.norm(P[k] - P[i]) > .03: continue
                s = good(i) + good(k); tw[i], tw[k] = tw[k], tw[i]
                if good(i) + good(k) > s: moved = True
                else: tw[i], tw[k] = tw[k], tw[i]
    for t in T[~inner]:
        if inn[t].any(): rim[t] = True; rim[tw[t[inn[t]]]] = True
    return P, q, tw, rim, n
def far(P, T, start):
    """Distance along the cloth from the given points."""
    import heapq; d = np.full(len(P), 9.); d[start] = 0; nb = {}
    for t in T:
        for i in range(3): a, b = t[i], t[(i + 1) % 3]; nb.setdefault(a, set()).add(b); nb.setdefault(b, set()).add(a)
    h = [(0., i) for i in np.where(start)[0]]
    while h:
        x, i = heapq.heappop(h)
        if x > d[i]: continue
        for j in nb.get(i, ()):
            y = x + np.linalg.norm(P[i] - P[j])
            if y < d[j]: d[j] = y; heapq.heappush(h, (y, j))
    return d
def line(V, F, inner, deep=.022, reach=.09, free=None):
    """Lining triangles redrawn along the outside's diagonals and set deeper with distance from the openings.
    Returns P (moved), corner to point map, lining triangles as points (same order as F[inner]), twin per point."""
    P, q, tw, rim, n = pair(V, F, inner); T = q[F]; out = {tuple(sorted(x)) for x in T[~inner]}; L = [list(t) for t in T[inner]]
    fits = lambda t: tuple(sorted(tw[list(t)])) in out; edge = {}
    for k, t in enumerate(L):
        for i in range(3): edge[t[i], t[(i + 1) % 3]] = k
    done = set(); flips = 0
    for k, t in enumerate(L):
        if k in done or fits(t): continue
        for i in range(3):
            a, b, c = t[i], t[(i + 1) % 3], t[(i + 2) % 3]; m = edge.get((b, a))
            if m is None or m in done or m == k or fits(L[m]): continue
            d = next(x for x in L[m] if x not in (a, b)); u, v = [c, a, d], [d, b, c]
            if fits(u) and fits(v): L[k], L[m] = u, v; done |= {k, m}; flips += 1; break
    L = np.array(L); b = np.unique(L); d = far(P, L, rim); Q = P.copy(); from mathutils import Vector; from mathutils.bvhtree import BVHTree; t = BVHTree.FromPolygons(P.tolist(), L.tolist(), all_triangles=True)
    for i in b:
        g = deep * float(smooth(.01, reach, d[i])); u = -n[tw[i]] if not rim[i] else None
        if u is None or g <= 0: continue
        h = t.ray_cast(Vector(P[i] + u * .002), Vector(u)); room = h[3] if h[0] is not None else 9
        if free is not None: g *= free(P[i])
        Q[i] = P[i] + u * min(g, .3 * room)
    return Q, q, L, tw, flips, sum(not fits(t) for t in L)
