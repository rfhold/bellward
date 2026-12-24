"""where.py KEEPER ID [pose]: which body points poke through which part, by limb and place."""
import sys; sys.path.insert(0, __file__.rsplit('/', 1)[0])
from measure import *
import rows, collections
a = sys.argv[sys.argv.index('--')+1:]; k = Keeper(a[0]); B = Body(k); T = rows.load(); it = Item(a[1]); st = states([a[1]]); F = k.F[k.tris(**st)]; v = np.unique(F); D = k.clip(None, 0); p = k.skin(D); L = B.lines(D)
pl = Placed(it, k, rows.parts(a[1], k, T[a[0]][a[1]], it.nodes, it.at)); q = pl.pose(D); nf = it.ni[it.F[:, 0]]; lb = B.lt[v]; m = covered(k, B, a[1], v, lb); v, lb = v[m], lb[m]; m = dedupe(k.V, v, lb); v, lb = v[m], lb[m]; sh = Shells(pl)
C = collections.defaultdict(list)
for i, n in enumerate(it.nodes):
    s2 = Shells(pl); s2.F = {l: f[it.ni[f[:, 0]] == i] for l, f in sh.F.items()}; d, c = s2.poke(q, p, v, lb, L, .003)
    for j in np.where(c > 0)[0]: C[n, str(lb[j])].append((*k.V[v[j]].round(2).tolist(), int(d[j] * 1000), int(c[j])))
print('W points', len(v))
for q, x in sorted(C.items(), key=lambda t: -len(t[1])): x = sorted(set(x), key=lambda t: -t[3]); print('W', q, len(x), x[:3], x[len(x)//2:len(x)//2+2])
