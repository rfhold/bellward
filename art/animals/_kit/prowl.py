"""Clips from key poses for animals on paws. A key is (seconds, {row: numbers}) and names only the rows it sets. Lengths are shares of the shoulder height.
Rows: at (aside, up, ahead); hips, spine, chest, mane, paunch, belly, tail, tail2 (pitch, yaw, roll); neck, neck2, head: the pitch of neck counts from the level ground, not from the back;
jaw (open); ears (left, right); a leg by its name: (outward, up, ahead, pitch, fold, blade) of its foot from the rest place; a leg with ~ behind it: (share, blade, upper, turn, spread, fore, cannon, foot) in the air."""
from copy import deepcopy
from math import pi, sin, tau

import numpy as np

import four
from motion import K, KK, bump, ring_of, smooth, tread
from rig import Pose

TURNS = dict(hips='Hips', spine='Spine', chest='Chest', neck='Neck', neck2='Neck2', head='Head', mane='Mane', paunch='Paunch', belly='Belly', tail='Tail', tail2='Tail2')
FEET = four.FEET


def bowed(s, p):
    """A neck of three joints: what is asked of the second is shared with the third."""
    if 'Neck3' in s.rig.at and 'Neck3' not in p.turns: q = p.turns.pop('Neck2', (0, 0, 0)); p.turns |= dict(Neck2=tuple(.55 * x for x in q), Neck3=tuple(.45 * x for x in q))
    return p


def shape(s, r):
    """The pose of one set of rows."""
    p = Pose(); h = s.size; full = lambda v: (*v, 0., 0., 0.)[:3]; p.move += np.array(full(r.get('at', ()))) * h
    for c, bone in TURNS.items():
        if c in r: p.turns[bone] = full(r[c])
    back = sum(p.turns.get(b, (0, 0, 0))[0] for b in ('Hips', 'Spine', 'Chest')); a = p.turns.get('Neck', (0, 0, 0)); p.turns['Neck'] = (a[0] - back, *a[1:])
    if 'jaw' in r: p.add(Jaw=(max(0., r['jaw'][0]), 0))
    if 'ears' in r: four.ears(p, s, *r['ears'])
    for leg in FEET:
        m = 1 if leg[0] == 'L' else -1; x, y, z, pitch, fold, blade = (*r.get(leg, ()), *(0.,) * 6)[:6]
        p.feet[leg] = dict(x=m * h * x, y=h * max(0., y) if y > 1e-4 else 0., z=h * z, pitch=pitch, fold=fold) | (dict(blade=blade) if leg[1] == 'F' else {})
        if (q := r.get(leg + '~')) is not None and q[0] > 1e-4:
            share, b, up, yaw, wide, fore, cannon, foot = q; p.limp[leg] = (min(1., share), [b, (up, yaw, m * wide), fore, cannon, foot] if leg[1] == 'F' else [(up, yaw, m * wide), fore, cannon, foot]); p.feet[leg]['y'] = max(p.feet[leg]['y'], .002 * h)
            if getattr(s, 'flat', False) and leg[1] == 'H': p.limp[leg][1].pop(2)
    return bowed(s, p)


def play(keys, T, steps=(), shake=(), home=None, loop=False):
    """A clip. home: the rows it comes from and goes back to. steps: (leg, from, to, outward, ahead, lift): the foot goes there and stays. shake: (row, size, times a second, from, to)."""
    home = home or {}; rows = {}
    for c in {c for _, k in keys for c in k} | set(home):
        row = [(t, tuple(np.atleast_1d(k[c]))) for t, k in keys if c in k]; n = max([len(v) for _, v in row] + [len(np.atleast_1d(home.get(c, 0.)))]); fill = lambda v: (*np.atleast_1d(v), *(0.,) * n)[:n]; row = [(t, fill(v)) for t, v in row]
        rest = fill(home.get(c, 0.)) if c in home or not row or c[-1] != '~' else (0., *row[0][1][1:]); last = rest if c in home or not row or c[-1] != '~' else (0., *row[-1][1][1:])
        if not row or row[0][0] > 0: row.insert(0, (0., rest))
        if row[-1][0] < T - 1e-6: row.append((T, row[0][1] if loop else last))
        rows[c] = row

    def fn(s, t, _):
        r = {c: KK(t, *row) for c, row in rows.items()}
        for c, size, hz, a, b in shake:
            w = np.array(np.atleast_1d(size), float) * sin(tau * hz * (t - a)) * bump(t, a, b); q = np.zeros(max(len(w), len(r.get(c, ())))); q[:len(r.get(c, ()))] += r.get(c, ()); q[:len(w)] += w; r[c] = q
        for leg in FEET:
            q = np.zeros(6); v = r.get(leg, ()); q[:len(v)] = v; x, z = q[0], q[2]; y = tip = fold = 0.; low = 1.
            for w, a, b, out, ahead, lift in steps:
                if w != leg or t <= a: continue
                u = min(1., (t - a) / (b - a)); e = smooth(u); x += (out - x) * e; z += (ahead - z) * e
                if u < 1: y = lift * sin(pi * u ** .85) ** 1.25; tip = min(1., lift / .10) * (34 if leg[1] == 'F' else 24) * bump(u, 0, .8); fold = min(1., lift / .10) * (44 if leg[1] == 'F' else -6) * sin(pi * u)
            r[leg] = q + (0, y, 0, tip, fold, 0); r[leg][0], r[leg][2] = x, z
        return shape(s, r)
    return fn


def pinned(s, keys, time, bone, point, place, home=None, **k):
    """The same keys with the body moved in the one at that time so that a point of a bone is exactly at a place."""
    n = next(i for i, (t, _) in enumerate(keys) if abs(t - time) < 1e-6)
    for _ in range(4):
        R, move = s.rig.solve(play(keys, max(keys[-1][0], time + .1), home=home, **k)(s, time, 0)); s.rig.short.clear(); W, P = s.rig.world(R, move)
        miss = np.array(place) - P[bone] - W[bone] @ (np.array(point) - s.rig.at[bone]); at = (*keys[n][1].get('at', ()), 0., 0., 0.)[:3]; keys = [(t, q | dict(at=tuple(np.array(at) + miss / s.size)) if i == n else q) for i, (t, q) in enumerate(keys)]
    print('PINNED', time, 'body at', np.round(keys[n][1]['at'], 3)); return keys


def gait(s, S, frames, spans, lift, rows, reach=None, back=None, wide=None, out=None, blade=12., brief=2, fold=56, peak=None):
    """Entry of a gait. S: the way of one round in shoulder heights; spans: {leg: [(lands, leaves)]}, a foot stands with its middle at reach[leg]; back: (when it leaves, most in the air) of fore and hind feet; wide, out: further apart on the ground and in the air; brief: of tread, more than 2 for a fast gait, or the feet fly too far; fold: of the wrist; peak: of tread, for the fore feet; brief and peak may be pairs, for fore and hind."""
    reach, back, wide, out = reach or {}, back or ((30, 66), (22, 46)), wide or {}, out or {}
    rows = {c: [(t, (*v, *(0.,) * (max(len(w) for _, w in row) - len(v)))) for t, v in row] for c, row in rows.items()}

    def fn(s, t, T):
        u = t / T; r = {c: ring_of(u, *row) for c, row in rows.items()}
        for leg in FEET:
            hind = leg[1] == 'H'; sp = [(a, b, S * (b - a) / 2 + reach.get(leg, 0.)) for a, b in spans[leg]]; z, y, w, n = tread(u, S, sp, lift[hind], peak=peak[hind] if isinstance(peak, tuple) else None if hind else peak, brief=brief[hind] if isinstance(brief, tuple) else brief); a, b, _ = sp[n]; off, most = back[hind]
            if w is None: f = ((u - a) % 1) / (b - a); f = 0. if f > 1.001 else f; tip, curl = off * smooth((f - .70) / .30), 0.
            else: tip = K(w, (0, off), (.28, most), (.86, -4), (1, 0)); curl = (fold if not hind else -8) * sin(pi * min(1., w / .86)) ** 1.5; y = max(y, 1e-3)
            r[leg] = (wide.get(leg, 0.) + out.get(leg, 0.) * (0. if w is None else sin(pi * w)), y, z, tip, curl, -(z - reach.get(leg, 0.)) / (S * (b - a) / 2) * blade)
        return shape(s, r)
    return fn, frames + 1, True, four.pace(s, (S, frames))


def between(p, q, w):
    """The pose a share w of the way from p to q."""
    if w <= 0: return deepcopy(p)
    if w >= 1: return deepcopy(q)
    o = Pose(); o.move += np.array(p.move) * (1 - w) + np.array(q.move) * w; o.floor = p.floor * (1 - w) + q.floor * w; none = (0, 0, 0); full = lambda t: (*t, 0, 0, 0)[:3]
    for n in {**p.turns, **q.turns}: o.turns[n] = tuple(a * (1 - w) + b * w for a, b in zip(full(p.turns.get(n, none)), full(q.turns.get(n, none))))
    for n in {**p.feet, **q.feet}: a, b = p.feet.get(n, {}), q.feet.get(n, {}); o.feet[n] = {k: a.get(k, 0) * (1 - w) + b.get(k, 0) * w for k in {**a, **b}}
    for n in {**p.limp, **q.limp}:
        (a, x), (b, y) = p.limp.get(n, (0., None)), q.limp.get(n, (0., None)); m = a * (1 - w) + b * w; v = b * w / m if m > 1e-9 else 0.
        o.limp[n] = (m, four.limbs(x, y, v) if x is not None and y is not None and len(x) == len(y) else y if x is None or y is not None else x)
    return o
