"""The goblin smith: the ratcatcher with green skin, yellow eyes, black hair, long ears and a long nose.

Skeleton, regions and clothes stay the same, so everything that fits the ratcatcher fits here too.
"""
import io, json, struct, sys
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
SKIN, GREEN = np.array([226., 170., 130.]), np.array([112., 142., 62.])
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


count = dict(skin=0, eye=0, dark=0)
for name in ('base', 'hands', 'hair'):
    for f in region(name):
        y, x = patch(f)
        c = im[y, x, :3].astype(float); mean = c.mean(0); hi, lo = mean.max(), mean.min()
        sat = (hi-lo)/max(hi, 1)
        if name == 'hair' or sat > .7:
            c = c @ LUMA[:, None]*np.array([[.33, .31, .36]]); count['dark'] += 1
        elif sat < .3:
            c = c*[1.02, .8, .3]; count['eye'] += 1
        elif hi > 80:
            c = (c @ LUMA)[:, None]/(SKIN @ LUMA)*GREEN*1.12; count['skin'] += 1
        im[y, x, :3] = c.clip(0, 250)

pos.flags.writeable or sys.exit('the buffer is locked')
base = np.unique(region('base'))
p = pos[base].astype(float); old = p.copy()
up = p[:, 1] > 1.56
side = np.sign(p[:, 0])
d = np.where(up, ((abs(p[:, 0])-.0735)/.0175).clip(0, 1), 0)
p[:, 0] += side*d*.105
p[:, 1] = 1.668+(p[:, 1]-1.668)*(1-.72*d)+d*.045
p[:, 2] = p[:, 2]*(1-.5*d)-d*.05
t = np.where(up & (abs(p[:, 0]) < .03), ((p[:, 2]-.152)/.016).clip(0, 1), 0)
p[:, 2] += t*.042
p[:, 1] -= t*.018
pos[base] = p
moved = np.zeros(len(pos), bool); moved[base] = (abs(p-old) > 1e-6).any(1)
for f in faces[moved[faces].any(1)]:
    n = np.cross(pos[f[1]]-pos[f[0]], pos[f[2]]-pos[f[0]]).astype(float)
    if np.linalg.norm(n) > 1e-12: nrm[f] = n/np.linalg.norm(n)
a = j['accessors'][prim['attributes']['POSITION']]
if 'min' in a: a['min'], a['max'] = pos.min(0).tolist(), pos.max(0).tolist()

out = io.BytesIO(); Image.fromarray(im).save(out, 'PNG', optimize=True)
png = out.getvalue()
start = shot.get('byteOffset', 0); after = start+shot['byteLength']
if after+4 > len(data):   # the picture lies last
    data = data[:start]
while len(data) % 4: data += b'\0'
shot['byteOffset'], shot['byteLength'] = len(data), len(png)
body = bytes(data)+png; body += b'\0'*(-len(body) % 4)
j['buffers'][0]['byteLength'] = len(body)
j['meshes'][0]['name'] = j['nodes'][-1]['name'] = 'Goblin smith'
text = json.dumps(j, separators=(',', ':')).encode(); text += b' '*(-len(text) % 4)
glb = struct.pack('<4sII', b'glTF', 2, 28+len(text)+len(body))+struct.pack('<I4s', len(text), b'JSON')+text+struct.pack('<I4s', len(body), b'BIN\0')+body
(HERE/'goblin-smith.glb').write_bytes(glb)
print('BUILT goblin-smith', len(glb), count, 'moved', int(moved.sum()))
