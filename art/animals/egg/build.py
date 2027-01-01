"""Egg sac of the spiders, whole and torn: two mesh nodes, Egg and Broken, on the same place. No skin, no clips.
blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py"""
import json
import os
import pathlib
import struct
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import bmesh
import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

import many
from shape import Model, color

SILK, WORN, GREY, DEEP, WET = color(188, 180, 158), color(168, 157, 132), color(140, 130, 110), color(70, 58, 48), color(104, 88, 68)
N = 10


def level(y, r, x=0., z=0., star=0., up=0., turn=0., low=None, wide=1.):
    """Ring around the sac. star: every second corner farther out, up: and higher."""
    a = np.arange(N) / N * 2 * np.pi + turn; far = (np.arange(N) % 2 == 0) * np.array([1, 1, .55, 1, 1.25, 1, .7, 1, 1.1, 1])
    q = r * (1 + star * far) * np.array(wide); return np.stack([x + q * np.sin(a), y + up * far + (0 if low is None else np.array(low)), z + q * np.cos(a) * .94], 1)


def silk(c, n, i):
    """Pale all over, darker towards the foot, one wound band."""
    if i == 0: return GREY if n[1] < .3 else WORN, 0
    return (WORN * .94, WORN * .55 + SILK * .45, SILK, SILK * .86, SILK, SILK)[min(i, 6) - 1], 0


def tree(m, part): return BVHTree.FromPolygons(*(lambda ss: (np.concatenate([q['v'] for q in ss]).tolist(), np.concatenate([q['f'] + sum(len(r['v']) for r in ss[:k]) for k, q in enumerate(ss)]).tolist()))(m.parts[part]))


def depth(t, p):
    """How far p lies inside the shell, negative outside."""
    q, n, _, far = t.find_nearest(Vector(p)); return far if (Vector(p) - q) @ n < 0 else -far


def thread(m, part, a, y, r, out, thick=.0065):
    """Taut thread: a foot flat on the ground, the other end in the wall of the shell."""
    t = tree(m, part); d = np.array([np.sin(a), 0, np.cos(a)]); foot, top = d * out, d * r + [0, y, 0]; way = (top - foot) / np.linalg.norm(top - foot)
    enter, *_ = t.ray_cast(Vector(foot + way * .02), Vector(way)); enter = np.array(enter); ring = lambda c, q: c + q * np.array([[np.sin(a + k * 2 * np.pi / 3), 0, np.cos(a + k * 2 * np.pi / 3)] for k in range(3)])
    for sink in np.arange(.012, .08, .002):
        end = ring(enter + way * sink, thick * .75)
        if min(depth(t, p) for p in end) >= .012: break
    else: raise ValueError(f'thread {a} ends too close to the surface')
    m.add(part + ' threads', np.concatenate([ring(foot, thick * 1.4), end]), [(2, 1, 0), (3, 4, 5)] + [q for k in range(3) for q in ((k, (k + 1) % 3, (k + 1) % 3 + 3), (k, (k + 1) % 3 + 3, k + 3))], [{'x': 1}] * 6, [(0, k) for k in (0, 1, 2, 2, 3, 3, 4, 4)], lambda c, n, i: (WORN, 0))
    print('THREAD', part, f'angle {a}: enters the shell at height {enter[1] * 1000:.0f} mm, goes {sink * 1000:.0f} mm on inside, its end is {min(depth(t, p) for p in end) * 1000:.1f} mm below the surface; foot at height {foot[1] * 1000:.1f} mm')


egg = Model(3); torn = Model(9)
egg.shell('Egg', [level(.0, .150, star=.95), level(.030, .140, star=.12), level(.105, .196, .002, 0, turn=.10), level(.200, .224, .004, .004, turn=.16), level(.300, .206, .010, .002, turn=.10), level(.395, .156, .016, -.004, turn=.16), level(.462, .085, .022, -.008, turn=.10)],
          {'x': 1}, silk, rough=.007, hold=(0,), caps=(0, .026))
for a, y, r, out in ((.8, .27, .17, .41), (2.3, .24, .17, .39), (3.8, .28, .16, .44), (5.5, .25, .17, .41)): thread(egg, 'Egg', a, y, r, out)

SKIN, YOLK = color(92, 48, 46), color(140, 88, 74)   # the skin of the queen
for a, y, r, high in ((.25, .225, .118, .030), (1.55, .315, .098, .028), (2.95, .200, .116, .031), (4.35, .300, .102, .029), (5.35, .175, .096, .026)):  # the young press from inside, as in the body of the queen
    d = np.array([np.sin(a), 0, np.cos(a) * .94]); hit, n, *_ = tree(egg, 'Egg').ray_cast(Vector(d * .6 + [0, y, 0]), Vector(-d)); p, n = np.array(hit), np.array(n); u = np.cross(n, (0, 1., 0)); u /= np.linalg.norm(u); v = np.cross(n, u); t = np.arange(7) / 7 * 2 * np.pi + a
    egg.shell('Egg lumps', [np.array([p + (u * np.cos(q) + v * np.sin(q) * 1.16) * r * k + n * h for q in t]) for k, h in ((1.0, -.042), (.80, high * .30), (.44, high * .84))] + [np.array([p + n * high])], {'x': 1}, lambda c, n, i: ((SKIN, YOLK * .88, YOLK)[min(i, 2)], 0), rough=.002)

RIM = (.105, .015, .055, -.055, -.060, -.045, .075, .025, -.060, -.015)
WIDE = np.array((.80, .98, .90, 1.12, 1.20, 1.10, .84, .96, 1.14, 1.03))


def rag(c, n, i):
    if i == 0: return GREY if n[1] < .3 else WORN, 0
    if i >= 5: return (DEEP, WET, DEEP, DEEP)[(i - 5) % 4], 0
    return ((SILK, SILK, WORN, SILK)[i - 1] if i < 4 else WORN), 0


torn.shell('Broken', [level(.0, .160, star=1.0), level(.028, .150, star=.12), level(.090, .205, turn=.10), level(.165, .236, 0, .004, turn=.14, low=.35 * np.array(RIM)), level(.232, .250, .004, .006, turn=.14, low=RIM, wide=WIDE), level(.228, .240, .004, .006, turn=.14, low=RIM, wide=WIDE), level(.142, .175, turn=.14, low=.42 * np.maximum(RIM, 0)), level(.075, .135, turn=.10), level(.045, .070)],
           {'x': 1}, rag, rough=.005, hold=(0, 4, 5), caps=(0, -.004))
wall = tree(torn, 'Broken')
for k, long, wide, fall in ((0, .17, .085, .5), (6, .22, .095, .4)):  # rags that hang on the rim, their root in the wall
    a = k / N * 2 * np.pi + .14; d = np.array([np.sin(a), 0, np.cos(a) * .94]); y = .232 + RIM[k]; root = d * (.245 * WIDE[k] - .001) + [.004, y - .016, .006]; way = d * fall + [.25 * d[2], -1, -.25 * d[0]]; way /= np.linalg.norm(way)
    many.tuft(torn, 'Broken rags', root, way * min(long, (y - .022) / -way[1]), d + [0, .5, 0], wide, 'x', SILK * .94, 0, False); print('RAG', k, f'root {depth(wall, root) * 1000:.1f} mm inside the wall')
for a, near, far, wide in ((1.95, .24, .36, .11),):  # torn off, flat on the ground
    d = np.array([np.sin(a), 0, np.cos(a)]); q = np.array([d[2], 0, -d[0]]) * wide / 2; torn.add('Fallen', [d * near - q, d * (near + .03) + q * 1.1, d * far + q * .3, d * (near + .05) + [0, .012, 0]], [(0, 1, 2), (0, 3, 1), (1, 3, 2), (2, 3, 0)], [{'x': 1}] * 4, [(0, k) for k in range(4)], lambda c, n, i: (SILK * .94, 0))
thread(torn, 'Broken', .85, .15, .20, .42); thread(torn, 'Broken', 4.55, .14, .20, .40)


def whole(name, parts):
    """The shell and all that sticks in it as one closed solid; each facet keeps the color of the facet it came from."""
    obs = []
    for k, p in parts.items(): me = bpy.data.meshes.new(k); me.from_pydata(p['v'].tolist(), [], p['f'].tolist()); obs.append(bpy.data.objects.new(k, me)); bpy.context.scene.collection.objects.link(obs[-1])
    for o in obs[1:]: b = obs[0].modifiers.new(o.name, 'BOOLEAN'); b.operation, b.solver, b.object = 'UNION', 'EXACT', o
    bm = bmesh.new(); bm.from_mesh(obs[0].evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh()); bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=2e-5)
    bmesh.ops.dissolve_limit(bm, angle_limit=2e-4, verts=bm.verts, edges=bm.edges); bmesh.ops.triangulate(bm, faces=bm.faces, ngon_method='BEAUTY'); bm.verts.index_update()
    v = np.array([q.co for q in bm.verts], float); f = np.array([[q.index for q in x.verts] for x in bm.faces]); bm.free()
    n = 0; F = []
    for p in parts.values(): F.append(p['f'] + n); n += len(p['v'])
    old = BVHTree.FromPolygons(np.concatenate([p['v'] for p in parts.values()]).tolist(), np.concatenate(F).tolist()); c = np.concatenate([p['c'] for p in parts.values()]); near = [old.find_nearest(Vector(q)) for q in v[f].mean(1)]
    assert max(q[3] for q in near) < 1e-4
    up = list(range(len(v)))
    def top(i):
        while up[i] != i: i = up[i]
        return i
    for a, b, d in f: up[top(a)] = top(b); up[top(b)] = top(d)
    print('SOLID', name, len({top(i) for i in f.reshape(-1)}), 'piece'); return dict(v=v, f=f, c=c[[q[2] for q in near]])


parts = {k: whole(k, m.join(['x'], reach=.12)) for k, m in (('Egg', egg), ('Broken', torn))}; blob = bytearray(); acc, views, nodes, meshes = [], [], [], []


def add(a, kind, comp, target):
    a = np.ascontiguousarray(a, {5126: '<f4', 5125: '<u4'}[comp]); views.append(dict(buffer=0, byteOffset=len(blob), byteLength=a.nbytes, target=target)); blob.extend(a.tobytes()); q = a.reshape(len(a), -1)
    acc.append(dict(bufferView=len(views) - 1, componentType=comp, type=kind, count=len(a), min=q.min(0).tolist(), max=q.max(0).tolist())); return len(acc) - 1


for name, p in parts.items():
    p['v'][:, 1] -= p['v'][:, 1].min(); P = p['v'][p['f']]; n = np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0]); n /= np.linalg.norm(n, axis=1, keepdims=True)
    attr = dict(POSITION=add(P.reshape(-1, 3), 'VEC3', 5126, 34962), NORMAL=add(np.repeat(n, 3, 0), 'VEC3', 5126, 34962), COLOR_0=add(np.repeat(p['c'], 3, 0), 'VEC4', 5126, 34962))
    meshes.append(dict(name=name, primitives=[dict(attributes=attr, indices=add(np.arange(P.size // 3), 'SCALAR', 5125, 34963), material=0)])); nodes.append(dict(name=name, mesh=len(meshes) - 1, extras=dict(kind='egg', height=round(float(p['v'][:, 1].max()), 3), radius=.25, mass=6)))
data = dict(asset=dict(version='2.0', generator='Bellward animals'), scene=0, scenes=[dict(name='egg', nodes=[0, 1])], nodes=nodes, meshes=meshes, materials=[dict(name='Hide and horn', pbrMetallicRoughness=dict(baseColorFactor=[1, 1, 1, 1], metallicFactor=0, roughnessFactor=.95))], bufferViews=views, accessors=acc, buffers=[dict(byteLength=len(blob))])
text = json.dumps(data, separators=(',', ':')).encode(); text += b' ' * (-len(text) % 4); out = pathlib.Path(os.environ.get('ANIMAL_OUT', HERE)) / 'egg.glb'
out.write_bytes(struct.pack('<4sIII4s', b'glTF', 2, 28 + len(text) + len(blob), len(text), b'JSON') + text + struct.pack('<I4s', len(blob), b'BIN\0') + blob); print('SAVED', out, out.stat().st_size, 'bytes', {k: len(p['f']) for k, p in parts.items()}, 'triangles')
