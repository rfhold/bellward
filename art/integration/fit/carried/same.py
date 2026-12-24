"""The skinned capes hold the same triangles, materials and names as the originals. On O01 and O02 only hidden faces (cape.py) may change tone and normal."""
import base, cape, numpy as np
from collections import Counter
def faces(g):
    """Every triangle as (node, corners), with its material name."""
    r = {}
    for n in g.j['nodes']:
        for p in g.j['meshes'][n['mesh']]['primitives'] if 'mesh' in n else []:
            v = g.acc(p['attributes']['POSITION'])[g.acc(p['indices']).reshape(-1, 3)]; m = g.j['materials'][p['material']]['name']
            for t in v: r.setdefault((n['name'], t.tobytes()), []).append((m, t))
    return r
for i in ('O01', 'O02', 'O03', 'O04'):
    a, b = base.Glb(base.G / f'models/{i}/{i}.glb'), base.Glb(base.HERE / f'items/{i}.glb'); assert a.j.get('materials') == b.j.get('materials'); A, B = faces(a), faces(b); assert A.keys() == B.keys(); n = 0
    for k in A:
        x, y = Counter(m for m, _ in A[k]), Counter(m for m, _ in B[k]); assert sum(x.values()) == sum(y.values())
        if x != y: n += 1; assert all(cape.TONE[i].get(m) in y for m in x if m not in y) and cape.hidden(i, k[0], A[k][0][1][None].astype(float))[0]
    if i > 'O02': assert n == 0
    w = np.concatenate([q['w'] for q in b.parts()]); assert abs(w.sum(1) - 1).max() < 1e-5; print(i, 'same triangles', sum(map(len, B.values())), 'hidden faces in another tone', n, 'weights sum to 1')
