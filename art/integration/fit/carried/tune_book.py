"""Search the book's carry: toe-out angle, distance from the leg, for every Keeper."""
import sys, pathlib; sys.dont_write_bytecode = True; sys.path.insert(0, str(pathlib.Path(__file__).parent))
import numpy as np, base, hold, poke
Q = {'rest': 1, 'idle 0': 2, 'idle 40': 2, 'walk 0': 1, 'walk 2': 1, 'walk 4': 1, 'walk 6': 1, 'run 2': .5, 'run 6': .5}; g = base.Glb(base.item_file('G03'))
for n in base.KEEPERS:
    k = base.Keeper(n); names = np.array(k.joints); T = k.faces(); m = names[k.j[k.f[T]][np.arange(len(T)), 0, k.w[k.f[T]][:, 0].argmax(1)]]; F0 = k.f[T[~np.isin(m, ['Hand.L', 'Forearm.L'])]]; P = {q: k.pose(q) for q in Q}; B = {q: poke.tree(k.skin(E), F0) for q, E in P.items()}; palm = hold.hand(k, 'L')['palm']; res = []
    for toe in (0, 15, 30, 45, 60):
        for lean in (0, 15, 30):
            for off in (.034, .045, .06):
                a, b = np.radians([toe, lean]); Y = np.array([0, 0, 1.]); X = -hold.UP; R = base.turn((0, 1, 0), toe) @ base.turn((0, 0, 1), lean) @ hold.frame(Y, X=X)
                parts = hold.rows(g, hold.put(palm + [off, 0, 0], R, .85, (-.172, .08, .05)), 'Hand.L'); c = 0
                for q, w in Q.items(): c += w * len({x for x, _ in poke.tree(*poke.merge(P[q], base.carry(k, g, parts))).overlap(B[q])})
                res.append((round(c), toe, lean, off))
    z = [r for r in res if r[1:3] == (0, 0)]; print('BOOK', n, 'now', z, 'best', sorted(res, key=lambda r: r[0] + r[1] * .4 + r[2] * .4 + r[3] * 1500)[:3])
