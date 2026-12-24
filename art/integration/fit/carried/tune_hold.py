"""Search carry directions that keep clear of the clothes. tune_hold.py TYPE,... ; prints the best few per type."""
import sys, json, itertools, pathlib; sys.dont_write_bytecode = True; sys.path.insert(0, str(pathlib.Path(__file__).parent))
import numpy as np, base, draw, place, poke, poses, aim
fit = json.loads((base.HERE / 'fit.json').read_text()); Q = ['idle 0', 'idle 40', 'walk 0', 'walk 2', 'walk 4', 'walk 6', 'run 0', 'run 2', 'run 4', 'run 6']; WT = [2, 2, 1, 1, 1, 1, .5, .5, .5, .5]
S = {'A': ('A04', 'A05'), 'E': ('E01', 'E03'), 'F': ('F02',), 'I': ('I01', 'I02'), 'C': ('C01',)}
grid = {'A': [dict(forward=1, out=o, up=u) for o in (-.1, 0, .12, .25, .38) for u in (-.4, -.22, -.05)], 'F': [dict(forward=1, out=o, up=u) for o in (-.1, .1, .3) for u in (0, .28, .6)],
        'E': [dict(up=1, forward=f, out=o) for f in (-.2, -.08, .05, .12, .25) for o in (-.12, -.05, .05, .12)], 'I': [dict(up=1, forward=f, out=o) for f in (-.1, .15, .42, .8) for o in (-.15, 0, .15)], 'C': [dict(forward=.92, up=u, out=o) for u in (.1, .3, .5) for o in (0, .12, .25)]}
C = {}
for n in base.KEEPERS:
    k = base.Keeper(n); names = np.array(k.joints); T0 = k.faces(); m = names[k.j[k.f[T0]][np.arange(len(T0)), 0, k.w[k.f[T0]][:, 0].argmax(1)]]
    for s in 'LR':
        for q in Q: D = k.pose(q); C[n, s, q] = (k, D, poses.palms(k, D), poke.tree(k.skin(D), k.f[T0[~np.isin(m, ['Hand.' + s, 'Forearm.' + s])]]))
for t in draw.args()[0].split(','):
    s = 'L' if t == 'C' else 'R'; res = []
    for spec in grid[t]:
        for out in (0, .012, .025):
            c = []
            for n in base.KEEPERS:
                e = 0
                for i in S[t]:
                    g = base.Glb(base.item_file(i)); q_ = fit[n][i]
                    for q, w in zip(Q, WT):
                        k, D, pl, B = C[n, s, q]; r = json.loads(json.dumps(aim.AIMS[t]['carry'])); r['Y'] = spec; b = k.joints.index('Hand.' + s); E = aim.apply(D, b, aim.turned(k, D, q_['grip'], r, pl)); sh = np.eye(4); sh[:3, 3] = D[b][:3, :3] @ [out * (1 if s == 'L' else -1), 0, 0]; E[b] = sh @ E[b]
                        P, F = poke.merge(E, base.carry(k, g, q_['parts'])); e += w * len({x for x, _ in poke.tree(P, F).overlap(B)})
                c.append(round(e))
            res.append((sum(c), max(c), spec, out, c))
    for r in sorted(res, key=lambda r: r[0])[:5]: print('BEST', t, r)
