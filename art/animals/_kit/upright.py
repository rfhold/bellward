"""Bodies that stand upright on the joints of the humans of the game. The game moves, arms and dresses them like its
humans, so they carry no clips. Test poses show what it does with the joints. Metres and degrees."""
import json
import math
import os
import pathlib

import numpy as np

import pack
from motion import smooth
from rig import Rig, between, ry, skin, turn

TALL, CROWN = 1.75, 1.785
# joint, parent, way from the parent: the Reed Cutter, in the order of the file
HUMAN = (('Hips', None, (0, .89, 0)), ('Spine', 'Hips', (0, .03, 0)), ('Chest', 'Spine', (0, .25, 0)), ('Neck', 'Chest', (0, .31, -.004)), ('Head', 'Neck', (0, .06, .02)),
         ('Thigh.R', 'Hips', (-.086, 0, 0)), ('Shin.R', 'Thigh.R', (-.016, -.43, -.038)), ('Foot.R', 'Shin.R', (-.007, -.36, -.08)),
         ('UpperArm.R', 'Chest', (-.176, .235, -.008)), ('Forearm.R', 'UpperArm.R', (-.059, -.295, .004)), ('Hand.R', 'Forearm.R', (-.023, -.24, .014)),
         ('Thigh.L', 'Hips', (.09, 0, 0)), ('Shin.L', 'Thigh.L', (.027, -.43, -.032)), ('Foot.L', 'Shin.L', (.025, -.36, -.064)),
         ('UpperArm.L', 'Chest', (.178, .235, -.012)), ('Forearm.L', 'UpperArm.L', (.05, -.295, .004)), ('Hand.L', 'Forearm.L', (.026, -.24, .018)),
         ('Jaw', 'Head', (0, .07074491239435976, .081)))
# where the game puts a grip into the hand, from the joint of the hand, and how the grip lies there
PALM = {'.R': (-.0135, -.09, 0), '.L': (.023, -.09, 0)}; GRIP = (0, -.57, .82)


def joints(tall=TALL, legs=1., arms=1., wide=1., head=1.):
    """{joint: (parent, place)} for a body of another height. legs, arms, head and wide (shoulders and hips) are sizes
    against those of a human of that height. The trunk takes what legs and head leave."""
    k = tall / TALL; way = {n: np.array(w, float) * k for n, _, w in HUMAN}; ankle = (.89 - .43 - .36) * k
    for s in ('.L', '.R'):
        for n, q in (('Shin', legs), ('Foot', legs), ('Forearm', arms), ('Hand', arms)): way[n + s] *= q
        for n in ('Thigh', 'UpperArm'): way[n + s][0] *= wide
    way['Hips'][1] = ankle - way['Shin.L'][1] - way['Foot.L'][1]; way['Jaw'] *= head
    trunk = (CROWN * k - (CROWN - 1.54) * k * head - way['Hips'][1]) / (.65 * k)
    if abs(trunk - 1) > 1e-9:
        for n in ('Spine', 'Chest', 'Neck', 'Head', 'UpperArm.L', 'UpperArm.R'): way[n][1] *= trunk
    out = {}
    for n, p, _ in HUMAN: out[n] = p, way[n] + (out[p][1] if p else 0)
    return out


def rod(path, sizes, n=5, up=(0, 0, 1), outline=None, carry=True):
    """Rings across a path. sizes: half width along up and across it, or one number for both. outline: corners in these
    units instead of n on an oval. carry takes up along with the bends of the path."""
    p = np.array(path, float); u = v = np.array(up, float); out = []; a = np.arange(n) / n * 2 * math.pi; o = np.array(outline, float) if outline else np.stack([np.cos(a), np.sin(a)], 1)
    for i in range(len(p)):
        d = p[min(i + 1, len(p) - 1)] - p[max(i - 1, 0)]; d /= np.linalg.norm(d); u = (u if carry else v) - d * ((u if carry else v) @ d); u /= np.linalg.norm(u)
        x, y = sizes[i] if isinstance(sizes[i], tuple) else (sizes[i], sizes[i]); out.append(p[i] + o[:, :1] * u * x + o[:, 1:] * np.cross(d, u) * y)
    return out


def sheet(m, part, grid, weights, paint, thick=.003, loop=False, rough=0., alike=False):
    """Thin cloth or skin from rows of corners, closed along its rim. alike: both sides are cut along the same corners, so that the inner one does not come through where a pose pulls the cloth askew. thick: half of it, one number or one for each row.
    weights: one dict, or rows of them. loop: the last column meets the first. paint gets the row."""
    g = np.array(grid, float); g += m.rng.uniform(-rough, rough, g.shape); a, b = g.shape[:2]; at = lambda i, j: g[min(max(i, 0), a - 1), j % b if loop else min(max(j, 0), b - 1)]
    n = np.array([[np.cross(at(i + 1, j) - at(i - 1, j), at(i, j + 1) - at(i, j - 1)) for j in range(b)] for i in range(a)]); n /= np.linalg.norm(n, axis=2, keepdims=True); h = np.broadcast_to(np.array(thick, float).reshape(-1, 1, 1), (a, 1, 1))
    v = np.concatenate([(g + n * h).reshape(-1, 3), (g - n * h).reshape(-1, 3)]); w = [weights if isinstance(weights, dict) else weights[i][j] for i in range(a) for j in range(b)] * 2; f, level = [], []; k = lambda i, j, back=0: i * b + j % b + back * a * b
    def quad(p, q, r, s, i, inner=False):
        flat = (np.cross(v[r] - v[p], v[s] - v[q]) @ ((v[p] + v[r]) - (v[q] + v[s])) >= 0) != (alike and inner); f.extend([[p, q, r], [p, r, s]] if flat else [[p, q, s], [q, r, s]]); level.extend([(i, len(f) // 2)] * 2)
    wide = b if loop else b - 1
    for i in range(a - 1):
        for j in range(wide): quad(k(i, j), k(i + 1, j), k(i + 1, j + 1), k(i, j + 1), i); quad(k(i, j, 1), k(i, j + 1, 1), k(i + 1, j + 1, 1), k(i + 1, j, 1), i, True)
        if not loop: quad(k(i, 0), k(i, 0, 1), k(i + 1, 0, 1), k(i + 1, 0), i); quad(k(i, b - 1), k(i + 1, b - 1), k(i + 1, b - 1, 1), k(i, b - 1, 1), i)
    for j in range(wide): quad(k(0, j), k(0, j + 1), k(0, j + 1, 1), k(0, j, 1), 0); quad(k(a - 1, j), k(a - 1, j, 1), k(a - 1, j + 1, 1), k(a - 1, j + 1), a - 2)
    m.add(part, v, f, w, level, paint)


def limb(root, end, pole, a, b):
    """Middle and end of two bones, as the game bends them. The pole points to the elbow or the knee."""
    way = end - root; axis = way / (np.linalg.norm(way) or 1); span = min(max(np.linalg.norm(way), abs(a - b) + .015), a + b - .004); along = (span ** 2 + a * a - b * b) / (2 * span)
    bend = pole - axis * (axis @ pole); bend /= np.linalg.norm(bend); return root + axis * along + bend * math.sqrt(max(a * a - along ** 2, 0)), root + axis * span


def arc(a, b):
    """The shortest turn from one direction to another."""
    a, b = a / np.linalg.norm(a), b / np.linalg.norm(b); x = np.cross(a, b); c = a @ b
    if c < -.999999: x = np.cross(a, [0, 0, 1.]); x /= np.linalg.norm(x); return 2 * np.outer(x, x) - np.eye(3)
    k = np.array([[0, -x[2], x[1]], [x[2], 0, -x[0]], [-x[1], x[0], 0]]); return np.eye(3) + k + k @ k / (1 + c)


# A pose: hips = way of the hips and lean, chest, head = turns against the world, hand = wrist from the shoulder in the frame of
# the chest (out, up, ahead) in lengths of the arm, elbow, knee = where they point, foot = way of the ankle, toe = turn of the foot.
# Ways of hips and feet in lengths of the leg. down: the feet follow the shins.
REST = dict(hips=(0, 0, 0), lean=(0, 0, 0), chest=(0, 0, 0), head=(0, 0, 0), hand={}, elbow={}, foot={}, toe={}, knee={}, down=0.)
POSES = {
    'Stride': dict(hips=(0, -.085, 0), lean=(6, -9, 0), chest=(9, 12, 0), head=(3, 0, 0), hand={'.L': (.16, -.90, -.34), '.R': (.10, -.80, .44)}, foot={'.L': (-.03, 0, .52), '.R': (-.03, .13, -.52)}),
    'Crouch': dict(hips=(0, -.46, -.16), lean=(26, 0, 0), chest=(38, 0, 0), head=(6, 0, 0), hand={'.L': (.10, -.42, .72), '.R': (.10, -.42, .72)}, foot={'.L': (.10, 0, .10), '.R': (.10, 0, -.10)}, knee={'.L': (.55, 0, 1), '.R': (.55, 0, 1)}),
    'Arms up': dict(chest=(-6, 0, 0), head=(-14, 0, 0), hand={'.L': (.30, .92, .12), '.R': (.30, .92, .12)}, elbow={'.L': (1, 0, -.3), '.R': (1, 0, -.3)}),
    'Sword up': dict(hips=(0, -.05, -.02), lean=(-3, -16, 0), chest=(-4, -34, 0), head=(4, 0, 0), hand={'.L': (.22, -.32, .62), '.R': (.26, .34, -.20)}, elbow={'.L': (.7, -1, -.2), '.R': (1, .15, .1)}, foot={'.L': (0, 0, .24), '.R': (.02, 0, -.22)}),
    'On the back': dict(hips=(0, -.952, -.10), lean=(-90, 0, 0), chest=(-92, 0, 0), head=(-97, 22, 0), hand={'.L': (.72, -.62, -.10), '.R': (.62, .62, -.10)}, elbow={'.L': (1, 0, -.2), '.R': (1, 0, -.2)},
                        foot={'.L': (.10, -.015, .90), '.R': (.16, -.015, .78)}, knee={'.L': (.7, 1, 0), '.R': (.9, 1, 0)}, down=1.)}


def pose(J, q, t=1.):
    """Local turns of all joints and the way of the hips, t of the way from rest into the pose q. Follows `Human::bones` of the game."""
    q = REST | q; at = {k: x for k, (_, x) in J.items()}; size = lambda a, b: np.linalg.norm(at[b] - at[a]); leg = size('Thigh.L', 'Shin.L') + size('Shin.L', 'Foot.L'); arm = size('UpperArm.L', 'Forearm.L') + size('Forearm.L', 'Hand.L')
    I = np.eye(3); hips, chest, head = (between(I, turn(*q[k]), t) for k in ('lean', 'chest', 'head')); W = dict(Hips=hips, Spine=between(hips, chest, .47), Chest=chest, Neck=between(chest, head, .5), Head=head, Jaw=head)
    move = t * leg * np.array(q['hips']); P = dict(Hips=at['Hips'] + move)
    for a, b in (('Hips', 'Spine'), ('Spine', 'Chest')): P[b] = P[a] + W[a] @ (at[b] - at[a])
    for s, m in (('.L', 1), ('.R', -1)):
        flip = np.array([m, 1, 1])
        for a, b, c, base, up in (('UpperArm', 'Forearm', 'Hand', chest, 'Chest'), ('Thigh', 'Shin', 'Foot', hips, 'Hips')):
            a, b, c = a + s, b + s, c + s; root = P[a] = P[up] + base @ (at[a] - at[up])
            if up == 'Chest':
                rest = (at[c] - at[a]) * flip / arm; goal = root + chest @ ((rest + t * (np.array(q['hand'].get(s, rest)) - rest)) * flip) * arm; pole = chest @ (np.array(q['elbow'].get(s, (.25, 0, -1.))) * flip)
            else: goal = at[c] + t * leg * np.array(q['foot'].get(s, (0, 0, 0))) * flip; pole = np.array(q['knee'].get(s, (.12, 0, 1.))) * flip
            mid, end = limb(root, goal, pole, size(a, b), size(b, c)) if t > 0 else (at[b], at[c]); P[b], P[c] = mid, end
            for i, j in ((a, b), (b, c)): W[i] = arc(base @ (at[j] - at[i]), P[j] - P[i]) @ base
            if up == 'Chest': W[c] = W[b]
            else: W[c] = between(ry(t * q['toe'].get(s, 0) * m), W[b], t if q['down'] else min(max((end[1] - at[c][1]) * 6 * TALL / CROWN, 0), .9))
    return {k: W[p].T @ W[k] if (p := J[k][0]) else W[k] for k in J}, move


def build(here, kind, model, J, anchors, extras, bare=(), poses=POSES):
    """KIND.glb without clips. With ANIMAL_REPORT also KIND.json and KIND-poses.glb, where each pose is a clip that goes into it."""
    rig = Rig(J, {}); parts = model.join(rig.names, bare=bare); assert len(rig.names) <= 30; more = dict(kind=kind) | extras
    for k, p in parts.items(): assert abs(p['w'].sum(1) - 1).max() < 1e-6, k
    pack.pack(pathlib.Path(os.environ.get('ANIMAL_OUT', here)) / f'{kind}.glb', kind, rig, parts, {}, anchors, more); print('PARTS', {k: len(p['f']) for k, p in parts.items()})
    if 'ANIMAL_REPORT' not in os.environ: return
    out = pathlib.Path(os.environ['ANIMAL_REPORT']); clips = {n: ([pose(J, q, smooth(i / 24)) for i in range(31)], dict(loop=False)) for n, q in poses.items()}
    low = {n: {k: round(float(skin(rig, p, *f[-1])[:, 1].min()) * 1000) for k, p in parts.items()} for n, (f, _) in clips.items()}
    for n, q in low.items(): print('POSE', n, 'lowest mm', dict(sorted(q.items(), key=lambda x: x[1])[:4]))
    pack.pack(out / f'{kind}-poses.glb', kind, rig, parts, clips, anchors, more)
    (out / f'{kind}.json').write_text(json.dumps(dict(triangles=sum(len(p['f']) for p in parts.values()), parts={k: len(p['f']) for k, p in parts.items()}, joints=rig.names, extras=more, clips={}, poses=low), indent=1))
