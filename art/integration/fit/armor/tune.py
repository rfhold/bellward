"""tune.py KEEPER,.. ID,.. [groups]: coordinate descent on tune.json. Cost = millimetres of poke-through in rest, idle and walk + scale + offset."""
import sys, time; sys.path.insert(0, __file__.rsplit('/', 1)[0])
from measure import *
import rows
a = sys.argv[sys.argv.index('--')+1:]; T = rows.load(); GR = a[2].split(',') if len(a) > 2 else None; ARM = bool(GR) and GR[0] in ('Sleeve', 'UpperArm', 'Forearm')   # arms are fitted against real game poses as well
GROUPS = lambda t: (['Mantle'] if GR == ['Mantle'] else ['Head']) if t[0] == 'J' else ['Chest', 'UpperArm.L', 'UpperArm.R', 'Forearm.L', 'Forearm.R'] if t < 'K06' and t[0] == 'K' else ['Body'] if t == 'K06' else ['Body', 'Sleeve.L', 'Sleeve.R'] if t == 'K07' else ['Hips', 'Thigh.L', 'Thigh.R', 'Shin.L', 'Shin.R'] if t < 'L06' and t[0] == 'L' else (['Waist'] if GR == ['Waist'] else ['Low.L', 'Low.R'] if GR == ['Low'] else ['Body']) if t[0] == 'L' else ['Foot.L', 'Foot.R'] if t[0] == 'M' else (['Cuff.L', 'Cuff.R'] if GR == ['Cuff'] else ['Hand.L', 'Hand.R'])
FR = [('Standing', .25), ('Walking', 1/8), ('Walking', 5/8)]
for kn in a[0].split(','):
    k = Keeper(kn); B = Body(k); fr = [(D, k.skin(D), B.lines(D)) for D in [k.clip(None, 0)] + [k.clip(*f) for f in FR] + ([d for _, d in game(k)] if ARM else [])]
    for t in a[1].split(','):
        t0 = time.time(); it = Item(t); F = k.F[k.tris(**states(['K01', 'L01'] if t[0] == 'L' else ['K01', t]))]; v = np.unique(F); lb = B.lt[v]; m = covered(k, B, t, v, lb); v, lb = v[m], lb[m]; m = dedupe(k.V, v, lb); v, lb = v[m], lb[m]; row = T[kn][t]; sh = Shells(Placed(it, k, rows.parts(t, k, row, it.nodes, it.at)))
        extra = []   # inner garments that must also stay inside: belts under chest items, forearm plates inside glove cuffs
        def inner(tag, pick): i = Item(tag); q = Placed(i, k, rows.parts(tag, k, T[kn][tag], i.nodes, i.at)); r = q.pose(k.clip(None, 0)); ix = np.where(pick(i, r))[0]; ix = ix[dedupe(r, ix, np.zeros(len(ix)))]; extra.append((q, ix, [q.pose(f[0])[ix] for f in fr]))
        if t[0] == 'K':
            for u in (('L0' + t[2],) if t < 'K06' else ('L06', 'L07')): inner(u, (lambda i, r: (r[:, 1] > .9) & np.array([n.startswith(('Belt', 'Padding', 'Buckle', 'Square')) for n in i.nodes])[i.ni]) if t < 'K06' else (lambda i, r: r[:, 1] > .80))
        if t[0] == 'N' and GR == ['Cuff']:
            gone = set(sh.it.nodes) and None; sh.F = {l: sh.it.F[np.array([n.startswith('Cuff') for n in sh.it.nodes])[sh.it.ni[sh.it.F[:, 0]]]] for l in ('Forearm.L', 'Forearm.R')}
            for u in ('K01', 'K02', 'K03', 'K04', 'K05'): inner(u, lambda i, r: np.array([n.startswith('Forearm plate') for n in i.nodes])[i.ni] & (r[:, 1] < k.head['Hand.L'][1] + .13))
        if t == 'J07' and GR == ['Mantle']:
            F = k.F[k.tris()]; v = np.unique(F); lb = B.lt[v]; m = (k.V[v, 1] > 1.28) & (lb != 'Head'); v = v[m]; v = v[dedupe(k.V, v, lb[m])]; lb = np.full(len(v), 'Trunk'); f = sh.it.F[np.array([n != 'Leather hood' for n in sh.it.nodes])[sh.it.ni[sh.it.F[:, 0]]]]; sh.F = {'Trunk': f}; inner('K07', lambda i, r: (r[:, 1] > 1.30) & np.array([n.startswith('Jerkin') for n in i.nodes])[i.ni])
        if t[0] == 'L' and GR == ['Low']:   # boot tops stay inside the trouser cuffs
            for u in ('M01', 'M02', 'M03', 'M04', 'M05'): inner(u, lambda i, r: r[:, 1] > .27)
        def poke_cost():
            pl = Placed(it, k, rows.parts(t, k, row, it.nodes, it.at)); s = 0; n = 0
            for D, p, L in fr: d, c = sh.poke(pl.pose(D), p, v, lb, L, .003); s += (np.minimum(d, .03) * np.where(c % 2, .3, 1)).sum() * 1000; n += (c > 0).sum()
            for q, ix, ps in extra:
                for (D, p, L), pp in zip(fr, ps):
                    l = np.full(len(ix), 'Trunk') if t[0] in 'KJ' else np.where(pp[:, 0] > D['Hips'][0, 3], 'Shin.L', 'Shin.R') if t[0] == 'L' else np.where(pp[:, 0] > D['Chest'][0, 3], 'Forearm.L', 'Forearm.R'); d, c = sh.poke(pl.pose(D), pp, np.arange(len(ix)), l, L, .002); s += (np.minimum(d, .03) * np.where(c % 2, .3, 1)).sum() * (300 if t[0] == 'K' else 600); n += (c > 0).sum()
            return s / len(fr), n
        pairs = {}
        for n in GROUPS(t): pairs.setdefault(n.split('.')[0], []).append(n)
        g = [n for q, s in pairs.items() if not GR or q in GR for n in s]; src = {}
        for n in g:
            q = n.split('.')[0]; r = rows.get(row, q, n[len(q):]) if q != 'Cuff' or n in row else json.loads(json.dumps(rows.get(row, 'Hand', n[4:]))); r['scale'] = [float(s) for s in np.ones(3) * np.array(r['scale'], float)]; r['offset'] = [float(s) for s in r['offset']]; row[n] = r; src[n] = (list(r['scale']), list(r['offset']))
        P = [([n for n in pairs[q] if n in g], 'scale', i) for q in pairs if pairs[q][0] in g for i in (0, 2)] + [([n], 'offset', i) for n in g for i in ((0, 1, 2) if n == 'Mantle' else (0, 2)) if i or '.' in n or kn == 'hearth-keeper']
        low = 1. if GR != ['Waist'] else .72
        cap = lambda n: {'Shin': 1.3, 'Thigh': 1.3, 'UpperArm': 1.5, 'Forearm': 1.6, 'Cuff': 1.12 * max(T[kn][t].get('Hand' + n[4:], {'scale': [2]})['scale'])}.get(n.split('.')[0], 1.45)
        for n in g: row[n]['scale'] = [min(s, cap(n)) for s in row[n]['scale']]
        def cost():
            s, n = poke_cost(); q = 0
            for n_ in g: r = row[n_]; q += (25 if '.' not in n_ else 8) * (r['scale'][0] + r['scale'][2]); q += 30 * sum(abs(u - w) for u, w in zip(r['offset'], src[n_][1]))
            return .3 * s + q, s, n
        best = cost(); first = best; step = dict(scale=.06, offset=.012)
        for rnd in range(8):
            moved = False
            for ns, key, i in P:
                for sg in (1, -1):
                    while True:
                        old = [row[n][key][i] for n in ns]; new = [round(o + sg * step[key], 4) for o in old]
                        if key == 'scale' and not low <= new[0] <= cap(ns[0]) or key == 'offset' and abs(new[0] - src[ns[0]][1][i]) > (.07 if ns[0][:6] == 'Sleeve' else .015 if ns[0][:4] == 'Shin' or ns[0] == 'Mantle' and i == 1 else .04): break
                        for n, w in zip(ns, new): row[n][key][i] = w
                        c = cost()
                        if c[0] < best[0] - 1e-6: best = c; moved = True
                        else:
                            for n, w in zip(ns, old): row[n][key][i] = w
                            break
            if not moved:
                step = {q: w / 2 for q, w in step.items()}
                if step['scale'] < .012: break
        print('TUNED', kn, t, 'poke mm/points', [round(q, 1) for q in first[1:]], '->', [round(q, 1) for q in best[1:]], {x: (row[x]['scale'], row[x]['offset']) for x in g}, f'{time.time()-t0:.0f}s', flush=True)
        now = rows.load(); now[kn][t] = row; (HERE / 'tune.json').write_text(json.dumps(now, indent=1))
