"""Pose all clips, test them, write the GLB."""
import json
import os
import pathlib

import numpy as np

import pack
from rig import skin

GROUND = ('Antlers', 'Tines', 'Horns', 'Ears', 'Jaw', 'Head', 'Eyes', 'Beak', 'Comb', 'Wattles')  # held up by the pose of the neck, not by the floor


def pose_all(rig, parts, style, table, held=()):
    names = [k for k in parts if k not in GROUND and k not in held]
    body = dict(v=np.concatenate([parts[k]['v'] for k in names]), j=np.concatenate([parts[k]['j'] for k in names]), w=np.concatenate([parts[k]['w'] for k in names]))
    out, poses = {}, {}
    for name, (fn, n, loop, more) in table.items():
        frames = []; late = []
        for i in range(n):
            p = fn(style, 0. if loop and i == n - 1 else i / 30, (n - 1) / 30)
            if p.floor:
                for _ in range(12): p.move[1] -= skin(rig, body, *rig.solve(p))[:, 1].min() * p.floor
            rig.short.clear(); frames.append(rig.solve(p)); poses[name, i] = p
            late += [(i, *q) for q in rig.short if not p.feet.get(q[0], {}).get('y')]
        if late: print('REACH', name, late)
        out[name] = (frames, dict(loop=loop) | more)
    return out, poses


def test(rig, parts, clips, poses):
    """Weights, spikes, sliding feet, closed loops, ground."""
    rep = {}; edges = {}
    for k, p in parts.items():
        assert abs(p['w'].sum(1) - 1).max() < 1e-6, k
        e = np.unique(np.sort(np.concatenate([p['f'][:, [0, 1]], p['f'][:, [1, 2]], p['f'][:, [2, 0]]]), 1), axis=0); edges[k] = e, np.linalg.norm(p['v'][e[:, 0]] - p['v'][e[:, 1]], axis=1)
    for name, (frames, more) in clips.items():
        r = dict(frames=len(frames), seconds=round((len(frames) - 1) / 30, 3)) | more; grow = shrink = step = 0; low = {}; last = None; toes = []
        for R, move in frames:
            W, P = rig.world(R, move); toes.append({k: P[g.bones[-1]] + W[g.bones[-1]] @ (g.toe - rig.at[g.bones[-1]]) for k, g in rig.legs.items()}); now = {}
            for k, p in parts.items():
                v = now[k] = skin(rig, p, R, move); e, L = edges[k]; long = np.linalg.norm(v[e[:, 0]] - v[e[:, 1]], axis=1)
                grow = max(grow, ((long - L) / (L + .04)).max()); low[k] = min(low.get(k, 9), v[:, 1].min())
                if last: step = max(step, np.linalg.norm(v - last[k], axis=1).max())
            last = now
        slide = 0.; planted = 0
        go = more.get('stride', 0) / (len(frames) - 1)
        for a, b, i in zip(toes, toes[1:], range(len(toes))):
            for k in a:
                if not any(poses[name, j].limp.get(k, (0,))[0] or poses[name, j].feet.get(k, {}).get('y') for j in (i, i + 1)):
                    planted += 1; slide = max(slide, abs(b[k][2] - a[k][2] + go), abs(b[k][0] - a[k][0]), abs(b[k][1]))
        r |= dict(planted=planted, slide_mm=round(slide * 1000, 2), stretch=round(float(grow), 2), fastest_corner_m=round(float(step), 3), lowest_mm={k: round(float(x) * 1000) for k, x in low.items() if x < -.002})
        if more.get('loop'):
            r['loop_gap'] = float(max(max(abs(a - b).max() for a, b in zip(frames[0][0].values(), frames[-1][0].values())), abs(frames[0][1] - frames[-1][1]).max())); assert r['loop_gap'] < 1e-9, name
        rep[name] = r; print('CLIP', name, json.dumps({k: v for k, v in r.items() if k not in ('loop', 'loop_gap')}))
    return rep


def build(here, kind, model, rig, table, style, anchors, extras, bare=(), held=()):
    """held: more parts that the floor does not carry."""
    parts = model.join(rig.names, bare=bare); assert len(rig.names) <= 30
    clips, poses = pose_all(rig, parts, style, table(style), held); rep = test(rig, parts, clips, poses)
    more = dict(kind=kind) | extras | {c.lower() + '_stride': clips[c][1]['stride'] for c in ('Walking', 'Running')}
    out = pathlib.Path(os.environ.get('ANIMAL_OUT', here)) / f'{kind}.glb'; pack.pack(out, kind, rig, parts, clips, anchors, more)
    print('PARTS', {k: len(p['f']) for k, p in parts.items()})
    if 'ANIMAL_REPORT' in os.environ: pathlib.Path(os.environ['ANIMAL_REPORT'], f'{kind}.json').write_text(json.dumps(dict(triangles=sum(len(p['f']) for p in parts.values()), parts={k: len(p['f']) for k, p in parts.items()}, joints=rig.names, extras=more, clips=rep), indent=1))
