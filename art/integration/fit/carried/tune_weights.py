"""Search the shared cape weights and per-Keeper depth: body through the cape, plus gaps opening between neighbouring pieces."""
import sys, json, pathlib; sys.dont_write_bytecode = True; sys.path.insert(0, str(pathlib.Path(__file__).parent))
import numpy as np, base, cape, place, poke
from mathutils.kdtree import KDTree
Q = {'idle 0': 3, 'walk 0': 2, 'walk 2': 2, 'walk 4': 2, 'walk 6': 2, 'run 2': .7, 'run 6': .7}; ks = {n: base.Keeper(n) for n in ('ratcatcher', 'hearth-keeper', 'drover')}; body = {}; items = {}
for n, k in ks.items():
    for q in Q: E = k.pose(q); body[n, q] = (E, k.skin(E), k.f[k.faces(hair=None)])
for i in ('O01', 'O03'):
    g = base.Glb(base.item_file(i)); P, F, o = [], [], 0
    for x in g.parts(): P.append(x['p']); F.append(x['f'] + o); o += len(x['p'])
    P, F = np.concatenate(P).astype(float), np.concatenate(F); lab = np.arange(len(P))
    while True:
        m = np.minimum.reduceat(lab[F].ravel(), np.arange(0, F.size, 3)); z = lab.copy()
        for a in range(3): np.minimum.at(z, F[:, a], m)
        if (z == lab).all(): break
        lab = z
    t = KDTree(len(P)); [t.insert(p, a) for a, p in enumerate(P)]; t.balance(); pr = [(a, b) for a in range(0, len(P), 3) for _, b, d in t.find_n(P[a], 14) if lab[a] != lab[b] and .002 < d < .03]
    items[i] = (P, F, np.array(pr) if pr else np.zeros((0, 2), int)); print('pairs', i, len(pr))


def score(c, detail=False):
    hit = gap = 0
    for i, (P, F, pr) in items.items():
        J, w = cape.weights(P, c); d0 = np.linalg.norm(P[pr[:, 0]] - P[pr[:, 1]], axis=1); v = np.c_[P, np.ones(len(P))]
        for n, k in ks.items():
            x = list(place.CAPE[n]['clothes']); x[0] *= c[5]; x[2] *= c[6]; g = base.Glb(base.item_file(i)); M = {r['bone']: base.unflat(r['matrix']) for r in place.cape(k, i, g, x)['parts']}
            for q, s in Q.items():
                E, Pb, Fb = body[n, q]; A = np.array([E[k.joints.index(b)] @ M[b] for b in cape.JOINTS]); X = (np.einsum('nk,nkij->nij', w, A[J]) @ v[..., None])[:, :3, 0]
                hit += s * len(poke.pokes(Pb, Fb, poke.tree(X, F), .13)); d = np.linalg.norm(X[pr[:, 0]] - X[pr[:, 1]], axis=1) - d0 * 1.25; gap += s * np.clip(d - .012, 0, None).sum() * 40
    size = 900 * (c[5] - 1) + 500 * (c[6] - 1); return (round(hit), round(gap), round(size)) if detail else hit + gap + size


c = cape.SHAPE + [1., 1.]; best = score(c); print('START', best, score(c, True), flush=True); step = [.04, .05, .2, .3, .12, .05, .08]; lim = [(.02, .2), (.12, .5), (.1, .9), (0, .9), (.1, .6), (1, 1.15), (1, 1.3)]
for r in range(3):
    for a in range(7):
        for s in (1, -1):
            while True:
                t = list(c); t[a] = round(float(np.clip(t[a] + s * step[a], *lim[a])), 4)
                if t == c or t[1] - t[0] < .06: break
                v = score(t)
                if v >= best - .5: break
                c, best = t, v
    step = [x / 2 for x in step]; print('ROUND', c, best, score(c, True), flush=True)
