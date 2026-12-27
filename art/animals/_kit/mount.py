"""Horse, camel and unicorn on top of four.py: a mane that falls to one side, long hair, and their own gaits and moves.
horses(s): with Kick and Rear. camels(s): both legs of a side together, with Kick and Spit. unicorns(s): with Flash, Heal and Kick."""
from dataclasses import dataclass
from math import cos, pi, sin, tau

import numpy as np

import four
from four import FEET, K, bump, drop, ears, feet_cycle, lean, step
from rig import Pose


# ---- hair

def spread(line, base, count):
    """Even places along a line of (z, y): place, direction, weights."""
    line = np.array(line, float); far = np.r_[0, np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))]; out = []
    for u in np.linspace(0, 1, count):
        s = u * far[-1]; k = min(int(np.searchsorted(far, s, 'right')) - 1, len(line) - 2); g = (s - far[k]) / (far[k + 1] - far[k]); d = line[k + 1] - line[k]; q = {}
        for part, x in ((base[k], 1 - g), (base[k + 1], g)):
            for j, y in part.items(): q[j] = q.get(j, 0) + x * y
        out.append((u, line[k] * (1 - g) + line[k + 1] * g, d / np.linalg.norm(d), {j: y for j, y in q.items() if y > 0}))
    return out


def wide(m, on, y, z, least=.03):
    """Half width of finished parts at this height and depth, least where there is nothing."""
    out = [least]
    for part in on:
        try: out.append(four.wall(m, part, y, z))
        except ValueError: pass
    return max(out)


def fall(m, line, base, count, long, paint, side=-1, high=.03, thick=.020, slant=-.10, part='Mane', on=('Body',), ragged=(.72, 1.12)):
    """Hair that grows on the crest and falls to one side of the neck in locks. long: (u, length) keys."""
    rows, hold = [], []
    for i, (u, at, d, q) in enumerate(spread(line, base, count)):
        up = np.array([-d[1], d[0]]); n = np.interp(u, *zip(*long)) * (ragged[1] if i % 2 else ragged[0]) * m.rng.uniform(.93, 1.07); h = high * (1.15 if i % 2 else .85); w = .016
        x = [wide(m, on, at[1] - n * k, at[0] + slant * n * k) for k in (.40, .95)]
        P = lambda x, a: (side * x, a[1], a[0]); low = lambda k: at + np.array([slant * n * k, -n * k])
        rows.append([P(-w, at - up * .022), P(-w * .5, at + up * h), P(w * 1.1, at + up * h * .7), P(x[0] + thick, low(.42)), P(x[1] + thick * .8, low(1)), P(x[1] - .006, low(.97)), P(x[0] - .012, low(.40)), P(.004, at - up * .040)]); hold.append(q)
    ends = [at + d * a - np.array([-d[1], d[0]]) * .012 for (_, at, d, _), a in ((spread(line, base, count)[0], -.045), (spread(line, base, count)[-1], .018))]
    m.shell(part, [np.array([[0, ends[0][1], ends[0][0]]])] + rows + [np.array([[0, ends[1][1], ends[1][0]]])], [hold[0]] + hold + [hold[-1]], paint)


def lock(m, part, path, radii, weights, paint, n=5, flat=.6):
    """One strand of long hair that ends in a point."""
    from shape import tube
    m.shell(part, tube(path, radii, n, flat=flat), weights, paint, rough=.002)


def striding(s, t, T):
    """The walk of four.py, but each foot comes down on its place from above."""
    p = four.walking(s, t, T); n = s.walk[1]; duty = s.walk[2]
    for leg, off in (('LH', 0), ('LF', .25), ('RH', .5), ('RF', .75)): drop(p.feet[leg], (t / T - off) % 1, duty, n, .016 * s.size)
    return p


# ---- horse
def galloping(s, t, T):
    """Four beats: hind, hind, fore, fore, then all feet are gathered in the air. The neck reaches out."""
    p = Pose(); u = t / T; h = s.size; stride, n, duty, lift = s.run; c = lambda at: cos(tau * (u - at)); q = s.calm
    p.move += [0, h * (-.060 + .034 * c(.92) + .004 * cos(2 * tau * (u - .4))), .012 * h * c(.65)]
    pitch = .5 + 6.5 * q * c(.62); arch = c(.93)
    p.add(Hips=(pitch - 8 * arch * q, 0, 1.2 * c(.10)), Spine=(7 * arch * q, 0), Chest=(4 * arch * q, 0, -1.2 * c(.10)), Belly=(-2 * c(.55), 0), Neck=(s.carry[0] + 9 - 1.1 * pitch + 6 * c(.62), 0), Neck2=(s.carry[1] + 4 - 3 * c(.72), 0), Head=(s.carry[2] - 11 - .3 * pitch - 4 * c(.70), 0),
          Tail=(40 + 9 * c(.22), 3 * c(.1)), Tail2=(12 + 14 * c(.42), 0))
    ears(p, s, 30 + 6 * c(.75))
    for leg, off, reach in (('LH', 0, .07), ('RH', .14, .08), ('LF', .43, .01), ('RF', .57, .04)):
        front = leg[1] == 'F'; ph = (u - round(off * n) / n) % 1; f = drop(feet_cycle(ph, stride * h, duty, lift * h, heel=32, back=78 if front else 66, reach=reach * h), ph, duty, n, s.drop[not front] * h)
        q = f.pop('swing'); f['fold'] = (74 if front else -16) * q; f['blade'] = -f['z'] / (stride * h * duty / 2) * 10; f['x'] = (-1 if leg[0] == 'L' else 1) * .034 * h; p.feet[leg] = f
    return p


REAR = .87
def rearing(s, t, T):
    """It gathers on its haunches, throws the front up and folds the forelegs, stands for a moment, then strikes out with the forehoofs and comes down."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); e = REAR
    up = k((0, 0), (.22, 0), (.60, 1), (.78, 1.06), (e, .98), (1.16, .05), (1.23, 0), (T, 0)); low = k((0, 0), (.20, 1), (.40, .1), (1.12, 0), (1.27, 1), (1.42, .15), (T, 0))
    p.move += [0, h * (-.050 * low - .115 * up), h * (-.045 * low * (t < .7) - .165 * up)]
    p.add(Hips=(-51 * up + 2.5 * low, 0), Spine=(-5 * up + 4 * low, 0), Chest=(-3 * up + 2 * low, 0), Belly=(-3 * up, 0), Neck=(k((0, 0), (.20, 10), (.60, 14), (.74, 8), (e, 32), (1.12, 6), (1.28, 14), (T, 0)), 0), Neck2=(k((0, 0), (.20, 6), (.62, 10), (e, 12), (1.28, 5), (T, 0)), 0),
          Head=(k((0, 0), (.20, 4), (.60, 20), (.76, 24), (e, 4), (1.10, -6), (1.30, -9), (T, 0)), 0), Jaw=(k((0, 0), (.5, 0), (.70, 12), (e + .1, 9), (1.2, 0), (T, 0)), 0), Tail=(k((0, 0), (.24, 10), (.58, 46), (e, 50), (1.24, -5), (T, 0)), 0), Tail2=(k((0, 0), (.30, -10), (.70, 12), (1.0, 28), (1.34, -10), (T, 0)), 0))
    ears(p, s, k((0, 0), (.18, 50), (1.0, 60), (T, 0)))
    for leg, o in (('LF', 0), ('RF', .035)):
        g = lambda *a: k(*((x + o * (0 < x < T), v) for x, v in a)); m = 1 if leg[0] == 'L' else -1; a = g((0, 0), (.25, 0), (.60, 1), (e - .12, 1), (e, 0), (T, 0)); b = g((0, 0), (.25, 0), (e - .12, 0), (e, 1), (1.10, .35), (T, .35))
        share = g((0, 0), (.245, 0), (.37, 1), (1.00, 1), (1.13, 0), (T, 0)); air = g((0, 0), (.24, 0), (.42, 1), (.96, 1), (1.14, 0), (T, 0))
        hi = 1 if m > 0 else .8
        p.limp[leg] = (share, [-6 * a - 14 * b, (4 * a - 20 * b, 0, m * 2), -66 * a * hi - 14 * b, 104 * a + 8 * b, 46 * a + 8 * b]); p.feet[leg] = dict(y=.34 * h * air, z=.12 * h * air, pitch=34 * air, fold=40 * air)
    for leg in ('LH', 'RH'): p.feet[leg] = dict(pitch=0)
    return p


def horses(s):
    c = four.equids(s)
    for k in ('Brace', 'Bray'): del c[k]
    return c | {'Walking': (striding, s.walk[1] + 1, True, four.pace(s, s.walk)), 'Running': (galloping, s.run[1] + 1, True, four.pace(s, s.run)), 'Rear': (rearing, 49, False, dict(hits=[REAR], by='ForeHoof.L'))}


# ---- camel

def coats(m, part, rows, weights, paint, down, fold=.05, slant=0.):
    """Shaggy hair: level or slanting rings from the top down, the last ones hang in locks. down: how far the locks of each ring hang. weights(corner) or one for each ring."""
    out, hold = [], []
    for i, (r, long) in enumerate(zip(rows, down)):
        r = np.array(r, float); c = r.mean(0); n = len(r); hold.append([weights(p) for p in r] if callable(weights) else weights[i])
        for j in range(n):
            up = j % 2; r[j, [0, 2]] += (r[j, [0, 2]] - c[[0, 2]]) * fold * (1 if up else -1) * (long > 0); r[j] += np.array([0, -1, slant]) * long * ((1 if up else .15) * m.rng.uniform(.7, 1.2))
        out.append(r)
    return dict(part=part, rings=out, weights=hold, paint=paint)


def pads(m, front, hind, wide, long, paint, nail):
    """Broad soft feet: a flat cushion with two nails. front, hind: (x, z of the tip)."""
    for (x, z), bone, k in ((front, 'ForeFoot.L', 1), (hind, 'Foot.L', .90)):
        a, b = wide * k, long * k; c = z - b
        form = lambda q, y, o: [(x + a * u * q, y, c + o + b * v * q) for u, v in ((0, .86), (.62, 1), (1, .45), (.94, -.50), (.45, -1), (-.45, -1), (-.94, -.50), (-1, .45), (-.62, 1))]
        m.shell('Feet', [form(.95, 0, 0), form(1, .026, 0), form(.86, .056, -.006), form(.50, .088, -.022)], {bone: 1}, paint, mirror=True)
        for s in (-1, 1):
            u = x + s * a * .56; m.shell('Nails', [[(u - .016, .010, c + b * .90), (u + .016, .010, c + b * .90), (u + .013, .040, c + b * .84), (u - .013, .040, c + b * .84)], [(u - .010, .012, c + b * 1.13), (u + .010, .012, c + b * 1.13), (u + .008, .026, c + b * 1.09), (u - .008, .026, c + b * 1.09)]], {bone: 1}, nail, mirror=True)


def bowed(fn):
    """A neck of three joints: what a clip asks of the second is shared with the third."""
    def one(s, t, T):
        p = fn(s, t, T); q = p.turns.pop('Neck2', (0, 0, 0)); p.add(Neck2=tuple(.55 * x for x in q), Neck3=tuple(.45 * x for x in q)); return p
    return one


def pairs(s, u, stride, n, duty, lift, lag, heel, back, fold, high, out):
    """Feet of an ambler: the foreleg of each side lands lag after its hind leg."""
    h = s.size; feet = {}
    for leg, off in (('LH', 0), ('LF', lag), ('RH', .5), ('RF', .5 + lag)):
        front = leg[1] == 'F'; ph = (u - round(off * n) / n) % 1; f = drop(feet_cycle(ph, stride * h, duty, lift * h, heel=heel[not front], back=back[not front], reach=s.reach[not front] * h), ph, duty, n, high * h)
        q = f.pop('swing'); f['fold'] = (fold if front else -10) * q; f['blade'] = -f['z'] / (stride * h * duty / 2) * 7; f['x'] = (-1 if leg[0] == 'L' else 1) * out * h; feet[leg] = f
    return feet


def ambling(s, t, T):
    """The walk of a camel: both legs of a side nearly together, the body sways over them, the long neck nods fore and aft."""
    p = Pose(); u = t / T; h = s.size; stride, n, duty, lift = s.walk; lag = 4 / 36; at = duty / 2 + lag / 2; w = tau * u; side = cos(w - tau * at); two = cos(2 * (w - tau * at)); q = s.calm
    p.move += [.022 * h * side, h * (-.042 + .009 * two), .008 * h * sin(2 * w)]
    p.add(Hips=(.7 * two * q, -3 * cos(w), 3.0 * side * q), Spine=(0, 2 * cos(w), -1.0 * side * q), Chest=(-.6 * two * q, 2 * cos(w - .8), -1.2 * side * q), Belly=(0, 0, 2 * side), Neck=(5 - 4.5 * s.nod * cos(2 * (w - tau * (at - .06))), -2 * cos(w - .5), -1.5 * side),
          Neck2=(-3 + 5 * s.nod * cos(2 * (w - tau * (at + .02))), -1.5 * cos(w - .8)), Head=(-2 - 2.5 * s.nod * cos(2 * (w - tau * (at + .08))), 0), Tail=(3, 9 * sin(w)))
    ears(p, s, 5 + 4 * sin(2 * w)); p.feet = pairs(s, u, stride, n, duty, lift, lag, (22, 18), (40, 32), 46, .014, .020)
    return p


def pacing(s, t, T):
    """The run of a camel: the two legs of a side swing as one, and between the sides it floats."""
    p = Pose(); u = t / T; h = s.size; stride, n, duty, lift = s.run; lag = 1 / n; at = duty / 2 + lag / 2; w = tau * u; side = cos(w - tau * at); two = cos(2 * (w - tau * at)); q = s.calm
    p.move += [.020 * h * side, h * (-.050 - .020 * two), .006 * h * sin(2 * w)]
    p.add(Hips=(1.5 - 1.0 * two * q, -4 * cos(w), 3.4 * side * q), Spine=(0, 3 * cos(w), -1.2 * side * q), Chest=(.8 * two * q, 2 * cos(w - .6), -1.6 * side * q), Belly=(3 * two, 0, 2 * side), Neck=(3 + 4 * cos(2 * (w - tau * (at + .08))), -1.5 * cos(w - .5), -1.2 * side),
          Neck2=(10 - 5 * cos(2 * (w - tau * (at + .14))), 0), Head=(-13 + 2.5 * cos(2 * (w - tau * (at + .2))), 0), Tail=(38 + 10 * cos(2 * w), 8 * sin(w)))
    ears(p, s, 24 + 6 * two); p.feet = pairs(s, u, stride, n, duty, lift, lag, (30, 26), (62, 50), 62, .040, .026)
    return p


SPIT = .63
def spitting(s, t, T):
    """The head goes high and back while the throat works, then the neck is thrown forward and the lips open."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); e = SPIT; q = sin(tau * 6 * t) * k((0, 0), (.16, 1), (.46, 1), (e - .06, 0), (T, 0))
    p.move += [0, h * k((0, 0), (.30, -.025), (e, -.045), (.85, -.030), (T, 0)), h * k((0, 0), (.32, -.065), (e - .08, -.070), (e, .055), (.80, .045), (T, 0))]
    p.add(Hips=(k((0, 0), (.32, -3), (e, 3), (T, 0)), 0), Chest=(k((0, 0), (.32, -4), (e, 5), (.80, 4), (T, 0)), 0), Belly=(1.6 * q, 0), Neck=(k((0, 0), (.30, -22), (e - .09, -25), (e, 14), (.78, 12), (T, 0)) + .8 * q, 0), Neck2=(k((0, 0), (.30, -16), (e - .09, -18), (e, 34), (.78, 28), (T, 0)), 0),
          Head=(k((0, 0), (.28, 14), (e - .09, 8), (e, -34), (.78, -26), (T, 0)) + 1.2 * q, 0), Jaw=(k((0, 0), (.10, 4), (e - .08, 6), (e - .01, 30), (e + .10, 26), (.98, 0), (T, 0)) + 2 * q, 0, 3 * q), Tail=(k((0, 0), (.32, 12), (e + .05, 30), (T, 0)), 0))
    ears(p, s, k((0, 0), (.16, 50), (.90, 50), (T, 0)))
    for leg in ('LF', 'RF'): p.feet[leg] = dict(blade=k((0, 0), (.32, -5), (e, 5), (T, 0)))
    return p


LASH = .57
def lashing(s, t, T):
    """One hind leg: the weight goes over to the right, the left foot is drawn up under the belly, then it lashes out to the rear and aside. The head turns to look."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); e = LASH; on = k((0, 0), (.26, 1), (.86, 1), (T, 0))
    lean(p, s, k((0, 0), (.36, -2), (e, 9), (.72, 7), (T, 0)))
    p.move += [-.055 * h * on, h * k((0, 0), (.24, -.066), (.36, -.080), (e, -.074), (.90, -.045), (T, 0)), h * k((0, 0), (.34, -.015), (e, .035), (T, 0))]
    p.add(Hips=(0, k((0, 0), (.36, 3), (e, -8), (.80, -4), (T, 0)), -4 * on), Spine=(0, 0, 4 * on), Chest=(0, k((0, 0), (.36, 3), (e, 6), (T, 0)), 3 * on), Neck=(k((0, 0), (.32, -6), (e, 14), (.75, 10), (T, 0)), k((0, 0), (.32, 20), (e, 13), (.90, 8), (T, 0))), Neck2=(k((0, 0), (.32, -4), (e, 10), (T, 0)), k((0, 0), (.32, 26), (e, 16), (T, 0))),
          Head=(k((0, 0), (e, -8), (T, 0)), k((0, 0), (.30, 20), (e, 12), (T, 0))), Jaw=(k((0, 0), (e, 10), (.8, 0), (T, 0)), 0), Tail=(k((0, 0), (.34, 10), (e, 62), (.75, 50), (T, 0)), k((0, 0), (.40, -12), (e, 10), (T, 0))))
    ears(p, s, k((0, 0), (.16, 50), (.90, 50), (T, 0)))
    p.feet['LH'] = dict(x=h * k((0, 0), (.20, 0), (.42, .01), (e, .13), (.68, .11), (.98, 0), (T, 0)), y=h * k((0, 0), (.14, 0), (.42, .30), (e, .42), (.66, .40), (.98, 0), (T, 0)), z=h * k((0, 0), (.14, 0), (.42, .25), (e, -.44), (.68, -.36), (.98, 0), (T, 0)),
                        pitch=k((0, 0), (.14, 0), (.42, 40), (e, 84), (.68, 70), (.98, 0), (T, 0)))
    return p


# long legs folded flat under the body
CUSH = {'LF': [4, (26, 0, 4), -113, 166, 25], 'RF': [4, (26, 0, -4), -113, 166, 25], 'LH': [(-62, 0, 10), 114, -132, 74], 'RH': [(-62, 0, -10), 114, -132, 74]}


def rising_rear(s, t, T, fold=CUSH):
    """The way of camels and cattle: it rolls onto its chest, heaves the rear up while it still kneels on its forelegs, then sets one forefoot after the other."""
    from four import SIDE, falling, limbs
    p = Pose(); h = s.size; u = t / T; k = lambda *a: K(u, *a); p.floor = 1.; n, n2, hd = s.dead
    e = falling(s, 1., 1.).turns
    p.move += [h * k((0, .12), (.28, .02), (.42, 0), (1, 0)), h * k((0, -.68), (.28, -.66), (.38, -.60), (.56, s.sit), (.64, s.sit + .02), (.82, -.05), (.92, .003), (1, 0)), h * k((0, 0), (.04, 0), (.28, s.back), (.40, s.back), (.56, s.back * .1), (.80, .015), (1, 0))]
    to = lambda b, i, *a: k((0, e.get(b, (0, 0, 0))[i]), *a, (1, 0))
    p.add(Hips=(to('Hips', 0, (.26, -2), (.36, -5), (.56, s.heave), (.64, s.heave), (.82, 3)), 0, to('Hips', 2, (.07, -90), (.27, -10), (.38, 2), (.5, -1))), Spine=(to('Spine', 0, (.36, 3), (.56, -3), (.8, 2)), to('Spine', 1, (.36, 0))), Chest=(to('Chest', 0, (.38, 2), (.56, -4)), to('Chest', 1, (.36, 0))),
          Neck=(to('Neck', 0, (.12, -6), (.27, -12), (.38, 8), (.52, 0), (.64, -14), (.80, 8)), to('Neck', 1, (.10, n[1] - 14), (.28, -3)), to('Neck', 2, (.26, 0))), Neck2=(to('Neck2', 0, (.27, -8), (.38, 4), (.54, -4), (.66, -10), (.82, 6)), to('Neck2', 1, (.10, n2[1] - 12), (.28, -2)), to('Neck2', 2, (.26, 0))),
          Head=(to('Head', 0, (.27, 4), (.38, -12), (.60, -8), (.80, -4)), to('Head', 1, (.26, 0)), to('Head', 2, (.26, 0), (.86, 0), (.90, 7), (.95, -6))), Jaw=(to('Jaw', 0, (.3, 2)), 0), Tail=(to('Tail', 0, (.10, 4), (.24, 46), (.34, 46), (.52, 0), (.70, -4)), 0, to('Tail', 2, (.06, e['Tail'][2]), (.22, 0))))
    ears(p, s, k((0, 22), (.4, 34), (.80, 10), (.88, 34), (1, 0)))
    for leg in FEET:
        front = leg[1] == 'F'; first = leg[0] == 'L'; x, y, z, tilt, bend, low = s.nest[not front]
        i, j = ((.60, .74) if first else (.68, .82)) if front else ((.34, .47) if first else (.36, .50))
        q = k((0, 0), (i, 0), (j, 1), (1, 1)); high = y * (1 - q) + (.06 if front else .03) * bump(u, i, j)
        p.feet[leg] = dict(x=(x if first else -x) * h * (1 - q), y=h * high if high > 1e-6 else 0, z=h * (z + s.back * (1 - s.kneel * front)) * (1 - q), pitch=tilt * (1 - q) + (0 if front else 20 * k((0, 0), (.42, 0), (.52, 1), (.72, 0), (1, 0))), fold=bend * (1 - q) + low * q * k((0, 1), (.46, 1), (.64, 0), (1, 0)))
        p.limp[leg] = (k((0, 1), (.27, 1), (.34, 0), (1, 0)), limbs(SIDE[leg], fold[leg], k((0, 0), (.17, 1), (1, 1))))
    return p


def camels(s):
    c = four.equids(s)
    for k in ('Brace', 'Bray'): del c[k]
    c |= {'Walking': (ambling, s.walk[1] + 1, True, four.pace(s, s.walk)), 'Running': (pacing, s.run[1] + 1, True, four.pace(s, s.run)), 'Falling': (four.buckling, 52, False, {}), 'Rising': (rising_rear, 82, False, {}),
          'Kick': (lashing, 40, False, dict(hits=[LASH], by='Hoof.L')), 'Spit': (spitting, 41, False, dict(hits=[SPIT], by='Mouth'))}
    return {k: (bowed(f), *more) for k, (f, *more) in c.items()}


# ---- unicorn

THRUST = .52
def thrusting(s, t, T):
    """It draws back on its haunches and levels the horn, then drives it forward with a step and tears it up."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); e = THRUST; a, b = .32, e - .10
    p.move += [0, h * k((0, 0), (a, -.070), (b, -.074), (e, -.050), (.70, -.035), (T, 0)), h * k((0, 0), (a, -.150), (b, -.165), (e, .185), (.62, .165), (.88, .02), (T, 0))]
    p.add(Hips=(k((0, 0), (a, -5), (b, -5), (e, 5), (.70, -2), (T, 0)), 0), Spine=(k((0, 0), (a, 5), (e, -2), (T, 0)), 0), Chest=(k((0, 0), (a, 4), (e, 4), (.70, -4), (T, 0)), 0), Belly=(k((0, 0), (b, 4), (e, -4), (T, 0)), 0),
          Neck=(k((0, 0), (a, 12), (b, 12), (e, 40), (.70, 8), (.90, -5), (T, 0)), k((0, 0), (e, 0), (.70, 9), (T, 0))), Neck2=(k((0, 0), (a, 14), (b, 14), (e, 8), (.70, -8), (T, 0)), 0), Head=(k((0, 0), (a, 27), (b, 28), (e, 2), (.70, -12), (.92, 3), (T, 0)), 0, k((0, 0), (e, 0), (.70, -10), (T, 0))),
          Tail=(k((0, 0), (a, 12), (e, 34), (.80, 10), (T, 0)), 0), Tail2=(k((0, 0), (a, 14), (e + .05, 26), (.90, -8), (T, 0)), 0))
    ears(p, s, k((0, 0), (.16, 62), (.75, 58), (T, 0)))
    p.feet['LF'] = step(t, .26, e, .16 * h, 58) | dict(z=.20 * h * k((0, 0), (b - .02, 0), (e, 1), (.78, 1), (.98, 0), (T, 0)))
    if t > .7: p.feet['LF'] |= step(t, .78, .98, .06 * h)
    p.feet['RF'] = dict(blade=k((0, 0), (a, -6), (e, 7), (T, 0)))
    for leg in ('LH', 'RH'): p.feet[leg] = dict(pitch=k((0, 0), (b, 0), (e, 24), (.66, 20), (.90, 0), (T, 0)))
    return p


FLASH = .77
def flashing(s, t, T):
    """The horn sinks while a forehoof paws, then the head is thrown up and the horn stands upright."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); e = FLASH; a, b = .34, e - .13
    p.move += [0, h * k((0, 0), (a, -.045), (b, -.055), (e, -.038), (1.05, -.034), (T, 0)), h * k((0, 0), (b, .020), (e, -.055), (1.08, -.045), (T, 0))]
    p.add(Hips=(k((0, 0), (b, 3), (e, -3), (1.08, -2.5), (T, 0)), 0), Spine=(k((0, 0), (b, 3), (e, -1), (T, 0)), 0), Chest=(k((0, 0), (b, 5), (e, -5), (1.08, -4), (T, 0)), 0), Belly=(k((0, 0), (b, 4), (e, -5), (T, 0)), 0),
          Neck=(k((0, 0), (a, 26), (b, 30), (e, -17), (1.08, -15), (T, 0)), 0), Neck2=(k((0, 0), (a, 14), (b, 16), (e, -9), (1.08, -8), (T, 0)), 0), Head=(k((0, 0), (a, 14), (b, 16), (e, -10), (e + .08, -7), (1.08, -8), (T, 0)), 0),
          Tail=(k((0, 0), (b, -4), (e + .05, 36), (1.1, 24), (T, 0)), 0), Tail2=(k((0, 0), (b, -6), (e + .12, 28), (T, 0)), 0))
    ears(p, s, k((0, 0), (.3, 40), (b, 44), (e, -4), (1.1, 0), (T, 0)))
    p.feet['RF'] = step(t, .12, .36, .12 * h, 56) if t < .37 else step(t, .37, .61, .12 * h, 56); p.feet['RF']['z'] = h * k((0, 0), (.12, 0), (.24, .10), (.36, -.05), (.37, -.05), (.49, .10), (.61, 0), (T, 0))
    return p


HEAL = (.8, 2.8)
def healing(s, t, T):
    """The forelegs go wide and forward, the neck bows until the tip of the horn stands on the ground. Between the times of HEAL it only breathes."""
    p = Pose(); h = s.size; a, b = HEAL; k = lambda x, lead=0.: K(t, (0, 0), (a - lead, x), (b + lead, x), (T, 0)); w = tau * (t - a) / (b - a); on = K(t, (0, 0), (a, 0), (a + .1, 1), (b - .1, 1), (b, 0), (T, 0)) if a <= t <= b else 0.
    q = sin(2 * w) * on; c, n, n2, hd = s.bow
    p.move += [0, k(-.137 * h) + .0015 * h * q, k(-.040 * h)]
    p.add(Hips=(k(6), 0), Spine=(k(3), 0), Chest=(k(c), 0), Belly=(-3.0 * q, 0), Neck=(k(n) - .15 * q, 0), Neck2=(k(n2), 0), Head=(k(hd) + .15 * q, 0), Tail=(3 * q, 5 * sin(w) * on), Tail2=(0, 8 * sin(w - .8) * on))
    ears(p, s, k(18) + 14 * bump(t, a + .5, a + .8), k(18) + 14 * bump(t, a + 1.2, a + 1.5))
    for leg, x, z, i, j in (('LF', .050, .16, .10, .36), ('RF', -.050, .09, .30, .54)):
        f = step(t, i, j, .07 * h, 44, 30) if t <= b else step(t, T - j, T - i, .07 * h, 44, 30)
        g = K(t, (0, 0), (i, 0), (j, 1), (T - j, 1), (T - i, 0), (T, 0)); p.feet[leg] = f | dict(x=x * h * g, z=z * h * g, blade=k(-8))
    return p


def unicorns(s):
    c = horses(s); del c['Rear']
    return c | {'Striking': (thrusting, 37, False, dict(hits=[THRUST], by='HornTip')), 'Flash': (flashing, 43, False, dict(hits=[FLASH], by='HornTip')), 'Heal': (healing, 109, False, dict(hold=[round(x, 4) for x in HEAL]))}


@dataclass
class Style(four.Style):
    kneel: float = 0.  # rising_rear: share of the way of the body that the knees do not follow
    bow: tuple = (7, 54, 20, 5)  # healing: chest, neck, neck2, head
