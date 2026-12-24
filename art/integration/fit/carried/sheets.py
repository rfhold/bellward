"""Blender: sheet-KEEPER.jpg pieces and motion.jpg pieces, written to the scratch folder; stack.py joins them. sheets.py keeper NAME | motion NAME"""
import sys, json, pathlib; sys.dont_write_bytecode = True; sys.path.insert(0, str(pathlib.Path(__file__).parent))
import numpy as np, base, draw, place, poses
kind, n = draw.args()[:2]; fit = json.loads((base.HERE / 'fit.json').read_text()); k = base.Keeper(n); OUT = base.WORK / 'sheet'; OUT.mkdir(exist_ok=True); name = {l.split(',')[0]: l.split(',')[1] for l in (base.G / 'tanner-v1/catalog.csv').read_text().splitlines()}


def worn(i, state, pose, at, yaw, arm=(), region=None, aimed=True, crop=None, above=None):
    D, E, parts = poses.place(fit, k, i, state, pose, aimed); st = {}
    if any(x[0] == 'K' for x in arm): st = dict(torso='fitted', skirt='fitted')
    if any(x[0] == 'N' for x in arm): st['hands'] = 'empty'
    t = k.faces(**st); t = t[region(k, t)] if region else t; len(t) and draw.keeper(k, D, t, at, yaw); pc = base.carry(k, base.Glb(base.item_file(i)), parts); draw.pieces(E, pc, at, yaw)
    for x in arm:
        ps = [q for q in base.armor(k, x) if not crop or k.joints[q['j'][0, 0]].endswith(crop)]
        if above:
            for q in ps: q['f'] = q['f'][base.posed(D, q)[q['f']].mean(1)[:, 1] > above]
        draw.pieces(D, [q for q in ps if len(q['f'])], at, yaw, tint=(.42, .47, .52) if x[0] == 'K' else None)


if kind == 'keeper':
    draw.start(10); L = [i for i in place.ALL if i[0] not in 'QP']; N = 10; W, H = 1.42, 2.3; rows = -(-len(L) // N)
    for c, i in enumerate(L):
        for v, yaw in enumerate((-25, 155)): x, z = (c % N) * W, -((c // N) * 2 + v) * H; worn(i, 'carry', 'idle 0', (x, 0, z), yaw)
        draw.label(f'{i} {name[i]}', (x, -.9, -(c // N) * 2 * H + 1.93), .09)
    draw.shot(OUT / f'{n}-a.jpg', 0, 12, ((N - 1) * W / 2, 0, .92 - (rows * 2 - 1) * H / 2), rows * 2 * H, 3000, int(3000 * rows * 2 * H / (N * W)))
    draw.start(12); W = .66
    chest = lambda k, t: k.p[k.f[t]].mean(1)[:, 1] > 1.17
    for c, i in enumerate([f'Q0{x}' for x in range(1, 8)]):
        for r, (st, yaw, arm) in enumerate((('carry', -15, ()), ('carry', 165, ()), ('armor', -15, ('K03',)))): worn(i, st, 'rest', (c * W, 0, -r * .72), yaw, arm, chest, above=1.17)
        draw.label(f'{i} {name[i]}', (c * W, -1, 1.93), .035)
    draw.shot(OUT / f'{n}-b.jpg', 0, 10, (3 * W, 0, 1.52 - .72), 3 * .72 + .1, 3000, int(3000 * (3 * .72 + .1) / (7 * W)))
    draw.start(12); W = .3
    for c, i in enumerate([f'P0{x}' for x in range(1, 9)]):
        for r, (st, yaw, s, arm) in enumerate((('carry', 75, 'R', ()), ('left', -75, 'L', ()), ('gloved', 75, 'R', ('N02',)))):
            h = k.at['Hand.' + s]; q = np.radians(yaw); x, y = h[0], -h[2]; reg = lambda k, t: np.isin(np.array(k.joints)[k.j[k.f[t][:, 0], 0]], ['Hand.' + s])
            worn(i, st, 'rest', (c * W - (x * np.cos(q) - y * np.sin(q)), -(x * np.sin(q) + y * np.cos(q)), -r * .3 - h[1]), yaw, arm, reg, crop=s)
        draw.label(f'{i} {name[i]}', (c * W, -1, .1), .02)
    draw.shot(OUT / f'{n}-c.jpg', 0, 8, (3.5 * W, 0, -.36), .93, 3000, int(3000 * .93 / (8 * W)))
else:
    draw.start(10); W, H = 1.9, 2.35
    C = [('A03', 'carry', 'walk 2'), ('A05', 'carry', 'run 2'), ('A02', 'strike', 'sword windup'), ('A02', 'strike', 'sword reach'), ('A02', 'strike', 'sword follow'), ('B04', 'strike', 'knife stab'), ('B02', 'strike', 'knife slash end'), ('B03', 'left strike', 'left stab'), ('E01', 'carry', 'walk 2'), ('E03', 'strike', 'staff load'), ('E03', 'strike', 'staff cut'), ('E02', 'carry', 'run 2'),
         ('C01', 'carry', 'walk 2'), ('C01', 'carry', 'run 2'), ('C02', 'draw', 'bow nock'), ('C02+D03', 'draw', 'bow draw'), ('F03', 'strike', 'wand reach'), ('F02', 'carry', 'walk 2'), ('H04', 'carry', 'walk 6'), ('H05', 'block', 'block'), ('H03', 'back', 'cast raised'), ('G02', 'carry', 'walk 2'), ('G01', 'use', 'cast beam'), ('I01', 'carry', 'walk 2'),
         ('I01', 'strike', 'axe load'), ('I01', 'strike', 'axe hit'), ('I02', 'strike', 'pick hit'), ('A05', 'back', 'cast forward'), ('C03', 'back', 'cast raised'), ('E04', 'back', 'cast shield'), ('D02', 'carry', 'run 2'), ('O03', 'carry', 'walk 2'), ('O02', 'carry', 'run 6'), ('O01', 'armor', 'walk 6'), ('O04', 'armor', 'run 2'), ('O04', 'carry', 'cast forward')]
    C += [(i, 'carry', q) for q in ('Crouching@0.5', 'Jumping@0.3') for i in ('A02', 'C01', 'E01', 'G01', 'H04', 'O03')]
    N = 12
    for c, (i, st, q) in enumerate(C):
        yaw = -50 if q in ('sword windup', 'staff load') else 40 if i[0] in 'CHGB' and st != 'back' else 200 if st == 'back' or i[0] in 'DO' else -40
        at = ((c % N) * W, 0, -(c // N) * H); i, *more = i.split('+'); worn(i, 'carry' if st == 'block' else st, q, at, yaw, ('K05',) if st == 'armor' else ())
        for m in more: D, E, parts = poses.place(fit, k, m, 'nocked', q); draw.pieces(E, base.carry(k, base.Glb(base.item_file(m)), parts), at, yaw)
        draw.label(f'{"+".join([i] + more)}  {q}', (at[0], -.9, at[2] + 2.02), .1)
    draw.shot(OUT / f'{n}-motion.jpg', 0, 12, ((N - 1) * W / 2, 0, .95 - 1.5 * H), 4 * H, 3000, int(3000 * 4 * H / (N * W)))
