"""verify.py: the placement formula written a second time, from fit.json and the GLBs alone (numpy, no lib.py, no Blender).
p = sum over parts of w * J * M * v; J = P_j(t) * inverse bind. Compares with reference.npz, written by lib.py (refs.py)."""
import json, struct, sys
from pathlib import Path
import numpy as np
H = Path(__file__).resolve().parent; G = H.parents[2]; REF = np.load(sys.argv[1]); FIT = json.loads((H / 'fit.json').read_text())
TY = {5121: 'u1', 5123: '<u2', 5125: '<u4', 5126: '<f4', 5120: 'i1', 5122: '<i2'}; WD = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4, 'MAT4': 16}
def load(f):
    d = f.read_bytes(); n = struct.unpack_from('<I', d, 12)[0]; return json.loads(d[20:20+n]), d[28+n:]
def arr(j, b, i):
    a = j['accessors'][i]; v = j['bufferViews'][a['bufferView']]; dt = np.dtype(TY[a['componentType']]); w = WD[a['type']]; o = v.get('byteOffset', 0) + a.get('byteOffset', 0); st = v.get('byteStride', dt.itemsize * w)
    return np.array([np.frombuffer(b, dt, w, o + st * k) for k in range(a['count'])])
def qmul(a, b): x, y, z, w = a; X, Y, Z, W = b; return np.array([w*X+x*W+y*Z-z*Y, w*Y-x*Z+y*W+z*X, w*Z+x*Y-y*X+z*W, w*W-x*X-y*Y-z*Z])
def rotm(q): return np.array([qmul(qmul(q, [*e, 0]), q * [-1, -1, -1, 1])[:3] for e in np.eye(3)]).T
def interp(a, b, f):
    b = -b if a @ b < 0 else b; th = np.arccos(min(1, a @ b)); q = a + (b - a) * f if th < 1e-3 else (np.sin((1 - f) * th) * a + np.sin(f * th) * b) / np.sin(th); return q / np.linalg.norm(q)
def joints(j, b, clip, u):
    N = j['nodes']; t0 = {i: np.array(n.get('translation', [0, 0, 0]), float) for i, n in enumerate(N)}; r0 = {i: np.array(n.get('rotation', [0, 0, 0, 1]), float) for i, n in enumerate(N)}; sk = j['skins'][0]; ib = arr(j, b, sk['inverseBindMatrices']).reshape(-1, 4, 4).astype(float)
    if clip:
        A = next(a for a in j['animations'] if a['name'] == clip); end = max(arr(j, b, s['input']).max() for s in A['samplers']); t = u * end
        for c in A['channels']:
            s = A['samplers'][c['sampler']]; x = arr(j, b, s['input'])[:, 0]; y = arr(j, b, s['output']).astype(float); i = min(max(np.searchsorted(x, t) - 1, 0), len(x) - 2); f = min(max((t - x[i]) / (x[i+1] - x[i]), 0), 1); n = c['target']['node']
            if c['target']['path'] == 'rotation': r0[n] = interp(y[i], y[i+1], f)
            elif c['target']['path'] == 'translation': t0[n] = y[i] * (1 - f) + y[i+1] * f
    P = {c: i for i, n in enumerate(N) for c in n.get('children', [])}
    def world(i):
        m = np.eye(4); m[:3, :3] = rotm(r0[i] / np.linalg.norm(r0[i])); m[:3, 3] = t0[i]; return world(P[i]) @ m if i in P else m
    return {N[n]['name']: (world(n) @ ib[k].T, np.linalg.inv(ib[k].T)[:3, 3]) for k, n in enumerate(sk['joints'])}
def place(tag, parts, J):
    own = H / f'items/{tag}.glb'; j, b = load(own if own.exists() else G / f'models/{tag}/{tag}.glb'); names = [j['nodes'][i]['name'] for i in j['skins'][0]['joints']] if j.get('skins') else None; out = []
    for nd in j['nodes']:
        if 'mesh' not in nd: continue
        for pr in j['meshes'][nd['mesh']]['primitives']:
            at = pr['attributes']; v = np.c_[arr(j, b, at['POSITION']).astype(float), np.ones(j['accessors'][at['POSITION']]['count'])]; p = np.zeros((len(v), 3))
            if names: jt, wt = arr(j, b, at['JOINTS_0']), arr(j, b, at['WEIGHTS_0']).astype(float); wt /= wt.sum(1, keepdims=True)
            for q in parts:
                if q['nodes'] != 'all' and nd['name'] not in q['nodes']: continue
                M = np.array(q['matrix']).reshape(4, 4, order='F'); w = sum(np.where(jt[:, c] == names.index(q['bone']), wt[:, c], 0) for c in range(4)) if names else np.ones(len(v)); r = v @ M.T; D, h = J[q['bone']]
                if q.get('mix'):   # turn toward the other joint about this joint's own posed origin
                    E = J[q['toward']][0]; assert q['mix'] == 1; o = D[:3, :3] @ h + D[:3, 3]; D = E.copy(); D[:3, 3] = o - E[:3, :3] @ h
                if 'flex' in q:
                    x = q['flex']; f = np.clip((r[:, 1] - x['from']) / (x['to'] - x['from']), 0, 1); f = f * f * (3 - 2 * f); p += ((r @ J[x['other']][0].T)[:, :3]) * (w * f)[:, None]; w = w * (1 - f)
                p += (r @ D.T)[:, :3] * w[:, None]
            out.append(p)
    return np.concatenate(out)
bad = 0; worst = 0; n = 0
for kn in FIT:
    j, b = load(G / f'keeper-remake/final/{kn}/{kn}.glb')
    for clip, u in ((None, 0), ('Walking', .375), ('Running', .125)):
        J = joints(j, b, clip, u)
        for t, r in FIT[kn].items(): d = np.abs(place(t, r['parts'], J) - REF[f'{kn}|{t}|{clip}']).max(); worst = max(worst, d); n += 1; bad += d > 1e-4
print(f'VERIFY {n} placements, largest difference {worst * 1000:.4f} mm, over 0.1 mm: {bad}'); sys.exit(bool(bad))
