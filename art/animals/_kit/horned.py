"""Ibex, goat, cow and bull: heads, horns, legs, and the clips that differ from those of four.py. clips(s): the ten that all of them have.
Butts: ramming (up on the hind legs, then down) and shoving (head low, then forward; with hook also up and aside). Moves: bounding, charging, starting, stomping."""
from dataclasses import dataclass, replace
from math import ceil, cos, radians, sin, sqrt, tau

import numpy as np

import finish
import four
from four import FEET, ears, step
from motion import K, bump, smooth
from rig import skin
from shape import mix, oval, ring


# ---- shape

class Skull:
    """Places on a head: s along it from the poll, h above that line, x to the left. tilt: how steep it hangs, size: of all lengths."""
    def __init__(self, z, y, tilt, size=1.): self.o, self.t, self.size = np.array([z, y]), radians(tilt), size

    def __call__(self, s, h, x=None):
        z, y = self.o + self.size * (s * np.array([cos(self.t), -sin(self.t)]) + h * np.array([sin(self.t), cos(self.t)]))
        return (z, y) if x is None else (x * self.size, y, z)

    def up(self, n): return n @ [0, cos(self.t), sin(self.t)]
    def rings(self, rows, outline): return [ring(self(*a), self(*b), w * self.size, outline) for a, b, w in rows]


def curve(points, n):
    """n places at even distances on a smooth line through the points."""
    p = np.array(points, float); p = np.vstack([2 * p[0] - p[1], p, 2 * p[-1] - p[-2]]); out = []
    for a, b, c, d in zip(p, p[1:], p[2:], p[3:]):
        for t in np.arange(24) / 24: out.append(.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3))
    q = np.array(out + [p[-2]]); far = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]
    return np.stack([np.interp(np.linspace(0, far[-1], n), far, q[:, i]) for i in range(3)], 1)


def horn(m, points, radii, n, paint, front=(0, 0, 1), corners=(40, 112, 180, 248, 320), flat=1., knobs=0., smooth_tip=.25, part='Horns'):
    """Horn along a line, closed to one corner at its end. front: the broad side; knobs: how far every second ring stands out there."""
    p = curve(points, n); r = np.interp(np.linspace(0, 1, n), np.linspace(0, 1, len(radii)), radii); u = np.array(front, float); rows = []; a = np.radians(corners)
    for i in range(n - 1):
        d = p[i + 1] - p[max(i - 1, 0)]; d /= np.linalg.norm(d); u = u - d * (u @ d); u /= np.linalg.norm(u); s = np.cross(d, u); q = np.cos(a)
        k = 1 + (knobs * (1 if i % 2 else -.45) if 0 < i < (1 - smooth_tip) * n else 0) * (q > .5)
        rows.append(p[i] + r[i] * ((q * k)[:, None] * u + (flat * np.sin(a) * (1 + (k - 1) * .4))[:, None] * s))
    m.shell(part, rows + [p[-1:]], {'Head': 1}, paint, mirror=True)


FORE = [{'Shoulder.L': 1}, {'Shoulder.L': 1}, mix('Shoulder.L', 'Upper.L', .5), {'Upper.L': .55, 'Fore.L': .45}, {'Fore.L': 1}, {'Fore.L': 1}, mix('Fore.L', 'Cannon.L', .5), {'Cannon.L': 1}, {'Cannon.L': 1}, mix('Cannon.L', 'ForeFoot.L', .5), {'ForeFoot.L': 1}]
REAR = [mix('Hips', 'Thigh.L', .5), {'Thigh.L': 1}, {'Thigh.L': 1}, mix('Thigh.L', 'Shin.L', .5), {'Shin.L': 1}, {'Shin.L': 1}, mix('Shin.L', 'Hock.L', .5), {'Hock.L': 1}, {'Hock.L': 1}, mix('Hock.L', 'Foot.L', .5), {'Foot.L': 1}]


def limbs(m, fore, hind, paint, rough=.002):
    """Eleven rings a leg, from inside the trunk to inside the hoof: shoulder, upper arm, elbow, forearm, knee, cannon, fetlock, pastern; and hip, thigh, stifle, shank, hock, cannon, fetlock, pastern."""
    m.shell('Legs', [oval(*q) for q in fore], FORE, paint, rough=rough, mirror=True); m.shell('Legs', [oval(*q) for q in hind], REAR, paint, rough=rough, mirror=True)


def ear(m, root, out, wide, long, cup, back, inner, n=(0, .30, .66, 1), shape=(.45, 1, .92), front=(0, 0, 1)):
    """Cupped leaf from root along out, open to the front."""
    out = np.array(out, float); out /= np.linalg.norm(out); f = np.array(front, float); f -= out * (f @ out); f /= np.linalg.norm(f); r = np.cross(out, f); rows = []
    for q, w in zip(n, shape):
        c = np.array(root) + out * long * q; k = cup * w; rows.append([c - f * k, c + f * k * .6 + r * wide * w, c - f * k * .1, c + f * k * .6 - r * wide * w])
    m.shell('Ears', rows + [[np.array(root) + out * long]], [{'Head': .5, 'Ear.L': .5}] + [{'Ear.L': 1}] * 3, lambda c, nn, i: (inner if nn @ f > .25 else back, 1), mirror=True)


# ---- clips

@dataclass
class Style(four.Style):
    soft: float = .03        # height of a walking foot one frame before it lands
    rear: float = 30         # ramming: how far it rises, in degrees
    rise: float = 0          # bounding: height of the ledge in metres
    top: float = .16         # bounding: how far above the ledge the hips fly, in metres
    hit: float = .56         # when a butt lands
    hook: float = 0          # shoving: how hard the horns go up and aside
    low: tuple = (40, 22, 30)  # neck, neck2, head with the horns down
    bulk: float = 1          # leaps and flinches of a heavy body are smaller
    slow: float = 1          # longer clips for a heavy body
    charge: tuple = (2.9, 14, 3 / 14, .16)
    crash: float = 1.0       # stomping: when the forefeet land
    still: object = None     # Standing


def scaled(p, k, only=None):
    """Less of a pose."""
    for b in only or list(p.turns): p.turns[b] = tuple(x * k for x in p.turns.get(b, (0, 0, 0)))
    if only is None:
        p.move *= k; p.feet = {leg: {a: x * k for a, x in f.items()} for leg, f in p.feet.items()}
    return p


def toward(p, q, w):
    """Mix two poses."""
    for b in set(p.turns) | set(q.turns): p.turns[b] = tuple(x + (y - x) * w for x, y in zip(p.turns.get(b, (0, 0, 0)), q.turns.get(b, (0, 0, 0))))
    p.move = p.move * (1 - w) + q.move * w
    for leg in FEET:
        a, b = p.feet.get(leg, {}), q.feet.get(leg, {}); p.feet[leg] = {k: a.get(k, 0) * (1 - w) + b.get(k, 0) * w for k in set(a) | set(b)}
    return p


def watching(s, t, T):
    p = four.standing(s, t, T); p.move[1] += .004 * s.size  # begins and ends in the pose of rest
    return p


def nosing(s, t, T):
    """A goat: head up and cocked, a look to each side, a stamp of one forefoot, quick flicks of the short tail."""
    p = watching(s, t, T); u = t / T; h = s.size; a = K(u, (0, 0), (.12, 0), (.20, 1), (.40, 1), (.47, 0), (1, 0)); b = K(u, (0, 0), (.56, 0), (.63, 1), (.84, 1), (.92, 0), (1, 0))
    p.add(Neck=(-7 * a - 4 * b, 0, 5 * a), Neck2=(-4 * a + 3 * b, 0, 5 * a - 3 * b), Head=(3 * a + 7 * b, 0, 13 * a - 11 * b), Jaw=(3 * b * (1 + sin(tau * 9 * u)), 0), Tail=(-14 * a, 16 * bump(u, .16, .34) * sin(tau * 14 * u)))
    p.move += [0, 0, -.012 * h * a]; q = bump(u, .66, .74) + bump(u, .75, .82); p.feet['RF'] = dict(y=.07 * h * q, fold=42 * q, pitch=26 * q)
    return p


def chewing(s, t, T):
    """A cow: all four feet planted, so that it can be milked. It chews the cud, blinks its ears, and the tail swings at flies."""
    p = four.Pose(); u = t / T; h = s.size; b = sin(tau * 2 * u); chew = sin(tau * 9 * u); stop = 1 - bump(u, .55, .70); a = K(u, (0, 0), (.28, 0), (.36, 1), (.56, 1), (.66, 0), (1, 0)); swat = bump(u, .34, .60)
    p.move += [.008 * h * sin(tau * u), .0022 * h * b, 0]
    p.add(Hips=(0, 0, .5 * sin(tau * u)), Spine=(-.3 * b, 0), Chest=(.5 * b, 0), Belly=(-1.8 * b, 0), Neck=(2 * sin(tau * u) - .5 * b, -7 * a), Neck2=(1.5 * sin(tau * u), -8 * a), Head=(-1.5 * sin(tau * u) + .5 * chew * stop, -7 * a, 3 * a),
          Jaw=((3 + 3 * chew) * stop - 3 * (stop == 1 and u in (0, 1)), 3.5 * sin(tau * 9 * u + 1.2) * stop * min(1, 12 * u, 12 * (1 - u))), Tail=(2 * b + 6 * swat, 4 * sin(tau * u) + 24 * swat * sin(tau * 5 * u)), Tail2=(12 * swat, 30 * swat * sin(tau * 5 * u - 1.1)))
    p.turns['Jaw'] = tuple(x * min(1, 12 * u, 12 * (1 - u)) for x in p.turns['Jaw'])
    ears(p, s, 24 * bump(u, .30, .40) + 20 * bump(u, .42, .50), 26 * bump(u, .10, .20) + 22 * bump(u, .74, .86))
    return p


def brooding(s, t, T):
    """A bull: the low head swings slowly from side to side, the weight goes over from one foreleg to the other, a snort."""
    p = four.Pose(); u = t / T; h = s.size; b = sin(tau * 2 * u); w = sin(tau * u); a = K(u, (0, 0), (.20, 1), (.40, 1), (.62, -1), (.82, -1), (1, 0)); snort = bump(u, .46, .56); swat = bump(u, .62, .84); low = bump(u, 0, 1)
    p.move += [.014 * h * a, .0022 * h * b - .006 * h * abs(a), 0]
    p.add(Hips=(0, 0, 1.2 * a), Spine=(-.3 * b, 0, -.6 * a), Chest=(.5 * b, 1.5 * a, -.6 * a), Belly=(-1.6 * b, 0), Neck=(7 * low - .5 * b, 6 * a), Neck2=(5 * low - 5 * snort, 7 * a), Head=(-5 * low + 9 * snort, 6 * a, -4 * a), Jaw=(3 * snort, 0),
          Tail=(5 * swat, 3 * w + 20 * swat * sin(tau * 5 * u)), Tail2=(10 * swat, 26 * swat * sin(tau * 5 * u - 1.1)))
    ears(p, s, 20 * bump(u, .12, .24) + 18 * snort, 24 * bump(u, .66, .76) + 18 * snort)
    return p


def walking(s, t, T):
    p = four.walking(s, t, T); stride, n, duty, _ = s.walk
    for leg, off in (('LH', 0), ('LF', .25), ('RH', .5), ('RF', .75)): four.drop(p.feet[leg], (t / T - off) % 1, duty, n, s.soft * s.size)
    return p


def galloping(s, t, T):
    """The gallop of four.running, but every foot lands on a whole frame and from above."""
    p = four.running(s, t, T); stride, n, duty, lift = s.run; h = s.size
    for leg, off, reach in (('LH', 0, .05), ('RH', .10, .07), ('LF', .39, .02), ('RF', .50, .05)):
        front = leg[1] == 'F'; ph = (t / T - round(off * n) / n) % 1; f = four.drop(four.feet_cycle(ph, stride * h, duty, lift * h, heel=34, back=70, reach=reach * h), ph, duty, n, s.drop[not front] * h)
        q = f.pop('swing'); f['fold'] = (72 if front else -16) * q; f['blade'] = -f['z'] / (stride * h * duty / 2) * 9; f['x'] = (-1 if leg[0] == 'L' else 1) * .035 * h; p.feet[leg] = f
    return scaled(p, s.calm, ('Hips', 'Spine', 'Chest'))


def charging(s, t, T):
    """A heavy gallop behind lowered horns."""
    p = galloping(replace(s, run=s.charge), t, T); u = t / T; c = lambda at: cos(tau * (u - at)); n, n2, hd = s.low
    p.turns['Neck'] = (n - 4 + 4 * c(.55) - p.turns['Hips'][0], 0, 0); p.turns['Neck2'] = (n2 - 2 * c(.72), 0, 0); p.turns['Head'] = (hd - 4 - 3 * c(.62), 0, 0)
    p.turns['Tail'] = (30 + 8 * c(.2), 0, 0); p.add(Tail2=(14 + 12 * c(.42), 0), Belly=(-2 * c(.55), 0)); p.move[1] -= .012 * s.size
    return p


def leaping(s, t, T):
    p = four.leaping(s, t, T)
    for leg in ('LF', 'RF'): p.feet[leg]['y'] *= 1.36  # drawn up under the chest
    return scaled(p, s.bulk)

def flinching(s, t, T): return scaled(four.hurt(s, t, T), .5 + .5 * s.bulk)


def ramming(s, t, T):
    """Sinks on its haunches, rises on the hind legs with the chin drawn in, then comes down behind the horns with all its weight."""
    p = four.Pose(); h = s.size; e = s.hit; k = lambda *a: K(t, *a); P = s.rear; w = P / 30; up = sin(radians(P)) * s.long
    p.move += [0, h * k((0, 0), (.13, -.085), (.36, -.03 * w), (e - .10, -.03 * w), (e, -.085), (e + .12, -.060), (T, 0)), h * k((0, 0), (.13, -.06), (.36, -.075), (e - .10, -.06), (e, .155), (e + .10, .135), (e + .36, .02), (T, 0))]
    p.add(Hips=(k((0, 0), (.13, 4), (.36, -P), (e - .10, -P - 2), (e, 6), (e + .14, 3), (T, 0)), 0), Spine=(k((0, 0), (.13, 5), (.36, -4 * w), (e - .10, -4 * w), (e, 3), (T, 0)), 0), Chest=(k((0, 0), (.13, 6), (.36, -5 * w), (e - .10, -5 * w), (e, 8), (e + .14, 4), (T, 0)), 0),
          Neck=(k((0, 0), (.13, 14), (.36, 17), (e - .10, 15), (e, 40), (e + .12, 30), (e + .36, 6), (T, 0)), 0), Neck2=(k((0, 0), (.13, 6), (.36, 18), (e - .10, 20), (e, 14), (e + .12, 16), (T, 0)), 0), Head=(k((0, 0), (.13, 8), (.36, 30), (e - .10, 32), (e, 18), (e + .12, 24), (e + .40, -5), (T, 0)), 0),
          Tail=(s.tail * k((0, 0), (.36, -22), (e, -34), (T, 0)), 0))
    ears(p, s, k((0, 0), (.16, 44), (e + .12, 44), (T, 0)))
    for leg, o in (('LF', 0), ('RF', .02)):
        a, b = .15 + o, e + o * .5; c, d = (e + .22, e + .37) if leg == 'LF' else (e + .33, e + .47); again = bump(t, c, d)
        air = k((0, 0), (a, 0), (.36, 1), (e - .09, 1), (b, 0), (T, 0))
        p.feet[leg] = dict(y=h * ((up * 1.15 + (.27 if o else .21)) * air + .05 * again), z=h * (.05 * air + .13 * k((0, 0), (e - .10, 0), (b, 1), (c, 1), (d, 0), (T, 0))), pitch=k((0, 0), (a - .03, 0), (a + .04, 26), (.36, 72), (e - .09, 60), (b, 0), (T, 0)) + 24 * again, fold=(84 + 14 * (o > 0)) * air + 34 * again, blade=k((0, 0), (.36, 6), (e, -4), (T, 0)))
    for leg in ('LH', 'RH'): p.feet[leg] = dict(pitch=k((0, 0), (e - .10, 0), (e, 26), (e + .12, 20), (e + .34, 0), (T, 0)))
    return p


def shoving(s, t, T):
    """The weight goes back and the horns go down, slowly; then the whole body drives forward behind them. hook throws the head up and aside after the hit."""
    p = four.Pose(); h = s.size; e = s.hit; a, b = .56 * e, e - .11; k = lambda *x: K(t, *x); n, n2, hd = s.low; q = s.hook
    p.move += [0, h * k((0, 0), (a, -.055), (b, -.066), (e, -.048), (e + .22, -.030), (T, 0)), h * k((0, 0), (a, -.095), (b, -.115), (e, .135), (e + .14, .125), (e + .50, .02), (T, 0))]
    p.add(Hips=(k((0, 0), (a, -2), (b, -2), (e, 5), (e + .16, 5 - 7 * q), (T, 0)), 0), Spine=(k((0, 0), (a, 4), (b, 4), (e, -1), (T, 0)), 0), Chest=(k((0, 0), (a, 6), (b, 7), (e, 6), (e + .16, 6 - 8 * q), (T, 0)), k((0, 0), (b, -4 * q), (e, 0), (e + .16, 7 * q), (T, 0))),
          Neck=(k((0, 0), (a, n * .82), (b, n), (e, n * .94), (e + .16, n * (.72 - .72 * q)), (T, 0)), k((0, 0), (a, -7 * q), (b, -9 * q), (e, 0), (e + .16, 13 * q), (T, 0))), Neck2=(k((0, 0), (a, n2 * .85), (b, n2), (e, n2 * .9), (e + .16, n2 * (.7 - 1.1 * q)), (T, 0)), k((0, 0), (b, -6 * q), (e, 0), (e + .16, 9 * q), (T, 0))),
          Head=(k((0, 0), (a, hd * .9), (b, hd), (e, hd * .75), (e + .16, hd * (.6 - .9 * q)), (e + .5, -3), (T, 0)), 0, k((0, 0), (a, 7 * q), (b, 10 * q), (e, 0), (e + .16, -24 * q), (T, 0))), Belly=(k((0, 0), (b, 3), (e + .04, -4), (e + .3, 2), (T, 0)), 0),
          Tail=(k((0, 0), (a, 5), (b, -4), (e + .08, 26), (T, 0)), 0), Tail2=(k((0, 0), (b, -6), (e + .14, 30), (e + .5, -6), (T, 0)), 0))
    ears(p, s, k((0, 0), (a * .7, 34), (e + .2, 34), (T, 0)))
    p.feet['LF'] = step(t, b - .06, e + .01, .10 * h, 48) | dict(z=.17 * h * k((0, 0), (b - .06, 0), (e, 1), (e + .40, 1), (e + .62, 0), (T, 0)), blade=k((0, 0), (b, -5), (e, 5), (T, 0)))
    if t > e + .3: p.feet['LF'] |= step(t, e + .40, e + .62, .055 * h)
    p.feet['RF'] = dict(blade=k((0, 0), (b, -7), (e, 7), (T, 0)))
    for leg in ('LH', 'RH'): p.feet[leg] = dict(pitch=k((0, 0), (b, 0), (e, 20), (e + .14, 18), (e + .42, 0), (T, 0)))
    return p


def flight(s):
    """When a bound leaves the ground, where it is highest, when it lands, and its first speed."""
    h = s.size; b = .52; v = sqrt(2 * 9.8 * (s.rise + s.top - .08 * h)); peak = b + v / 9.8
    return b, peak, peak + sqrt(2 * 9.8 * (s.top - .02 * h)) / 9.8, v


def bounding(s, t, T):
    """One high leap from standing onto a ledge: a deep crouch, the forehand goes up, the hind legs throw the body, all feet are drawn in and set down on the edge, the fore ones first."""
    p = four.Pose(); h = s.size; R = s.rise; b, m, c, v = flight(s); a = .38; end = c + .12; k = lambda *x: K(t, *x)
    if t <= a: y = h * K(t, (0, 0), (a, -.24))
    elif t <= b: q = (t - a) / (b - a); D = b - a; y0, y1 = -.24 * h, .08 * h; y = y0 * (1 + 2 * q) * (1 - q) ** 2 + y1 * q * q * (3 - 2 * q) + v * D * q * q * (q - 1)
    elif t <= c: y = .08 * h + v * (t - b) - 4.9 * (t - b) ** 2
    else:
        D = end - c; q = min(1, (t - c) / D); w = v - 9.8 * (c - b); y0, y1 = R + .02 * h, R - .13 * h
        y = y0 * (1 + 2 * q) * (1 - q) ** 2 + w * D * q * (1 - q) ** 2 + y1 * q * q * (3 - 2 * q) if t <= end else R + h * K(t, (end, -.13), (T - .06, 0), (T, 0))
    p.move += [0, y, h * k((0, 0), (a, -.10), (b, .10), (m, .04), (c, .01), (end, .03), (T, 0))]; f = (m - b); steep = min(1., .55 + .3 * R)
    pitch = k((0, 0), (.20, 5), (a, -12 * steep), (b, -40 * steep), (b + .55 * f, -24 * steep), (m, -4), (c, 9), (end, 5), (T, 0))
    p.add(Hips=(pitch, 0), Spine=(k((0, 0), (a, 9), (b, -7), (m, 7), (c, 4), (end, 7), (T, 0)), 0), Chest=(k((0, 0), (a, 7), (b, -5), (m, 5), (end, 5), (T, 0)), 0), Neck=(k((0, 0), (a, 6), (b, 10), (m, 12), (c, -8), (end, 12), (T, 0)), 0), Neck2=(k((0, 0), (a, -4), (b, 6), (m, 6), (end, 6), (T, 0)), 0),
          Head=(k((0, 0), (a, -16), (b, 6), (m, 8), (c, 6), (end, -8), (T, 0)), 0), Tail=(s.tail * k((0, 0), (a, 6), (b, -44), (m, -30), (end, 10), (T, 0)), 0))
    ears(p, s, k((0, 0), (.2, 20), (b, 40), (c, 34), (T, 0)))
    for i, leg in enumerate(FEET):
        front = leg[1] == 'F'; o = .016 * (i % 2); go = (a + .03 if front else b) + o; land = (c - .02 if front else c + .04) + o; to = land - (.17 if front else .22)
        up = y + h * (.27 + s.long * sin(radians(-pitch)) if front else k((0, -.05), (b + .06, .02), (m, .24), (T, .24)))
        out, down = smooth((t - go) / (.15 if front else .09)), smooth((t - to) / (land - to)); high = max(up * out, 0) * (1 - down) + R * down if go < t < land else R * (t >= land)
        p.feet[leg] = dict(y=high, z=h * (k((0, 0), (go, 0), (b + .10, .06), (m, .14), (land, 0), (T, 0)) if front else k((0, 0), (go, 0), (go + .16, -.30), (m, .06), (land, 0), (T, 0))),
                           pitch=k((0, 0), (go, 0), (b + .10, 84), (to, 74), (land, 0), (T, 0)) if front else k((0, 0), (a, 0), (b, 36), (go + .16, 78), (to, 44), (land, 0), (T, 0)), fold=k((0, 0), (go, 0), (b + .10, 92), (to, 70), (land, 0), (T, 0)) if front else k((0, 0), (go, 0), (m, -14), (land, 0), (T, 0)))
    return p


def bound(s):
    b, _, c, _ = flight(s); n = ceil((c + .52) * 30) + 1
    return bounding, n, False, dict(air=[round(b + .016, 3), round(c - .02, 3)], rise=s.rise)


def starting(s, t, T):
    """The horns go down, one forefoot tears the ground twice, the body sinks back and throws itself into the first step of the charge."""
    p = four.Pose(); h = s.size; k = lambda *a: K(t, *a); n, n2, hd = s.low; go = T - .30; one, two = (.34, .68), (.74, 1.08); q = sum(bump(t, a, b) for a, b in (one, two))
    p.move += [h * k((0, 0), (.28, .030), (1.08, .030), (go, 0), (T, 0)), h * k((0, 0), (.30, -.045), (1.08, -.050), (go, -.105), (T, 0)), h * k((0, 0), (.30, -.045), (1.08, -.055), (go, -.145), (T, 0))]
    p.add(Hips=(k((0, 0), (.3, 1), (go, -3), (T, 0)), 0, -1.5 * k((0, 0), (.28, 1), (1.08, 1), (go, 0), (T, 0))), Spine=(k((0, 0), (go, 6), (T, 0)), 0), Chest=(k((0, 0), (.3, 6), (go, 8), (T, 0)) + 1.5 * q, 0), Neck=(k((0, 0), (.32, n), (go, n * 1.05), (T, 0)) - 4 * q, k((0, 0), (.34, -5), (.70, 5), (1.06, -5), (go, 0), (T, 0))),
          Neck2=(k((0, 0), (.32, n2), (go, n2), (T, 0)), 0), Head=(k((0, 0), (.32, hd), (go, hd), (T, 0)) + 4 * q, 0, k((0, 0), (.34, 6), (.70, -6), (1.06, 6), (go, 0), (T, 0))), Belly=(3 * q, 0), Tail=(k((0, 0), (.4, 8), (go, -5), (T, 0)), 14 * k((0, 0), (.3, 1), (1.1, 1), (go, 0), (T, 0)) * sin(tau * 1.6 * t)), Tail2=(k((0, 0), (.4, 10), (go, -8), (T, 0)), 0))
    ears(p, s, k((0, 0), (.25, 32), (go, 34), (T, 0)))
    x = [f for a, b in (one, two) for f in ((a, 0), (a + .13, .14), (a + .16, .14), (b - .06, -.17))]; far = K(t, (0, 0), *x, (two[1], -.17), (two[1] + .14, 0), (T, 0))
    lift = sum(.085 * bump(t, a, a + .16) + .004 * (a < t < b + .14) for a, b in (one, two)) + .05 * bump(t, two[1], two[1] + .14)
    p.feet['RF'] = dict(z=h * far, y=h * lift, pitch=sum(K(t, (a, 0), (a + .08, 26), (a + .15, -8), (b - .10, 34), (b, 0)) for a, b in (one, two)) + 24 * bump(t, two[1], two[1] + .14), fold=sum(52 * bump(t, a, a + .17) for a, b in (one, two)) + 30 * bump(t, two[1], two[1] + .14))
    w = smooth((t - go) / (T - go))
    if w: q = charging(s, 0., (s.charge[1]) / 30); toward(p, q, w)
    for leg, lead in (('LF', 0), ('RF', .03), ('LH', .13), ('RH', .10)):  # each foot leaves the ground before it goes to its place in the first step
        if t > go + lead and t < T: p.feet[leg]['y'] = p.feet[leg].get('y', 0) + .07 * h * bump(t, go + lead, T)
        elif go < t <= go + lead: p.feet[leg] = {}
    return p


def stomping(s, t, T):
    """The forehand rises, hangs for a moment, and both forefeet crash down."""
    p = four.Pose(); h = s.size; e = s.crash; k = lambda *a: K(t, *a); P = s.rear; a = .30; b = .74 * e; w = e - .12; up = sin(radians(P)) * s.long
    p.move += [0, h * k((0, 0), (a - .04, -.075), (b, -.050), (w, -.045), (e, -.10), (e + .12, -.115), (e + .42, -.02), (T, 0)), h * k((0, 0), (a - .04, -.05), (b, -.075), (w, -.065), (e, .045), (e + .3, .02), (T, 0))]
    p.add(Hips=(k((0, 0), (a - .04, 4), (b, -P), (w, -P - 1.5), (e, 5), (e + .14, 3), (T, 0)), 0), Spine=(k((0, 0), (a, 4), (b, -3), (e, 4), (T, 0)), 0), Chest=(k((0, 0), (a, 6), (b, -4), (w, -4), (e, 7), (e + .16, 8), (T, 0)), 0), Belly=(k((0, 0), (b, 3), (e + .05, -6), (e + .22, 4), (T, 0)), 0),
          Neck=(k((0, 0), (a - .04, 16), (b, -2), (w, -4), (e, 26), (e + .13, 34), (e + .5, 6), (T, 0)), 0), Neck2=(k((0, 0), (a, 8), (b, 4), (e, 10), (e + .13, 14), (T, 0)), 0), Head=(k((0, 0), (a, 6), (b, 20), (w, 20), (e, -4), (e + .13, 4), (T, 0)), 0), Jaw=(k((0, 0), (e, 0), (e + .10, 9), (e + .4, 0), (T, 0)), 0),
          Tail=(k((0, 0), (b, -4), (e + .10, 34), (T, 0)), 0), Tail2=(k((0, 0), (b, -6), (e + .16, 36), (e + .6, -6), (T, 0)), 0))
    ears(p, s, k((0, 0), (a, 30), (e + .2, 34), (T, 0)))
    for leg, o in (('LF', 0), ('RF', .03)):
        i = a - .04 + o; air = k((0, 0), (i, 0), (b, 1), (w, 1), (e, 0), (T, 0))
        p.feet[leg] = dict(y=h * (up * 1.1 + (.22 if o else .17)) * air, z=h * k((0, 0), (i, 0), (b, .10), (w, .13), (e, 0), (T, 0)), pitch=k((0, 0), (i - .03, 0), (i + .05, 24), (b, 66), (w, 40), (e, 0), (T, 0)), fold=(80 + 12 * (o > 0)) * air)
    for leg in ('LH', 'RH'): p.feet[leg] = {}
    return p


def clips(s):
    """name: (function, frames, loops, more) of the ten."""
    n = lambda q: round((q - 1) * s.slow) + 1; go = lambda q: four.pace(s, q); run = four.cantering if s.bulk < 1 else galloping; leap = leaping, n(31), False; hit = shoving if s.rear == 0 or s.bulk < 1 else ramming
    return {'Standing': (s.still or watching, n(121), True, {}), 'Eating': (four.eating, n(121), True, {}), 'Walking': (walking, s.walk[1] + 1, True, go(s.walk)), 'Running': (run, s.run[1] + 1, True, go(s.run)), 'Leaping': (*leap, dict(air=four.aloft(leaping, s, n(31)))),
            'Striking': (hit, round((s.hit + (.62 if hit is ramming else .80)) * 30) + 1, False, dict(hits=[round(s.hit, 4)], by='Brow')), 'Casting': (four.casting, 61, True, {}), 'Hurt': (flinching, n(17), False, {}),
            'Falling': (four.buckling, n(40), False, {}), 'Rising': (four.rising_front, n(70), False, {})}


def build(here, kind, model, rig, table, style, anchors, extras, held=()):
    """finish.build, with the ends of clips it does not know: a bound ends rise above Standing, ChargeStart in the first pose of Charge. Charge also has to pass the test of the gaits."""
    old = finish.seams

    def seams(rig, parts, clips, shoulder):
        plain = {}; far = lambda a, b: max(np.linalg.norm(skin(rig, p, *a) - skin(rig, p, *b), axis=1).max() for p in parts.values()) * 1000
        for name, (frames, more) in clips.items():
            if name in ('Bound', 'Hop'): frames = frames[:-1] + [(frames[-1][0], frames[-1][1] - [0, more['rise'], 0])]
            if name == 'ChargeStart':
                a, b = far(frames[0], clips['Standing'][0][0]), far(frames[-1], clips['Charge'][0][0])
                if max(a, b) > 1: print('SEAM', name, dict(start=round(float(a), 1), end=round(float(b), 1)), 'mm')
            else: plain[name] = frames, more
        old(rig, parts, plain, shoulder)
        if 'Charge' in clips: print('Charge takes the place of Running:'); old(rig, parts, {k: plain[k] for k in ('Standing', 'Walking')} | {'Running': clips['Charge']}, shoulder)
    finish.seams = seams
    try: finish.build(here, kind, model, rig, table, style, anchors, extras, held=held)
    finally: finish.seams = old
