"""seen.py BONES.npz ITEM,.. [KEEPER,..]: lining seen from its back in real game poses, in square centimetres per view.
Rays from 14 directions, 12 mm apart. A lining faces the body, so its back shows only where it has come through the outside."""
import sys; sys.path.insert(0, __file__.rsplit('/', 1)[0])
from measure import *
a = sys.argv[sys.argv.index('--')+1:]; Z = np.load(a[0]); FIT = json.loads((HERE / 'fit.json').read_text()); KS = a[2].split(',') if len(a) > 2 else KEEPERS
if __name__ == '__main__':
    VIEW = [Vector((math.sin(y) * math.cos(e), math.sin(e), math.cos(y) * math.cos(e))) for e in (.1, .8) for y in np.radians(range(0, 360, 52))]
    for t in a[1].split(','):
        it = Item(t); lin = np.array(['lining' in it.mats[m][0] for m in it.M]); tot = {}; worst = (0,)
        for kn in KS:
            k = Keeper(kn); n = KEEPERS.index(kn); pl = Placed(it, k, FIT[kn][t]['parts'])
            for key in Z.files:
                if not key.startswith(f'{n}|') or not key.endswith('|body'): continue
                act = key.split('|')[1]; M = Z[key].astype(float)
                for f in np.linspace(9, len(M) - 2, 4).astype(int):
                    p = pl.pose(dict(zip(k.names, M[f]))); T = tree(p, it.F); c = p.mean(0); s = 0
                    for v in VIEW:
                        x = v.cross(Vector((0, 1, 0))).normalized(); y = x.cross(v); u = (p - c); X, Y = u @ np.array(x), u @ np.array(y); o = Vector(c) + v * 3
                        for gx in np.arange(X.min(), X.max(), .012):
                            for gy in np.arange(Y.min(), Y.max(), .012):
                                h = T.ray_cast(o + x * gx + y * gy, -v)
                                if h[2] is not None and lin[h[2]] and h[1].dot(v) < 0: s += 1
                    s *= 1.44 / len(VIEW); tot[act] = max(tot.get(act, 0), s)
                    if s > worst[0]: worst = (round(s, 1), kn, act, int(f))
        print('SEEN', t, 'worst', worst, {q: round(v, 1) for q, v in tot.items()}, flush=True)
