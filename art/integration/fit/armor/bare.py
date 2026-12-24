"""bare.py KEEPER,.. ID,.. FIT.json ..  or  bare.py KEEPER,.. ID,.. tune
Arm skin or shirt seen through a chest item in real game poses (poses-full.npz), cm2 per view: mean over poses and worst pose. 12 views, 8 mm rays.
Counted from 4 cm under the shoulder to where the sleeve ends (K01-K05: 6.5 cm above the wrist; below that the wrist is bare by design).
tune: small steps on the arm offsets in tune.json, sizes stay."""
import sys; sys.path.insert(0, __file__.rsplit('/', 1)[0])
from measure import *
import rows
VIEW = [Vector((math.sin(y) * math.cos(e), math.sin(e), math.cos(y) * math.cos(e))) for e in (.25, .8) for y in np.radians(range(0, 360, 60))]
class Bare:
    def __init__(self, t, kn, step=.008):
        self.it, self.k, self.step = Item(t), Keeper(kn), step; k = self.k; B = Body(k); F = self.F = k.F[k.tris(**states([t]))]; lb = B.lt[F]; y = k.V[F][:, :, 1].mean(1); e = k.head['Forearm.L'][1]
        lo = k.head['Hand.L'][1] + .065 if t < 'K06' else e - .03 if t == 'K07' else e + .02; hi = k.head['UpperArm.L'][1] - .04
        self.arm = np.isin(lb, ['UpperArm.L', 'UpperArm.R', 'Forearm.L', 'Forearm.R']).all(1) & (y > lo) & (y < hi); self.P = []
        for n, D in [('rest', k.clip(None, 0))] + game(k):
            p = k.skin(D); T = tree(p, F); fa = np.unique(F[self.arm]); c = p[fa].mean(0); R = []
            for v in VIEW:
                X = v.cross(Vector((0, 1, 0))).normalized(); Y = X.cross(v); u = p[fa] - c; U, W = u @ np.array(X), u @ np.array(Y); o = Vector(c) + v * 3
                for gx in np.arange(U.min(), U.max(), step):
                    for gy in np.arange(W.min(), W.max(), step):
                        s = o + X * gx + Y * gy; h = T.ray_cast(s, -v)
                        if h[2] is not None and self.arm[h[2]]: R.append((s, -v, h[3]))
            self.P.append((n, D, R))
    def seen(self, parts):
        pl = Placed(self.it, self.k, parts); r = {}
        for n, D, R in self.P: T = tree(pl.pose(D), self.it.F); r[n] = sum(T.ray_cast(s, v, d)[0] is None for s, v, d in R) * (self.step * 100) ** 2 / len(VIEW)
        return r
def text(r): w = max(r, key=r.get); return f'mean {np.mean(list(r.values())):.1f} worst {r[w]:.1f} ({w})'
if __name__ == '__main__':
    a = sys.argv[sys.argv.index('--')+1:]
    for t in a[1].split(','):
        for kn in a[0].split(','):
            if a[2] != 'tune': b = Bare(t, kn); print('BARE', t, kn, ' -> '.join(text(b.seen(json.loads(open(f).read())[kn][t]['parts'])) for f in a[2:]), flush=True); continue
            b = Bare(t, kn, .012); T = rows.load(); row = T[kn][t]; src = json.loads(json.dumps(row)); G_ = ['Sleeve.L', 'Sleeve.R'] if t == 'K07' else ['UpperArm.L', 'UpperArm.R', 'Forearm.L', 'Forearm.R']; it = b.it
            for g in G_: q = g.split('.')[0]; row[g] = rows.get(row, q, g[len(q):]); row[g]['offset'] = [float(x) for x in row[g]['offset']]
            org = {g: list(row[g]['offset']) for g in G_}
            def cost(): r = b.seen(rows.parts(t, b.k, row, it.nodes, it.at)); return float(np.mean(list(r.values())) + 40 * sum(abs(x - y) for g in G_ for x, y in zip(row[g]['offset'], org[g])))
            best = first = cost()
            for st in (.012, .006):
                for _ in range(2):
                    m = False
                    for g in G_:
                        for i in (0, 2):
                            for sg in (1, -1):
                                while abs(row[g]['offset'][i] + sg * st - org[g][i]) <= .031:
                                    row[g]['offset'][i] = round(row[g]['offset'][i] + sg * st, 4); c = cost()
                                    if c < best - .02: best = c; m = True
                                    else: row[g]['offset'][i] = round(row[g]['offset'][i] - sg * st, 4); break
                    if not m: break
            now = rows.load(); now[kn][t] = row; (HERE / 'tune.json').write_text(json.dumps(now, indent=1)); print('BARED', t, kn, round(first, 2), '->', round(best, 2), {g: row[g]['offset'] for g in G_}, flush=True)
