"""The goblin smith: the older kin of the goblins in art/animals/goblin. Narrow pale eyes under a heavy brow, ears laid back
along the skull, a short hooked nose, the same dull olive skin, a belly, and a burnt apron over whatever he wears.

Skeleton and fitted regions are those of the ratcatcher, so everything that fits that one fits here too. The game makes him short,
broad and bent by his bones (game/src/character/smith.rs), and the clothes follow. The apron belongs to the region base, which is
always drawn. It stands clear of K02, K03, K04 and K07 with L02, L03, L04 and L07, which the smiths of Ember Fort wear.
"""
import io, json, struct, sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
SKIN, GREEN = np.array([226., 170., 130.]), np.array([146., 147., 102.])   # the skin of the goblin
INNER, NOSE, IRIS = np.array([96., 86., 64.]), np.array([196., 188., 140.]), np.array([250., 214., 116.])
LUMA = np.array([.35, .5, .15])

raw = (HERE.parents[2] / 'game/assets/humans/ratcatcher.glb').read_bytes()
size = struct.unpack('<I', raw[12:16])[0]
j, data = json.loads(raw[20:20+size]), bytearray(raw[28+size:])
prim, regions = j['meshes'][0]['primitives'][0], j['meshes'][0]['extras']['regions']
KIND = {5121: 'u1', 5123: '<u2', 5125: '<u4', 5126: '<f4'}
WIDE = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4}


def view(i):
    a = j['accessors'][i]; v = j['bufferViews'][a['bufferView']]
    assert 'byteStride' not in v
    n = WIDE[a['type']]
    return np.frombuffer(data, KIND[a['componentType']], a['count']*n, v.get('byteOffset', 0)+a.get('byteOffset', 0)).reshape(-1, n)


pos, nrm, uv = (view(prim['attributes'][k]) for k in ('POSITION', 'NORMAL', 'TEXCOORD_0'))
faces = view(prim['indices']).reshape(-1, 3)
shot = j['bufferViews'][j['images'][0]['bufferView']]
im = np.array(Image.open(io.BytesIO(bytes(data[shot.get('byteOffset', 0):][:shot['byteLength']]))).convert('RGBA'))
tall, wide = im.shape[:2]


def region(name):
    a, n = regions[name]['loose']
    return faces[a//3:(a+n)//3]


def patch(face):
    """Texels of a facet with its padding: a right-angled half of a cell."""
    P = uv[face]*[wide, tall]
    k = np.argmin([abs((P[i-1]-P[i]) @ (P[i-2]-P[i])) for i in range(3)])
    o, a, b = P[k], P[(k+1) % 3]-P[k], P[(k+2) % 3]-P[k]
    e = np.linalg.norm(a)
    lo, hi = np.floor(P.min(0)-3).astype(int).clip(0), np.ceil(P.max(0)+3).astype(int)
    X, Y = np.meshgrid(np.arange(lo[0], min(hi[0], wide)), np.arange(lo[1], min(hi[1], tall)))
    q = np.stack([X+.5, Y+.5], -1)-o
    s, t = q @ a/(a @ a), q @ b/(b @ b)
    m = (s > -2.6/e) & (t > -2.6/e) & (s+t < 1+1.2/e)
    return Y[m], X[m]




def whole(seeds):
    """All facets that hang together with the seeds."""
    F = region('base'); K = np.unique(pos[F.ravel()].round(6), axis=0, return_inverse=True)[1].reshape(-1, 3); on = np.zeros(K.max()+1, bool); on[K[seeds]] = True
    while (more := on[K].any(1) & ~on[K].all(1)).any(): on[K[more]] = True
    return F[on[K].all(1)]


pale = []
for i, f in enumerate(region('base')):                        # the white of an eye
    y, x = patch(f); c = im[y, x, :3].mean(0)
    if (c.max()-c.min())/max(c.max(), 1) < .3: pale.append(i)
eyes = whole(pale); looks = {tuple(f) for f in eyes}
count = dict(skin=0, eye=0, dark=0)
for name in ('base', 'hands', 'hair'):
    for f in region(name):
        y, x = patch(f)
        c = im[y, x, :3].astype(float); mean = c.mean(0); hi, lo = mean.max(), mean.min()
        sat = (hi-lo)/max(hi, 1)
        if tuple(f) in looks:
            c = IRIS*((c @ LUMA)[:, None]/210).clip(0, 1)**.55; count['eye'] += 1
        elif name == 'hair' or sat > .7:
            c = c @ LUMA[:, None]*np.array([[.33, .31, .36]]); count['dark'] += 1
        elif hi > 80:
            c = (c @ LUMA)[:, None]/(SKIN @ LUMA)*GREEN*.92; count['skin'] += 1
        im[y, x, :3] = c.clip(0, 250)

pos.flags.writeable or sys.exit('the buffer is locked')
base = np.unique(region('base')); first = pos.copy()
p = pos[base].astype(float); old = p.copy()
up = p[:, 1] > 1.56
side = np.sign(p[:, 0])
d = np.where(up, ((abs(p[:, 0])-.0735)/.0175).clip(0, 1), 0)
p[:, 0] += side*d*.072
p[:, 1] = 1.668+(p[:, 1]-1.668)*(1+2.6*d*(1-d)-.30*d)+d*.052
p[:, 2] = p[:, 2]*(1-.3*d)-d*.165
t = np.where(up & (abs(p[:, 0]) < .03), ((p[:, 2]-.152)/.016).clip(0, 1), 0)
p[:, 2] += t*.044
p[:, 1] -= t*.036
pos[base] = p
looks = np.unique(eyes)                       # narrow eyes: wide, low, and higher outside than inside
for k in (1, -1):
    v = looks[pos[looks, 0]*k > 0]; o = (pos[v].min(0)+pos[v].max(0))/2; q = pos[v]-o; q[:, 1] = q[:, 1]*.80+q[:, 0]*k*.22; pos[v] = o+q*[1.45, 1., 1.]+[k*.002, -.003, .004]
names = [j['nodes'][i]['name'] for i in j['skins'][0]['joints']]; joint, load = view(prim['attributes']['JOINTS_0']), view(prim['attributes']['WEIGHTS_0'])
for k, n in ((1, 'Brow.L'), (-1, 'Brow.R')):  # a brow like a ledge that comes down over the nose
    g = ((joint[base] == names.index(n))*load[base]).sum(1).clip(0, 1)[:, None]; q = pos[base].astype(float); x = abs(q[:, 0]); down = (1-(x-.012)/.045).clip(0, 1)
    pos[base] = q+g*np.stack([0*x, -.0095*down+.0035*(1-down)+(q[:, 1]-1.690)*.5, .013+0*x], 1)
for name, belly, hump in (('torso', .30, .30), ('skirt', .34, .12)):   # under the clothes: a belly, and a back like a hill
    v = np.unique(region(name)); q = pos[v].astype(float); near = 1-((abs(q[:, 0])-.13)/.06).clip(0, 1); y = q[:, 1]
    front = np.exp(-((y-1.02)/.20)**2)*belly+.10; back = np.exp(-((y-1.36)/.14)**2)*hump+.04
    q[:, 2] *= 1+near*np.where(q[:, 2] > 0, front, back); pos[v] = q
moved = (abs(pos-first) > 1e-6).any(1)
for f in faces[moved[faces].any(1)]:
    n = np.cross(pos[f[1]]-pos[f[0]], pos[f[2]]-pos[f[0]]).astype(float)
    if np.linalg.norm(n) > 1e-12: nrm[f] = n/np.linalg.norm(n)
ear, tip = np.zeros(len(pos)), np.zeros(len(pos)); ear[base], tip[base] = d, t
for f in region('base'):                                      # the hollow of the ears is dark, the bridge of the nose pale
    rgb = INNER if ear[f].max() > .05 and nrm[f[0]][0]*np.sign(pos[f[0]][0]) > .35 else NOSE if tip[f].min() > .5 else None
    if rgb is not None: y, x = patch(f); c = im[y, x, :3].astype(float) @ LUMA; im[y, x, :3] = (c[:, None]/max(c.max(), 1)*rgb).clip(0, 250); count['flush'] = count.get('flush', 0)+1

# --- the apron: burnt leather over all clothes, a belt, straps over the shoulders and the tongs in its pocket
rng = np.random.default_rng(7)
CELL, ROW = 24, tall-40                                       # colors for it, in the free rows at the foot of the picture
tones = dict(hide=(124, 78, 48), worn=(158, 104, 62), burnt=(64, 46, 42), char=(38, 31, 33), belt=(88, 56, 42), strap=(112, 72, 48), iron=(120, 124, 132), brass=(214, 160, 66), inside=(82, 56, 44))
cells = {}
for name, rgb in tones.items():
    for shade in (.90, .97, 1.04): x = len(cells)*CELL; im[ROW:ROW+CELL, x:x+CELL] = [*(min(250, int(c*shade)) for c in rgb), 0]; cells[name, round(shade*100)] = ((x+CELL/2)/wide, (ROW+CELL/2)/tall)
new = dict(p=[], n=[], t=[], j=[], w=[])


def tri(points, weights, tone):
    n = np.cross(points[1]-points[0], points[2]-points[0]); size = np.linalg.norm(n)
    if size < 1e-9: return
    at = cells[tone, (90, 97, 104)[rng.integers(3)]]
    for p, w in zip(points, weights):
        w = sorted(w.items(), key=lambda k: -k[1])[:4]; total = sum(x for _, x in w); w += [('Hips', 0)]*(4-len(w))
        new['p'].append(p); new['n'].append(n/size); new['t'].append(at); new['j'].append([names.index(k) for k, _ in w]); new['w'].append([x/total for _, x in w])


def quad(a, b, c, d, w, tone):
    """Counterclockwise from outside."""
    tri([a, b, c], [w[0], w[1], w[2]], tone); tri([a, c, d], [w[0], w[2], w[3]], tone)


def hangs(p):
    """Bones for a place on trunk or apron: chest above, hips at the belt, and the skirt of the apron below."""
    x, y = p[0], p[1]; ramp = lambda a, b: float(np.clip((y-a)/(b-a), 0, 1))
    if y > 1.: c = ramp(1.02, 1.24); return {'Chest': c, 'Spine': (1-c)*.7, 'Hips': (1-c)*.3} if c < 1 else {'Chest': 1.}
    if y > .93: return {'Spine': .7, 'Hips': .3}
    a = 1-ramp(.62, .93); left = float(np.clip(.5+x/.20, 0, 1)); return {'Hips': 1-a, 'Apron.L': a*left, 'Apron.R': a*(1-left)}


def panel(rows, across, tone, thick=.012):
    """A sheet of leather: rows from the top down of (y, half width, z in the middle, how far its edges lie back)."""
    P = np.array([[[u*half, y+(drop[i] if drop is not None else 0), z-back*u*u] for i, u in enumerate(across)] for y, half, z, back, drop in rows]); Q = P-[0, 0, thick]
    W = [[hangs(p) for p in row] for row in P]; R, C = len(rows), len(across)
    for r in range(R-1):
        for c in range(C-1):
            k = [(r, c), (r+1, c), (r+1, c+1), (r, c+1)]; w = [W[a][b] for a, b in k]
            quad(*(P[a][b] for a, b in k), w, tone(r, c)); quad(*(Q[a][b] for a, b in k[::-1]), w[::-1], 'inside')
    edge = [(0, c) for c in range(C)]+[(r, C-1) for r in range(1, R)]+[(R-1, c) for c in range(C-2, -1, -1)]+[(r, 0) for r in range(R-2, 0, -1)]
    for a, b in zip(edge, edge[1:]+edge[:1]): quad(P[a], P[b], Q[b], Q[a], [W[a[0]][a[1]], W[b[0]][b[1]]]*1+[W[b[0]][b[1]], W[a[0]][a[1]]], 'burnt' if a[0] == R-1 == b[0] else 'worn')


def rail(points, half, thick, side, tone, ring=False, weigh=hangs):
    """A strap along points; side is the way across it at each of them."""
    P = np.array(points, float); S = np.array(side, float)*half; n = len(P); f = np.roll(P, -1, 0)-np.roll(P, 1, 0)
    if not ring: f[0], f[-1] = P[1]-P[0], P[-1]-P[-2]
    U = np.cross(S, f); U *= thick/np.linalg.norm(U, axis=1)[:, None]; w = [weigh(p) for p in P]
    for a in range(n if ring else n-1):
        b = (a+1) % n
        quad(P[a]+S[a]+U[a], P[a]-S[a]+U[a], P[b]-S[b]+U[b], P[b]+S[b]+U[b], [w[a], w[a], w[b], w[b]], tone); quad(P[a]-S[a], P[a]+S[a], P[b]+S[b], P[b]-S[b], [w[a], w[a], w[b], w[b]], tone)
        for q in (1, -1): e = [P[a]+q*S[a], P[a]+q*S[a]+U[a], P[b]+q*S[b]+U[b], P[b]+q*S[b]]; quad(*(e if q > 0 else e[::-1]), [w[a], w[a], w[b], w[b]] if q > 0 else [w[b], w[b], w[a], w[a]], tone)


five = (-1, -.52, 0, .52, 1)
panel([(1.375, .098, .238, .012, None), (1.24, .125, .276, .030, None), (1.12, .140, .284, .040, None), (1.00, .150, .284, .066, None)], five, lambda r, c: 'worn' if (r, c) in ((0, 1), (1, 2)) else 'burnt' if (r, c) == (2, 3) else 'hide')
panel([(1.00, .150, .284, .066, None), (.86, .188, .288, .036, None), (.70, .212, .284, .040, None), (.56, .222, .268, .040, None), (.455, .216, .258, .040, (.035, -.030, .040, -.012, .050))], five,
      lambda r, c: 'char' if r == 3 and c in (1, 2) else 'burnt' if r == 3 or (r, c) in ((2, 0), (1, 3)) else 'worn' if (r, c) in ((0, 1), (0, 2)) else 'hide')
belt = [(0, .296), (.085, .282), (.150, .205), (.196, .095), (.206, -.020), (.168, -.120), (.090, -.174), (0, -.180), (-.090, -.174), (-.168, -.120), (-.206, -.020), (-.196, .095), (-.150, .205), (-.085, .282)]
rail([(x, 1.005, z) for x, z in belt], .026, .012, [(0, 1, 0)]*len(belt), 'belt', ring=True)
panel([(1.040, .040, .322, 0, None), (.970, .040, .322, 0, None)], (-1, 1), lambda r, c: 'brass', .016)
for k in (1, -1):                                             # straps: from the bib over the shoulders, crossed on the back
    way = [(.088, 1.350, .238), (.106, 1.450, .184), (.114, 1.530, .138), (.116, 1.606, .050), (.116, 1.614, -.030), (.108, 1.545, -.116), (.080, 1.420, -.160), (0, 1.230, -.162-.008*(k > 0)), (-.080, 1.010, -.184)]
    rail([(x*k, y, z) for x, y, z in way], .021, .010, [(1, 0, 0)]*6+[(.95, .3*k, 0)]*3, 'strap', weigh=lambda p: {'Chest': 1.} if p[1] > 1.2 else hangs(p))
for x, lean in ((.030, .012), (.058, .030)):                  # tongs behind the bib pocket
    rail([(x, 1.13, .292), (x+lean*.5, 1.29, .292), (x+lean, 1.40, .286)], .008, .012, [(1, 0, 0)]*3, 'iron', weigh=lambda p: hangs((p[0], min(p[1], 1.2), p[2])))
panel([(1.215, .060, .306, 0, None), (1.075, .060, .310, 0, None)], (-1, 0, 1), lambda r, c: 'worn' if c else 'hide', .018)

n = len(new['p']); total = len(pos)+n; start, many = regions['base']['loose']; F = faces.ravel()
F = np.concatenate([F, F[start:start+many], np.arange(len(pos), total)]).astype('<u4'); regions['base']['loose'] = [len(faces)*3, many+n]
fresh = {'POSITION': 'p', 'NORMAL': 'n', 'TEXCOORD_0': 't', 'JOINTS_0': 'j', 'WEIGHTS_0': 'w'}
blocks = {k: np.concatenate([view(prim['attributes'][k]), np.array(new[q], view(prim['attributes'][k]).dtype)]) for k, q in fresh.items()}; pos = blocks['POSITION']
a = j['accessors'][prim['attributes']['POSITION']]
if 'min' in a: a['min'], a['max'] = pos.min(0).tolist(), pos.max(0).tolist()

out = io.BytesIO(); Image.fromarray(im).save(out, 'PNG', optimize=True)
png = out.getvalue()
put = {prim['attributes'][k]: x for k, x in blocks.items()} | {prim['indices']: F}
whose = {j['accessors'][i]['bufferView']: x for i, x in put.items()}; body = b''
for i, x in put.items(): j['accessors'][i]['count'] = x.size if i == prim['indices'] else len(x)
j['accessors'][prim['indices']] |= dict(min=[0], max=[int(F.max())])
for i, v in enumerate(j['bufferViews']):
    x = png if v is shot else whose[i].tobytes() if i in whose else bytes(data[v.get('byteOffset', 0):][:v['byteLength']])
    v['byteOffset'], v['byteLength'] = len(body), len(x); body += x+b'\0'*(-len(x) % 4)
j['buffers'][0]['byteLength'] = len(body)
j['meshes'][0]['name'] = j['nodes'][-1]['name'] = 'Goblin smith'
text = json.dumps(j, separators=(',', ':')).encode(); text += b' '*(-len(text) % 4)
glb = struct.pack('<4sII', b'glTF', 2, 28+len(text)+len(body))+struct.pack('<I4s', len(text), b'JSON')+text+struct.pack('<I4s', len(body), b'BIN\0')+body
(HERE/'goblin-smith.glb').write_bytes(glb)
print('BUILT goblin-smith', len(glb), count, 'moved', int(moved.sum()), 'apron', n//3)
