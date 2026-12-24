"""bootcut.py ID: split Shin, Calf plate and Padding triangles at the boot-cuff line and move those below it to the end of each primitive.
Primitive extras `under_boots`: [first index, index count], to skip while boots are worn. Shape is unchanged."""
import json, pathlib, struct, sys
import numpy as np
M = pathlib.Path(__file__).resolve().parents[2]; CUT = -.555; EPS = .0012  # metres from the Hips head, glTF Y up
TY = {5121: np.uint8, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}; N = dict(SCALAR=1, VEC2=2, VEC3=3, VEC4=4, MAT4=16)
def run(tag):
    f = M / tag / f'{tag}.glb'; d = f.read_bytes(); n = struct.unpack('<I', d[12:16])[0]; j = json.loads(d[20:20+n]); B = d[28+n:]
    def get(i):
        a = j['accessors'][i]; v = j['bufferViews'][a['bufferView']]; k = N[a['type']]; t = TY[a['componentType']]; o = v.get('byteOffset', 0) + a.get('byteOffset', 0); assert 'byteStride' not in v
        return np.frombuffer(B, t, a['count'] * k, o).reshape(-1, k)
    data = {i: get(i).copy() for i in range(len(j['accessors']))}; tot = low = 0
    names = {x['mesh']: x['name'] for x in j['nodes'] if 'mesh' in x}
    for mi, m in enumerate(j['meshes']):
        for p in m['primitives']:
            T = data[p['indices']].reshape(-1, 3).astype(int); tot += len(T)
            if not names[mi].startswith(('Shin', 'Calf plate', 'Padding')): continue
            A = {k: data[v] for k, v in p['attributes'].items()}; P = A['POSITION'].astype(float); new = {k: [] for k in A}; nv = len(P); memo = {}; up, dn = [], []
            h = P[:, 1] - CUT; s = np.where(np.abs(h) < EPS, 0, np.sign(h)).astype(int)
            def mid(a, b):
                nonlocal nv
                if tuple(P[a]) > tuple(P[b]): a, b = b, a
                if (a, b) not in memo:
                    u = h[a] / (h[a] - h[b])
                    for k in A:
                        x, y = A[k][a].astype(float), A[k][b].astype(float); q = x + (y - x) * u
                        if k == 'NORMAL': q /= np.linalg.norm(q)
                        if k.startswith(('JOINTS', 'WEIGHTS')): q = x
                        new[k].append(q)
                    memo[a, b] = nv; nv += 1
                return memo[a, b]
            for t in T:
                q = s[t]
                if q.min() >= 0: up.append(t); continue
                if q.max() <= 0: dn.append(t); continue
                for side, out in ((1, up), (-1, dn)):
                    r = []
                    for i in range(3):
                        a, b = t[i], t[(i+1) % 3]
                        if s[a] * side >= 0: r.append(a)
                        if s[a] * s[b] < 0: r.append(mid(a, b))
                    for i in range(1, len(r)-1): out.append((r[0], r[i], r[i+1]))
            tot += len(up) + len(dn) - len(T); low += len(dn)
            data[p['indices']] = np.array(up + dn, dtype=data[p['indices']].dtype if nv < 65536 else np.uint32).reshape(-1, 1)
            for k, v in p['attributes'].items():
                if new[k]: data[v] = np.vstack([A[k], np.array(new[k]).astype(A[k].dtype)])
            if dn: p['extras'] = dict(p.get('extras', {}), under_boots=[len(up) * 3, len(dn) * 3])
    views, blob = [], b''
    for i, a in enumerate(j['accessors']):
        v = j['bufferViews'][a['bufferView']]; b = data[i].tobytes(); x = dict(buffer=0, byteOffset=len(blob), byteLength=len(b))
        if 'target' in v: x['target'] = v['target']
        a['bufferView'] = len(views); a.pop('byteOffset', None); a['count'] = len(data[i]); views.append(x)
        if 'min' in a: a['min'], a['max'] = data[i].min(0).tolist(), data[i].max(0).tolist()
        blob += b + b'\0' * (-len(b) % 4)
    assert not j.get('images'); j['bufferViews'] = views; j['buffers'] = [dict(byteLength=len(blob))]
    J = json.dumps(j, separators=(',', ':')).encode(); J += b' ' * (-len(J) % 4)
    f.write_bytes(struct.pack('<4sII', b'glTF', 2, 28 + len(J) + len(blob)) + struct.pack('<I4s', len(J), b'JSON') + J + struct.pack('<I4s', len(blob), b'BIN\0') + blob); print('CUT', tag, 'tris', tot, 'under boots', low)
for t in sys.argv[1:]: run(t)
