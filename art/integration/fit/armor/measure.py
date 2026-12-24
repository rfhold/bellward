"""Poke-through test. A body (or inner garment) point fails when a plate lies between it and the centre line of its own limb."""
import sys; sys.path.insert(0, __file__.rsplit('/', 1)[0])
from lib import *
from mathutils import Vector
from mathutils.bvhtree import BVHTree
TRUNK = {'Hips', 'Spine', 'Chest', 'Skirt.L', 'Skirt.R', 'Apron.L', 'Apron.R'}; HEAD = {'Head', 'Neck', 'Jaw', 'Brow.L', 'Brow.R', 'Lid.L', 'Lid.R', 'Cheek.L', 'Cheek.R', 'Lip.L', 'Lip.R'}
def limb(b): return 'Trunk' if b in TRUNK else 'Head' if b in HEAD else b.replace('Hand', 'Forearm').replace('Foot', 'Shin')
def tree(p, F): return BVHTree.FromPolygons(p.tolist(), F.tolist(), all_triangles=True)
class Body:
    """Fitted body triangles and limb centre lines measured from the fitted body itself."""
    def __init__(self, k):
        self.k = k; F = k.F[k.tris(torso='fitted', skirt='tucked', legs='fitted', hair='fitted')]; b = np.array([limb(x) for x in k.dom]); c = k.V[F].mean(1); lb = b[F[:, 0]]; self.line = {}
        def cen(sel, y, h=.03):
            q = k.V[np.unique(F[sel])]; q = q[abs(q[:, 1] - y) < h]; return np.array([(q[:, 0].min() + q[:, 0].max()) / 2, y, (q[:, 2].min() + q[:, 2].max()) / 2]) if len(q) > 3 else None
        for n in set(lb):
            s = lb == n; lo, hi = np.percentile(k.V[np.unique(F[s])][:, 1], (4, 96)); P = [x for x in (cen(s, y) for y in np.linspace(lo, hi, 7)) if x is not None]
            if n == 'Head': m = np.mean(P, 0); P = [np.array([m[0], k.head['Neck'][1] - .03, k.head['Neck'][2]]), np.array([m[0], k.head['Head'][1] + .06, m[2]]), np.array([m[0], hi - .07, m[2]])]
            if n == 'Trunk': P = [p * [0, 1, 1] for p in P if p[1] < k.head['Neck'][1] - .02]
            self.line[n] = np.array(P)
        self.lt = np.array([limb(x) for x in k.dom])
    def bone(self, n, y): return 'Head' if n == 'Head' else ('Hips' if y < .95 else 'Spine' if y < 1.12 else 'Chest') if n == 'Trunk' else n
    def lines(self, D): return {n: np.array([app(D[self.bone(n, p[1])], p) for p in P]) for n, P in self.line.items()}
def inward(p, L):
    """Nearest point of the polyline L for each point of p."""
    best = np.full(len(p), 9.); out = np.zeros_like(p)
    for a, b in zip(L, L[1:]):
        e = b - a; t = np.clip((p - a) @ e / (e @ e), 0, 1); q = a + t[:, None] * e; d = np.linalg.norm(p - q, axis=1); m = d < best; best[m] = d[m]; out[m] = q[m]
    return out, best
def poke(p, lb, lines, T, margin=.002):
    """Depth in metres to the innermost plate face lying inside each point, and the number of faces crossed."""
    dep, cnt = np.zeros(len(p)), np.zeros(len(p), int)
    for n in set(lb):
        if n not in lines: continue
        ix = np.where(lb == n)[0]; q, d = inward(p[ix], lines[n]); u = (q - p[ix]) / np.maximum(d, 1e-6)[:, None]
        for i, o, v, L in zip(ix, p[ix] - u * margin, u, d + margin):
            if L < .008: continue
            at = 0.; o = Vector(o); v = Vector(v)
            while at < L - .004:
                h = T.ray_cast(o + v * at, v, L - .004 - at)
                if h[0] is None: break
                at += h[3] + 1e-5; cnt[i] += 1
            dep[i] = at
    return dep, cnt
DIRS = [Vector((math.sin(y) * math.cos(e), math.sin(e), math.cos(y) * math.cos(e))) for e in np.radians((-8, 18, 42)) for y in np.radians(range(0, 360, 24))]
def visible(c, nr, T):
    c = Vector(c + nr * 4e-4)
    return any(d.dot(nr) > .05 and T.ray_cast(c, d)[0] is None for d in DIRS)
COVER = {'J': ['Head'], 'K': ['Trunk', 'UpperArm.L', 'UpperArm.R', 'Forearm.L', 'Forearm.R'], 'L': ['Trunk', 'Thigh.L', 'Thigh.R', 'Shin.L', 'Shin.R'], 'M': ['Shin.L', 'Shin.R'], 'N': ['Forearm.L', 'Forearm.R']}
def covered(k, B, t, v, lb):
    """Which of the vertices v (limb lb) item t is meant to hide."""
    y = k.V[v, 1]; x = abs(k.V[v, 0]); m = np.isin(lb, COVER[t[0]]); skin = v < 0; b = k.reg['base']['loose'][1] // 3; skin = np.isin(v, np.unique(k.F[:b])); sh = abs(k.head['UpperArm.L'][0])
    if t[0] == 'K': m &= ~((lb == 'Trunk') & (skin | ((x > sh - .035) & (y > 1.25)))) & (y > (k.head['Hand.L'][1] + .03 if t < 'K06' else np.where(lb == 'Trunk', 1.2, k.head['Forearm.L'][1] - .04) if t == 'K07' else 1.14)) | (lb == 'Trunk') & ~skin & (y > (.93 if t < 'K06' else .80)) & (y < 1.25)
    if t[0] == 'L': m &= (y < (.97 if t < 'L06' else .985)) & (y > (.16 if t < 'L06' else .36))
    if t[0] == 'M': m &= (y > .13) & (y < .33)
    if t[0] == 'N': m &= y > k.head['Hand.L'][1] - .02
    return m
def dedupe(p, v, lb):
    s = {}
    for i, q in enumerate(map(tuple, p[v].round(4))): s.setdefault((q, lb[i]), i)
    return np.array(sorted(s.values()), int)
class Shells:
    """An item's triangles split by the limb they wrap, so a hanging arm is not tested against the breastplate."""
    def __init__(self, pl, skip=('Pauldron',)):
        it = self.it = pl.it; W = {}; nv = len(it.V)
        for ix, w, M, b, mx, tw in pl.G: W.setdefault(limb(b), np.zeros(nv))[ix] += w
        ok = np.array([not n.startswith(skip) for n in it.nodes])[it.ni[it.F[:, 0]]]; self.F = {}
        for l, w in W.items():
            arm = np.array([n.startswith(('Sleeve', 'Under-sleeve', 'Armpit')) for n in it.nodes])[it.ni[it.F[:, 0]]]; f = it.F[(w[it.F].mean(1) > .3) & ok & ~(arm & (l == 'Trunk'))]
            if len(f): self.F[l] = f
        if it.tag[0] == 'N': self.F = {l: it.F for l in self.F}
    def poke(self, q, p, v, lb, L, margin=.002):
        d, c = np.zeros(len(v)), np.zeros(len(v), int)
        for l, f in self.F.items():
            m = lb == l
            if m.any(): d[m], c[m] = poke(p[v[m]], lb[m], L, tree(q, f), margin)
        return d, c
