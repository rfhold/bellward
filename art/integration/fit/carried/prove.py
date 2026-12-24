"""Independent proof that fit.json is enough. Uses only fit.json, aims-free formula, the item GLBs and the Keeper GLBs. No project imports, no Blender.

Rest check: p = sum over joints w * matrix[joint] * v must equal the shape the pictures and checks used (proof.npz, saved by base.py).
Pose check: p = sum over joints w * jointWorld * inverseBind * matrix[joint] * v, on the Walking clip's own first frame."""
import json, struct, sys, pathlib
import numpy as np
H = pathlib.Path(__file__).resolve().parent; G = H.parents[2]; fit = json.loads((H / 'fit.json').read_text()); ref = np.load(H / 'proof.npz')
KIND = {5120: 'i1', 5121: 'u1', 5123: '<u2', 5125: '<u4', 5126: '<f4'}; SIZE = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4, 'MAT4': 16}


def glb(f): b = f.read_bytes(); n = struct.unpack_from('<I', b, 12)[0]; return json.loads(b[20:20 + n]), b[28 + n:]


def read(g, b, i):
    a = g['accessors'][i]; v = g['bufferViews'][a['bufferView']]; t = np.dtype(KIND[a['componentType']]); n = SIZE[a['type']]; s = v.get('byteStride', t.itemsize * n); o = v.get('byteOffset', 0) + a.get('byteOffset', 0)
    return np.array([np.frombuffer(b, t, n, o + s * k) for k in range(a['count'])], float)


def mat(n):
    x, y, z, w = n.get('rotation', (0, 0, 0, 1)); R = np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - w * z), 2 * (x * z + w * y)], [2 * (x * y + w * z), 1 - 2 * (x * x + z * z), 2 * (y * z - w * x)], [2 * (x * z - w * y), 2 * (y * z + w * x), 1 - 2 * (x * x + y * y)]])
    m = np.eye(4); m[:3, :3] = R * np.array(n.get('scale', (1, 1, 1))); m[:3, 3] = n.get('translation', (0, 0, 0)); return m


items, worst, count = {}, 0., 0
for who, rows in fit.items():
    g, b = glb(G / f'keeper-remake/final/{who}/{who}.glb'); s = g['skins'][0]; names = [g['nodes'][j]['name'] for j in s['joints']]; inv = read(g, b, s['inverseBindMatrices']).reshape(-1, 4, 4).transpose(0, 2, 1)
    an = next(a for a in g['animations'] if a['name'].startswith('Walking')); nodes = json.loads(json.dumps(g['nodes']))
    for c in an['channels']: nodes[c['target']['node']][c['target']['path']] = read(g, b, an['samplers'][c['sampler']]['output'])[0].tolist()
    par = {c: i for i, n in enumerate(nodes) for c in n.get('children', [])}

    def world(i): m = mat(nodes[i]); return world(par[i]) @ m if i in par else m
    D = {n: world(j) @ inv[k] for k, (n, j) in enumerate(zip(names, s['joints']))}
    for i, r in rows.items():
        if i not in items:
            f = H / f'items/{i}.glb'; items[i] = glb(f if f.exists() else G / f'models/{i}/{i}.glb')
        q, qb = items[i]
        for state, parts in [('carry', r['parts'])] + [(a, x['parts']) for a, x in r.get('states', {}).items()]:
            rest, walk = [], []; M = [(p['nodes'], p['bone'], np.array(p['matrix']).reshape(4, 4).T) for p in parts]
            for n in q['nodes']:
                if 'mesh' not in n: continue
                for pr in q['meshes'][n['mesh']]['primitives']:
                    key = (i, pr['attributes']['POSITION'])
                    if key not in items: items[key] = [read(q, qb, pr['attributes'][a]) if a in pr['attributes'] else None for a in ('POSITION', 'JOINTS_0', 'WEIGHTS_0')]
                    v, J, W = items[key]; v = np.c_[v, np.ones(len(v))]; mine = [(bo, m) for nn, bo, m in M if nn == 'all' or n['name'] in nn]
                    if J is None:
                        for bo, m in mine: rest.append((v @ m.T)[:, :3]); walk.append((v @ (D[bo] @ m).T)[:, :3])
                    else:
                        T = dict(mine); jn = [q['nodes'][j]['name'] for j in q['skins'][n['skin']]['joints']]; a, c = np.zeros((len(v), 4)), np.zeros((len(v), 4))
                        for k in range(4):
                            for z, name in enumerate(jn): m = (J[:, k] == z) & (W[:, k] > 0); a[m] += W[m, k:k + 1] * (v[m] @ T[name].T); c[m] += W[m, k:k + 1] * (v[m] @ (D[name] @ T[name]).T)
                        rest.append(a[:, :3]); walk.append(c[:, :3])
            for lab, x in (('rest', rest), ('walk', walk)):
                x = np.concatenate(x); x = np.r_[x.mean(0), x.min(0), x.max(0)]; e = np.abs(x - ref[f'{who}|{i}|{state}|{lab}']).max(); worst = max(worst, e); count += 1
print(f'{count} placements, largest difference {worst * 1000:.4f} mm'); sys.exit(int(worst > 2e-5))
