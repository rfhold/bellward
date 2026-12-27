"""Clips of the Spider Queen: those of the spider, slower, and her own. Signs take .7 to .9 s, blows about .1 s."""
from math import sin, tau

import numpy as np

import many
from many import each, stand
from motion import K, bump
from rig import Pose


def warp(fn, *keys):
    """The clip fn with its parts stretched: keys are (seconds now, share of the old clip)."""
    return lambda s, t, T: fn(s, float(np.interp(t, *zip(*keys))), 1.)


def heavy(fn):
    """The abdomen hangs low, so it swings down less, and so does she."""
    def go(s, t, T):
        p = fn(s, t, T); a, *b = p.turns['Abdomen']; p.turns['Abdomen'] = (a * (.3 if a < 0 else 1), *b); p.move[1] *= .7 if p.move[1] < 0 else 1; return p
    return go


def striking(s, t, T):
    """She turns her right side away, the right blade stands high; then it comes down far ahead and stays in the ground for a moment."""
    p = Pose(); h = s.size; hit = 26 / 30; k = lambda *a: K(t, *a); d = k((0, 0), (.66, 1), (.76, 1.04), (hit, 0), (T, 0)); o = k((0, 0), (.76, 0), (hit, 1), (1.20, .94), (1.72, -.03), (T, 0))
    p.move += [h * (.12 * d + .02 * o), h * (.12 * d - .07 * o), h * (-.34 * d + .46 * o)]
    p.add(Hips=(-22 * d + 5 * o, -13 * d + 9 * o, -9 * d + 5 * o), Abdomen=(12 * d - 5 * o + 7 * bump(t, hit, 1.2), 9 * d - 7 * o), Head=(9 * d + 3 * o, 9 * d - 6 * o), Palps=(-22 * d - 10 * o, 0), Fang_L=(-34 * d - 14 * o, 0), Fang_R=(-34 * d - 14 * o, 0))
    a = k((0, 0), (.08, 0), (.56, 1), (.76, 1), (hit, 0), (T, 0)); back = bump(t, 1.18, 1.74); f = k((0, 0), (.76, 0), (hit, 1), (1.22, 1), (1.70, 0), (T, 0))
    p.limp['R1'] = (a, (-20, 56, 72, 74 + 12 * bump(t, .5, .8), 1)); p.feet['R1'] = dict(z=h * .56 * f, x=h * .24 * f, y=h * (.34 * back - .045 * f * (1 - back)) + 1e-6 * (0 < t < T))
    b = k((0, 0), (.30, 0), (.62, 1), (1.4, 1), (1.8, 0), (T, 0)); p.feet['L1'] = dict(x=h * .16 * b, z=-h * .12 * b, y=h * .18 * (bump(t, .30, .62) + bump(t, 1.4, 1.8)))
    for leg, i in (('L2', 0), ('R2', 1)): q = k((0, 0), (.70, 0), (hit, 1), (1.36 + .1 * i, 1), (1.72 + .1 * i, 0), (T, 0)); p.feet[leg] = dict(z=h * .30 * q, y=h * .20 * (bump(t, .70, hit + .001) + bump(t, 1.36 + .1 * i, 1.72 + .1 * i)))
    return p


def spray(s, t, T):
    """She rears with spread blades, then the head comes forward and the open fangs swing over the ground ahead."""
    p = Pose(); h = s.size; a, b = 26 / 30, 68 / 30; k = lambda *q: K(t, *q); d = k((0, 0), (.62, 1), (b, 1), (T, 0)); o = k((0, 0), (.74, -.35), (a, 1), (b, 1), (T, 0)); w = sin(tau * (t - a) / (b - a)) if a < t < b else 0.; q = sin(tau * 12 * (t - a) / (b - a)) if a < t < b else 0.
    p.move += [h * .05 * w, h * (.12 * d + .02 * o), h * (-.32 * d + .14 * o)]
    p.add(Hips=(-34 * d + 5 * o + .5 * q, 11 * w), Abdomen=(26 * d - 7 * o, -9 * w), Head=(-4 * d + 15 * o, 9 * w), Fang_L=(-52 * d - 14 * o + 2 * q, 0), Fang_R=(-52 * d - 14 * o - 2 * q, 0), Palps=(-40 * d - 8 * o, 0))
    for leg, m, i, g in each():
        if i == 0: p.limp[leg] = (k((0, 0), (.05, 0), (.60, 1), (b, 1), (T - .10, 0), (T, 0)), (-16 + 3 * m * w, 52 + 3 * m * w, 40, -30, 1)); p.feet[leg] = dict(y=h * .20 * bump(t, b, T - .05) + 1e-6 * (0 < t < T))
        else: at = .10 + .08 * g + .05 * i; r = k((0, 0), (at, 0), (at + .34, 1), (b, 1), (b + .12 * g + .02, 1), (b + .12 * g + .40, 0), (T, 0)); p.feet[leg] = dict(x=m * h * (0, .12, .10, .10)[i] * r, z=h * (0, .10, -.02, -.14)[i] * r, y=h * .12 * (bump(t, at, at + .34) + bump(t, b + .12 * g + .02, b + .12 * g + .40)))
    return p


LAY = (28 / 30, 46 / 30, 64 / 30)


def lay(s, t, T):
    """The rear goes down between spread hind legs, and the abdomen presses three times."""
    p = Pose(); h = s.size; k = lambda *q: K(t, *q); d = k((0, 0), (.72, 1), (LAY[2] + .14, 1), (T, 0)); push = sum(bump(t, a - .20, a + .30) for a in LAY); full = sum(bump(t, a - .46, a) for a in LAY); side = k((0, 0), (LAY[0], -1), (LAY[0] + .25, -1), (LAY[1], 1), (LAY[1] + .25, 1), (LAY[2], 0), (T, 0))
    p.move += [h * .03 * side, h * (.24 * d - .03 * push + .02 * full), h * (.10 * d - .05 * push)]
    p.add(Hips=(-9.5 * d - push + full, 3 * side), Abdomen=(-17 * d - 6 * push + 6 * full, 12 * side), Head=(12 * d + 3 * push, -4 * side), Palps=(-8 * d + 5 * push, 0), Fang_L=(-10 * d, 0), Fang_R=(-10 * d, 0))
    for leg, m, i, g in each():
        if i < 2: continue
        at = .06 + .16 * g + .06 * (3 - i); end = LAY[2] + .22 + .16 * g; r = k((0, 0), (at, 0), (at + .36, 1), (end, 1), (end + .36, 0), (T, 0)); p.feet[leg] = dict(x=m * h * (0, 0, .10, .22)[i] * r, z=h * (0, 0, .08, .10)[i] * r, y=h * .16 * (bump(t, at, at + .36) + bump(t, end, end + .36)))
    return p


BEAT = (25, 37, 49, 55, 61)


def call(s, t, T):
    """Low in front, both blades high; they beat the ground five times, the last three faster, and the abdomen answers."""
    p = Pose(); h = s.size; k = lambda *q: K(t, *q); hits = [b / 30 for b in BEAT]; end = hits[-1]; d = k((0, 0), (.60, 1), (end, 1), (T, 0))
    keys = [(0, 0), (.56, 1), (hits[0] - .10, 1)]
    for a, b in zip(hits, hits[1:]): keys += [(a, 0), (a + .04, 0), ((a + b) / 2, .55 + .9 * (b - a - .2)), (b - .08, .58 + .9 * (b - a - .2))]
    up = k(*keys, (end, 0), (T, 0)); knock = sum(bump(t, a - .05, a + .16) for a in hits)
    p.move += [0, h * (.07 * up * d - .07 * d - .05 * knock), h * (-.16 * d + .05 * knock)]
    p.add(Hips=(-9 * up + 3 * knock + 2 * d, 0), Abdomen=(16 * d + 9 * up - 13 * knock, 0), Head=(5 * up - 4 * knock, 0), Palps=(-14 * d - 6 * up, 0), Fang_L=(-22 * d, 0), Fang_R=(-22 * d, 0))
    for leg, m, i, g in each():
        if i == 0: p.feet[leg] = dict(y=h * (1.62 + .06 * m) * up + 1e-6 * (0 < t < T), z=h * (.14 * d - .10 * up), x=m * h * .22 * up, fold=8 * up)
        elif i == 1: r = d; p.feet[leg] = dict(x=m * h * .10 * r, y=h * .14 * (bump(t, .05 + .15 * g, .45 + .15 * g) + bump(t, end + .04 + .1 * g, end + .44 + .1 * g)) + 1e-6 * (0 < r < 1))
    return p


def clips(s):
    go = lambda q: dict(stride=round(q[0] * s.size, 4), speed=round(q[0] * s.size * 30 / q[1], 3)); at = lambda f: round(f / 30, 3); f = stand
    return {'Standing': (f(many.standing), 181, True, {}), 'Eating': (f(many.eating), 166, True, {}), 'Walking': (many.walking, s.walk[1] + 1, True, go(s.walk)), 'Running': (many.running, s.run[1] + 1, True, go(s.run)), 'Leaping': (f(heavy(many.leaping)), 46, False, dict(air=[at(13), at(27)])),
            'Striking': (f(striking), 64, False, dict(hits=[at(26)], by='Blade.R')), 'Casting': (f(many.casting), 81, True, {}), 'Hurt': (f(heavy(many.hurt)), 25, False, {}), 'Falling': (f(many.falling), 64, False, {}), 'Rising': (f(many.rising), 76, False, {}),
            'Bite': (f(heavy(warp(many.striking, (0, 0), (.77, .36), (26 / 30, .45), (59 / 30, 1)))), 60, False, dict(hits=[at(26)], by='Mouth')), 'Web': (f(many.web), 53, False, dict(hits=[at(24)], by='Spinner')), 'Climb': (many.climb, s.climb[1] + 1, True, go(s.climb) | dict(wall=round(s.wall * s.size, 4))),
            'Drop': (f(heavy(many.drop)), 58, False, dict(hits=[round(s.fall, 3)], by='Belly', rise=s.rise, air=[0, round(s.fall, 3)])), 'Spray': (f(spray), 91, False, dict(hits=[at(26)], by='Mouth', hold=[at(26), at(68)])), 'Lay': (f(lay), 92, False, dict(hits=[round(a, 3) for a in LAY], by='Spinner')), 'Call': (f(call), 82, False, dict(hits=[at(b) for b in BEAT], by='Blade.R'))}
