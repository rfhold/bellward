"""Fit every necklace to every neck: against the loose tunic and skin, and against K03, K05 and K07. Writes neck.json (across, up, front to back, then up, forward offset, pitch)."""
import sys, json, pathlib; sys.dont_write_bytecode = True; sys.path.insert(0, str(pathlib.Path(__file__).parent))
import numpy as np, base, draw, place, poke
from mathutils import Vector
out = json.loads((base.HERE / 'neck.json').read_text())
for n in base.KEEPERS:
    k = base.Keeper(n); D = k.pose('rest'); n
    for mode in draw.args()[0].split(','):
        S = [poke.tree(k.p, k.f[k.faces(hair=None)])] if mode == 'clothes' else [poke.tree(*poke.merge(D, base.armor(k, a))) for a in ('K03', 'K05', 'K07')] + [poke.tree(k.p, k.f[k.faces(hair=None, torso='fitted', skirt=None)])]
        P, w = [], []; ax = k.at['Neck'][2]
        for i in [f'Q0{v}' for v in range(1, 8)]:
            for q in base.Glb(base.item_file(i)).parts():
                p = (np.c_[q['p'], np.ones(len(q['p']))] @ q['world'].T)[:, :3]; p = np.unique(p.round(4), axis=0); p = p[::max(1, len(p) // 40)]; P.append(p); w += [1. if q['name'] == 'Cord' else .35] * len(p)
        P, w = np.concatenate(P), np.array(w); lo, hi = np.array([.85, .92, .85, -.06, -.05, -20]), np.array([1.7, 1.2, 1.8, .08, .05, 20]); rnd = np.random.default_rng(3)

        def cost(x):
            if (x < lo).any() or (x > hi).any(): return 1e9
            M = place.neck(k, x); q = P @ M[:3, :3].T + M[:3, 3]; c = 0
            for v, z in zip(q, w):
                d = 9; v = Vector(v)
                for T in S:
                    a, nr, _, r = T.find_nearest(v, .1)
                    if a is not None: d = min(d, r if (v - a).dot(nr) > 0 else -r)
                if mode == 'armor':   # plates have an inner face, so also ask whether anything lies outside the point
                    e = Vector((v.x, .02, v.z - ax)).normalized()
                    for T in S:
                        _, _, _, r = T.ray_cast(v, e, .3)
                        if r is not None: d = min(d, -min(r, .08))
                d = min(d, .1); c += z * ((max(0, .002 - d) * 100) ** 2 * 5 + (max(0, d - .012) * 100) ** 2 * .3)
            return c / w.sum() * 100 + 6 * abs(x[0] - x[2]) + 15 * abs(x[1] - 1)
        x0 = np.array([1.1, 1., 1.1, 0, 0, 0] if mode == 'clothes' else [1.45, 1, 1.5, .03, 0, 5]); sd = np.array([.15, .06, .15, .02, .015, 6]); pool = sorted([(cost(x), tuple(x)) for x in [x0] + [np.clip(x0 + rnd.normal(size=6) * sd, lo, hi) for _ in range(90)]])[:4]; done = []
        for best, x in pool:
            x = np.array(x); s = .5
            while s > .03:   # random pattern search
                hits = 0
                for _ in range(22):
                    y = x + rnd.normal(size=6) * sd * s; c = cost(y)
                    if c < best: x, best, hits = y, c, hits + 1
                s *= 1.1 if hits > 4 else .7
            done.append((best, x))
        best, x = min(done, key=lambda t: t[0]); x = [round(float(v), 4) for v in x]; print('ROW', n, mode, x, round(best, 1), flush=True)
        for i in range(1, 8): out[n].setdefault(f'Q0{i}', {})[mode] = x
(base.HERE / 'neck.json').write_text(json.dumps(out, indent=0))
