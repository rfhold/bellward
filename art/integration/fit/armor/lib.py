"""Load humans and items straight from their GLBs, place items with fit.json, pose both. glTF axes, metres. No Blender rig involved."""
import json, math, struct
from pathlib import Path
import numpy as np
HERE = Path(__file__).resolve().parent; G = HERE.parents[2]; SC = Path.home() / '.cache/bellward-art/fit-armor'
HUMANS = ['reed-cutter', 'potter', 'drover', 'ferryman', 'ratcatcher', 'hearth-tender']
ITEMS = [f'{s}0{i}' for s, n in (('J', 7), ('K', 7), ('L', 7), ('M', 5), ('N', 3)) for i in range(1, n + 1)]
OWN = {'K06', 'K07', 'K08', 'K10', 'L06', 'L07'}   # skinned copies in items/
CT = {5120: np.int8, 5121: np.uint8, 5122: np.int16, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}; NC = dict(SCALAR=1, VEC2=2, VEC3=3, VEC4=4, MAT4=16)

class Glb:
    def __init__(self, f):
        d = Path(f).read_bytes(); n = struct.unpack('<I', d[12:16])[0]; self.j = json.loads(d[20:20+n]); self.b = d[28+n:]
    def get(self, i):
        a = self.j['accessors'][i]; v = self.j['bufferViews'][a['bufferView']]; k = NC[a['type']]; t = np.dtype(CT[a['componentType']]); st = v.get('byteStride') or t.itemsize * k
        raw = np.frombuffer(self.b, np.uint8, st * (a['count'] - 1) + t.itemsize * k, v.get('byteOffset', 0) + a.get('byteOffset', 0))
        idx = np.arange(a['count'])[:, None] * st + np.arange(t.itemsize * k); return raw[idx].copy().view(t).reshape(-1, k)
def quat(q):
    x, y, z, w = q / np.linalg.norm(q); return np.array([[1-2*(y*y+z*z), 2*(x*y-z*w), 2*(x*z+y*w)], [2*(x*y+z*w), 1-2*(x*x+z*z), 2*(y*z-x*w)], [2*(x*z-y*w), 2*(y*z+x*w), 1-2*(x*x+y*y)]])
def toquat(R):
    K = np.array([[R[0,0]-R[1,1]-R[2,2], 0, 0, 0], [R[0,1]+R[1,0], R[1,1]-R[0,0]-R[2,2], 0, 0], [R[0,2]+R[2,0], R[1,2]+R[2,1], R[2,2]-R[0,0]-R[1,1], 0], [R[2,1]-R[1,2], R[0,2]-R[2,0], R[1,0]-R[0,1], np.trace(R)]]) / 3
    w, v = np.linalg.eigh(K); return v[:, 3]
def slerp(a, b, t):
    if a @ b < 0: b = -b
    c = min(1, a @ b)
    if c > .9999: q = a + (b - a) * t
    else: h = math.acos(c); q = (math.sin((1-t)*h) * a + math.sin(t*h) * b) / math.sin(h)
    return q / np.linalg.norm(q)
def mat(R=np.eye(3), t=(0, 0, 0)): m = np.eye(4); m[:3, :3] = R; m[:3, 3] = t; return m
def arc(a, b):
    a, b = a / np.linalg.norm(a), b / np.linalg.norm(b); v, c = np.cross(a, b), a @ b; K = np.array([[0, -v[2], v[1]], [v[2], 0, -v[0]], [-v[1], v[0], 0]]); return np.eye(3) + K + K @ K / (1 + c)
def app(M, p): return p @ M[:3, :3].T + M[:3, 3]
def smooth(a, b, x): t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)

class Human:
    def __init__(self, name):
        self.name = name; g = self.g = Glb(G / f'humans/{name}/{name}.glb'); j = g.j; p = j['meshes'][0]['primitives'][0]; a = p['attributes']
        self.V, self.N, self.UV = (g.get(a[k]).astype(float) for k in ('POSITION', 'NORMAL', 'TEXCOORD_0')); s = j['skins'][0]; self.names = [j['nodes'][i]['name'] for i in s['joints']]; self.J, self.W = g.get(a['JOINTS_0']).astype(int), g.get(a['WEIGHTS_0']).astype(float); self.W /= self.W.sum(1, keepdims=True)
        self.F = g.get(p['indices']).reshape(-1, 3).astype(int); self.reg = j['meshes'][0]['extras']['regions']; self.ibm = g.get(s['inverseBindMatrices']).astype(float).reshape(-1, 4, 4).transpose(0, 2, 1); self.head = {n: np.linalg.inv(m)[:3, 3] for n, m in zip(self.names, self.ibm)}
        self.nodes = j['nodes']; self.node = s['joints']; self.par = {}
        for i, n in enumerate(self.nodes):
            for c in n.get('children', []): self.par[c] = i
        self.anim = {x['name']: x for x in j['animations']}; self.dom = np.array(self.names)[self.J[np.arange(len(self.J)), self.W.argmax(1)]]; self.cache = {}
    def tris(self, **st):
        """Triangle indices with the given region states; the rest loose. skirt='tucked', torso='fitted', hair='none' ..."""
        return np.concatenate([np.arange(v[t][0] // 3, sum(v[t]) // 3) for r, v in self.reg.items() for t in [st.get(r, 'loose')] if t in v])
    def length(self, clip): return max(self.g.j['accessors'][s['input']]['max'][0] for s in self.anim[clip]['samplers'])
    def clip(self, name, u):
        """Skin matrices per joint (posed from rest) at fraction u of a clip; None is rest."""
        if name is None: return {n: np.eye(4) for n in self.names}
        L = {i: [np.array(n.get('translation', [0, 0, 0]), float), np.array(n.get('rotation', [0, 0, 0, 1]), float)] for i, n in enumerate(self.nodes)}; t = u * self.length(name); an = self.anim[name]
        for ch in an['channels']:
            s = an['samplers'][ch['sampler']]; k = (name, ch['sampler'])
            if k not in self.cache: self.cache[k] = self.g.get(s['input'])[:, 0], self.g.get(s['output']).astype(float)
            T, O = self.cache[k]; i = int(np.clip(np.searchsorted(T, t) - 1, 0, len(T) - 2)); f = float(np.clip((t - T[i]) / (T[i+1] - T[i]), 0, 1)); p = ch['target']['path']; n = ch['target']['node']
            if p == 'translation': L[n][0] = O[i] * (1 - f) + O[i+1] * f
            elif p == 'rotation': L[n][1] = slerp(O[i], O[i+1], f)
        M = {}
        def world(i):
            if i not in M: m = mat(quat(L[i][1]), L[i][0]); M[i] = world(self.par[i]) @ m if i in self.par else m
            return M[i]
        return {n: world(i) @ b for n, i, b in zip(self.names, self.node, self.ibm)}
    def act(self, L, R):
        """Rest body with arms solved as GAME src/character/stance.rs limb() and models.rs do. Wrist: outward, up, forward from the shoulder; None hangs."""
        D = self.clip(None, 0)
        for k, w, sg in (('L', L, 1), ('R', R, -1)):
            gg = 1 if w is not None else 0; w = w if w is not None else (.105, -.49, .085); U, F, H = (x + k for x in ('UpperArm.', 'Forearm.', 'Hand.')); end = np.array([sg * w[0], w[1], w[2]]); pole = np.array([sg * (.68 + .24 * gg), -.72, -1.])
            a, b = .286, .245; ln = np.linalg.norm(end); ax = end / ln; sp = min(max(ln, abs(a-b) + .015), a + b - .004); al = (sp*sp + a*a - b*b) / (2*sp); bd = pole - ax * (ax @ pole); bd /= np.linalg.norm(bd); mid = ax * al + bd * math.sqrt(max(0, a*a - al*al)); tip = ax * sp; h = self.head
            q = arc(h[F] - h[U], mid); e = h[U] + q @ (h[F] - h[U]); D[U] = mat(q, h[U] - q @ h[U]); q2 = arc(h[H] - h[F], tip - mid); D[F] = D[H] = mat(q2, e - q2 @ h[F])
        return D
    def skin(self, D, N=False):
        S = np.stack([D[n] for n in self.names]); B = np.einsum('vk,vkij->vij', self.W, S[self.J]); p = np.einsum('vij,vj->vi', B[:, :3, :3], self.V) + B[:, :3, 3]
        return (p, np.einsum('vij,vj->vi', B[:, :3, :3], self.N)) if N else p

class Item:
    def __init__(self, tag, orig=False):
        self.tag = tag; f = HERE / f'items/{tag}.glb' if tag in OWN and not orig else G / f'models/{tag}/{tag}.glb'; g = self.g = Glb(f); j = g.j; self.mats = [(m.get('name', ''), m.get('pbrMetallicRoughness', {})) for m in j.get('materials', [])]
        V, N, F, MT, NI, JO, WE, U = [], [], [], [], [], [], [], []; self.nodes = []; self.at = []; n = 0; sk = j['skins'][0]['joints'] if j.get('skins') else None; self.joints = [j['nodes'][i]['name'] for i in sk] if sk else None
        for nd in j['nodes']:
            if 'mesh' not in nd: continue
            k = len(self.nodes); self.nodes.append(nd['name']); self.at.append(mat(quat(np.array(nd.get('rotation', [0, 0, 0, 1.]))), nd.get('translation', [0, 0, 0])) if not sk else np.eye(4)); assert 'scale' not in nd
            for p in j['meshes'][nd['mesh']]['primitives']:
                a = p['attributes']; v = g.get(a['POSITION']).astype(float); ix = g.get(p['indices']).reshape(-1, 3).astype(int); V.append(v); N.append(g.get(a['NORMAL']).astype(float)); F.append(ix + n); MT += [p.get('material', 0)] * len(ix); NI += [k] * len(v)
                e = p.get('extras', {}); r = e.get('under_gloves') or e.get('under_boots') or [0, 0]; u = np.zeros(len(ix), bool); u[r[0]//3:sum(r)//3] = True; U.append(u)
                if sk: JO.append(g.get(a['JOINTS_0']).astype(int)); w = g.get(a['WEIGHTS_0']).astype(float); WE.append(w / w.sum(1, keepdims=True))
                n += len(v)
        self.V, self.N, self.F = map(np.concatenate, (V, N, F)); self.M, self.ni, self.under = np.array(MT), np.array(NI), np.concatenate(U); self.J, self.W = (np.concatenate(JO), np.concatenate(WE)) if sk else (None, None)

class Placed:
    """An item placed on a human: bind() gives rest positions, pose(D) applies  sum_j w_j * D'_j * M_j * v  (see NOTES.md)."""
    def __init__(self, it, k, parts):
        self.it, self.k, self.tag = it, k, it.tag; nv = len(it.V); self.G = []   # groups: vertex ids, weight, matrix, bone, mix
        for p in parts:
            M = np.array(p['matrix'], float).reshape(4, 4).T; nd = np.ones(len(it.nodes), bool) if p['nodes'] == 'all' else np.isin(it.nodes, p['nodes']); v = nd[it.ni]
            if it.J is None: w = v.astype(float)
            else: w = np.where(v, (it.W * (np.array(it.joints)[it.J] == p['bone'])).sum(1), 0)
            if 'flex' in p:
                x = p['flex']; f = smooth(x['from'], x['to'], app(M, it.V)[:, 1]); self.G.append([w * f, M, x['other'], 0, None]); w = w * (1 - f)
            self.G.append([w, M, p['bone'], p.get('mix', 0), p.get('toward')])
        t = sum(g[0] for g in self.G); assert np.allclose(t, 1, atol=1e-3), (it.tag, k.name, t.min(), t.max(), set(it.nodes[i] for i in it.ni[abs(t-1) > 1e-3]))
        self.G = [(np.where(g[0] > 1e-5)[0], g[0][g[0] > 1e-5], *g[1:]) for g in self.G]
    def joint(self, D, b, mix, tw):
        if not mix: return D[b]
        h = self.k.head[b]; q = slerp(toquat(D[b][:3, :3]), toquat(D[tw][:3, :3]), mix); R = quat(q); return mat(R, app(D[b], h) - R @ h)
    def pose(self, D, N=False):
        p = np.zeros_like(self.it.V); n = np.zeros_like(p)
        for ix, w, M, b, mx, tw in self.G:
            T = self.joint(D, b, mx, tw) @ M; p[ix] += w[:, None] * app(T, self.it.V[ix])
            if N: n[ix] += w[:, None] * (self.it.N[ix] @ np.linalg.inv(T[:3, :3]))
        return (p, n / np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9)) if N else p

# --- poses used by every check ------------------------------------------------------
CLIPS = [('rest', None, 0)] + [(f'idle {i}', 'Standing', u) for i, u in enumerate((.25, .75))] + [(f'walk {i}', 'Walking', i / 8) for i in range(8)]
MOVE = [(f'run {i}', 'Running', i / 8) for i in range(8)] + [(f'crouch {i}', 'Crouching', u) for i, u in enumerate((.35, .7, 1.))] + [(f'jump {i}', 'Jumping', u) for i, u in enumerate((.25, .5, .75))]
ACTS = {'cast forward': ((-.115, .05, .395), (-.082, 0, .343)), 'cast raised': ((.06, .41, .31), (.06, .36, .26)), 'sword windup': (None, (.42, .05, 0)), 'sword reach': (None, (0, -.06, .53)), 'sword follow': (None, (-.32, -.21, .31)), 'bow nock': ((-.03, .05, .52), (-.27, .03, .39)), 'bow draw': ((-.03, .05, .52), (.05, .1, .05))}
GAME = [('Bow', 20), ('Bow', 58), ('Revive', 14), ('Beam*2', 14), ('Sword', 15), ('Staff', 14), ('walk', 28), ('walk', 36), ('sprint', 22), ('sprint', 30)]
def game(k, use=GAME):
    """Joint matrices recorded from the game itself (poses-full.npz): scene name, frame, and the pose."""
    Z = np.load(HERE / 'poses-full.npz'); return [(f'{a} {f}', dict(zip(k.names, Z[f'{k.name}|{a}|{f}'].astype(float)))) for a, f in use]
def poses(k, which):
    r = [(n, k.clip(c, u)) for n, c, u in which]
    return r
def acts(k): return [(n, k.act(*w)) for n, w in ACTS.items()]
# --- worn states --------------------------------------------------------------------
HAIR_LOOSE = {'J01', 'J06'}
def states(worn):
    s = {}
    for t in worn:
        if t[0] == 'J' and t not in HAIR_LOOSE: s['hair'] = 'fitted'
        if t[0] == 'K': s['torso'] = 'fitted'; s.setdefault('skirt', 'fitted')
        if t[0] == 'L': s['skirt'] = 'tucked'; s['legs'] = 'fitted'
        if t[0] == 'M': s['feet'] = s['legs'] = 'fitted'
        if t[0] == 'N': s['hands'] = 'fitted'
    return s
def itris(it, worn):
    """Item triangles drawn: under_gloves and under_boots ranges drop out with gloves or boots."""
    hide = (it.tag[0] == 'K' and any(t[0] == 'N' for t in worn)) or (it.tag[0] == 'L' and any(t[0] == 'M' for t in worn)); return np.where(~it.under)[0] if hide else np.arange(len(it.F))
