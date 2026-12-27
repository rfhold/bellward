"""Bears: the clips of paw.py for a heavy animal that swipes, bites and rises on its hind legs. Lengths in clips are shares of the shoulder height."""
from math import sin, tau

import paw
from four import aloft, ears
from motion import K, bump, smooth
from rig import Pose

SWIPE = .80


def heavy(fn):
    """The long hind foot does not tip over in the air."""
    def go(s, t, T):
        p = fn(s, t, T)
        for k in ('LH', 'RH'):
            if (a := p.feet.get(k, {}).get('pitch', 0)) > 30: p.feet[k]['pitch'] = 30 + .3 * (a - 30)
        return p
    return go


def walking(s, t, T):
    """The whole sole comes down at once, and claws and heels clear the ground at each step."""
    p = heavy(paw.walking)(s, t, T)
    for f in p.feet.values():
        if f['y']: f['y'] += .030 * s.size * smooth(f['y'] / (.012 * s.size)); f['pitch'] = max(0, f['pitch'])
    return p


def swiping(s, t, T):
    """The weight goes to the left foreleg, the right paw is raised out to the side; then it sweeps across the front and comes down."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); e = SWIPE; a = e - .10
    p.move += [h * k((0, 0), (.45, .07), (a, .07), (e, -.01), (1.05, -.02), (T, 0)), h * k((0, 0), (.20, -.06), (.55, -.015), (a, -.015), (e, -.05), (1.02, -.08), (1.25, -.03), (T, 0)), h * k((0, 0), (.55, -.10), (a, -.11), (e, .10), (1.02, .09), (T, 0))]
    p.add(Hips=(k((0, 0), (.20, 3), (.60, -4), (a, -4), (e, 1), (1.02, 3), (T, 0)), k((0, 0), (.60, -2), (a, -2), (e, 7), (1.0, 9), (T, 0)), k((0, 0), (.60, -5), (a, -6), (e, 3), (1.0, 5), (T, 0))), Spine=(k((0, 0), (.6, -1), (e, 2), (T, 0)), k((0, 0), (.60, -2), (a, -3), (e, 6), (1.0, 8), (T, 0))),
          Chest=(k((0, 0), (.6, -1), (e, 3), (T, 0)), k((0, 0), (.60, -4), (a, -5), (e, 9), (1.0, 12), (T, 0)), k((0, 0), (.60, -9), (a, -10), (e, 6), (1.0, 7), (T, 0))), Jaw=(k((0, 0), (.40, 8), (a, 20), (e, 24), (1.1, 8), (T, 0)), 0))
    paw.steady(p, k((0, 0), (.6, 2), (e, 8), (1.0, 12), (T, 0)), k((0, 0), (.6, 4), (T, 0)), k((0, 0), (.6, -6), (e, -14), (T, 0)), .7)
    p.add(Neck=(0, k((0, 0), (.60, 9), (a, 10), (e, -8), (1.0, -10), (T, 0))), Neck2=(0, k((0, 0), (.60, 8), (a, 9), (e, -6), (1.0, -8), (T, 0))), Head=(0, 0, k((0, 0), (.60, 8), (e, -6), (T, 0)))); ears(p, s, k((0, 0), (.25, 48), (1.0, 48), (T, 0)))
    p.feet['RF'] = dict(x=h * k((0, 0), (.24, 0), (.58, -.47), (a, -.50), (e, .12), (e + .09, .33), (1.08, .12), (1.22, 0), (T, 0)), y=h * k((0, 0), (.22, 0), (.58, .60), (a, .64), (e, .42), (e + .09, .22), (1.08, .08), (1.22, 0), (T, 0)),
                        z=h * k((0, 0), (.22, 0), (.58, .10), (a, .04), (e, .46), (e + .09, .34), (1.08, .12), (1.22, 0), (T, 0)), pitch=k((0, 0), (.22, 0), (.58, 10), (a, -30), (e, -20), (e + .09, 30), (1.12, 24), (1.22, 0), (T, 0)), fold=k((0, 0), (.22, 0), (.58, 30), (a, 10), (e, 0), (e + .09, 14), (1.22, 0), (T, 0)), blade=k((0, 0), (.58, -10), (e, -20), (1.22, 0), (T, 0)))
    p.feet['LF'] = dict(blade=k((0, 0), (.6, 6), (e, -4), (T, 0)))
    return p


def leaping(s, t, T):
    """A low bound: the hind feet stay under the body, so that the knees do not rise beside the back."""
    p = heavy(paw.leaping)(s, t, T)
    for k in ('LH', 'RH'): p.feet[k]['y'] *= .30
    return p


def rising(s, t, T):
    p = heavy(paw.rising)(s, t, T); p.move[1] += .20 * s.size * bump(t / T, .46, .80); return p


def slow(t):
    """The bite of a wolf with the long sign of a heavy animal."""
    return K(t, (0, 0), (.62, .29), (.72, .34), (.80, .42), (1.0, .60), (1.5, 1.0))


def biting(s, t, T): return paw.striking(s, slow(t), 1.)


ROAR, SINK = 1.10, 2.30
def roaring(s, t, T):
    """Sinks, throws the front up and stands on its hind legs; the forelegs hang, the head goes up and it roars. Between ROAR and SINK it sways and shakes, then it drops on its forefeet."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); a, b = ROAR, SINK; land = 2.78
    up = k((0, 0), (.30, 0), (a - .12, 1), (b, 1), (land, 0), (T, 0)); w = tau * (t - a) / (b - a) if a <= t <= b else 0.; q = sin(9 * w); v = sin(w); sag = bump(t, .02, .56); give = bump(t, land - .10, T)
    call = k((0, 0), (a - .16, 0), (a, 1), (b, 1), (b + .22, 0), (T, 0))
    p.move += [.030 * h * v, h * (-.085 * sag - .11 * give + .02 * up + .006 * q * call), h * (-.10 * sag - .13 * up)]
    p.add(Hips=(-57 * up + 4 * sag + 3 * give + .8 * v, 0, 2.5 * v), Spine=(-7 * up + 4 * sag, 3 * v), Chest=(-8 * up + 3 * sag - 2 * call, 4 * v), Neck=(26 * up + 10 * sag + 9 * give + .5 * q * call, 4 * v), Neck2=(22 * up + 3 * sag, 3 * v), Head=(14 * up - 12 * call - 9 * sag - 6 * give + .7 * q * call, 0, 3 * v),
          Jaw=(4 * up + 30 * call + 1.2 * q * call, 0)); ears(p, s, 46 * k((0, 0), (.5, 1), (b, 1), (T, 0)))
    off = lambda i, j: k((0, 0), (i, 0), (i + .22, 1), (j - .20, 1), (j, 0), (T, 0))
    for leg, m, o in (('LF', 1, 0.), ('RF', -1, .05)):
        share = off(.36 + o, land - .02 + o); sway = 5 * v * m
        p.limp[leg] = (share, [8, (38 + sway + 1.2 * q, 0, 15 * m), -52 - sway, 26, 18])
        if share: p.feet[leg] = dict(y=.10 * h * share, z=.10 * h * share)
        else: p.limp.pop(leg)
    return p


def bears(s):
    c = paw.clips(s); return c | {'Walking': (walking, *c['Walking'][1:])} | {k: (heavy(c[k][0]), *c[k][1:]) for k in ('Running',)} | {'Leaping': (leaping, 31, False, dict(air=aloft(leaping, s, 31))), 'Rising': (rising, *c['Rising'][1:]), 'Striking': (swiping, 46, False, dict(hits=[SWIPE], by='Paw.R')), 'Bite': (biting, 46, False, dict(hits=[.80], by='Mouth')), 'Roar': (roaring, 97, False, dict(hits=[ROAR], by='Mouth', hold=[ROAR, SINK]))}
