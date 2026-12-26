"""Write the skinned, animated GLB. No clock and no random numbers, so the same input gives the same bytes."""
import json
import struct

import numpy as np

from rig import quat


def pack(path, kind, rig, parts, clips, anchors, extras):
    """clips: {name: (frames, extras)}, a frame is (local turns, way of the hips). anchors: {name: (bone, place)}."""
    data = {'asset': {'version': '2.0', 'generator': 'Bellward animals'}, 'scene': 0, 'bufferViews': [], 'accessors': []}; blob = bytearray()

    def add(a, kind, comp=5126, bounds=False, target=None):
        a = np.ascontiguousarray(a, {5126: '<f4', 5123: '<u2', 5125: '<u4'}[comp]); raw = a.tobytes()
        data['bufferViews'].append({'buffer': 0, 'byteOffset': len(blob), 'byteLength': len(raw)} | ({'target': target} if target else {}))
        blob.extend(raw); blob.extend(b'\0' * (-len(blob) % 4)); q = a.reshape(len(a), -1)
        data['accessors'].append({'bufferView': len(data['bufferViews']) - 1, 'componentType': comp, 'type': kind, 'count': len(a)} | ({'min': q.min(0).tolist(), 'max': q.max(0).tolist()} if bounds else {}))
        return len(data['accessors']) - 1

    n = len(rig.names); ids = {k: i for i, k in enumerate(rig.names)}
    nodes = [{'name': k, 'translation': (rig.at[k] - (rig.at[p] if (p := rig.parent[k]) else 0)).tolist()} for k in rig.names]
    for k in rig.names:
        if rig.parent[k]: nodes[ids[rig.parent[k]]].setdefault('children', []).append(ids[k])
    for k, (b, at) in anchors.items():
        nodes[ids[b]].setdefault('children', []).append(len(nodes)); nodes.append({'name': k, 'translation': (np.array(at) - rig.at[b]).tolist()})
    top = {'name': kind.capitalize(), 'children': [0], 'extras': extras}; meshes = []
    for name, p in parts.items():
        c = p['f'].reshape(-1); P = p['v'][p['f']]; m = np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0]); m /= np.linalg.norm(m, axis=1, keepdims=True)
        attr = {'POSITION': add(p['v'][c], 'VEC3', bounds=True, target=34962), 'NORMAL': add(np.repeat(m, 3, 0), 'VEC3', target=34962),
                'COLOR_0': add(np.repeat(p['c'], 3, 0), 'VEC4', target=34962), 'JOINTS_0': add(p['j'][c], 'VEC4', 5123, target=34962), 'WEIGHTS_0': add(p['w'][c], 'VEC4', target=34962)}
        meshes.append({'name': name, 'primitives': [{'attributes': attr, 'indices': add(np.arange(len(c)), 'SCALAR', 5125, target=34963), 'material': 0}]})
        top['children'].append(len(nodes)); nodes.append({'name': name, 'mesh': len(meshes) - 1, 'skin': 0})
    nodes.append(top); inv = np.tile(np.eye(4), (n, 1, 1)); inv[:, 3, :3] = [-rig.at[k] for k in rig.names]
    data |= {'scenes': [{'name': kind, 'nodes': [len(nodes) - 1]}], 'nodes': nodes, 'meshes': meshes, 'skins': [{'name': kind + ' rig', 'joints': list(range(n)), 'skeleton': 0, 'inverseBindMatrices': add(inv, 'MAT4')}],
             'materials': [{'name': 'Hide and horn', 'pbrMetallicRoughness': {'baseColorFactor': [1, 1, 1, 1], 'metallicFactor': 0, 'roughnessFactor': .95}}], 'animations': []}
    for title, (frames, more) in clips.items():
        t = add(np.arange(len(frames))[:, None] / 30, 'SCALAR', bounds=True); ch, sa = [], []
        for k in rig.names:
            q = np.array([quat(R[k]) for R, _ in frames])
            for i in range(1, len(q)):
                if q[i] @ q[i - 1] < 0: q[i] *= -1
            for way, o, kind_ in [('rotation', q, 'VEC4')] + ([('translation', np.array([rig.at[k] + m for _, m in frames]), 'VEC3')] if k == rig.names[0] else []):
                ch.append({'sampler': len(sa), 'target': {'node': ids[k], 'path': way}}); sa.append({'input': t, 'output': add(o, kind_), 'interpolation': 'LINEAR'})
        data['animations'].append({'name': title, 'channels': ch, 'samplers': sa, 'extras': more})
    if not clips: del data['animations']
    data['buffers'] = [{'byteLength': len(blob)}]
    text = json.dumps(data, separators=(',', ':'), allow_nan=False).encode(); text += b' ' * (-len(text) % 4)
    path.write_bytes(struct.pack('<4sIII4s', b'glTF', 2, 28 + len(text) + len(blob), len(text), b'JSON') + text + struct.pack('<I4s', len(blob), b'BIN\0') + blob)
    print('SAVED', path, path.stat().st_size, 'bytes', sum(len(p['f']) for p in parts.values()), 'triangles', n, 'joints')
