"""Large bodies on two legs, on top of two.py: hands and feet of any size, blows with a long club in both hands, a rock thrown from over the head, fists on the ground,
and an anchor that stays between the palms. Channels, lengths and seconds as in two.py."""
import math

import numpy as np

import finish
import two
import upright
from two import AXIS, act, times


class Rig(two.Rig):
    """Arms that reach the ground, and hands round a long club: a hand that holds something stands across it, with the wrist on the side of the forearm."""
    thick = 0.   # least height of an elbow above the ground, 0: no guard
    held = {}    # side -> corners from the wrist that stay above the ground, see guard
    rounds = 9
    hinged = ('Chest', 'Hips')

    def guard(self, model, thick, right=()):
        """Keeps elbows, hands and what the right hand holds (names of parts) out of the ground, for bodies whose arms reach it."""
        self.thick = thick; self.held = {t: np.array([v for n, x in model.parts.items() if n in ('Fists', 'Fingers', 'Thumbs') + (tuple(right) if t == 'R' else ()) for q in x for v, w in zip(q['v'], q['w']) if any(j.endswith('.' + t) for j in w)]) - self.at['Hand.' + t] for t in 'LR'}

    def limb(self, W, P, base, up, bones, goal, pole, rest):
        if up == 'Chest' and self.thick:
            super().limb(W, P, base, up, bones, goal, pole, rest); a, b, _ = bones; u = two.unit(goal - P[a]); mid = P[a] + u * ((P[b] - P[a]) @ u); v = P[b] - mid; far = np.linalg.norm(v); e = np.array([0, 1., 0]) - u * u[1]; rise = np.linalg.norm(e)
            if P[b][1] < self.thick and far > 1e-6 and rise > 1e-6:
                e = e / rise; f = np.cross(u, e); c = min(1., (self.thick - mid[1]) / (far * rise)); pole = e * c + f * math.copysign(math.sqrt(1 - c * c), v @ f or 1)
        return super().limb(W, P, base, up, bones, goal, pole, rest)

    def least(self, t, H): return max(self.flat, -(self.held[t] @ H[1]).min() if self.held else 0)

    def grip(self, W, P, H, d, t, s, m):
        back = two.unit(P['Forearm' + s] - P['Hand' + s]) + .2 * W['Chest'] @ np.array([.4 * m, 0, -1]); across = lambda d, v: np.stack([d, (v := two.unit(v - d * (v @ d))), np.cross(d, v)], 1)
        return across(d, back) @ across(AXIS, np.array([0, 1., 0])).T


def between_palms(J):
    """Adds the joint Palms in the right palm, see follow."""
    J['Palms'] = 'Hand.R', np.array(J['Hand.R'][1], float); return J


def follow(rig, half, club=None):
    """also-function for two.build: turns the joint Palms so that a place `half` to the left of it lies on the way from the right palm to the left one. half: metres from a palm to the middle.
    club: (length ahead of the palm, half width at its end); in Rising it is held above the ground."""
    J = rig.at; J['Palms'] = J['Hand.R'] + rig.palm['R']

    def fn(p, name, t, T):
        if club and name == 'Rising': p.q['spotR'] = p.q['spotR'] + [0, .16 * club[1] / .12 * two.smooth(t / .3), 0, 0]   # leans on the fist that holds the club
        for _ in range(12 if club and name == 'Rising' else 0):
            keep = list(rig.short); W, P = rig.world(*rig.solve(p)); rig.short[:] = keep; end = P['Hand.R'] + W['Hand.R'] @ (rig.palm['R'] + AXIS * club[0]); low = end[1] - club[1] * two.smooth(t / .2) - .06 * two.smooth(t / .3) * (1 - two.smooth((t - 1.1) / .4))
            if low >= 0: break
            p.q['aimR'] = p.q['aimR'] + [0, -low / club[0] + .01, 0, 0]
        keep = list(rig.short); W, P = rig.world(*rig.solve(p)); rig.short[:] = keep; a, b = (P['Hand.' + t] + W['Hand.' + t] @ rig.palm[t] for t in 'RL')
        p.set['Palms'] = W['Hand.R'].T @ upright.arc(np.array([1., 0, 0]), b - a if np.linalg.norm(b - a) > 1e-6 else np.array([1., 0, 0]))
    return fn


def grip_gap(s, entry, gap):
    """(seconds, millimetres) of the left palm from its place on the club, for all frames in which it should be closed round it."""
    fn, n, *_ = entry; r = s.rig; out = []
    for i in range(n):
        p = fn(s, i / 30, (n - 1) / 30)
        if p.q['both'][0] < .999: continue
        W, P = r.world(*r.solve(p)); a, b = (P['Hand.' + t] + W['Hand.' + t] @ r.palm[t] for t in 'RL'); out.append((round(i / 30, 3), round(float(np.linalg.norm(a + W['Hand.R'] @ AXIS * gap * r.arm - b)) * 1000, 1)))
    r.short.clear(); return out


def twirls(s, table, most=75):
    """Frames in which a hand turns by more than `most` degrees at once: there the wrist flips over."""
    r = s.rig; out = {}
    for name, (fn, n, *_) in table.items():
        old = None
        for i in range(n):
            W, _p = r.world(*r.solve(fn(s, i / 30, (n - 1) / 30))); now = {t: W['Hand.' + t] for t in 'LR'}
            for t in now if old else ():
                a = math.degrees(math.acos(max(-1, min(1, (np.trace(old[t].T @ now[t]) - 1) / 2))))
                if a > most: out.setdefault(name, []).append((round(i / 30, 3), t, round(a)))
            old = now
    r.short.clear(); return out


def higher(entry, up):
    """The same clip with the hips higher by a share of the leg; up may be fn(t)."""
    fn, n, loop, more = entry
    def f(s, t, T): u = up(t) if callable(up) else up; p = fn(s, t, T); p.q['hips'] = p.q['hips'] + [0, u, 0]; p.move = p.move + [0, u * s.rig.leg, 0]; return p
    return f, n, loop, more


# --- shapes

def hand(m, R, s, k, q, skin, nail, thick=1., ring=(.0235, .0185), fingers=((.021, (.034, .025, .020)), (-.002, (.036, .027, .021)), (-.024, (.031, .023, .018))), thumb=True):
    """A hand of size q round a grip that lies along AXIS. ring: half sizes of the way of the fingers round the grip. fingers: (place along the grip, lengths of the links)."""
    H, F = 'Hand' + s, 'Fingers' + s; t = s[1]; p = R.at[H] + R.palm[t]; o = lambda out, up, z: p + np.array([k * out, up, z]) * q; inn = -abs(R.palm[t][0]) / q; slope = AXIS[1] / AXIS[2]; f1 = thick
    m.shell('Fists', upright.rod([o(inn, .062, 0), o(inn + .006, .040, .001), o(.017, .014, .001), o(.021, .002, .001)], [(.021 * q, .017 * q), (.031 * q, .017 * q), (.035 * q, .014 * q), (.032 * q, .010 * q)], 6), {H: 1}, skin, rough=.0012 * q)
    for z, links in fingers:
        c = np.array([.020, .012 + .3 * abs(z)]); mid = np.array([0, slope * z * .55]); rad = np.array(ring); path = [o(*c, z)]
        for l in links:
            u = (c - mid) / rad; d = np.linalg.norm(u); f = math.asin(min(1, 1 / d)); v = -u / d; v = np.array([v[0] * math.cos(f) - v[1] * math.sin(f), v[0] * math.sin(f) + v[1] * math.cos(f)]) * rad; c = c + v / np.linalg.norm(v) * l; path.append(o(*c, z * (1 - .05 * len(path))))
        n = len(links); m.shell('Fingers', upright.rod(path, [r * q * f1 for r in (.0102, .0104, .0096, .0062)[:n] + (.0062,)], 4), {F: 1}, lambda c, n_, i: (nail, 0) if i == n - 1 else skin(c, n_, 0), rough=.0006 * q, caps=(0, .002 * q))
    if thumb: m.shell('Thumbs', upright.rod([o(inn - .003, .044, .014), o(-.024, .022, .032), o(-.023, -.004, .040), o(-.016, -.018, .042)], [.0115 * q * f1, .0118 * q * f1, .0096 * q * f1, .0060 * q], 4), {H: 1}, lambda c, n_, i: (nail, 0) if i == 2 else skin(c, n_, 0), rough=.0006 * q, caps=(0, .001 * q))


def foot(m, R, s, k, q, skin, nail, wide=1.25, toes=((-.029, .096, .150, .0150), (.003, .098, .146, .0130), (.031, .090, .130, .0120))):
    """A broad bare foot of size q, turned out as the joints are. toes: (to the outside, from, to, half width)."""
    c = R.at['Foot' + s]; Fo, To = 'Foot' + s, 'Toes' + s; a = math.radians(21) * k; ahead, out = np.array([math.sin(a), 0, math.cos(a)]), np.array([math.cos(a), 0, -math.sin(a)]) * k; h0 = c[1] / q
    g = lambda x, y, z: c * [1, 0, 1] + (out * x * wide + ahead * z + [0, y, 0]) * q
    sect = lambda z, w, h: np.array([g(-w, 0, z), g(-w * 1.05, h * .45, z), g(-w * .5, h, z), g(w * .45, h * .92, z), g(w * 1.05, h * .38, z), g(w, 0, z)])
    m.shell('Feet', [sect(-.045, .020, .036), sect(-.028, .027, h0 * 1.02), sect(.014, .030, h0 * 1.12), sect(.086, .043, .036), sect(.100, .042, .029)], [{Fo: 1}, {Fo: 1}, {Fo: 1}, {Fo: .5, To: .5}, {To: 1}], skin, rough=.0008 * q, caps=(.005 * q, 0))
    for x, z0, z1, w in toes:
        m.shell('Toes', [np.array([g(x + (x1 - w) * v, y0, z), g(x + (x1 - w * .8) * v, h, z), g(x + (x1 + w * .8) * v, h, z), g(x + (x1 + w) * v, y0, z)]) for z, h, v, y0, x1 in ((z0 - .012, .023, .9, .002, 0), (z0 + (z1 - z0) * .62, .027, 1, 0, x * .05), (z1 + .008, .008, .5, .001, x * .06))], {To: 1}, lambda c_, n, i: (nail, 0) if i == 1 and n[1] > .2 else skin(c_, n, 0), rough=.0005 * q)


# --- blows

def maul(s, wind=None, blow=None, by='Cast.R', gap=-.22, ahead=.86, up=.50, aim=(0, -.35, 1), step=.24, top=(-.26, .66, .06), stay=.20, deep=1., hands=2, **more):
    """Overhead with a long club in both hands. The left hand closes round it early and lets go only as the body stands again. top: right wrist from its shoulder at the end of the sign. stay: seconds in which the club lies where it fell.
    hands=1: the right hand alone, the left arm balances."""
    w, h, k = times(s, wind, blow); b = h - w; t = h + stay * k; two_ = hands == 2; g = dict(both=(1, gap), openL=(0,)) if two_ else {}; spot = lambda x, y, z, q: dict(spotR=(x, y, z, q)); free = lambda **q: {} if two_ else q
    x0 = .10 if two_ else .22
    keys = [(w * .26, dict(hips=(.03, -.09 * deep, .02), lean=(5, -3, 0), chest=(11, -7, 2), handR=(-.22 if two_ else .1, -.40, .54), elbowR=(1, -.2, -.6), handL=(.02, -.45, .55), elbowL=(1, -.2, -.6), aimR=(.12, .95, .15, 1), **g)),
            (w * .60, dict(hips=(-.03, -.04, -.05), lean=(-2, -9, 0), chest=(-4, -15, -2), handR=(top[0] * .7, .18, .56), elbowR=(1, -.3, .1), elbowL=(1, -.3, .1), aimR=(.06, 1, -.25, 1), **g, **free(handL=(.18, -.10, .66)))),
            (w * .90, dict(hips=(-.045, -.015, -.13), lean=(-8, -13, 0), chest=(-19, -17, -4), head=(10, 8, 0), handR=top, elbowR=(1, 0, .5), elbowL=(1, 0, .5), aimR=(.05, .30, -1, 1), toeL=(12, 0), jaw=(10,), **g, **free(handL=(.24, .14, .60)))),
            (w, dict(hips=(-.045, -.02, -.145), lean=(-9, -14, 0), chest=(-21, -18, -4), handR=(top[0], top[1] - .01, top[2] - .03), aimR=(.05, .20, -1, 1), **g, **spot(x0, 2.1, .5, 0))),
            (h - b * .42, dict(hips=(.0, -.08, .06), chest=(8, -6, 0), handR=(top[0] * 1.05, top[1] * .78, .44), aimR=(.03, 1, .45, 1), **g)),
            (h, dict(hips=(.02, -.27 * deep, .17), lean=(22, 5, 0), chest=(40, 9, 3), head=(18, 2, 0), handR=(-.24, -.35, .80), elbowR=(1, -.1, -.2), elbowL=(1, -.1, -.2), aimR=(*aim, 1), toeR=(26, 0), jaw=(18,), **g, **spot(x0, up, ahead, 1), **free(handL=(.46, -.42, -.34)))),
            (h + .09 * k, dict(hips=(.02, -.31 * deep, .18), lean=(24, 6, 0), chest=(45, 10, 3), aimR=(aim[0], aim[1] + .02, aim[2], 1), toeR=(29, 0), **g, **spot(x0, up - .02, ahead + .01, 1))),
            (t, dict(hips=(.02, -.29 * deep, .15), lean=(22, 5, 0), chest=(42, 8, 2), head=(12, 0, 0), aimR=(*aim, 1), toeR=(26, 0), jaw=(8,), **g, **spot(x0, up, ahead, 1))),
            (t + .38 * k, dict(hips=(0, -.13, .02), lean=(8, 0, 0), chest=(16, 0, 0), handR=(-.14, -.55, .56), elbowR=(1, -.1, -.6), elbowL=(1, -.1, -.6), aimR=(.05, .15, 1, 1), toeR=(4, 0), jaw=(2,), **g, **spot(x0, up + .16, ahead * .8, 0))),
            (t + .62 * k, dict(hips=(0, -.03, 0), lean=(2, 0, 0), chest=(4, -3, 0), handR=(-.10, -.48, .46), aimR=(.12, .90, .45, 1), **(dict(both=(.9, gap), openL=(6,)) if two_ else {}))), (t + .80 * k, dict(both=(0, gap)) if two_ else {}), (t + 1.02 * k, {})]
    return act(s, keys, [('L', w - .04, h - .01, .02, step, .08), ('L', t + .24 * k, t + .56 * k, 0, 0, .06)], hits=[h], by=by, **more)


def boulder(s, half, size, wind=None, blow=.14, by='Hands', ahead=.80, lift=.95, high=.70, step=.26, aim=None, **more):
    """Lifts a rock of the radius size from the ground, holds it over the head, throws it. half: metres between a palm and the middle of the rock; the palms keep it all the way."""
    r = s.rig; k = s.slow ** .7; L, A = r.leg, r.arm; c = .46 * k; top = c + lift; w = top + (wind or s.wind) * .5; h = round((w + blow) * 30) / 30; w = h - blow; x = half / L; y = size / L
    side = (r.at['UpperArm.L'][0] - half - abs(r.palm['L'][0])) / A; over = lambda up, z: (x, (r.at['UpperArm.L'][1] + up * A) / L, z * A / L, 1)
    keys = [(c * .45, dict(hips=(0, -.16, -.06), lean=(12, 0, 0), chest=(20, 0, 0), head=(18, 0, 0))), (c, dict(hips=(0, -.44, -.14), lean=(36, 0, 0), chest=(50, 0, 0), head=(26, 0, 0))), (c + .20 * k, dict(hips=(0, -.46, -.13), lean=(36, 0, 0), chest=(52, 0, 0), head=(18, 0, 0), jaw=(4,))),
            (c + lift * .52, dict(hips=(0, -.22, -.12), lean=(8, 0, 0), chest=(6, 0, 0), head=(6, 0, 0), jaw=(16,))), (top, dict(hips=(0, -.07, -.07), lean=(-6, 0, 0), chest=(-12, 0, 0), head=(4, 0, 0))), (w, dict(hips=(0, -.11, -.15), lean=(-10, 0, 0), chest=(-22, 0, 0), head=(6, 0, 0), jaw=(20,))),
            (h, dict(hips=(0, -.15, .19), lean=(16, 0, 0), chest=(26, 0, 0), head=(8, 0, 0), jaw=(20,), toeR=(30, 0))), (h + .18 * k, dict(hips=(0, -.23, .24), lean=(24, 0, 0), chest=(44, 0, 0), jaw=(6,), toeR=(34, 0))), (h + .62 * k, dict(hips=(0, -.10, .06), lean=(6, 0, 0), chest=(12, 0, 0), head=(2, 0, 0), toeR=(6, 0))), (h + 1.1 * k, {})]
    for t in 'LR':
        for i, q in ((0, {'hand': (.10, -.72, .42), 'elbow': (1, 0, -.5), 'open': (34,), 'spot': (x * 1.5, y * 1.6, ahead * .9, 0)}), (1, {'hand': (0, -.8, .5), 'elbow': (1, 0, -.4), 'open': (30,), 'spot': (x, y, ahead, 1)}), (2, {'spot': (x, y, ahead, 1)}),
                     (3, {'hand': (-side, -.12, .66), 'elbow': (1, -.5, -.1), 'open': (30,), 'spot': (x, y + .75, ahead * .85, 1)}), (4, {'hand': (-side, high, .16), 'elbow': (1, 0, .6), 'spot': over(high - .05, .08)}), (5, {'hand': (-side, high - .04, -.14), 'elbow': (1, 0, .6), 'open': (30,), 'spot': over(high - .15, -.48)}),
                     (6, {'hand': (-side, high * .52, .78), 'elbow': (1, -.2, .2), 'open': (46,), 'spot': over(0, 1.55)}), (7, {'hand': (0, -.50, .78), 'elbow': (1, 0, -.2), 'spot': over(-.8, 1.8)[:3] + (0,)}), (8, {'hand': (.16, -.72, .40)})): keys[i][1].update({a + t: v for a, v in q.items()})
    if aim: [q.update(aimR=(*aim, 1)) for _, q in keys[:-1]]
    return act(s, keys, [('L', w - .02, h - .01, .02, step, .08), ('L', h + .55 * k, h + .90 * k, 0, 0, .06)], hits=[h], by=by, **more)


def fists(s, half, wind=None, blow=None, by='Crash', ahead=1.12, up=.09, high=.72, stay=.22, aim=None, deep=1., tall=False, **more):
    """Both fists from over the head to the ground; the body falls after them and stays there. half: metres between a fist and the middle. tall: the arms go up at once and the whole body stretches on its toes."""
    r = s.rig; w, h, k = times(s, wind, blow); b = h - w; t = h + stay * k; x = half / r.leg; A = r.arm; side = (r.at['UpperArm.L'][0] - half) / A; over = lambda up, z: (x, (r.at['UpperArm.L'][1] + up * A) / r.leg, z * A / r.leg, 1)
    keys = [(w * .28, dict(hips=(0, -.15, .02), lean=(10, 0, 0), chest=(16, 0, 0), head=(4, 0, 0))), (w * .84, dict(hips=(0, .0, -.08), lean=(-9, 0, 0), chest=(-22, 0, 0), head=(4, 0, 0), jaw=(18,))), (w, dict(hips=(0, .0, -.10), lean=(-10, 0, 0), chest=(-25, 0, 0))), (h - b * .42, dict(hips=(0, -.12, .04), chest=(12, 0, 0))),
            (h, dict(hips=(0, -.40 * deep, .12), lean=(38, 0, 0), chest=(56, 0, 0), head=(26, 0, 0), jaw=(24,))), (h + .09 * k, dict(hips=(0, -.44 * deep, .13), lean=(41, 0, 0), chest=(61, 0, 0), head=(22, 0, 0))), (t, dict(hips=(0, -.42 * deep, .11), lean=(39, 0, 0), chest=(58, 0, 0), head=(10, 0, 0), jaw=(8,))),
            (t + .46 * k, dict(hips=(0, -.20, .0), lean=(15, 0, 0), chest=(24, 0, 0), head=(4, 0, 0), jaw=(3,))), (t + 1.0 * k, {})]
    for q in 'LR':
        for i, v in ((0, {'hand': (.24, -.55, .45), 'elbow': (1, -.2, -.5)}), (1, {'hand': (-side, high, .10), 'elbow': (1, 0, .6), 'toe': (10, 0), 'open': (0,), 'spot': over(high, -.12)}), (2, {'hand': (-side, high, .02), 'elbow': (1, 0, .6), 'spot': over(high - .02, -.32), 'toe': (12, 0)}), (3, {'hand': (-side, high * .85, .58), 'spot': over(.22, 1.40)}),
                     (4, {'hand': (-side, -.60, .70), 'elbow': (1, .1, -.2), 'spot': (x, up, ahead, 1), 'toe': (0, 0), 'open': (0,)}), (6, {'spot': (x, up, ahead, 1)}), (7, {'hand': (.16, -.78, .36), 'elbow': (.8, 0, -.8), 'spot': (x * 1.3, up + .3, ahead * .8, 0)})): keys[i][1].update({a + q: c for a, c in v.items()})
    if tall:
        for q, v in zip(keys, (dict(hips=(0, .02, -.02), lean=(-4, 0, 0), chest=(-10, 0, 0), head=(-4, 0, 0), handL=(.34, .10, .62), handR=(.34, .10, .62), elbowL=(1, 0, .1), elbowR=(1, 0, .1), toeL=(8, 0), toeR=(8, 0)), dict(hips=(0, .08, -.04), lean=(-14, 0, 0), chest=(-30, 0, 0), head=(-6, 0, 0), jaw=(30,), toeL=(26, 0), toeR=(26, 0)), dict(hips=(0, .09, -.05), lean=(-15, 0, 0), chest=(-33, 0, 0), toeL=(28, 0), toeR=(28, 0)))): q[1].update(v)
    if aim: [q.update(aimR=(*aim, 1)) for _, q in keys[:-1]]
    return act(s, keys, hits=[h], by=by, **more)


def start(s, gait, keys, steps=(), last=.5, lift=.10, **more):
    """Key poses that end in the first pose of a gait, for ChargeStart. last: seconds in which the body falls into the first step. lift: height of the feet on that way."""
    fn, n, loop, extra = act(s, keys, steps, **more); go = two.going(s, gait)[0]; end = (n - 1) / 30; long = gait.frames / 30
    def f(style, t, T):
        p = fn(s, t, T); u = (t - (end - last)) / last
        if u <= 0: return p
        w = two.smooth(u) if u < 1 else 1.; g = go(s, 0., long); q = {k: p.q[k] * (1 - w) + g.q[k] * w for k in p.q}
        for side, lead in (('R', 0.), ('L', .30)):
            v = min(1, max(0, (u - lead) / (1 - lead))); x = two.smooth(v)
            for c in ('foot', 'toe'): q[c + side] = p.q[c + side] * (1 - x) + g.q[c + side] * x
            q['foot' + side] = q['foot' + side] + [0, lift * math.sin(math.pi * v), 0]; q['toe' + side] = q['toe' + side] + [26 * math.sin(math.pi * v) * (1 - v), 0]
        return two.Pose(q, s.rig)
    return f, n, loop, extra


def build(*args, **more):
    """two.build for a table with Charge and ChargeStart: ChargeStart has to end in the first pose of Charge, and Charge has to pass the test of the gaits."""
    old = finish.seams

    def seams(rig, parts, clips, shoulder):
        far = lambda a, b: max(np.linalg.norm(finish.skin(rig, p, *a) - finish.skin(rig, p, *b), axis=1).max() for p in parts.values()) * 1000; gap = far(clips['ChargeStart'][0][0], clips['Standing'][0][0]), far(clips['ChargeStart'][0][-1], clips['Charge'][0][0])
        if max(gap) > 1: print('SEAM ChargeStart', [round(float(x), 1) for x in gap], 'mm')
        old(rig, parts, {k: v for k, v in clips.items() if k != 'ChargeStart'}, shoulder); print('slide of Charge, in the place of Running:'); old(rig, parts, {k: clips[k] for k in ('Standing', 'Walking')} | {'Running': clips['Charge']}, shoulder)
    finish.seams = seams
    try: two.build(*args, **more)
    finally: finish.seams = old


def rock(m, part, middle, out, side, wide, high, thick, weights, paint, n=7, rough=.10, tip=.72, deep=1.):
    """A slab of stone with a broken rim. out: way of its face, side: way of its width. wide, high: half sizes; deep: how far it reaches into the body, in thicknesses."""
    o = two.unit(out); u = np.array(side, float); u = two.unit(u - o * (u @ o)); v = np.cross(o, u); a = (np.arange(n) + m.rng.uniform(-.22, .22, n)) / n * 2 * math.pi; r = m.rng.uniform(1 - rough, 1 + rough, n); r = r / np.maximum(abs(np.cos(a)), abs(np.sin(a))) ** .55
    at = lambda f, d, dx=0, dy=0: np.array([np.array(middle, float) + u * wide * (f * q * math.cos(t) + dx) + v * high * (f * q * math.sin(t) + dy) + o * d for t, q in zip(a, r)])
    dx, dy = m.rng.uniform(-.09, .09, 2); top = at(tip, thick, dx, dy) + o * (thick * m.rng.uniform(-.30, .16, n))[:, None]; m.shell(part, [at(.86, -thick * deep), at(1, thick * .15), top], weights, paint, rough=0, caps=(0, thick * .12))
