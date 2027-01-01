"""Clips of birds from key poses, as prowl.py does it for paws. A key is (seconds, {row: numbers}) and names only the rows it sets. Lengths are shares of the height.
Rows: at (aside, up, ahead); hips, chest (pitch, yaw, roll); tail (pitch, yaw, roll, fan); head (up, ahead, pitch, yaw, roll) of the head joint, which stays there whatever the body does; bite (share, high, far, pitch): the tip of the bill at a point;
jaw (open); wing, wingL, wingR (open, flap, sweep, hand, twist, tip, back), the last two on top of the first; a foot L, R (outward, up, ahead, pitch, fold); a leg L~, R~ (share, thigh, yaw, spread, shin, foot, toes) in the air."""
from math import cos, pi, sin, tau

import numpy as np

import bird
from bird import bump, drop, feet_cycle, limbs, tail, toward
from motion import K, KK, ring_of, smooth
from rig import Pose

SIZE = dict(at=3, hips=3, chest=3, tail=4, head=5, bite=4, jaw=1, wing=7, wingL=7, wingR=7, L=5, R=5) | {'L~': 7, 'R~': 7, 'floor': 1}
full = lambda c, v: (*np.atleast_1d(v), *(0.,) * 7)[:SIZE[c]]


def folded(s, p, w, only='LR'):
    """Wings by a row."""
    o, flap, sweep, hand, twist, tip, back = w; o = min(1., max(0., o))
    if getattr(s, 'wing', None): s.wing.open(p, o, flap, sweep, hand=hand, twist=twist, tip=tip, back=back, only=only)
    else: s.wings(p, o, flap, sweep, hand, back, twist, only)


def pose(s, r, eye=0.):
    """The pose of one set of rows."""
    p = Pose(); h = s.size; g = lambda c: np.array(r.get(c, (0.,) * SIZE[c]), float); p.move += g('at') * h
    p.add(Hips=tuple(g('hips')), Chest=tuple(g('chest'))); p.floor = float(g('floor')[0])
    if 'Fan.L' in s.rig.at: tail(s, p, *g('tail'))
    else: p.add(Tail=tuple(g('tail')[:3]))
    head, (q, high, far, pitch) = g('head') + eye, g('bite')
    if q > 1e-4: bird.pick(s, p, q, high, far, pitch, tuple(head))
    else: bird.neck(s, p, *head)
    if r.get('jaw', (0,))[0] > 0: p.add(Jaw=(r['jaw'][0], 0))
    if 'wingL' in r or 'wingR' in r: folded(s, p, g('wing') + g('wingL'), 'L'); folded(s, p, g('wing') + g('wingR'), 'R')
    else: folded(s, p, g('wing'))
    for leg, m in (('L', 1), ('R', -1)):
        x, y, z, tip, fold = g(leg); p.feet[leg] = dict(x=m * h * x, y=h * y if y > 1e-4 else 0., z=h * z, pitch=tip, fold=fold); a = r.get(leg + '~')
        if a is not None and a[0] > 1e-4: p.limp[leg] = (min(1., a[0]), [(a[1], a[2], m * a[3]), a[4], a[5], a[6]]); p.feet[leg]['y'] = max(p.feet[leg]['y'], .002 * h)
    return p


def rowed(keys, T, home, loop):
    home = home or {}; rows = {}
    for c in {c for _, k in keys for c in k} | set(home):
        row = [(t, full(c, k[c])) for t, k in keys if c in k]; rest = full(c, home.get(c, 0.))
        if c[-1] == '~': rest = (0., *row[0][1][1:])
        if not row or row[0][0] > 0: row.insert(0, (0., rest))
        if row[-1][0] < T - 1e-6: row.append((T, row[0][1] if loop else rest if c[-1] != '~' else (0., *row[-1][1][1:])))
        rows[c] = row
    return rows


def play(keys, T, home=None, eyes=(), quick=.10, shake=(), steps=(), loop=False):
    """A clip. eyes: (when, a row of head) on top of the row, in jumps with long rests, as birds look; shake: (row, size, times a second, from, to); steps: (leg, from, to, outward, ahead, lift): the foot goes there and stays."""
    rows = rowed(sorted(keys, key=lambda k: k[0]), T, home, loop)

    def fn(s, t, _):
        r = {c: KK(t, *row) for c, row in rows.items()}
        for c, size, hz, a, b in shake: r[c] = np.array(r.get(c, full(c, 0.)), float) + np.array(full(c, size)) * sin(tau * hz * (t - a)) * bump(t, a, b)
        for leg in 'LR':
            q = np.array(r.get(leg, (0.,) * 5), float); on = False
            for w, a, b, out, ahead, lift in steps:
                if w != leg or t <= a: continue
                u = min(1., (t - a) / (b - a)); e = smooth(u); q[0] += (out - q[0]) * e; q[2] += (ahead - q[2]) * e; on = True
                if u < 1: q[1] = lift * sin(pi * u ** .85) ** 1.25; q[3] = 42 * bump(u, 0, .8); q[4] = -12 * sin(pi * u)
            if on or leg in r: r[leg] = q
        return pose(s, r, bird.glances(t, quick, *eyes) if eyes else 0.)
    return fn


def sure(s, keys, time, high, far, pitch, mouth, home=None, **k):
    """The same keys, with the point mouth (place at rest) at one time exactly this high and far ahead, metres: there the rules look for it. The game mixes two frames, so does this. The head goes there; only if the neck is too short does the body come after."""
    keys = [(t, dict(r)) for t, r in keys]; n = next(i for i, (t, _) in enumerate(keys) if abs(t - time) < 1e-6); at = np.array(full('at', keys[n][1].get('at', 0.)), float); goal = np.array([0, high, far]); aim = goal.copy(); m = np.array(mouth, float) - s.rig.at['Head']; a = int(time * 30 + 1e-6); x = time * 30 - a
    def there(t):
        W, P = s.rig.world(*s.rig.solve(play(keys, 9., home, **k)(s, t, 0))); s.rig.short.clear(); return P['Head'] + W['Head'] @ m
    old = 9.
    for _ in range(60):
        keys[n][1].update(at=tuple(at), bite=(1, aim[1] / s.size, aim[2] / s.size, pitch)); miss = (goal - there(a / 30) * (1 - x) - there((a + 1) / 30) * x) * (0, 1, 1); now = np.linalg.norm(miss)
        if now < 2e-4: break
        if now > .7 * old: at += .5 * miss / s.size   # the neck is stretched
        else: aim += .8 * miss
        old = now
    print('PINNED', time, 'body at', at.round(3), 'miss mm', (miss * 1000).round(1)); return keys


def air(a, b, tuck=((-26, 0, 4), 66, -78, 38), grow=.10, gone=.13):
    """Rows of both legs drawn up between a and b, as they leave and touch the ground."""
    v = (*tuck[0], *tuck[1:]); return [(t, {'L~': (q, *v), 'R~': (q, *v)}) for t, q in ((a, 0), (a + grow, 1), (b - gone, 1), (b, 0))]


def gait(s, q, rows, still=None, heel=42, back=72, reach=.02, land=3, close=.035, soft=.04, lag=None, fold=14):
    """Entry of a gait from rows on a round of length 1 (see motion.ring_of). q: stride, frames, share on the ground, lift. still: share of a step in which the head rests in the world, then it darts ahead. close: how far under the body the feet are set. lag: two hops a round, the right foot so much later."""
    stride, n, duty, lift = q; rows = {c: [(t, full(c, v)) for t, v in row] for c, row in rows.items()}

    def fn(s, t, T):
        u = t / T; r = {c: ring_of(u, *row) for c, row in rows.items()}; h = s.size
        if still:
            step = stride / 2; e = (2 * u - .08) % 1; way = step * still; z = way / 2 - step * e if e < still else way / 2 - step * still + way * smooth((e - still) / (1 - still)); r['head'] = r.get('head', np.zeros(5)) + (0, z, 0, 0, 0)
        p = pose(s, r)
        for leg, m in (('L', 1), ('R', -1)):
            if lag is None: ph, one, go = (u - (0 if m > 0 else .5)) % 1, n, stride
            else: ph, one, go = (2 * u - (0 if m > 0 else lag)) % 1, n / 2, stride / 2
            f = drop(feet_cycle(ph, go * h, duty, lift * h, heel=heel, back=back, reach=reach * h, land=land), ph, duty, one, soft * h); w = f.pop('swing'); f['fold'] = -fold * w; f['x'] = -m * close * h; p.feet[leg] = f
        return p
    return fn, n + 1, True, dict(stride=round(stride * s.size, 4), speed=round(stride * s.size * 30 / n, 3))


# in the air --------------------------------------------------------------------------------------

def stroke(s, p, v, amp=1., mid=0., sweep=0., twist=0., soft=1.):
    """One beat of both wings, v from 0 at the top. soft: how much the hand folds on the way up; an owl hardly folds it."""
    w = tau * v; v %= 1; a, m = s.beat[2:]; down, up = bump(v, -.04, .54), bump(v, .44, 1.)
    s.wing.open(p, 1 - .06 * up * soft, m + mid + a * amp * cos(w), 3 + sweep - 8 * cos(w), hand=amp * (12 * down - 30 * up * soft), back=26 * amp * up * soft, twist=twist + 7 * down - 13 * up * soft, tip=amp * (13 * down - 12 * up * soft), close=20 * amp * up * soft, roll=8 * down - 14 * up * soft)


def flying(amps, bob=.05, sway=3.5, fan=.30, soft=1., pitch=0., droop=-4., looks=((0, 0), (.1, 0), (.25, 14), (.42, 0), (.55, 0), (.7, -10), (.85, 0))):
    """amps: how strong each beat of the round is: a crow rows, then lets itself be carried."""
    def fn(s, t, T):
        p = Pose(); u = t / T; h = s.size; w = tau * u; n = s.beat[1]; x = u * n; v = x % 1; q = tau * v; row = [((i + .5) / n, (a,)) for i, a in enumerate(amps)]; a = ring_of(u, *row)[0]
        p.move += [0, -bob * h * sin(q) * a, .015 * h * sin(q)]; bird.level(s, p, pitch + 1.6 * cos(q - .5) * a); p.add(Hips=(0, 0, sway * sin(w)), Chest=(-1.6 * cos(q - .5) * a, 0))
        tail(s, p, droop + 3.5 * sin(q) * a, -4 * sin(w), -7 * sin(w), fan + .08 * sin(w)); bird.neck(s, p, s.ahead[0], s.ahead[1], 2, ring_of(u, *looks[:-1])[0] - ring_of(0., *looks[:-1])[0]); stroke(s, p, v, a, soft=soft); return p
    return fn


def gliding(lift=5., hand=5., tip=10., sway=6., fan=.62, back=0., look=24, sweep=5.):
    """The wings are held as each kind holds them: that is how one tells them from below and from above."""
    def fn(s, t, T):
        p = Pose(); u = t / T; h = s.size; w = tau * u; q = sin(tau * 3 * u) * .6 + .4 * sin(tau * 7 * u)
        p.move += [0, .014 * h * sin(tau * 2 * u), 0]; bird.level(s, p, -1.5); p.add(Hips=(0, .5 * sway * sin(w), sway * sin(w)))
        tail(s, p, -3 + 1.5 * q, -5 * sin(w + .4) + 5 * sin(.4), -1.6 * sway * sin(w), fan + .12 * sin(2 * w)); a = K(u, (0, 0), (.12, 0), (.20, 1), (.40, 1), (.50, -1), (.74, -1), (.84, 0), (1, 0))
        bird.neck(s, p, s.ahead[0] + .01, s.ahead[1], 4 + 7 * abs(a), look * a, 6 * a); s.wing.open(p, 1., lift + .9 * q, sweep, hand=hand - .8 * q, twist=1, tip=tip + 1.6 * q, back=back + 3 * sin(w) ** 2); return p
    return fn


def leaving(fly, keys, home=None, eyes=(), amps=(1.35, 1.2, 1.), steep=-20, soft=1., clap=0.):
    """TakeOff: keys until the feet leave the ground, then three beats and into the first pose of Flying. clap: how much higher the wings go at the top, until they meet."""
    def fn(s, t, T):
        h = s.size; one = s.beat[0] / 30; go = T - 3 * one; e = fly(s, 0, 1.); e.move[1] += s.rise; k = lambda *a: K(t, *a); on = k((0, 0), (go + .02, 0), (go + .15, 1), (T, 1))
        p = play(keys(go), 9., home, eyes)(s, min(t, go), 0)
        if t > go:
            x = (t - go) / (T - go); q = Pose(); v = (t - go) / one; a = K(v, (0, amps[0]), (1, amps[1]), (2, amps[2]), (3, 1)); q.move += [0, h * .05 + (s.rise - h * .05) * smooth(x) ** .80, h * K(x, (0, .10), (.3, .16), (1, 0))]
            q.add(Hips=(K(x, (0, steep), (.45, .5 * steep), (1, s.axis)), 0)); bird.neck(s, q, K(x, (0, .08), (1, s.ahead[0])), K(x, (0, .20), (1, s.ahead[1])), K(x, (0, -14), (1, 2)))
            stroke(s, q, v, a, mid=clap * bump(v % 1, .7, 1.3) * (v < 2.7) + clap * bump(v % 1, -.3, .3) * (v < 2.3), sweep=K(x, (0, 0), (.3, 8), (1, 0)), twist=K(x, (0, 0), (.3, -14), (1, 0)), soft=soft); tail(s, q, K(x, (0, 14), (.4, -18), (1, -4)), 0, 0, K(x, (0, .8), (.3, 1), (1, .30)))
            p = toward(p, q, smooth((t - go) / .10))
        if on > 0:
            for leg in 'LR': p.limp[leg] = (on, limbs([(4, 0, 0), 14, -10, 40], s.legs, k((go, 0), (go + .55, 1))))
        return toward(p, e, smooth((t - T + .2) / .2))
    return fn


def arriving(fly, after, home=None, brake=-26, flaps=24, hz=4.5, legs=((-44, 0, 0), 16, 10, -20), fall=.80, eyes=(), soft=1.):
    """Landing: comes down as it flies, swings the body up, brakes with wings and tail, feet ahead. after(d): keys from the touch d on."""
    def fn(s, t, T):
        h = s.size; d = T - .52; k = lambda *a: K(t, *a); e = fly(s, 0, 1.); e.move[1] += s.rise; x = max(0., min(1, t / d)); q = Pose()
        q.move += [0, s.rise * (1 - smooth(x ** fall)), h * k((0, 0), (d * .5, -.10), (d, -.12))]; q.add(Hips=(k((0, s.axis), (d * .55, brake), (d, .6 * brake)), 0)); bird.neck(s, q, k((0, s.ahead[0]), (d * .5, .04), (d, .04)), k((0, s.ahead[1]), (d * .5, .10), (d, .06)), k((0, 2), (d * .5, 14), (d, 10)))
        a = bump(t, .10, d + .06); v = (t - .14) * hz; s.wing.open(q, 1., k((0, sum(s.beat[2:])), (.18, 26), (d, 32)) + flaps * a * cos(tau * v), k((0, -5), (.25, 14), (d, 16)), hand=12 * a * sin(tau * v) * soft, tip=k((0, 0), (.3, 12), (d, 10)) + 8 * a * sin(tau * v - .6) * soft, twist=k((0, 0), (.3, -16), (d, -20)))
        tail(s, q, k((0, -4), (d * .42, -26), (d - .20, 10), (d, 20)), 0, 0, k((0, .30), (d * .4, 1), (d, 1))); q.move[1] = max(q.move[1], 0)
        if t < d + .10: g = play([(d, {})] + after(d), T, home, eyes)(s, max(d, t), T); p = toward(q, g, smooth((t - d + .02) / .12))
        else: p = play([(d, {})] + after(d), T, home, eyes)(s, t, T)
        on = 1 - smooth((t - d + .10) / .10)
        if on > 0:
            for leg in 'LR': p.limp[leg] = (on, limbs(s.legs, list(legs), k((.05, 0), (d - .1, 1))))
        return toward(p, e, 1 - smooth(t / .24))
    return fn


# down and up again -------------------------------------------------------------------------------

TRAIL = dict(L=((20, 0, -8), 62, -4, 58), R=((-4, 0, 10), 66, 14, 66))


def lying(s, r, legs=TRAIL):
    """The dead bird: rows of the body, flat on the ground."""
    p = pose(s, {c: full(c, v) for c, v in r.items()}); p.floor = 1.
    for leg in 'LR': p.limp[leg] = (1., [tuple(legs[leg][0]), *legs[leg][1:]])
    return p


def dying(keys, dead, when, home=None, legs=TRAIL, give=None, kick=(), shake=()):
    """It goes down by its keys and lies as dead says. when: (from, to) in which it comes to lie; give: (from, to) in which the legs stop to carry; kick: (second, leg, degrees)."""
    a, b = when; give = give or (a - .06, b)

    def fn(s, t, T):
        p = play(keys, 9., home, shake=shake)(s, t, 0); e = lying(s, dead, legs); x = smooth((t - a) / (b - a)); p.floor = smooth((t - a + .04) / .12); slip = smooth((t - give[0]) / (give[1] - give[0])); from_ = bird.under(s, p) if 0 < slip < 1 else bird.TUCK
        toward(p, e, x)
        if slip > 0:
            for leg in 'LR':
                q = limbs(from_[leg], [legs[leg][0], *legs[leg][1:]], slip); q[0] = (*q[0][:2], q[0][2] + (46 if leg == 'L' else -46) * bump(slip, 0, 1)); j = sum(g * bump(t, c - .12, c + .12) for c, w, g in kick if w == leg); q[1] = (q[1][0] + j, *q[1][1:]); p.limp[leg] = (1., q)
        return p
    return fn


def getting(keys, dead, off, home=None, legs=TRAIL, stand=(.30, .62), shake=()):
    """Out of the lying pose until off, then by its keys. stand: (from, to) in which the legs begin to carry."""
    def fn(s, t, T):
        p = play(keys, T, home, shake=shake)(s, t, T); e = lying(s, dead, legs); x = 1 - smooth((t - .03) / off); p.floor = 1. if t < stand[1] else 1 - smooth((t - stand[1]) / .12); toward(p, e, x)
        for leg, lag in (('L', 0), ('R', .07)):
            on = 1 - smooth((t - stand[0] - lag) / (stand[1] - stand[0] - lag))
            if on > 0: q = limbs([legs[leg][0], *legs[leg][1:]], bird.TUCK[leg], smooth((t - .03) / stand[0])); q[0] = (*q[0][:2], q[0][2] + (46 if leg == 'L' else -46) * bump(t, 0, stand[0] + .1)); p.limp[leg] = (on, q)
        return p
    return fn


def table(s, clips):
    """Adds to each flying clip what the game reads of it. clips: name: function; the lengths are those of the kit."""
    n = {'TakeOff': 3 * s.beat[0] + 13, 'Flying': s.beat[0] * s.beat[1] + 1, 'Landing': 43}; far = lambda k: dict(stride=round(s.speed * (n.get(k, 121) - 1) / 30, 4), speed=s.speed); out = {}
    for k, v in clips.items():
        if isinstance(v, tuple): out[k] = v; continue
        if k in ('Flying', 'Gliding'): out[k] = v, n.get(k, 121), True, far(k)
        elif k in ('TakeOff', 'Landing'): out[k] = v, n[k], False, dict(rise=s.rise, air=bird.off_ground(v, s, n[k]))
    return out
