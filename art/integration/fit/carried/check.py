"""Blender: count contacts for every human, item, state and pose. check.py [HUMAN ...] writes check.json."""
import sys, json, pathlib; sys.dont_write_bytecode = True; sys.path.insert(0, str(pathlib.Path(__file__).parent))
import numpy as np, aim, base, draw, place, poke, poses
from poses import MOVE, CLIPS, CASTS, ACT
fit = json.loads((base.HERE / 'fit.json').read_text()); f = base.HERE / 'check.json'; rep = json.loads(f.read_text()) if f.exists() else {}
for n in draw.args() or base.HUMANS:
    k = base.Human(n); names = np.array(k.joints); out = {}; T0 = k.faces(); main = names[k.j[k.f[T0]][np.arange(len(T0)), 0, k.w[k.f[T0]][:, 0].argmax(1)]]; torso0, torso1 = k.regions['torso']['loose']; sleeve = (T0 >= torso0 // 3) & (T0 < (torso0 + torso1) // 3)
    cache = {}

    def body(pose, side):
        """Everything except the gripping hand and forearm, and separately the head."""
        if (pose, side) not in cache:
            P = k.skin(k.pose(pose)); own = np.zeros(len(T0), bool)
            for s in side: own |= np.isin(main, ['Hand.' + s, 'Forearm.' + s]) | ((main == 'UpperArm.' + s) & ~sleeve)
            hd = np.isin(main, ['Head', 'Jaw', 'Brow.L', 'Brow.R', 'Lid.L', 'Lid.R', 'Cheek.L', 'Cheek.R', 'Lip.L', 'Lip.R'])
            cache[pose, side] = (poke.tree(P, k.f[T0[~own]]), poke.tree(P, k.f[T0[hd]]))
        return cache[pose, side]

    def test(i, state, ps, side, aimed=True):
        g = base.Glb(base.item_file(i)); r = {}
        for q in ps:
            _, E, parts = poses.place(fit, k, i, state, q, aimed); P, F = poke.merge(E, base.carry(k, g, parts)); t = poke.tree(P, F); b, h = body(q, side)
            r[q] = dict(body=len({x for x, _ in t.overlap(b)}), head=len({x for x, _ in t.overlap(h)}), low_cm=round(float(P[:, 1].min()) * 100, 1))
        return r
    for i in place.ALL:
        t = aim.family(i); o = out[i] = {}
        if t in 'ABCEFGHIM':
            both = t in 'CEIM'; s = 'L' if t in 'CGH' else 'R'; o['carry'] = test(i, 'carry', MOVE + CLIPS, s)
            if t in 'ABCEFIM': o['carry, bone only'] = test(i, 'carry', MOVE + CLIPS, s, False)
            st, ps = ACT[t]; o[st if t != 'H' else 'block'] = test(i, st, ps, 'LR' if both else s)
            if i[0] == 'B': o['left carry'] = test(i, 'left carry', MOVE + CLIPS, 'L'); o['left strike'] = test(i, 'left strike', ['left stab', 'left slash', 'left slash end'], 'L')
            if t in 'ABCEHIM' and not place.tool(i): o['back'] = test(i, 'back', ['rest'] + CASTS, '')
        if t == 'D': o['back'] = test(i, 'carry', MOVE + CLIPS + CASTS, ''); o['nocked'] = test(i, 'nocked', ['bow half', 'bow draw'], 'LR')
        if t == 'O':
            g = base.Glb(base.item_file(i))
            for lab, st, arm in (('tunic', 'carry', None), ('K07', 'armor', 'K07'), ('K03', 'armor', 'K03'), ('K05', 'armor', 'K05')):
                r = o[lab] = {}
                for q in MOVE + CLIPS + CASTS:
                    D = k.pose(q); C = poke.tree(*poke.merge(D, base.carry(k, g, poses.row(fit, k, i, st)['parts']))); P = k.skin(D); fc = k.f[k.faces(hair=None, **(dict(torso='fitted', skirt='fitted') if arm else {}))]; hits = len(poke.pokes(P, fc, C, .13)) if not arm else 0
                    if arm: A, F = poke.merge(D, base.armor(k, arm)); hits = len(poke.pokes(A, F, C, .13))
                    leg = np.isin(names[k.j[fc[:, 0], 0]], ['Thigh.L', 'Thigh.R', 'Shin.L', 'Shin.R', 'Foot.L', 'Foot.R']); r[q] = dict(through=hits, legs=len(poke.pokes(P, fc[leg], C, .13)))
        if t == 'Q':
            for lab, st, arm in (('tunic', 'carry', None), ('K03', 'armor', 'K03'), ('K05', 'armor', 'K05'), ('K07', 'armor', 'K07')):
                r = o[lab] = {}
                for q in ['rest', 'idle 0', 'walk 2', 'run 2', 'Crouching@0.5']:
                    D = k.pose(q); P, F = poke.merge(D, base.carry(k, base.Glb(base.item_file(i)), poses.row(fit, k, i, st)['parts'])); own = poke.tree(P, F)
                    B = poke.merge(D, base.armor(k, arm)) if arm else (k.skin(D), k.f[k.faces(hair=None)]); T = poke.tree(np.r_[B[0], P], np.r_[B[1], F + len(B[0])]); c = P[F].mean(1); nn = np.cross(P[F[:, 1]] - P[F[:, 0]], P[F[:, 2]] - P[F[:, 0]]); nn /= np.linalg.norm(nn, axis=1)[:, None] + 1e-12; see = tot = 0
                    for w in ([0, .5, .87], [.6, .5, .62], [-.6, .5, .62]):
                        m = np.where((nn @ w > .1) & (c[:, 2] > k.at['Neck'][2] + .06))[0]; tot += len(m); see += sum(T.ray_cast(poke.Vector(c[x] + nn[x] * 2e-4), poke.Vector(w), 1.)[0] is None for x in m)
                    r[q] = dict(hidden=100 - round(100 * see / max(tot, 1)))
        if t == 'P':
            for st, gl in (('carry', None), ('left', None), ('gloved', 'N01'), ('left gloved', 'N01')):
                D = k.pose('rest'); P, F = poke.merge(D, base.carry(k, base.Glb(base.item_file(i)), poses.row(fit, k, i, st)['parts'])); c = P[F].mean(1); nn = np.cross(P[F[:, 1]] - P[F[:, 0]], P[F[:, 2]] - P[F[:, 0]]); nn /= np.linalg.norm(nn, axis=1)[:, None] + 1e-12
                Bp, Bf = (k.skin(D), k.f[T0]) if not gl else poke.merge(D, base.armor(k, gl)); H = poke.tree(np.r_[Bp, P], np.r_[Bf, F + len(Bp)]); sun = 0
                for a, m in zip(c, nn): sun += H.ray_cast(poke.Vector(a + m * 2e-4), poke.Vector(m), .05)[0] is None
                o[st] = dict(open_share=round(sun / len(F), 2), scale=round(float(np.linalg.norm(base.unflat(poses.row(fit, k, i, st)['parts'][0]['matrix'])[:3, 0])), 2))
    rep[n] = out; f.write_text(json.dumps(rep, separators=(',', ':'))); print('DONE', n, flush=True)
