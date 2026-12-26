"""Pose all clips, test them, write the GLB."""
import json
import os
import pathlib

import numpy as np

import pack
from rig import quat, skin, unquat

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


def seams(rig, parts, clips, shoulder):
    """What the game does between two frames, which test does not see. SEAM: a clip whose start, end or hold does not meet its neighbour within 1 mm. SLIDE: a gait whose feet drag over the ground
    by more than the 20 mm that the game allows, at 60 ticks a second."""
    body = lambda f: np.concatenate([skin(rig, p, *f) for p in parts.values()]); far = lambda a, b: np.linalg.norm(body(a) - body(b), axis=1).max() * 1000
    first = lambda k, up=0.: (clips[k][0][0][0], clips[k][0][0][1] + [0, up, 0]); last = lambda k: clips[k][0][-1]; stand = first('Standing')
    # What comes before and after a clip that begins or ends off the ground. A dive goes under water, or down out of the air.
    under = clips['Dive'][1].get('rise', 0) < 0 if 'Dive' in clips else False
    before = {'Landing': 'Flying', 'Dive': 'Swimming' if under else 'Flying'}; after = {'TakeOff': 'Flying'} | ({'Dive': 'Swimming'} if under else {})
    for name, (frames, more) in clips.items():
        gaps = {}; rise = more.get('rise', 0)
        if 'hold' in more: i, k = (round(x * 30) for x in more['hold']); gaps['hold'] = far(frames[i], frames[k])
        if not more.get('loop'):
            # A drop begins with hanging legs, and the game blends them in.
            if name != 'Drop': gaps['start'] = far(frames[0], last('Falling') if name == 'Rising' else first(before[name], max(rise, 0)) if name in before else stand)
            gaps['end'] = far(frames[-1], first('Rising') if name == 'Falling' else first(after[name], rise) if name in after else stand)
        if max(gaps.values(), default=0) > 1: print('SEAM', name, {k: round(float(v), 1) for k, v in gaps.items()}, 'mm')
    toes = [k for k in rig.names if k.startswith('Toes')] or [k for k in rig.names if k.startswith(('Foot', 'ForeFoot'))]
    sole = {k: np.concatenate([p['v'][((p['j'] == rig.names.index(k)) & (p['w'] > .95)).any(1)] for p in parts.values()]) - rig.at[k] for k in toes}
    # The claws of a dragon dig in as its foot comes down and rolls off. Only a corner that is still carries it, as in the test of the game.
    tall = max(shoulder, .5); digs = {'Wing.L', 'ForeFoot.L'} <= set(rig.names)
    for name in ('Walking', 'Running') if toes else ():
        frames, more = clips[name]; n = len(frames) - 1; Q = [{k: quat(R[k]) for k in rig.names} for R, _ in frames]; worst = {}
        for rate in (.6, .7, .85, 1, 1.2, 1.4):
            old, slid = None, dict.fromkeys(toes, 0.)
            for t in range(int(4 * n / rate / .5)):
                i, f = divmod(t * rate * .5 % n, 1); i = int(i); a, b = Q[i], Q[i + 1]
                W, P = rig.world({k: unquat(a[k] * (1 - f) + b[k] * (f if a[k] @ b[k] > 0 else -f)) for k in rig.names}, frames[i][1] * (1 - f) + frames[i + 1][1] * f)
                now = {k: sole[k] @ W[k].T + P[k] + [0, 0, more['speed'] * t * rate / 60] for k in toes}
                for k in toes if old else ():
                    c = (old[k][:, 1] + now[k][:, 1]).argmin(); a, b = old[k][c], now[k][c]
                    if max(a[1], b[1]) >= .004 * tall: slid[k] = 0.
                    elif not digs or abs(b[1] - a[1]) < .0015 * tall: slid[k] += b[2] - a[2]
                    worst[k] = max(worst.get(k, (0, 1)), (abs(slid[k]), rate))
                old = now
        most, rate = max(worst.values()); print('SLIDE' if most > .02 else 'slide', name, {k: round(float(x) * 1000, 1) for k, (x, _) in worst.items()}, f'mm, the most at {rate} times its speed')


def build(here, kind, model, rig, table, style, anchors, extras, bare=(), held=()):
    """held: more parts that the floor does not carry."""
    parts = model.join(rig.names, bare=bare); assert len(rig.names) <= 30
    clips, poses = pose_all(rig, parts, style, table(style), held); rep = test(rig, parts, clips, poses); seams(rig, parts, clips, extras['shoulder'])
    more = dict(kind=kind) | extras | {c.lower() + '_stride': clips[c][1]['stride'] for c in ('Walking', 'Running')}
    out = pathlib.Path(os.environ.get('ANIMAL_OUT', here)) / f'{kind}.glb'; pack.pack(out, kind, rig, parts, clips, anchors, more)
    print('PARTS', {k: len(p['f']) for k, p in parts.items()})
    if 'ANIMAL_REPORT' in os.environ: pathlib.Path(os.environ['ANIMAL_REPORT'], f'{kind}.json').write_text(json.dumps(dict(triangles=sum(len(p['f']) for p in parts.values()), parts={k: len(p['f']) for k, p in parts.items()}, joints=rig.names, extras=more, clips=rep), indent=1))
