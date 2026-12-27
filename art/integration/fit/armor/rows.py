"""tune.json (hand-set numbers) to fit.json (matrices). Offsets: outward for paired parts or to the human's left, up, forward; metres, on top of a bone-to-bone carry."""
import sys; sys.path.insert(0, __file__.rsplit('/', 1)[0])
from lib import *
AX = np.array([[1, 0, 0], [0, 0, 1], [0, -1, 0]], float)
def heads(f): return {n: AX @ np.array([r[3] for r in d['matrix'][:3]]) for n, d in json.loads(f.read_text())['bones'].items()}
def reed():
    return {n: np.array(p) for n, p in json.loads((HERE / 'old-joints.json').read_text()).items()}  # joints of the first Reed Cutter, which K06, K07, L06, L07 and the small armor were placed on
OLD = reed(); KR = heads(G / 'models/_groups/cuirasses/rig.json'); LR = {n: v + [0, .89, 0] for n, v in heads(G / 'models/_groups/greaves/rig.json').items()}; ATT = {t: json.loads((G / f'models/{t}/item.json').read_text())['attach'] for t in ITEMS}
def rot(deg):
    x, y, z = np.radians(deg); c, s = np.cos, np.sin; X = np.array([[1, 0, 0], [0, c(x), -s(x)], [0, s(x), c(x)]]); Y = np.array([[c(y), 0, s(y)], [0, 1, 0], [-s(y), 0, c(y)]]); Z = np.array([[c(z), -s(z), 0], [s(z), c(z), 0], [0, 0, 1]]); return AX @ Z @ Y @ X @ AX.T
def yaw(d): y = np.radians(d); return np.array([[np.cos(y), 0, np.sin(y)], [0, 1, 0], [-np.sin(y), 0, np.cos(y)]])
def pitch(d): y = np.radians(d); return np.array([[1, 0, 0], [0, np.cos(y), -np.sin(y)], [0, np.sin(y), np.cos(y)]])
KID = dict(UpperArm='Forearm', Forearm='Hand', Thigh='Shin', Shin='Foot')
def get(row, grp, sd=''):
    r = dict(scale=1, offset=[0, 0, 0]); r.update(row.get(grp, {})); r.update(row.get(grp + sd, {})); return r
def S(r): return np.diag(np.ones(3) * np.array(r['scale'], float))
def parts(tag, k, row, nodes, at, actual=None):
    """Placement parts for one item. k: human; row: its tune entry; nodes, at: node names and node matrices."""
    N, out, a = k.head, [], ATT[tag]
    def put(nodes, bone, M, **e): out.append(dict(nodes=nodes, bone=bone, matrix=M, **e))
    def carry(b, old, org, r, sd):
        o = np.array(r['offset'], float) * [-1 if sd == '.R' else 1, 1, 1]; kid = KID[b] + sd; u, v = old[kid] - old[b + sd], N[kid] - N[b + sd]; s = np.array(r['scale'], float) * np.ones(3); s[1] *= np.linalg.norm(v) / np.linalg.norm(u); return mat(yaw(r.get('yaw', 0) * (-1 if sd == '.R' else 1)) @ arc(u, v) @ np.diag(s), N[b + sd] + o) @ mat(t=org - old[b + sd])
    if tag in ('K01', 'K02', 'K03', 'K04', 'K05'):
        P = [n for n in nodes if n.startswith('Pauldron')]; rest = [n for n in nodes if n not in P]; org = np.array(a['position_gltf_world'], float); r = get(row, 'Chest'); put(rest, 'Chest', mat(pitch(r.get('pitch', 0)) @ S(r), N['Chest'] + r['offset']) @ mat(t=org - KR['Chest']))
        for sd in ('.L', '.R'):
            for b in ('UpperArm', 'Forearm'): put(rest, b + sd, carry(b, KR, org, get(row, b, sd), sd))
            r = get(row, 'Pauldron', sd); o = np.array(r['offset'], float) * [-1 if sd == '.R' else 1, 1, 1]; tl = rot([0, r.get('tilt', 0) * (-1 if sd == '.L' else 1), 0]); put([n for n in P if n[-1] == sd[1]], 'UpperArm' + sd, mat(tl @ S(r), N['UpperArm' + sd] + o) @ mat(t=org - KR['UpperArm' + sd]), mix=r.get('mix', 1), toward='Chest')
    elif tag in ('L01', 'L02', 'L03', 'L04', 'L05'):
        org = np.array(a['position_gltf_world'], float); r = get(row, 'Hips'); put('all', 'Hips', mat(S(r), N['Hips'] + r['offset']) @ mat(t=org - LR['Hips']))
        for sd in ('.L', '.R'):
            for b in ('Thigh', 'Shin'): put('all', b + sd, carry(b, LR, org, get(row, b, sd), sd))
    elif tag[0] in 'KL':
        b0 = 'Chest' if tag[0] == 'K' else 'Hips'; org = np.array(a['position_gltf_world'], float); r = get(row, 'Body'); M = mat(S(r), N[b0] + r['offset']) @ mat(t=org - OLD[b0]); U = [n for n in nodes if n.startswith('Under-sleeve')]; rest = [n for n in nodes if n not in U] if U else 'all'
        if tag[0] == 'K':
            for b in ('Chest', 'Spine', 'Hips', 'Skirt.L', 'Skirt.R'): put(rest, b, M)
            put(rest, 'Forearm.L', M); put(rest, 'Forearm.R', M)
            for sd in ('.L', '.R'):
                q = get(row, 'Arm', sd) if 'Arm' in row or 'Arm' + sd in row else None; o = lambda r: np.array(r['offset'], float) * [-1 if sd == '.R' else 1, 1, 1]; b = 'UpperArm' + sd
                put(rest, b, mat(S(q), N[b] + o(q)) @ mat(t=org - OLD[b]) if q else M)
                if U:
                    q = get(row, 'Sleeve', sd)
                    for j in (b, 'Forearm' + sd): put([n for n in U if n[-1] == sd[1]], j, mat(S(q), N[b] + o(q)) @ mat(t=org - OLD[b]))
        else:
            w = get(row, 'Waist') if 'Waist' in row else r; put('all', 'Spine', mat(S(w), N['Hips'] + w['offset']) @ mat(t=org - OLD['Hips'])); put('all', 'Hips', M)
            for sd in ('.L', '.R'):
                q = get(row, 'Leg', sd) if 'Leg' in row or 'Leg' + sd in row else None
                lo = get(row, 'Low', sd); ax_ = N['Shin' + sd]; W_ = mat(t=ax_ + np.array(lo['offset'], float) * [-1 if sd == '.R' else 1, 1, 1]) @ mat(S(lo)) @ mat(t=-ax_)
                for b in ('Thigh', 'Shin'): put('all', b + sd, mat(S(q), N['Hips'] + np.array(q['offset'], float) * [-1 if sd == '.R' else 1, 1, 1]) @ mat(t=org - OLD['Hips']) if q else (W_ @ M if b == 'Shin' else M))
    elif tag[0] == 'J':
        r = get(row, 'Head'); p = np.array(a['position_gltf_world'], float); mk = lambda r: mat(pitch(r.get('pitch', 0)) @ rot(a['rotation_blender_xyz_deg']) @ S(r), N['Head'] + p - OLD['Head'] + r['offset'])
        if tag == 'J07':
            h = [n for n in nodes if n.startswith('Hood')] if actual == 'J08' else ['Leather hood']; put(h, 'Head', mk(r)); m = get(row, 'Mantle') if 'Mantle' in row else r; put([n for n in nodes if n not in h], 'Chest', mk(m))
        else: put('all', 'Head', mk(r))
    else:
        for sd in 'LR':
            q = a[sd]; b = q['bone']; r = get(row, 'Foot' if tag[0] == 'M' else 'Hand', '.' + sd); s = -1 if sd == 'R' else 1; p = AX @ np.array(q.get('position_blender') or q['world_position_blender'], float); d = p - OLD[b]
            if tag[0] == 'M' and 'position_blender' in q: d[1] = -N[b][1]
            cf = [n for n in nodes if n == 'Cuff ' + sd] if tag[0] == 'N' and any(q.startswith('Cuff') for q in row) else []; nd = [n for n in nodes if n.endswith(' ' + sd) and n not in cf]; tr = {tuple(at[nodes.index(n)][:3, 3].round(6)) for n in nd}; assert len(tr) == 1
            M = mat(yaw(r.get('yaw', 0) * s) @ rot(q.get('rotation_blender_xyz_deg') or [0, 0, q['world_yaw_deg']]) @ S(r), N[b] + d + np.array(r['offset'], float) * [s, 1, 1])   # each side is modelled about its own joint, so the file's side by side node offset is dropped
            if cf: c = get(row, 'Cuff', '.' + sd); put(cf, b, mat(yaw(c.get('yaw', 0) * s) @ rot([0, 0, q['world_yaw_deg']]) @ S(c), N[b] + d + np.array(c['offset'], float) * [s, 1, 1]))
            put(nd, b, M, **({'flex': {'other': 'Shin.' + sd, 'from': .07, 'to': .17}} if tag[0] == 'M' else {}))
    if actual == 'K10':
        out += [{**p, 'bone': p['bone'].replace('Skirt', 'Thigh')} for p in out if 'Skirt' in p['bone']]
    for p in out: p['matrix'] = [round(float(v), 6) for v in np.asarray(p['matrix']).T.ravel()]
    return [p for p in out if p['nodes']]
def load(): return json.loads((HERE / 'tune.json').read_text())
NEIGHBOR = dict(N04='N01', M06='M01', M07='M02', J08='J07', J09='J02', K08='K07', K10='K06', K09='K04')


def fitted(tag, k, tune, item):
    base = NEIGHBOR.get(tag, tag)
    return dict(parts=parts(base, k, tune[base], item.nodes, item.at, tag))


if __name__ == '__main__':
    T = load(); fit = {}; I = {t: Item(t) for t in [*ITEMS, *NEIGHBOR]}
    for kn in HUMANS: k = Human(kn); fit[kn] = {t: fitted(t, k, T[kn], i) for t, i in I.items()}
    (HERE / 'fit.json').write_text('{\n' + ',\n'.join(f' "{k}": {{\n' + ',\n'.join(f'  "{t}": {json.dumps(v)}' for t, v in d.items()) + '\n }' for k, d in fit.items()) + '\n}\n'); print('WROTE fit.json', sum(len(d) for d in fit.values()), 'rows')
