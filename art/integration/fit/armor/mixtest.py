"""mixtest.py: for each pauldron mix, pauldron triangles crossing the head, neck and breastplate in the arm poses, summed over Keepers and poses"""
import sys; sys.path.insert(0, __file__.rsplit('/', 1)[0])
from measure import *
import rows
T = rows.load(); mm = [0, .5, .75, .85, .9, 1.]
for t in ('K01', 'K02', 'K03', 'K04', 'K05'):
    it = Item(t); R = {m: [0, 0, 0, 0, 0.] for m in mm}; sl = np.array([n.startswith(('Sleeve', 'Upper arm')) for n in it.nodes])[it.ni]
    for kn in KEEPERS:
        k = Keeper(kn); P0 = rows.parts(t, k, T[kn][t], it.nodes, it.at); pn = np.array([n.startswith('Pauldron') for n in it.nodes])[it.ni]; bp = np.array([n.startswith(('Breastplate', 'Torso', 'Collar', 'Neck rim')) for n in it.nodes])[it.ni]; ix = np.where(pn)[0]; ix = ix[dedupe(it.V, ix, np.zeros(len(ix)))]
        F = k.F[k.tris(**states([t]))]; hd = np.isin(k.dom, list(HEAD)); hF = F[hd[F].all(1)]; bF = it.F[bp[it.F[:, 0]]]; arm = np.char.startswith(k.dom.astype(str), 'UpperArm') & (k.V[:, 1] > k.head['UpperArm.L'][1] - .04); av = np.intersect1d(np.unique(F), np.where(arm)[0]); av = av[dedupe(k.V, av, np.zeros(len(av)))]
        pF = it.F[pn[it.F[:, 0]]]
        for pose in ('cast raised', 'cast forward', 'sword windup', 'sword follow', 'bow draw', 'bow nock'):
            D = k.act(*ACTS[pose]); p = k.skin(D); th = tree(p, hF)
            for m in mm:
                for q in P0:
                    if 'mix' in q: q['mix'] = m
                q = Placed(it, k, P0).pose(D); a = len({i for i, _ in tree(q, pF).overlap(th)})
                b = len({i for i, _ in tree(q, pF).overlap(tree(q, bF))}); r = R[m]; r[0] += a; r[1] = max(r[1], a); r[2] += b; r[3] = max(r[3], b); r[4] += len({i for i, _ in tree(q, pF).overlap(tree(q, it.F[sl[it.F[:, 0]]]))});
    for m in mm: print('MIX', t, m, 'head+neck tris, worst %d %d' % tuple(R[m][:2]), 'breastplate tris, worst %d %d' % tuple(R[m][2:4]), 'arm tris %d' % R[m][4], flush=True)
