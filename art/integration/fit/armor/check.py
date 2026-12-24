"""check.py [KEEPER,..]: reads only fit.json, items/ and the source GLBs; merges its counts into check.json.
through = body points that sit more than 3 mm outside the plate meant to hide them AND can be seen; worst = deepest in mm."""
import sys; sys.path.insert(0, __file__.rsplit('/', 1)[0])
from measure import *
a = sys.argv[sys.argv.index('--')+1:] if '--' in sys.argv else []; FIT = json.loads((HERE / 'fit.json').read_text()); f = HERE / 'check.json'; OUT = json.loads(f.read_text()) if f.exists() else {}
SETS = {'1': ['J01','K01','L01','M01','N01'], '2': ['J02','K02','L02','M02','N02'], '3': ['J03','K03','L03','M04','N02'], '4': ['J04','K04','L04','M05','N03'], '5': ['J05','K05','L05','M03','N01'], 'cloth': ['J07','K07','L07','M01','N01'], 'linen': ['J06','K06','L06','M02'], 'mixed': ['K03','L07','M04','N03']}
I = {t: Item(t) for t in ITEMS}; grp = lambda n: n.split(' ')[0] if n.split(' ')[0] in ('rest', 'idle', 'walk', 'run', 'crouch', 'jump') else n
def ring(q, F, y0, y1, c, how):
    """Highest (or lowest) point of a surface in 16 directions round the waist."""
    P = np.concatenate([q[F].mean(1)] + [q[F[:, i]] for i in range(3)] + [(q[F[:, i]] + q[F[:, i-1]]) / 2 for i in range(3)]); P = P[(P[:, 1] > y0) & (P[:, 1] < y1)]; s = ((np.arctan2(P[:, 0] - c[0], P[:, 2] - c[2]) + math.pi) / (2 * math.pi) * 16).astype(int) % 16
    return np.array([how(P[s == i, 1]) if (s == i).any() else np.nan for i in range(16)])
for kn in (a[0].split(',') if a else KEEPERS):
    k = Keeper(kn); B = Body(k); PL = {t: Placed(I[t], k, FIT[kn][t]['parts']) for t in ITEMS}; POSES = [(n, k.clip(c, u)) for n, c, u in CLIPS + MOVE] + acts(k); res = {'items': {}, 'waist gap mm (chest hem above trouser top, worst of rest, idle, walk)': {}, 'sets': {}}
    SK = {n: (k.skin(D), B.lines(D)) for n, D in POSES}
    def test(t, worn, names):
        F = k.F[k.tris(**states(worn))]; v = np.unique(F); lb = B.lt[v]; m = covered(k, B, t, v, lb); v, lb = v[m], lb[m]; m = dedupe(k.V, v, lb); v, lb = v[m], lb[m]
        if t[0] == 'L' and any(w[0] == 'M' for w in worn): m = k.V[v, 1] > .30; v, lb = v[m], lb[m]
        sh = Shells(PL[t]); out = {}
        for n, D in POSES:
            if names and grp(n) not in names: continue
            p, L = SK[n]; q = {w: PL[w].pose(D) for w in worn}; d, c = sh.poke(q[t], p, v, lb, L, .003); hit = np.where((d > .003) & (c % 2 == 1))[0]; see = []
            if len(hit):
                T = [tree(q[w], PL[w].it.F[itris(PL[w].it, worn)]) for w in worn]
                for i in hit:
                    u = inward(p[v[i]][None], L[lb[i]])[0][0] - p[v[i]]; nr = Vector(-u).normalized(); o = Vector(p[v[i]]) + nr * .0005
                    if any(x.dot(nr) > .05 and all(tr.ray_cast(o, x)[0] is None for tr in T) for x in DIRS): see.append(d[i])
            g = out.setdefault(grp(n), {'through': 0, 'worst': 0}); g['through'] = max(g['through'], len(see)); g['worst'] = max(g['worst'], round(max(see, default=0) * 1000, 1))
        out['points'] = len(v); return out
    for t in ITEMS:
        r = res['items'][t] = test(t, [t], None); it = I[t]
        if t in OWN:   # longest edge growth in motion: spikes
            e = np.unique(np.sort(np.concatenate([it.F[:, [0, 1]], it.F[:, [1, 2]], it.F[:, [2, 0]]]), 1), axis=0); q0 = PL[t].pose(POSES[0][1]); l0 = np.linalg.norm(q0[e[:, 0]] - q0[e[:, 1]], axis=1); w = {}
            for n, D in POSES: q = PL[t].pose(D); l = np.linalg.norm(q[e[:, 0]] - q[e[:, 1]], axis=1); w[grp(n)] = max(w.get(grp(n), 0), round(float((l - l0).max() * 1000)))
            r['edge growth mm'] = w
        if 'K00' < t < 'K06':   # pauldron triangles crossing head or neck
            pn = np.array([n.startswith('Pauldron') for n in it.nodes])[it.ni]; F = k.F[k.tris(**states([t]))]; hd = np.isin(k.dom, list(HEAD)); hF = F[hd[F].all(1)]; r['pauldron in head'] = {n: len({i for i, _ in tree(PL[t].pose(D), it.F[pn[it.F[:, 0]]]).overlap(tree(SK[n][0], hF))}) for n, D in POSES if n in ACTS}
    for t in ITEMS[7:14]:
        for u in ITEMS[14:21]:
            w = -99
            for n, D in POSES:
                if grp(n) not in ('rest', 'idle', 'walk'): continue
                c = app(D['Hips'], k.head['Hips']); hem = ring(PL[t].pose(D), Shells(PL[t]).F['Trunk'], .6, 1.4, c, np.min); q = PL[u].pose(D); top = ring(q, Shells(PL[u]).F['Trunk'], .8, 1.3, c, np.max); w = max(w, float(np.nanmax(hem - top)) * 1000)
            res['waist gap mm (chest hem above trouser top, worst of rest, idle, walk)'][f'{t}+{u}'] = round(w)
    for s, worn in SETS.items(): res['sets'][s] = {t: {g: x['through'] for g, x in test(t, worn, ('rest', 'idle', 'walk')).items() if g != 'points'} for t in worn}
    OUT[kn] = res; f.write_text(json.dumps(OUT, indent=1)); q = [(x['through'], x['worst'], t, g) for t, r in res['items'].items() for g, x in r.items() if g in ('rest', 'idle', 'walk')]; calm = {t: max(z[0] for z in q if z[2] == t) for t in res['items']}
    print('CHECK', kn, 'calm, item alone:', {t: (c, max(z[1] for z in q if z[2] == t)) for t, c in calm.items() if c}, '| sets:', {s: {t: max(g.values()) for t, g in r.items() if max(g.values())} for s, r in res['sets'].items()}); W = list(res['waist gap mm (chest hem above trouser top, worst of rest, idle, walk)'].items()); print('CHECK   waist gaps over 0:', {x: g for x, g in W if g > 0}); print('CHECK   edge growth:', {t: r['edge growth mm'] for t, r in res['items'].items() if t in OWN}, '| pauldron in head:', {t: r['pauldron in head'] for t, r in res['items'].items() if 'pauldron in head' in r}, flush=True)
