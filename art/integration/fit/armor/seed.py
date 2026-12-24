"""First tune.json from the rows that already exist. Later edits belong in tune.json itself."""
import json, pathlib
H = pathlib.Path(__file__).resolve().parent; G = H.parents[2]; T = {}
FK = json.loads((G / 'models/_groups/cuirasses/fits.json').read_text())
# rough body size against the Reed Cutter: chest across, up, deep; arm; hips across, deep
SZ = {'reed-cutter': (1, 1.04, 1.06, 1.05, 1.0, 1.0), 'potter': (1.15, 1.12, 1.15, 1.4, 1.15, 1.2), 'drover': (1.1, 1.05, 1.12, 1.15, 1.12, 1.15), 'ratcatcher': (1, 1.05, 1.05, 1.05, 1.0, 1.05), 'hearth-keeper': (1.15, 1.02, 1.3, 1.35, 1.15, 1.35)}
for k in ('reed-cutter', 'potter', 'drover', 'ferryman', 'ratcatcher', 'hearth-keeper'):
    A = json.loads((G / f'keeper-remake/final/{k}/armor-fit.json').read_text()); q = T[k] = {}; g = lambda t, *f: {x: A[t][x] for x in ('scale', 'offset', 'yaw') if x in A[t]}
    for t in ('J01', 'J02', 'J03', 'J04', 'J06', 'J07'): q[t] = dict(Head=g('J03'))
    q['J05'] = dict(Head=g('J05'))
    for i in '12345':
        t = 'K0' + i
        if k == 'ferryman':
            f = FK[t]; c, u, w, p = (f[x] for x in ('Chest', 'UpperArm', 'Forearm', 'Pauldron')); z = lambda o: [o[0], o[2], -o[1]]; q[t] = dict(Chest=dict(scale=[c['scale'][0], c['scale'][2], c['scale'][1]], offset=z(c['offset'])), UpperArm=dict(scale=[u['scale'][0], 1, u['scale'][1]], offset=z(u['offset'])), Forearm=dict(scale=[w['scale'][0], 1, w['scale'][1]], offset=z(w['offset'])), Pauldron=dict(scale=[p['scale'][0], p['scale'][2], p['scale'][1]], offset=z(p['offset']), mix=.5)); q['L0' + i] = dict(Hips=dict(scale=[1.2, 1, 1.2], offset=[0, 0, -.005]), Thigh=dict(scale=[1.2, 1, 1.2], offset=[0, 0, -.005]), Shin=dict(scale=[1.2, 1, 1.2], offset=[0, 0, .017]))
        else:
            x, y, d, a, hx, hd = SZ[k]; q[t] = dict(Chest=dict(scale=[x, y, d], offset=[0, 0, 0]), UpperArm=dict(scale=[a, 1, a], offset=[0, 0, 0]), Forearm=dict(scale=[a, 1, a], offset=[0, 0, 0]), Pauldron=dict(scale=[x, y, d], offset=[0, 0, 0], mix=.5)); q['L0' + i] = {b: dict(scale=[hx, 1, hd], offset=[0, 0, 0]) for b in ('Hips', 'Thigh', 'Shin')}
    q['K07'] = dict(Body=g('K07'), Sleeve=A['K07']['sleeve']); q['K06'] = dict(Body=g('K07')); q['L07'] = dict(Body=g('L07')); q['L06'] = dict(Body=g('L07'))
    for t, s in dict(M01='M01', M02='M01', M03='M03', M04='M04', M05='M03').items(): q[t] = dict(Foot=g(s))
    for t, s in dict(N01='N01', N02='N02', N03='N02').items(): q[t] = dict(Hand=g(s))
SH = {'reed-cutter': 1.405, 'potter': 1.42, 'drover': 1.40, 'ratcatcher': 1.425, 'hearth-keeper': 1.375}
for k, h in SH.items():   # chest height from shoulder joint to a hem 93 cm up, so it covers the leg padding
    sy = (h - .932) / .448
    for i in '12345': c = T[k]['K0' + i]['Chest']; c['scale'][1] = round(sy, 3); c['offset'][1] = round(.932 - 1.17 + .213 * sy, 4)
(H / 'tune.json').write_text(json.dumps(T, indent=1))
