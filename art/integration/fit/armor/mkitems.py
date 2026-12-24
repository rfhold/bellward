"""Write items/K06 K07 L06 L07 .glb: the original plus JOINTS_0, WEIGHTS_0 and a skin. The outside is untouched. The lining follows its outer twin (cloth.py)."""
import sys; sys.path.insert(0, __file__.rsplit('/', 1)[0])
from cloth import *
import sleeve, rows
R = Keeper('reed-cutter')
WRAP = ['Chest', 'Spine', 'Hips', 'Skirt.L', 'Skirt.R', 'UpperArm.L', 'UpperArm.R', 'Forearm.L', 'Forearm.R']
LEGS = ['Spine', 'Hips', 'Thigh.L', 'Thigh.R', 'Shin.L', 'Shin.R']
def chest(tag, name, p):
    """Arms by distance from the side, trunk by height: Chest, Spine, Hips, then half-follow the legs at the hem."""
    x, y = p[:, 0], p[:, 1]; w = np.zeros((len(p), len(WRAP))); s = abs(x)
    if name.startswith('Under-sleeve'): a = np.ones(len(p))
    elif tag == 'K07': a = .9 * smooth(.17, .30, s) * smooth(-.12, -.02, y)
    else: a = .95 * smooth(.19, .31, s) * smooth(-.24, -.17, y)
    sp = smooth(-.02, -.14, y); hp = smooth(-.13, -.25, y); sk = .85 * smooth(-.24, -.42, y); lf = smooth(-.07, .07, x)
    w[:, 0] = 1 - sp; w[:, 1] = sp * (1 - hp); w[:, 2] = hp * (1 - sk); w[:, 3] = hp * sk * lf; w[:, 4] = hp * sk * (1 - lf); w *= (1 - a)[:, None]; w[:, 5] = a * (x > 0); w[:, 6] = a * (x <= 0)
    if name.startswith('Under-sleeve'):   # it reaches past the elbow and bends there
        for s, i in ((1, 5), (-1, 6)):
            e, h = R.head['Forearm.' + 'LR'[i - 5]], R.head['Hand.' + 'LR'[i - 5]]; t = (p + R.head['Chest'] - e) @ ((h - e) / np.linalg.norm(h - e)); f = smooth(-.05, .05, t) * (x * s > 0); w[:, i + 2] = w[:, i] * f; w[:, i] *= 1 - f
    return w
def legs(tag, name, p):
    """Waistband on Spine, so it can be narrower than the hips; crotch blends Hips to Thigh; knee blends Thigh to Shin."""
    x, y = p[:, 0], p[:, 1]; w = np.zeros((len(p), 6)); up = smooth(-.03, .06, y); th = 1 - smooth(-.17, .0, y); kn = smooth(-.27, -.42, y) if tag == 'L06' else smooth(-.36, -.50, y); lf = smooth(-.05, .05, x)
    w[:, 0] = up; w[:, 1] = (1 - up) * (1 - th); t = (1 - up) * th; w[:, 2] = t * lf * (1 - kn); w[:, 3] = t * (1 - lf) * (1 - kn); w[:, 4] = t * lf * kn; w[:, 5] = t * (1 - lf) * kn; return w
def wrap(P, F, w):
    """Replace the arm weights of the K06 tunic by solved ones. P points, F triangles, w weights of chest()."""
    Z = np.load(HERE / 'poses-game.npz'); jn = [str(q) for q in Z['joints']]; T = rows.load(); poses = {k: [dict(zip(jn, m.astype(float))) for m in Z[k]] for k in KEEPERS}; Ms = {}
    for k in KEEPERS: r = rows.get(T[k]['K06'], 'Body'); Ms[k] = mat(rows.S(r), Keeper(k).head['Chest'] + r['offset'])
    e = np.unique(np.sort(np.concatenate([F[:, [0, 1]], F[:, [1, 2]], F[:, [2, 0]]]), 1), axis=0); W = np.zeros((len(P), len(WRAP)))
    W[:] = w; arm = w[:, 5] + w[:, 6]
    for s, sd in ((1, '.L'), (-1, '.R')):
        am = np.where(P[:, 0] * s > 0, smooth(.0, .6, arm), 0); cuff = (P[:, 0] * s > .30) & (arm > .9); end = P[cuff & (P[:, 0] * s > np.quantile(P[cuff, 0] * s, .4))].mean(0); J, X, er = sleeve.solve(P, am, end, Ms, poses, WRAP, s, e); m = am > .02; trunk = W[m, :5].copy(); trunk /= np.maximum(trunk.sum(1, keepdims=True), 1e-9); empty = trunk.sum(1) < .5; trunk[empty, 0] = 1
        W[m] = 0; W[np.ix_(m, range(5))] = trunk * X[m][:, [J.index('Chest')]]
        for j in J:
            if j != 'Chest': W[m, WRAP.index(j)] = X[m, J.index(j)]
        print('SLEEVE', sd, 'opening centre', end.round(3), 'off the goal mm, mean and worst point', round(er.mean() * 1000), round(er.max() * 1000), {j: round(float(X[cuff, J.index(j)].mean()), 2) for j in J})
    return W
STIFF = ('Brass toggle', 'Toggle studs', 'Buckle', 'Square buckle', 'Sash knot')   # one weight for the whole part
for tag in ('K06', 'K07', 'L06', 'L07'):
    f = G / f'models/{tag}/{tag}.glb'; g = Glb(f); j = g.j; JN = WRAP if tag[0] == 'K' else LEGS; fn = chest if tag[0] == 'K' else legs; org = R.head['Chest' if tag[0] == 'K' else 'Hips']; blob = bytearray(g.b); made = {}; g2 = lambda i: made[i] if i in made else g.get(i)
    def add(a, ct, ty, extra={}):
        while len(blob) % 4: blob.append(0)
        made[len(j['accessors'])] = a
        j['bufferViews'].append(dict(buffer=0, byteOffset=len(blob), byteLength=a.nbytes)); blob.extend(a.tobytes()); j['accessors'].append(dict(bufferView=len(j['bufferViews']) - 1, componentType=ct, count=len(a), type=ty, **extra)); return len(j['accessors']) - 1
    for nd in j['nodes']:
        if 'mesh' not in nd: continue
        assert not any(k in nd for k in ('translation', 'rotation', 'scale', 'matrix')); P = j['meshes'][nd['mesh']]['primitives']; vs = [g.get(p['attributes']['POSITION']).astype(float) for p in P]
        lin = ['lining' in j['materials'][p['material']]['name'] for p in P]; at = np.cumsum([0] + [len(v) for v in vs]); own = np.concatenate(vs)
        if any(lin):
            Fs = [g.get(p['indices']).reshape(-1, 3).astype(int) + s for p, s in zip(P, at)]; inner = np.repeat(lin, [len(f) for f in Fs]); Q, cp, L, tw, fl, odd = line(own, np.concatenate(Fs), inner); print('LINED', tag, nd['name'], 'diagonals turned', fl, 'left', odd, 'deepest mm', round(float(np.linalg.norm(Q - weld(own)[0], axis=1).max()) * 1000, 1))
            W0 = weld(own)[0]; lead = np.where(tw >= 0, tw, np.arange(len(tw))); own = W0[lead[cp]]; k = 0
        for n_, (p, v) in enumerate(zip(P, vs)):
            v = own[at[n_]:at[n_ + 1]]
            if lin[n_]:
                m = len(Fs[n_]); t = L[k:k + m]; k += m; c = Q[t]; nn = np.cross(c[:, 1] - c[:, 0], c[:, 2] - c[:, 0]); nn /= np.maximum(np.linalg.norm(nn, axis=1, keepdims=True), 1e-12); v = W0[lead[t.ravel()]]; c = c.reshape(-1, 3).astype(np.float32)
                p['attributes']['POSITION'] = add(c, 5126, 'VEC3', dict(min=c.min(0).tolist(), max=c.max(0).tolist())); p['attributes']['NORMAL'] = add(np.repeat(nn, 3, 0).astype(np.float32), 5126, 'VEC3'); p['indices'] = add(np.arange(3 * m, dtype=np.uint16), 5123, 'SCALAR')
            q = np.repeat(np.concatenate(vs).mean(0)[None], len(v), 0) if nd['name'].startswith(STIFF) else v
            w = fn(tag, nd['name'], q)
            if tag == 'K06' and nd['name'] == 'Tunic':
                if n_ == 0: ww_ = wrap(W0, cp[np.concatenate(Fs)][~inner], fn(tag, nd['name'], W0))
                w = ww_[[int(np.argmin(((W0 - r) ** 2).sum(1))) for r in q]]
            w[w < .01] = 0; o = np.argsort(-w, 1)[:, :4]; ww = np.take_along_axis(w, o, 1); ww /= ww.sum(1, keepdims=True); o[ww == 0] = 0
            p['attributes']['JOINTS_0'] = add(o.astype(np.uint8), 5121, 'VEC4'); p['attributes']['WEIGHTS_0'] = add(ww.astype(np.float32), 5126, 'VEC4')
        if tag == 'K06' and nd['name'] == 'Tunic':
            # sleeve inside: each lining face takes the tone of the cloth outside it, one shade down for linen
            nm = [m['name'] for m in j['materials']]; C = [(nm[p['material']][0] == 'S', g2(p['attributes']['POSITION'])[g2(p['indices']).reshape(-1, 3)].mean(1)) for p in P if 'lining' not in nm[p['material']]]
            oc = np.concatenate([c for _, c in C]); ok = np.concatenate([np.full(len(c), s) for s, c in C])
            for s in (False, True): j['materials'].append({**json.loads(json.dumps(j['materials'][nm.index('Slate cloth' if s else 'Linen hem')])), 'name': ('Slate' if s else 'Linen') + ' lining sleeve'})
            for p in [p for p in P if 'lining' in nm[p['material']]]:
                v = g2(p['attributes']['POSITION']).reshape(-1, 3, 3); c = v.mean(1); arm = (np.abs(c[:, 0]) > .17) & (c[:, 1] > -.2); slate = np.array([ok[np.argmin(((oc - q) ** 2).sum(1))] for q in c]); ids = np.arange(3 * len(v), dtype=np.uint16).reshape(-1, 3)
                for s in (False, True):
                    m = arm & (slate == s)
                    if m.any(): P.append({**p, 'attributes': dict(p['attributes']), 'material': len(nm) + s, 'indices': add(ids[m].ravel(), 5123, 'SCALAR')})
                p['indices'] = add(ids[~arm].ravel(), 5123, 'SCALAR') if (~arm).any() else None
            P[:] = [p for p in P if p['indices'] is not None]
        nd['skin'] = 0
    b0 = len(j['nodes']); heads = np.array([R.head[n] - org for n in JN]); j['nodes'] += [dict(name=n, translation=h.tolist()) for n, h in zip(JN, heads)]; I = np.repeat(np.eye(4, dtype=np.float32)[None], len(JN), 0); I[:, 3, :3] = -heads
    j['skins'] = [dict(joints=list(range(b0, len(j['nodes']))), inverseBindMatrices=add(I.reshape(-1, 16), 5126, 'MAT4'))]; j['scenes'][0]['nodes'] += list(range(b0, len(j['nodes'])))
    while len(blob) % 4: blob.append(0)
    j['buffers'][0]['byteLength'] = len(blob); js = json.dumps(j, separators=(',', ':')).encode(); js += b' ' * (-len(js) % 4)
    (HERE / f'items/{tag}.glb').write_bytes(struct.pack('<4sII', b'glTF', 2, 28 + len(js) + len(blob)) + struct.pack('<I4s', len(js), b'JSON') + js + struct.pack('<I4s', len(blob), b'BIN\0') + blob)
    a, b = Item(tag, True), Item(tag); out = lambda i: np.array(['lining' not in m[0] for m in i.mats])[i.M]; tri = lambda i, q: getattr(i, q)[i.F[out(i)]]
    assert a.nodes == b.nodes and a.mats == b.mats[:len(a.mats)] and len(a.F) == len(b.F) and all(np.array_equal(tri(a, q), tri(b, q)) for q in 'VN'); print('MADE', tag, len(b.F), b.joints)
