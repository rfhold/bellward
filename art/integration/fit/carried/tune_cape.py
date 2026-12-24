"""tune_cape.py KEEPER...: coordinate search for the cape placement, against clothes and against armour. Prints rows for place.py."""
import sys, json, pathlib; sys.dont_write_bytecode = True; sys.path.insert(0, str(pathlib.Path(__file__).parent))
import numpy as np, base, draw, place, poke
POSES = ['rest', 'idle 0', 'walk 0', 'walk 2', 'walk 6', 'run 2', 'run 6']; WT = [2, 2, 1, 1, 1, .3, .3]
for n in draw.args():
    k = base.Keeper(n); DD = {q: k.pose(q) for q in POSES}; capes = {i: base.Glb(base.item_file(i)) for i in ('O01', 'O02', 'O03')}
    for mode in ('armor',):
        body = {}
        for q in POSES:
            P = k.skin(DD[q])
            if mode == 'clothes': f = k.faces(hair=None); body[q] = [(P, k.f[f], poke.tree(P, k.f[f]))]
            else: body[q] = [(P, F, poke.tree(P, F)) for P, F in (poke.merge(DD[q], base.armor(k, a)) for a in ('K03', 'K05', 'K07'))]
        lim = [(1., 1.65), (.94, 1.12), (1., 1.75), (-.02, .08), (-.06, .05), (1, 1.28), (-.03, .025), (0, .13)]
        def cost(x):
            if any(not a <= v <= b for v, (a, b) in zip(x, lim)): return 1e9
            t = 0
            for i, g in capes.items():
                ps = base.carry(k, g, place.cape(k, i, g, x)['parts'])
                for q, w in zip(POSES, WT):
                    T = poke.tree(*poke.merge(DD[q], ps))
                    for P, F, O in body[q]: t += w * len(poke.pokes(P, F, T, .13, O))
            s = np.array(x); return t / 3 + 260 * (max(s[0] - 1, 0) + max(s[2] - 1, 0) + abs(s[1] - 1)) + 350 * abs(s[3]) + 500 * (abs(s[4]) + abs(s[6])) + 150 * s[7] + 150 * abs(s[5] - 1)
        x = list(place.CAPE[n]['armor']); best = cost(x); step = [.06, .04, .06, .03, .02, .06, .01, .03]
        for r in range(3):
            for d in range(8):
                for sg in (1, -1):
                    while True:
                        y = list(x); y[d] += sg * step[d]; c = cost(y)
                        if c < best - 1: x, best = y, c
                        else: break
            step = [s / 2 for s in step] if r else step
        print('ROW', n, mode, [round(float(v), 3) for v in x], round(best), flush=True)
