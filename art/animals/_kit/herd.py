"""What the hoofed animals share beside their own keys: mane, belly and tail that come after the trunk, a death that ends in the lying pose of the kit, and getting up again."""
from dataclasses import replace
from math import radians, sin, tanh

import numpy as np

import four
import mount
import prowl
from motion import K, bump, smooth

ALL = ('LF', 'RF', 'LH', 'RH')
NONE = dict(LF=(0,) * 6, RF=(0,) * 6, LH=(0,) * 6, RH=(0,) * 6)   # all feet at home


def lagging(fn, loop, soft, hold=()):
    """soft: {bone: (pitch, roll)}, how far it swings against the way in which the trunk gathers speed."""
    def way(s, t, T):
        if loop: t %= T
        p = fn(s, min(T, max(0., t)), T); a = lambda b, i: radians(p.turns.get(b, (0, 0, 0))[i])
        return np.array([p.move[1] / s.size - .55 * sin(a('Hips', 0)) - .3 * a('Chest', 0) - .25 * a('Neck', 0), p.move[0] / s.size + .5 * (a('Hips', 2) + a('Chest', 2)) + .4 * a('Chest', 1) + .35 * a('Neck', 1)])

    def go(s, t, T):
        p = fn(s, t, T); d = .045; a, b, c = (way(s, t - .05 + x, T) for x in (-d, 0, d)); up, side = np.tanh((a - 2 * b + c) / d ** 2 / 9); q = 1. if loop else max(0., min(1., t / .12, (T - t) / .12, *(abs(t - x) / .12 for x in hold)))
        for bone, (pitch, roll) in soft.items(): p.add(**{bone: (pitch * up * q, 0, roll * side * q)})
        for bone in [b for b in p.turns if b not in s.rig.at]: del p.turns[bone]
        return p
    return go


def soften(table, soft):
    """All clips of a table."""
    return {k: (lagging(fn, loop and k != 'Standing', soft, more.get('hold', ())), n, loop, more) for k, (fn, n, loop, more) in table.items()}


def homing(fn, home, start=.16, end=.20):
    """A clip of the kit that leaves the carriage of this animal and comes back to it. start, end: 0 where it does not."""
    names = dict(neck='Neck', neck2='Neck2', head='Head', tail='Tail', tail2='Tail2')

    def go(s, t, T):
        p = fn(s, t, T); w = max(1 - smooth(t / start) if start else 0., 1 - smooth((T - t) / end) if end else 0.)
        p.add(**{names[c]: tuple(w * x for x in (*v, 0, 0, 0)[:3]) for c, v in home.items() if c in names and not (c == 'neck2' and 'Neck3' in s.rig.at)})
        if 'neck2' in home and 'Neck3' in s.rig.at: p.add(Neck2=(w * .55 * home['neck2'][0], 0), Neck3=(w * .45 * home['neck2'][0], 0))
        if 'ears' in home: four.ears(p, s, *(w * x for x in home['ears']))
        return p
    return go


def kneel(q):
    """A forefoot on its way under the chest of an animal that goes down on its knees."""
    return (.02 * q, .015 * q + .16 * q * (1 - q), -.20 * q, 97 * q, 126 * q, 0)


def drawn(p, leg, g, up=0.):
    """Folds a lying leg by the share g and lifts it by some degrees."""
    share, v = p.limp[leg]; v = list(v); i, m = (1, 1) if leg[1] == 'F' else (0, -1)
    for n, x in enumerate((44, -84, 50), i): v[n] = (v[n][0] + m * x * g, *v[n][1:]) if isinstance(v[n], tuple) else v[n] + m * x * g
    v[i] = (*v[i][:2], v[i][2] - up); p.limp[leg] = (share, v)


def dying(keys, roll, steps=(), home=None, limp=1., bounce=.035, after=None, curl={}):
    """It goes down by its keys until roll[0], then the trunk rolls over the legs and lies at roll[1] as four.falling ends. limp: how much the legs fold meanwhile, or they would swing through the ground; curl: {leg: how much it stays folded}, the same as in getting."""
    a, b = roll; d = b - a; fall = prowl.play(keys, 9., steps, home=home)

    def fn(s, t, T):
        if t < a: return fall(s, t, T)
        w = K(t, (a, 0), (a + .30 * d, .16), (a + .72 * d, 1 + bounce), (a + .86 * d, 1 - bounce), (b, 1), (max(T, b + .01), 1)); p = prowl.between(fall(s, a, T), prowl.bowed(s, four.falling(s, 1., 1.)), min(1., w))
        p.floor = 1 - (1 - smooth((t - a - .12 * d) / (.55 * d))) ** (1 / 12)   # the kit lifts it twelve times by this share
        g = limp * min(1., 1.5 * bump(t, a + .02, a + .78 * d))
        for leg in p.limp: drawn(p, leg, g + curl.get(leg, 0.) * min(1., w), 8 * curl.get(leg, 0.) * min(1., w))
        if w > 1: p.add(Hips=(0, 0, -90 * (w - 1)))
        if after: after(p, t)
        return p
    return fn


def getting(rise, warp, more=None, curl={}, **k):
    """Getting up in the way of the kit, with a timing of its own: warp are keys (second, share of the way)."""
    def fn(s, t, T):
        u = K(t, *warp); p = prowl.bowed(s, rise(s, u, 1., **k))
        for leg, g in curl.items():
            if leg in p.limp: q = g * K(u, (0, 1), (.20, 0)); drawn(p, leg, q, 8 * q)
        if more: more(p, t, T)
        return p
    return fn


def round_(n, *off):
    """Beats of a gait on whole frames."""
    return [round(x * n) / n for x in off]


def spans(n, duty, LH, RH, LF, RF):
    return {k: [(a - 1e-7, a + duty + 1e-7)] for k, a in zip(('LH', 'RH', 'LF', 'RF'), round_(n, LH, RH, LF, RF))}


def sure(s, keys, time, bone, point, place, home=None, **k):
    """prowl.pinned for a time between two pictures: the game goes straight from one to the next, and there the point has to be at the place."""
    goal = np.array(place, float); a = np.floor(time * 30 + 1e-6) / 30; w = (time - a) * 30; end = max(keys[-1][0], time + .1)

    def seen(fn, t):
        R, move = s.rig.solve(fn(s, t, end)); s.rig.short.clear(); W, P = s.rig.world(R, move); return P[bone] + W[bone] @ (np.array(point) - s.rig.at[bone])
    for _ in range(5):
        out = prowl.pinned(s, keys, time, bone, point, goal, home, **k)
        if w < 1e-3: break
        fn = prowl.play(out, end, home=home, **k); goal = goal + np.array(place) - (1 - w) * seen(fn, a) - w * seen(fn, a + 1 / 30)
    return out


def sinking(table, share, rest):
    """A mane that stands off the neck: when the neck goes down it does not rise like a comb. rest: pitch of the neck in the carriage."""
    def wrap(fn):
        def go(s, t, T):
            p = fn(s, t, T); g = lambda b: p.turns.get(b, (0, 0, 0))[0]; p.add(Mane=(-share * max(-15., sum(map(g, ('Hips', 'Spine', 'Chest', 'Neck'))) - rest), 0)); return p
        return go
    return {k: (wrap(v[0]), *v[1:]) for k, v in table.items()}


def behind_first(s, **k):
    """Getting up in the way of cattle, for a style that knows only the way of horses."""
    q = replace(s, **k); q.kneel = 0.
    return lambda _, t, T: mount.rising_rear(q, t, T, four.FOLD)
