"""Bodies on two legs with arms, on the joints of the humans: solver for legs and arms, gaits, the ten common clips and blocks for moves.
Lengths are shares: of the leg (thigh + shin) for hips, feet and spots, of the arm (upper arm + forearm) for hands. Degrees, seconds.

Channels of a pose. A side ends in L or R; the first number of a side counts to the outside.
hips  way of the hips (left, up, ahead)          lean, chest, head  turns against the world (pitch, yaw, roll)     jaw  opens by degrees
hand  wrist from the shoulder (out, up, ahead), up is the sky, ahead turns with the chest        elbow, knee  where they point
spot  (out, up, ahead, share): palm at this place of the world      mouth  share in which the palm goes to the mouth
aim   (out, up, ahead, share): where the thing in the hand points, turns with the chest           wrist  turns of the hand
foot  way of the foot (out, up, ahead)           toe  (pitch, yaw to the outside); pitch lifts the heel, below 0 the toes
open  opens the fingers by degrees, for joints Fingers.L and Fingers.R
shrug (up, ahead) lifts a shoulder by degrees, for joints Shoulder.L and Shoulder.R that carry the upper arms; they also follow the hand by themselves
both  (share, gap): the left hand holds the thing in the right hand, gap further along it
In keys and gaits hips, lean, chest, head, foot and toe count from the stance of the Style, all others are plain values."""
from dataclasses import dataclass, field, replace
from math import asin, cos, degrees, pi, radians, sin, tau

import numpy as np

import finish
import rig
import upright
from motion import K, bump, smooth
from rig import Leg, between, rx, ry, rz, turn
from upright import GRIP, PALM, TALL, arc

SIDE = (('L', '.L', 1), ('R', '.R', -1))
WIDE = dict(hips=3, lean=3, chest=3, head=3, jaw=1, both=2, hand=3, elbow=3, spot=4, mouth=1, aim=4, wrist=3, open=1, shrug=2, foot=3, toe=2, knee=3)
ADD = ('hips', 'lean', 'chest', 'head', 'foot', 'toe')
AXIS = np.array(GRIP) / np.linalg.norm(GRIP)


def kind(c): return c if c in WIDE else c[:-1]
def unit(v): v = np.array(v, float); return v / (np.linalg.norm(v) or 1)


def frame(d, pole):
    d = unit(d); n = unit(np.cross(d, pole)); return np.stack([d, n, np.cross(n, d)], 1)


def toes(J, ahead, high, out=21):
    """Adds Toes.L and Toes.R, ahead of the ankle, so that the heel can lift while the toes stay flat. out: how far the feet point to the side."""
    for _, s, m in SIDE:
        a = np.array(J['Foot' + s][1]); J['Toes' + s] = 'Foot' + s, a * [1, 0, 1] + [m * sin(radians(out)) * ahead, high, cos(radians(out)) * ahead]
    return J


class Pose(rig.Pose):
    """q: the channels, all plain values. steady: directions of the elbows and turns of the hands from steady(). turns: local turns of all other joints, and on top of the solved ones.
    high: height of the hips in metres in place of floor, for frames in which hands and feet carry the body."""
    def __init__(self, q, rig):
        super().__init__(); self.q = q; self.move = np.array(q['hips'], float) * rig.leg; self.set = {}; self.steady = {}; self.high = None
        for t, _, m in SIDE:
            x, y, z = (float(v) * rig.leg for v in q['foot' + t]); self.feet[t] = dict(x=m * x, y=y or (1e-9 if q['toe' + t][0] < -.01 or q['toe' + t][0] > 55 else 0.), z=z)


class Rig(rig.Rig):
    """tip, heel: from the ankle to the tip of the toes and to the heel, along the foot. out: how far the feet point to the side at rest.
    palm: size of the hands against those of a human of this height. flat: least height of a palm over the ground."""
    def __init__(self, J, tip, heel, out=21, palm=1., flat=.02):
        super().__init__(J, {}); at = self.at; span = lambda *b: sum(np.linalg.norm(at[y] - at[x]) for x, y in zip(b, b[1:]))
        self.leg, self.arm, self.high, self.flat = span('Thigh.L', 'Shin.L', 'Foot.L'), span('UpperArm.L', 'Forearm.L', 'Hand.L'), at['Hips'][1], flat; self.heel, self.palm = {}, {}; self.clear = 0.; k = palm * (at['Head'][1] + .245 * at['Hips'][1] / .89) / 1.785
        for t, s, m in SIDE:
            a = at['Foot' + s] * [1, 0, 1]; d = np.array([m * sin(radians(out)), 0, cos(radians(out))]); self.heel[t] = a - d * heel
            self.pin = getattr(self, 'pin', {}); self.pin[t] = at.get('Toes' + s, a + d * tip); self.legs[t] = Leg(['Thigh' + s, 'Shin' + s, 'Foot' + s] + ['Toes' + s] * ('Toes' + s in at), self.pin[t] * [1, 0, 1], ()); up = np.array([0, 1, 0]); hi = at['Foot' + s][1]; self.block = getattr(self, 'block', {}); self.block[t] = np.array([self.heel[t], self.heel[t] + up * hi * .7, a + d * tip * .2 + up * hi * 1.15]), np.array([self.pin[t] * [1, 0, 1], a + d * tip, a + d * tip * .85 + up * hi * .4]); self.long = tip - np.linalg.norm((self.pin[t] - a) * [1, 0, 1]); self.palm[t] = np.array(PALM[s]) * k

    def limb(self, W, P, base, up, bones, goal, pole, rest):
        """Two bones to a goal; they turn so that the middle joint always bends the same way. Returns how far the goal is out of reach."""
        a, b, c = bones; at = self.at; root = P[a] = P[up] + W[up] @ (at[a] - at[up]); A, B = np.linalg.norm(at[b] - at[a]), np.linalg.norm(at[c] - at[b]); far = np.linalg.norm(goal - root)
        P[b], P[c] = upright.limb(root, goal, pole, A, B); n = unit(np.cross(P[c] - root, pole))
        # both bones share the hinge of the elbow or the knee, also when one of them swings past the pole; against the pole alone it would turn over there
        line = (lambda d: np.stack([(d := unit(d)), n, np.cross(n, d)], 1)) if up in self.hinged or up.startswith('Shoulder') else lambda d: (f := frame(d, pole)) * (1, *[1 if f[:, 1] @ n >= 0 else -1] * 2)   # legs: against the pole, on the side of the hinge
        W[a] = line(P[b] - root) @ frame(at[b] - at[a], rest).T; W[b] = line(P[c] - P[b]) @ frame(at[c] - at[b], rest).T
        return far - (A + B - .004)

    def legged(self, W, P, q, t, s, m, move):
        """One leg to its planted foot. Override this for another kind of leg."""
        x, y, z = np.array(q['foot' + t]) * self.leg; pitch, yaw = q['toe' + t]; at, foot = self.at, 'Foot' + s; F = ry(yaw * m) @ rx(pitch); pin = self.pin[t] if pitch >= 0 else self.heel[t]
        goal = pin + [m * x, y, z] + F @ (at[foot] - pin); flip = np.array([m, 1, 1]); G = F
        if 'Toes' + s in at: free = degrees(asin(min(1, max(0, y) * .3 / (self.long + 1e-6)))); G = ry(yaw * m) @ rx(pitch if pitch < 0 else max(min(pitch * .8, free), pitch - 58))
        if pitch > 58 or self.clear:  # a foot that lies on its back: no corner below the ground
            a, b = self.block[t]; low = min(goal[1] + ((a - at[foot]) @ F[1]).min(), (goal + F @ (self.pin[t] - at[foot]))[1] + ((b - self.pin[t]) @ G[1]).min()); goal[1] += max(0, self.clear - low)
        miss = self.limb(W, P, None, 'Hips', ['Thigh' + s, 'Shin' + s, foot], goal, unit(np.array(q['knee' + t]) * flip), np.array([.12 * m, 0, 1])); W[foot] = F
        if 'Toes' + s in at: W['Toes' + s] = G
        if miss > 2e-4: self.short.append((t, round(float(miss), 4)))

    def armed(self, W, P, q, t, s, m, held):
        """One arm. held: (palm, direction, share) when it grips the thing in the other hand."""
        flip = np.array([m, 1, 1]); hand = 'Hand' + s; Y = ry(q['chest'][1]); up = self.parent['UpperArm' + s]
        if up != 'Chest': self.shoulder(W, P, q, t, s, m, Y)
        root = P[up] + W[up] @ (self.at['UpperArm' + s] - self.at[up]); plain = root + Y @ (np.array(q['hand' + t]) * flip) * self.arm
        pole = Y @ (np.array(q['elbow' + t]) * flip); w = np.array(q['wrist' + t]) * [1, m, m]; aim = np.array(q['aim' + t]); spot = np.array(q['spot' + t]); mouth = q['mouth' + t][0]; H = np.eye(3); palm = self.palm[t]; pole = self.fixed.get('Elbow' + s, pole); fixed = self.fixed.get(hand); H = H if fixed is None else fixed
        for _ in range(self.rounds):
            p = plain + H @ palm; p = p + (spot[:3] * flip * self.leg - p) * spot[3]
            if mouth: p = p + (P['Head'] + W['Head'] @ self.lips - p) * mouth
            if held: p = p + (held[0] - p) * held[2]
            p = self.fixed.get('Palm' + s, p); goal = (p - H @ palm); goal[1] = max(goal[1], self.least(t, H)); self.limb(W, P, None, up, ['UpperArm' + s, 'Forearm' + s, hand], goal, pole, np.array([.35 * m, 0, -1]))
            if fixed is not None: continue
            H = W['Forearm' + s] @ turn(*w)
            for d, x in ((Y @ (aim[:3] * flip), aim[3]), (held[1], held[2]) if held else (None, 0)):
                if x > 0: H = between(H, self.grip(W, P, H, unit(d), t, s, m), min(x, 1))
        if 'Fingers' + s in self.at: W['Fingers' + s] = H @ turn(0, 0, m * q['open' + t][0])
        W[hand] = H; return P[hand] + H @ palm, H @ AXIS

    def shoulder(self, W, P, q, t, s, m, Y):
        """The shoulder blade goes along with the hand: up with a raised one, ahead with one that reaches. At the stance it lies as modelled."""
        j = 'Shoulder' + s; flip = np.array([m, 1, 1]); P[j] = P['Chest'] + W['Chest'] @ (self.at[j] - self.at['Chest']); root = P['Chest'] + W['Chest'] @ (self.at['UpperArm' + s] - self.at['Chest']); spot = np.array(q['spot' + t]); hand = np.array(q['hand' + t])
        hand = hand + (flip * (Y.T @ (spot[:3] * flip * self.leg - root)) / self.arm - hand) * spot[3]; d = hand - self.ease[t]; up, ahead = q['shrug' + t]
        W[j] = W['Chest'] @ ry(-m * (ahead + 16 * np.tanh(d[2] * .9))) @ rz(m * (up + 24 * np.tanh(d[1] * .75)))

    ease = {}   # hands of the stance, set by Style
    rounds = 5   # of the solver of an arm
    hinged = ('Chest',)   # limbs whose bones share a hinge, by the joint that carries them
    def least(self, t, H): return self.flat   # height of the wrist that keeps the hand out of the ground
    def grip(self, W, P, H, d, t, s, m): return arc(H @ AXIS, d) @ H   # the hand H turned so that the thing in it points along d

    lips = np.array([0, .053, .122])

    def solve(self, pose):
        q = pose.q; at = self.at; I = np.eye(3); hips, chest, head = (turn(*q[k]) for k in ('lean', 'chest', 'head')); W = dict(Hips=hips, Spine=between(hips, chest, .47), Chest=chest, Neck=between(chest, head, .5), Head=head); P = dict(Hips=at['Hips'] + pose.move)
        for a, b in (('Hips', 'Spine'), ('Spine', 'Chest'), ('Chest', 'Neck'), ('Neck', 'Head')): P[b] = P[a] + W[a] @ (at[b] - at[a])
        self.clear = .001 * min(1, pose.floor * 5); self.fixed = pose.steady
        for t, s, m in SIDE: self.legged(W, P, q, t, s, m, pose.move)
        palm, way = self.armed(W, P, q, 'R', '.R', -1, None); share, gap = q['both']; self.armed(W, P, q, 'L', '.L', 1, (palm + way * gap * self.arm, way, share) if share > 0 else None)
        W['Jaw'] = head @ rx(q['jaw'][0]); R = {}
        for k in self.names:
            p = self.parent[k]
            if k not in W: W[k] = W[p] @ pose.set.get(k, I)
            R[k] = W[p].T @ W[k] if p else W[k]
            if k in pose.turns: R[k] = R[k] @ turn(*pose.turns[k])
        return R, pose.move


@dataclass
class Gait:
    """A loop that travels. Pairs are (left, right), so that a gait may be uneven."""
    stride: float                          # way of a round
    frames: int
    duty: tuple = (.62, .62)               # share on the ground
    off: float = .5                        # when the right foot lands
    lift: tuple = (.10, .10)
    heel: tuple = (42, 42)                 # heel up as the foot leaves
    back: tuple = (58, 58)                 # most in the air
    land: tuple = (-12, -12)               # toes up as it lands
    peel: float = .55                      # share of the time on the ground after which the heel lifts
    reach: tuple = (0., 0.)                # middle of the step
    drop: float = .05                      # how high the foot still is one frame before it lands
    narrow: float = .5                     # share of the stance width that is left
    toe: tuple = (0, 0)
    low: float = .04
    bob: float = .02                       # up over the standing foot; below 0 for a run, that is up in the air
    sway: float = .04
    twist: float = 8                       # hips
    turn: float = 10                       # chest, against the hips
    tilt: float = 3                        # the free hip drops
    sink: float = 0.                       # drops over the right foot, for a limp
    lurch: tuple = (0, 0, 0)               # and the chest with it
    hips: float = 0.                       # hips ahead of the feet
    lean: float = 4
    chest: float = 6
    look: float = 0
    nod: float = 2
    hands: tuple = None                    # middle of the swing, None: the hands of the stance; or a pair (left, right)
    elbows: tuple = None
    swing: tuple = (.24, .24)
    rise: float = .12                      # the hand comes up in front
    out: float = .03                       # and in
    lag: float = .06                       # arms after legs, share of a round
    over: dict = field(default_factory=dict)  # channels that stay as they are, such as an arm with a load
    also: object = None                    # fn(q, u): last word on the channels


@dataclass
class Style:
    rig: Rig
    walk: Gait
    run: Gait
    low: float = .05                       # stance: hips lowered
    back: float = 0.                       # hips behind the feet
    lean: tuple = (4, 0, 0)
    stoop: tuple = (10, 0, 0)              # turn of the chest
    look: tuple = (4, 0, 0)                # turn of the head
    hands: tuple = ((.18, -.93, .10), (.18, -.93, .10))
    elbows: tuple = ((.35, 0, -1), (.35, 0, -1))
    feet: tuple = ((.03, .06), (.03, -.06))  # out, ahead
    toe: tuple = (0, 0)
    knees: tuple = ((.30, 0, 1), (.30, 0, 1))
    more: dict = field(default_factory=dict)   # more channels of the stance, such as aimR
    slow: float = 1.                       # a heavy body takes longer: all common clips
    wind: float = .36                      # sign before a blow
    blow: float = .09                      # the blow itself
    breath: float = 1.
    alert: float = 1.                      # how much it looks about and shifts its weight
    leap: float = .22
    late: dict = field(default_factory=dict)   # seconds by which channels come after the body, below 0 before it: {'hips': -.03, 'head': .08}. Hits, holds and both ends stay
    eat: str = 'L'                         # hand that eats
    cast: dict = field(default_factory=dict)   # channels of Casting

    def __post_init__(self):
        b = dict(hips=(0, -self.low, -self.back), lean=self.lean, chest=self.stoop, head=self.look, jaw=(0,), both=(0, 0))
        for i, t in enumerate('LR'): b |= {'hand' + t: self.hands[i], 'elbow' + t: self.elbows[i], 'spot' + t: (0, 0, 0, 0), 'mouth' + t: (0,), 'aim' + t: (0, -.57, .82, 0), 'wrist' + t: (0, 0, 0), 'open' + t: (0,), 'shrug' + t: (0, 0), 'foot' + t: (self.feet[i][0], 0, self.feet[i][1]), 'toe' + t: (0, self.toe[i]), 'knee' + t: self.knees[i]}
        self.base = {k: np.array(v, float) for k, v in (b | self.more).items()}; self.rig.ease = {t: self.base['hand' + t] for t in 'LR'}

    def down(self, y): return y - self.rig.high / self.rig.leg + self.low
    """Way of the hips in a key that puts them y leg lengths above the ground."""


def full(s, q):
    """A pose from channels as in a key."""
    out = {k: v.copy() for k, v in s.base.items()}
    for k, v in q.items(): out[k] = out[k] + v if kind(k) in ADD else np.array(v, float)
    return Pose(out, s.rig)


def key(s, h=None, z=0., x=0., lean=None, chest=None, head=None, **q):
    """One key in plain numbers. h: hips above the ground in legs, z and x: their way ahead and to the left. lean, chest, head: turns against the world, not against the stance."""
    if h is not None: q['hips'] = (x, s.down(h), z)
    for c, v in (('lean', lean), ('chest', chest), ('head', head)):
        if v is not None: q[c] = tuple(np.array((*v, 0, 0)[:3], float) - s.base[c])
    return q


def tramp(s, S, frames, spans, lift, pitch, rows, wide=(1., 1.), out=(0., 0.)):
    """Entry for a gait with uneven steps, any number in one round of S legs. spans, lift: of each foot, for tread; pitch: (lands, leaves, most in the air) of each foot; wide: share of the stance width that is left, out: how far a foot swings out;
    rows: {channel: [(place in the round, key)]}, hips, lean, chest and head in the plain numbers of key: (h, z, x) and turns against the world."""
    from motion import ring_of, tread
    plain = {c: [(u, key(s, *v)['hips'] if c == 'hips' else key(s, **{c: v})[c] if c in ('lean', 'chest', 'head') else v) for u, v in row] for c, row in rows.items()}; base = s.base
    def fn(style, t, T):
        u = t / T; q = {c: np.array(ring_of(u, *row)) for c, row in plain.items()}
        for i, side in enumerate('LR'):
            z, y, w, j = tread(u, S, spans[i], lift[i]); a, b, _ = spans[i][j]; land, off, most = pitch[i]; x = 0.
            if w is None: f = ((u - a) % 1) / (b - a); f = 0. if f > 1.001 else f; p = land * (1 - smooth(f / .25)) + off * smooth((f - .5) / .5)
            else: p = K(w, (0, off), (.28, most), (.86, land), (1, land)); y = max(y, 1e-5); x = out[i] * sin(pi * w)
            q['foot' + side] = np.array([base['foot' + side][0] * (wide[i] - 1) + x, y, z - base['foot' + side][2]]); q['toe' + side] = (p, -base['toe' + side][1])
        return full(s, q)
    return fn, frames + 1, True, dict(stride=round(S * s.rig.leg, 4), speed=round(S * s.rig.leg * 30 / frames, 3))


def flip(keys):
    """Keys or steps for the other side."""
    if isinstance(keys, dict):
        out = {}
        for k, v in keys.items():
            if k == 'both': raise ValueError('a grip with both hands has no twin')
            out[k if k in WIDE else k[:-1] + 'RL'[k[-1] == 'R']] = (-v[0], *v[1:]) if k == 'hips' else (v[0], -v[1], -v[2]) if k in ('lean', 'chest', 'head') else v
        return out
    return [(q[0], flip(q[1])) if isinstance(q[1], dict) else ('R' if q[0] == 'L' else 'L', *q[1:]) for q in keys]


def curve(s, c, keys, T, loop, pins=()):
    """(time, value) of one channel through all keys that name it. Before the first and after the last lies the stance."""
    row = [(t, tuple(float(x) for x in np.atleast_1d(q[c]))) for t, q in keys if c in q]; rest = (0.,) * WIDE[kind(c)] if kind(c) in ADD else tuple(s.base[c])
    still = lambda v: (*v[:3], 0.) if kind(c) in ('spot', 'aim') and not rest[3] else rest
    late = s.late.get(c, s.late.get(kind(c), 0))
    if late and not loop: row = [(t + late * min(1, min(abs(t - p) for p in (0, T, *pins)) / (2.5 * abs(late))), v) for t, v in row]
    if row[0][0] > 0: row.insert(0, (0., still(row[0][1])))
    if abs(T - row[-1][0]) < .034 and (len(row) < 2 or row[-2][0] < T - .034): row[-1] = T, row[-1][1]  # the clip ends on a whole frame
    if row[-1][0] < T: row.append((T, row[0][1] if loop else still(row[-1][1])))
    return row


STEP = 38


def act(s, keys, steps=(), hits=None, by=None, hold=None, shake=(), waves=(), loop=False, floor=0., end=None, **more):
    """A clip from key poses: an entry of the table. keys: [(seconds, {channel: value})]; a key names only the channels that it sets, so that hips, chest and hand can turn at different times.
    steps: [(side, from, to, out, ahead, lift[, yaw])], the foot goes to that place, counted from its stance. hold: [from, to], part that goes round.
    shake: [(channel, size, times a second, from, to)] fades in and out; waves: [(channel, size, rounds, phase)] goes round within hold, or within a loop. end: seconds of the clip."""
    n = round((end or keys[-1][0]) * 30); T = n / 30; tracks = {c: curve(s, c, keys, T, loop, [*(hits or ()), *(hold or ())]) for c in sorted({c for _, q in keys for c in q})}; hold = [round(round(x * 30) / 30, 4) for x in hold] if hold else None; a, b = hold or (0, T); cache = {}

    def fn(style, t, _):
        q = {c: np.array([K(t, *((x, v[i]) for x, v in row)) for i in range(WIDE[kind(c)])]) for c, row in tracks.items()}; put = lambda c, v: q.__setitem__(c, q.get(c, np.zeros(WIDE[kind(c)]) if kind(c) in ADD else s.base[c]) + v)
        for c, size, hz, x, y in shake: put(c, np.atleast_1d(np.array(size, float)) * sin(tau * hz * (t - x)) * bump(t, x, y))
        if a <= t <= b:
            for c, size, rounds, ph in waves: put(c, np.atleast_1d(np.array(size, float)) * (sin(tau * (rounds * (t - a) / (b - a) + ph)) - sin(tau * ph)))
        for side in 'LR':
            x = z = yaw = 0.; y = pitch = 0.
            for w, t0, t1, out, ahead, lift, *yw in steps:
                if w != side or t <= t0: continue
                u = min(1, (t - t0) / (t1 - t0)); g = smooth(u); x += (out - x) * g; z += (ahead - z) * g; yaw += ((yw[0] if yw else yaw) - yaw) * g
                if u < 1: y = lift * sin(pi * u ** .8) ** 1.1; pitch = K(u, (0, 0), (.30, STEP * min(1, lift / .10)), (.82, -7), (1, 0))
            if any(w[0] == side for w in steps): put('foot' + side, (x, y, z)); put('toe' + side, (pitch, yaw))
        p = full(s, q); p.floor = floor(t) if callable(floor) else floor; return p
    more = {k: v for k, v in dict(hits=[round(h, 4) for h in hits] if hits else None, by=by, hold=hold).items() if v is not None} | more
    return fn, n + 1, loop, more


def rest(entry, h):
    """A hit that lies between two pictures: both show its pose, so that the game meets the very place between them."""
    fn, n, loop, more = entry; return (lambda st, t, T: fn(st, h if abs(t - h) < .018 else t, T)), n, loop, more


def layer(s, entry, **rows):
    """More on top of a clip: {channel: ((seconds, value), ..)}, 0 before the first and after the last. Feet, hits and places of the hands stay."""
    fn, n, loop, more = entry
    def f(st, t, T):
        p = fn(st, t, T)
        for c, row in rows.items():
            v = np.array([K(t, (row[0][0] - .10, 0), *((x, q[i]) for x, q in row), (row[-1][0] + .25, 0)) for i in range(len(row[0][1]))]); p.q[c] = p.q[c] + v
            if c == 'hips': p.move = p.move + v * s.rig.leg
        return p
    return f, n, loop, more


def fingers(J, knuckle=(.030, -.045)):
    """Adds Fingers.L and Fingers.R at the knuckles; knuckle: (out, up) from the joint of the hand."""
    for _, s, m in SIDE: J['Fingers' + s] = 'Hand' + s, np.array(J['Hand' + s][1]) + [m * knuckle[0], knuckle[1], 0]
    return J


def aloft(entry, s, *more):
    """Adds air: the seconds in which no foot is on the ground."""
    fn, n, loop, extra = entry; free = [i / 30 for i in range(n) if all(f['y'] > 1e-6 for f in fn(s, i / 30, (n - 1) / 30).feet.values())]
    last = next((a for a, b in zip(free, free[1:]) if b - a > .05), free[-1]); return fn, n, loop, dict(extra, air=[round(free[0], 3), round(last, 3)])


# --- gaits

def going(s, g):
    """Entry of the table for a gait."""
    n = g.frames; whole = lambda x: round(x * n) / n; duty = [whole(d) for d in g.duty]; off = (0., whole(g.off)); mid = duty[0] / 2; h = s.base

    def fn(style, t, T):
        u = t / T; w = tau * u; over = cos(w - tau * mid); twice = cos(2 * (w - tau * mid)); right = (1 + cos(w - tau * (off[1] + duty[1] / 2))) / 2; c = cos(w - .25)
        q = dict(hips=(g.sway * over, s.low - g.low + g.bob * twice - g.sink * right, s.back + g.hips), lean=(g.lean, -g.twist * cos(w), g.tilt * over), chest=np.array([g.chest + g.nod * twice, g.turn * c, -.6 * g.tilt * over]) + np.array(g.lurch) * right,
                 head=np.array([g.look, 0, 0]) + np.array(g.lurch) * .4 * right)
        for i, (side, _, m) in enumerate(SIDE):
            d, ph = duty[i], (u - off[i]) % 1; ph = 0. if ph > 1 - 1e-9 else ph; half = g.stride * d / 2; land, heel = g.land[i], g.heel[i]
            if ph <= d + 1e-9:
                f = ph / d; z = half - g.stride * ph; y = 0.; pitch = land * (1 - smooth(f / .22)) if land < 0 and f < .22 else heel * smooth((f - g.peel) / (1 - g.peel))
            else:
                v = (ph - d) / (1 - d); k = -g.stride * (1 - d); z = -half * (1 + 2 * v) * (1 - v) ** 2 + k * v * (1 - v) ** 2 + half * v * v * (3 - 2 * v) + k * v * v * (v - 1)
                y = g.lift[i] * sin(pi * v ** .85) ** 1.25 + g.drop * K((1 - ph) * n, (0, 0), (1, 1), (.5 * (1 - d) * n, 0)); pitch = K(v, (0, heel), (.28, g.back[i]), (.86, land), (1, land))
            q['foot' + side] = np.array([h['foot' + side][0] * (g.narrow - 1), y, z + g.reach[i] - h['foot' + side][2]]); q['toe' + side] = (pitch, g.toe[i] - h['toe' + side][1])
            e = -m * cos(w - tau * g.lag) * (1 if g.off == .5 else 1); base = np.array(h['hand' + side] if g.hands is None else g.hands[i] if np.ndim(g.hands) == 2 else g.hands, float)
            q['hand' + side] = base + [-g.out * max(e, 0), g.rise * (e + 1) / 2 * (1 + .3 * e), g.swing[i] * e]
            if g.elbows is not None: q['elbow' + side] = g.elbows[i] if np.ndim(g.elbows) == 2 else g.elbows
        q |= {k: np.array(v, float) for k, v in g.over.items()}
        if g.also: g.also(q, u)
        return full(s, q)
    L = s.rig.leg; return fn, n + 1, True, dict(stride=round(g.stride * L, 4), speed=round(g.stride * L * 30 / n, 3))


def paces(s, body, swing, way=(0., 0.), turn=0., lift=(.10, .10), land=(0., 0.), off=(20., 20.), home=((0., 0.), (0., 0.)), high=(20., 20.), front=(0., 0.)):
    """Feet for a loop that goes aside, back or round on the spot; body: an entry from act with loop=True that moves the rest. way: (to the left, ahead) in legs for a round, turn: degrees to the left for a round.
    swing: ((from, to), (from, to)), when the left and the right foot are in the air. lift, land, off, high: height, and pitch as a foot lands, leaves and flies (above 0: on its toes). home: (out, ahead) from the stance. front: how far a foot goes round ahead of the other on its way."""
    fn, n, _, more = body; frames = n - 1; swing = tuple(tuple(round(x * frames) / frames for x in w) for w in swing); S = np.array(way, float)
    def along(u, a, b):
        """Place on the way of a round, in shares of it, and the share of the swing."""
        d = b - a; half = (1 - d) / 2; f = (u - b) % 1; f = 0. if f > 1 - 1e-9 else f
        if f <= 1 - d + 1e-9: return half - f, None, f / (1 - d)
        v = (f - (1 - d)) / d; k = -d; return -half * (1 + 2 * v) * (1 - v) ** 2 + k * v * (1 - v) ** 2 + half * v * v * (3 - 2 * v) + k * v * v * (v - 1), v, None
    def f(style, t, T):
        q = dict(fn(s, t, T).q); u = t / T
        for i, (side, _, m) in enumerate(SIDE):
            x, v, g = along(u, *swing[i]); base = s.base['foot' + side]; at = np.array([m * s.rig.pin[side][0] / s.rig.leg + base[0] + home[i][0], s.rig.pin[side][2] / s.rig.leg + base[2] + home[i][1]]) * [m, 1]
            yaw = radians(turn * x); to = np.array([at[0] * cos(yaw) + at[1] * sin(yaw), at[1] * cos(yaw) - at[0] * sin(yaw)]) + S * x; go = to - at; y = 0.
            if v is None: pitch = land[i] * (1 - smooth(g / .22)) + off[i] * smooth((g - .70) / .30)
            else: y = max(1e-5, lift[i] * sin(pi * v ** .85) ** 1.25); pitch = K(v, (0, off[i]), (.35, high[i]), (.88, land[i]), (1, land[i])); go = go + [0, front[i] * sin(pi * v)]
            if pitch < 0:  # the foot stands on its heel then, and a turn about the heel is not one about the toes
                d = (s.rig.pin[side] - s.rig.heel[side])[[0, 2]] / s.rig.leg; w = radians(s.base['toe' + side][1] * m + turn * x); go = go + d - np.array([d[0] * cos(w) + d[1] * sin(w), d[1] * cos(w) - d[0] * sin(w)])
            q['foot' + side] = np.array([base[0] + home[i][0] + m * go[0], y, base[2] + home[i][1] + go[1]]); q['toe' + side] = np.array([pitch, s.base['toe' + side][1] + m * turn * x])
        return full_(s, q)
    way_ = float(np.hypot(*S)) * s.rig.leg
    return f, n, True, more | dict(stride=round(way_, 4), speed=round(way_ * 30 / frames, 3)) | ({'turn': turn} if turn else {})


def full_(s, q):
    """A pose from whole channels."""
    return Pose({k: np.array(v, float) for k, v in q.items()}, s.rig)


def weight(sway=.10, drop=.06, rise=.02, surge=.02, roll=5., twist=8., turn=9., nod=5., shrug=6., heavy=(1., 1.2), late=.05, arms=.05, level=.6):
    """also of a Gait for a heavy body, in place of its even waves: the hips go over to the next leg before that lands, give way under the weight as it does, rise slowly and wait on top;
    chest, head and arms get each jolt later. heavy: the left and the right step. late: share of a round between hips and chest, and again to the head. level: how well the head stays level."""
    from motion import ring_of
    wave = lambda u, *row: float(ring_of(u, *row)[0]); a, b = heavy
    def also(q, u):
        side = lambda x: wave(x, (.02, .15), (.17, 1), (.36, 1), (.46, .35), (.52, -.15), (.67, -1), (.86, -1), (.96, -.35))          # +1: all on the left leg
        jolt = lambda x: wave(x, (.0, 0.), (.10, a), (.30, 0), (.499, 0), (.60, b), (.80, 0))                                        # as each foot takes the weight
        up = lambda x: wave(x, (.0, .1), (.10, -a), (.33, .8), (.41, 1), (.5, .1), (.60, -b), (.83, .8), (.91, 1))
        h = up(u); q['hips'] = np.array([sway * side(u), q['hips'][1] + (drop * h if h < 0 else rise * h), q['hips'][2] + surge * (1 - jolt(u - .02) * 1.6)])
        q['lean'] = np.array([q['lean'][0] + .35 * nod * jolt(u - .03), -twist * cos(tau * (u - .03)), roll * side(u - .04)])
        q['chest'] = np.array([q['chest'][0] + nod * (jolt(u - late) - .35), turn * cos(tau * (u - late - .03)), -.7 * roll * side(u - late - .02)])
        q['head'] = np.array([q['head'][0] - level * nod * (jolt(u - late) - .35) + .55 * nod * (jolt(u - 2.2 * late) - .35), .25 * turn * cos(tau * (u - 2.5 * late)), .35 * roll * side(u - 2.2 * late)])
        for t, m in (('L', 1), ('R', -1)):
            q['hand' + t] = q['hand' + t] - [0, arms * jolt(u - 1.6 * late), 0]; q['shrug' + t] = np.array([-shrug * m * side(u - late) - .5 * shrug * (jolt(u - late) - .3), .6 * shrug * -m * cos(tau * (u - late))])
    return also


# --- blocks for moves; each returns an entry of the table. wind: seconds of the sign, blow: of the blow. Settling scales with Style.slow

def times(s, wind, blow):
    w = wind or s.wind; b = blow or s.blow; h = round((w + b) * 30) / 30; return h - b, h, s.slow ** .7


def stab(s, wind=None, blow=None, by='Cast.R', high=-.10, aim=(-.05, -.08, 1), deep=1., step=.34):
    """Right hand draws back beside the hip, the body coils; then a step with the left foot, and the whole side goes behind the point. high: height of the hand from the shoulder."""
    w, h, k = times(s, wind, blow); a = (*aim, 1)
    return act(s, [(w * .55, dict(hips=(-.03, -.07 * deep, -.07), lean=(2, -12, 0), handR=(.34, -.62, -.18), elbowR=(.5, .2, -1), aimR=a)),
                   (w, dict(hips=(-.05, -.12 * deep, -.13), lean=(3, -22, 0), chest=(4, -44, -4), head=(4, -4, 0), handR=(.36, -.46, -.44), elbowR=(.45, .5, -1), handL=(.10, -.34, .60), elbowL=(1, -.4, -.4), aimR=a, toeL=(16, 0))),
                   (h, dict(hips=(.03, -.17 * deep, .24), lean=(11, 16, 0), chest=(17, 36, 5), head=(6, 6, 0), handR=(-.30, high, .92), elbowR=(1, -.5, -.3), handL=(.52, -.52, -.42), elbowL=(1, .2, -.8), aimR=a, toeR=(34, 0), jaw=(14,))),
                   (h + .10 * k, dict(hips=(.03, -.16 * deep, .25), chest=(19, 38, 5), handR=(-.31, high - .02, .93), aimR=a, toeR=(36, 0), jaw=(10,))),
                   (h + .30 * k, dict(hips=(0, -.10, .10), lean=(5, 0, 0), chest=(6, 2, 0), handR=(.20, -.55, .28), elbowR=(.6, -.2, -1), handL=(.30, -.70, .10), toeR=(8, 0))), (h + .62 * k, {})],
               [('L', w - .02, h - .005, .02, step, .07), ('L', h + .22 * k, h + .46 * k, 0, 0, .06)], hits=[h], by=by)


def throw(s, wind=None, blow=.12, by='Cast.R', step=.36):
    """Overhand from the right: turned far to the side, the left arm shows the mark, the hand comes over the head."""
    w, h, k = times(s, (wind or s.wind + .08), blow); b = blow
    return act(s, [(w * .5, dict(hips=(-.04, -.06, -.06), chest=(2, -24, 0), handR=(.52, -.42, -.36), elbowR=(1, 0, -.6), handL=(.10, -.36, .62), elbowL=(1, -.5, -.3))),
                   (w, dict(hips=(-.07, -.08, -.16), lean=(-5, -28, 0), chest=(-12, -56, -8), head=(0, -8, 0), handR=(.46, .34, -.52), elbowR=(1, -.2, -.1), wristR=(-25, 0, 0), handL=(.06, .06, .86), elbowL=(1, -.5, 0), toeL=(20, 0))),
                   (h - b * .45, dict(chest=(4, -14, 0), handR=(.44, .74, .02), elbowR=(1, -.1, .5))),
                   (h, dict(hips=(.03, -.13, .20), lean=(10, 14, 0), chest=(22, 28, 6), head=(8, 4, 0), handR=(.10, .42, .84), elbowR=(1, -.4, .2), wristR=(20, 0, 0), handL=(.40, -.55, -.20), toeR=(30, 0), jaw=(12,))),
                   (h + .15 * k, dict(hips=(.03, -.16, .23), lean=(13, 20, 0), chest=(32, 44, 8), handR=(-.42, -.52, .58), elbowR=(1, 0, -.3), wristR=(10, 0, 0), handL=(.52, -.55, -.42), toeR=(38, 0))),
                   (h + .38 * k, dict(hips=(0, -.09, .10), lean=(5, 4, 0), chest=(8, 6, 0), handR=(.08, -.72, .30), toeR=(8, 0))), (h + .72 * k, {})],
               [('L', w - .02, h - .02, .02, step, .10), ('L', h + .28 * k, h + .54 * k, 0, 0, .06)], hits=[h], by=by)


def grab(s, wind=None, blow=.11, by='Cast.L', ahead=.82, up=.16, step=.30, side='L'):
    """Crouches, then snatches something from the ground with the left hand and tucks it under the breast. ahead, up: place of the hand in the blow, in legs."""
    w, h, k = times(s, wind, blow); keys = [
        (w, dict(hips=(.02, -.24, -.12), lean=(16, 14, 0), chest=(20, 26, 0), head=(12, -2, 0), handL=(.42, -.50, -.10), elbowL=(1, .3, -.8), handR=(.42, -.62, -.16), elbowR=(1, .2, -.8))),
        (h, dict(hips=(0, -.46, .10), lean=(34, -16, 0), chest=(44, -34, 0), head=(18, 0, 0), handL=(.02, -.5, .85), elbowL=(1, .1, -.3), spotL=(-.10, up, ahead, 1), handR=(.40, -.52, -.34), elbowR=(1, .3, -.8), toeL=(26, 0))),
        (h + .09 * k, dict(hips=(0, -.47, .10), lean=(34, -17, 0), chest=(45, -36, 0), spotL=(-.10, up, ahead, 1), toeL=(28, 0))),
        (h + .30 * k, dict(hips=(0, -.24, -.04), lean=(14, 6, 0), chest=(20, 14, 0), head=(4, 8, 0), handL=(-.22, -.52, .34), elbowL=(1, -.3, -.4), spotL=(-.10, up + .5, ahead * .5, 0), handR=(.40, -.62, .10))),
        (h + .52 * k, dict(hips=(0, -.06, -.02), chest=(4, 6, 0), handL=(-.20, -.58, .32))), (h + .84 * k, {})]
    steps = [('R', w - .04, h - .01, .02, step, .07), ('R', h + .20 * k, h + .46 * k, 0, 0, .07)]
    return act(s, keys if side == 'L' else flip(keys), steps if side == 'L' else flip(steps), hits=[h], by=by)


def club(s, wind=None, blow=None, by='Cast.R', both=0., gap=-.22, ahead=.86, up=.50, aim=(0, -.35, 1), step=.26, over=0.):
    """Overhead: the weapon goes up and behind the head, the back arches; then it comes down with the weight of the whole trunk. both: 1 for a grip with two hands.
    ahead, up: palm in the blow, in legs. aim: where the weapon points then. over: to the right in the sign, 0 to 1, for a slanting blow."""
    w, h, k = times(s, wind, blow); b = h - w; g = (both, gap); spot = lambda x, y, z, q: dict(spotR=(x, y, z, q))
    return act(s, [(w * .40, dict(hips=(-.03, -.08, -.02), chest=(8, -16, 0), handR=(.30, -.30, .40), elbowR=(1, -.4, -.4), aimR=(.1, .9, .4, 1), both=g)),
                   (w * .88, dict(hips=(-.05, -.02, -.12), lean=(-6, -16, 0), chest=(-14, -28 - 14 * over, -8 * over), head=(2, -3, 0), handR=(.22 + .20 * over, .76, -.02), elbowR=(1, .1, .55), aimR=(.12, .35, -1, 1), handL=(.26, .10, .52), elbowL=(1, 0, .4), both=g, toeL=(12, 0))),
                   (w, dict(hips=(-.05, -.03, -.14), lean=(-7, -17, 0), chest=(-16, -30 - 14 * over, -8 * over), handR=(.22 + .20 * over, .77, -.05), aimR=(.12, .25, -1, 1), both=g, **spot(.10, 1.6, .5, 0))),
                   (h - b * .4, dict(chest=(10, -4, 0), handR=(.16, .70, .52), aimR=(.05, .9, .5, 1))),
                   (h, dict(hips=(.02, -.24, .16), lean=(20, 8, 0), chest=(36, 14, 4), head=(14, 2, 0), handR=(.02, -.20, .86), elbowR=(1, -.3, -.1), aimR=(*aim, 1), handL=(.40, -.60, -.20), elbowL=(1, .2, -.8), both=g, toeR=(26, 0), jaw=(16,), **spot(.06, up, ahead, 1))),
                   (h + .16 * k, dict(hips=(.02, -.27, .17), lean=(22, 9, 0), chest=(40, 15, 4), aimR=(*aim, 1), both=g, toeR=(28, 0), **spot(.06, up - .03, ahead, 1))),
                   (h + .52 * k, dict(hips=(0, -.12, .04), lean=(8, 0, 0), chest=(14, 0, 0), handR=(.20, -.52, .48), elbowR=(.8, -.2, -.8), aimR=(0, .1, 1, 1), both=g, toeR=(4, 0), **spot(.10, up, ahead * .8, 0))), (h + 1.0 * k, {})],
               [('L', w - .02, h - .01, .02, step, .07), ('L', h + .40 * k, h + .72 * k, 0, 0, .06)], hits=[h], by=by)


def claw(s, side='R', wind=None, blow=None, by=None, step=.30, high=-.06, lead=1.):
    """One open hand, drawn back wide at the height of the head, tears across to the other side."""
    w, h, k = times(s, wind, blow); b = h - w; by = by or 'Cast.' + side
    keys = [(w, dict(hips=(-.06, -.09, -.10), lean=(2, -22, 0), chest=(-2, -50, -8), head=(4, -4, 0), handR=(.66, .22, -.34), elbowR=(.8, -.1, -1), wristR=(-28, 0, 0), handL=(.24, -.42, .52), elbowL=(1, -.3, -.5), jaw=(10,))),
            (h - b * .5, dict(handR=(.72, .10, .42), elbowR=(1, .2, -.4), chest=(10, -10, 0))),
            (h, dict(hips=(.03, -.15, .20), lean=(12, 16, 0), chest=(20, 28, 4), head=(8, 4, 0), handR=(.10, high, .90), elbowR=(1, .1, -.2), wristR=(14, 0, 0), handL=(.46, -.55, -.30), jaw=(20,), toeR=(28, 0))),
            (h + .11 * k, dict(hips=(.05, -.17, .22), lean=(14, 24, 0), chest=(26, 52, 6), handR=(-.58, -.34, .52), elbowR=(1, .1, .2), toeR=(34, 0))),
            (h + .36 * k, dict(hips=(0, -.09, .08), lean=(4, 4, 0), chest=(8, 8, 0), handR=(.04, -.70, .34), toeR=(6, 0), jaw=(4,))), (h + .72 * k, {})]
    steps = [('L', w - .02, h - .01, .02, step * lead, .07), ('L', h + .26 * k, h + .52 * k, 0, 0, .06)]
    return act(s, keys if side == 'R' else flip(keys), steps if side == 'R' else flip(steps), hits=[h], by=by)


def claws(s, wind=None, blow=None, gap=.34, by=None, step=.24, high=-.06):
    """Right, then left without a stop. gap: seconds between the hits."""
    w, h, k = times(s, wind, blow); h2 = round((h + gap) * 30) / 30; b = h - w; up = lambda sgn: dict(hips=(-.06 * sgn, -.09, -.08), lean=(2, -22 * sgn, 0), chest=(-2, -48 * sgn, -8 * sgn), jaw=(10,)); hit = lambda sgn: dict(hips=(.03 * sgn, -.16, .18), lean=(12, 16 * sgn, 0), chest=(20, 28 * sgn, 4 * sgn), head=(8, 4 * sgn, 0), jaw=(20,))
    return act(s, [(w, up(1) | dict(handR=(.66, .22, -.34), elbowR=(.8, -.1, -1), handL=(.24, -.42, .52), elbowL=(1, -.3, -.5))), (h - b * .5, dict(handR=(.72, .10, .42), elbowR=(1, .2, -.4))),
                   (h, hit(1) | dict(handR=(.10, high, .90), elbowR=(1, .1, -.2), handL=(.62, -.12, -.36), elbowL=(.9, 0, -1), toeR=(26, 0))), (h + gap * .36, dict(hips=(.05, -.16, .18), lean=(12, 24, 0), chest=(20, 50, 8), handR=(-.46, -.30, .55), handL=(.70, .20, -.30), elbowL=(.8, 0, -1))),
                   (h2 - b * .5, dict(handL=(.72, .10, .42), elbowL=(1, .2, -.4))), (h2, hit(-1) | dict(hips=(-.03, -.17, .30), handL=(.10, high, .90), elbowL=(1, .1, -.2), handR=(.44, -.45, -.10), elbowR=(1, .1, -.8), toeL=(26, 0), toeR=(0, 0))),
                   (h2 + .11 * k, dict(hips=(-.05, -.18, .31), lean=(14, -24, 0), chest=(26, -52, -6), handL=(-.58, -.34, .52), elbowL=(1, .1, .2))), (h2 + .38 * k, dict(hips=(0, -.09, .08), lean=(4, -4, 0), chest=(8, -8, 0), handL=(.04, -.70, .34), handR=(.26, -.80, .14), toeL=(6, 0), jaw=(4,))), (h2 + .76 * k, {})],
               [('L', w - .02, h - .01, .02, step, .07), ('R', h + gap * .36, h2 - .01, .02, step + .14, .08), ('L', h2 + .20 * k, h2 + .44 * k, 0, 0, .06), ('R', h2 + .40 * k, h2 + .64 * k, 0, 0, .06)], hits=[h, h2], by=by or 'Cast.R')


def slam(s, wind=None, blow=None, by='Crash', ahead=.80, up=.10, out=.20):
    """Both fists go up over the head, the body rises on its toes; then all of it comes down on the ground."""
    w, h, k = times(s, wind, blow); b = h - w; top = (.20, .80, .02); keys = [(w * .35, {}), (w * .85, dict(hips=(0, .02, -.06), lean=(-8, 0, 0), chest=(-20, 0, 0), head=(-6, 0, 0), jaw=(16,))), (w, dict(hips=(0, .025, -.08), lean=(-9, 0, 0), chest=(-23, 0, 0))),
                   (h - b * .4, dict(chest=(14, 0, 0))), (h, dict(hips=(0, -.40, .12), lean=(40, 0, 0), chest=(58, 0, 0), head=(26, 0, 0), jaw=(22,))), (h + .22 * k, dict(hips=(0, -.43, .12), lean=(42, 0, 0), chest=(61, 0, 0), head=(20, 0, 0), jaw=(10,))),
                   (h + .62 * k, dict(hips=(0, -.20, .02), lean=(16, 0, 0), chest=(24, 0, 0), head=(4, 0, 0), jaw=(4,))), (h + 1.15 * k, {})]
    keys[0] = (w * .35, dict(hips=(0, -.12, .02), lean=(8, 0, 0), chest=(14, 0, 0)))
    for t in 'LR':
        for i, q in ((0, {'hand': (.30, -.55, .45), 'elbow': (1, -.2, -.5)}), (1, {'hand': top, 'elbow': (1, 0, .6), 'toe': (10, 0)}), (2, {'hand': (.20, .80, -.04), 'elbow': (1, 0, .6), 'spot': (out, up + 1.4, ahead * .7, 0), 'toe': (12, 0)}), (3, {'hand': (.20, .68, .55)}),
                     (4, {'hand': (.16, -.62, .70), 'elbow': (1, .1, -.3), 'spot': (out, up, ahead, 1), 'toe': (0, 0)}), (5, {'spot': (out, up, ahead, 1)}), (6, {'hand': (.24, -.80, .34), 'elbow': (.8, 0, -.8), 'spot': (out, up + .3, ahead * .8, 0)})): keys[i][1].update({c + t: v for c, v in q.items()})
    return act(s, keys, hits=[h], by=by)


def hoist(s, wind=None, blow=.14, by='Hands', ahead=.55, up=.14, out=.18, lift=.9):
    """Takes something heavy from the ground with both hands, lifts it over the head and throws it. wind: from the lift to the throw, lift: seconds until it is over the head."""
    k = s.slow ** .7; c = .42 * k; top = c + lift; w = top + (wind or s.wind) * .6; h = round((w + blow) * 30) / 30; w = h - blow
    keys = [(c, dict(hips=(0, -.46, -.10), lean=(34, 0, 0), chest=(52, 0, 0), head=(30, 0, 0))), (c + .14 * k, dict(hips=(0, -.47, -.10), lean=(34, 0, 0), chest=(53, 0, 0), head=(22, 0, 0))), (c + lift * .55, dict(hips=(0, -.20, -.10), lean=(6, 0, 0), chest=(8, 0, 0), head=(0, 0, 0), jaw=(12,))),
            (top, dict(hips=(0, -.06, -.06), lean=(-6, 0, 0), chest=(-14, 0, 0), head=(-6, 0, 0))), (w, dict(hips=(0, -.12, -.15), lean=(-10, 0, 0), chest=(-24, 0, 0), head=(-2, 0, 0), jaw=(18,))), (h, dict(hips=(0, -.16, .20), lean=(16, 0, 0), chest=(26, 0, 0), head=(8, 0, 0), jaw=(20,))),
            (h + .18 * k, dict(hips=(0, -.22, .24), lean=(22, 0, 0), chest=(42, 0, 0), jaw=(6,))), (h + .55 * k, dict(hips=(0, -.10, .06), lean=(6, 0, 0), chest=(12, 0, 0), head=(2, 0, 0))), (h + 1.0 * k, {})]
    for t in 'LR':
        for i, q in ((0, {'hand': (.05, -.8, .5), 'elbow': (1, 0, -.4), 'spot': (out, up, ahead, 1)}), (1, {'spot': (out, up, ahead, 1)}), (2, {'hand': (.02, -.24, .66), 'elbow': (1, -.6, -.2), 'spot': (out, up + .7, ahead * .8, 0)}), (3, {'hand': (.02, .82, .10), 'elbow': (1, 0, .6)}),
                     (4, {'hand': (.02, .76, -.22), 'elbow': (1, 0, .6)}), (5, {'hand': (.02, .42, .84), 'elbow': (1, -.2, .2)}), (6, {'hand': (.10, -.45, .80), 'elbow': (1, 0, -.2)}), (7, {'hand': (.22, -.75, .35)})): keys[i][1].update({x + t: v for x, v in q.items()})
    keys[5][1]['toeR'] = (30, 0); keys[6][1]['toeR'] = (34, 0); keys[7][1]['toeR'] = (6, 0)
    return act(s, keys, [('L', w - .02, h - .01, .02, .30, .08), ('L', h + .45 * k, h + .75 * k, 0, 0, .06)], hits=[h], by=by)


def reach(s, wind=None, blow=.12, hold=1.2, by='Hands', out=.02, high=-.10, far=.90, hands='LR', step=.28, hit=True, jaw=8, **pose):
    """Held: one or both arms stretch out and stay there. pose: more channels while it holds."""
    w, h, k = times(s, wind, blow); e = h + hold; m = {'LR': 0, 'R': 1, 'L': -1}[hands]; held = dict(hips=(0, -.12, .18), lean=(10, 12 * m, 0), chest=(16, 24 * m, 0), head=(6, 0, 0), jaw=(jaw,), toeR=(22, 0)); draw = dict(hips=(0, -.08, -.10), lean=(0, -14 * m, 0), chest=(-4, -30 * m, 0), jaw=(jaw * .5,))
    for t in hands: held |= {'hand' + t: (out, high, far), 'elbow' + t: (1, -.5, -.2)}; draw |= {'hand' + t: (.32, -.30, .22), 'elbow' + t: (1, .1, -.8)}
    held |= pose
    return act(s, [(w, draw), (h, held), (e, held), (e + .30 * k, dict(hips=(0, -.06, .06), chest=(5, 4 * m, 0), toeR=(4, 0))), (e + .62 * k, {})], [('L', w - .02, h - .01, .02, step, .07), ('L', e + .20 * k, e + .46 * k, 0, 0, .06)],
               hits=[h] if hit else None, by=by if hit else None, hold=[h, e], waves=[('hips', (0, .008, .010), 1, 0), ('chest', (1.2, 0, .8), 1, .1)] + [('hand' + t, (.010, .018, .012), 2, .2 * i) for i, t in enumerate(hands)])


def pounce(s, wind=None, air=.34, by='Cast.R', high=None):
    """A long leap at the prey with both hands ahead; they strike as the feet come down."""
    w, _, k = times(s, wind, .1); a = w + .10; l = a + air; h = round((l - .02) * 30) / 30; up = high or 1.5 * s.leap; keys = [
        (w * .9, dict(hips=(0, -.36, -.14), lean=(26, 0, 0), chest=(34, 0, 0), head=(6, 0, 0), jaw=(6,))), (a, dict(hips=(0, .02, .16), lean=(26, 0, 0), chest=(24, 0, 0), head=(4, 0, 0))), ((a + l) / 2, dict(hips=(0, up, .16), lean=(34, 0, 0), chest=(28, 0, 0), head=(4, 0, 0), jaw=(24,))),
        (l, dict(hips=(0, -.12, .02), lean=(20, 0, 0), chest=(36, 0, 0), head=(10, 0, 0))), (l + .14 * k, dict(hips=(0, -.40, .02), lean=(28, 0, 0), chest=(46, 0, 0), jaw=(10,))), (l + .42 * k, dict(hips=(0, -.16, 0), lean=(8, 0, 0), chest=(14, 0, 0))), (l + .75 * k, {})]
    for t, d in (('L', .03), ('R', -.03)):
        for i, q in ((0, {'hand': (.34, -.52, -.42), 'elbow': (.8, .4, -1), 'toe': (18, 0)}), (1, {'hand': (.22, -.10, .60), 'elbow': (1, -.2, -.3), 'toe': (44, 0)}), (2, {'hand': (.24, .42 + d, .72), 'elbow': (1, 0, 0), 'toe': (50, 0)}), (3, {'hand': (.06, -.18 + d, .92), 'toe': (0, 0)}), (4, {'hand': (.06, -.62, .66)}), (5, {'hand': (.22, -.80, .24)})): keys[i][1].update({c + t: v for c, v in q.items()})
    return aloft(act(s, keys, [('L', a, l, .02, .10, .62 * up + .16), ('R', a + .02, l + .04, .02, -.06, .62 * up + .22), ('L', l + .40 * k, l + .60 * k, 0, 0, .05), ('R', l + .52 * k, l + .72 * k, 0, 0, .05)], hits=[h], by=by), s)


# --- the ten

def standing(s, T=4.0):
    """Breathes, shifts its weight, looks to one side and then to the other."""
    T *= s.slow ** .5; a, b = s.alert, s.breath; k = [(0, dict(hips=(0, 0, 0), lean=(0, 0, 0), chest=(0, 0, 0), head=(0, 0, 0))), (.14 * T, dict(head=(0, 0, 0))), (.22 * T, dict(head=(2 * a, 34 * a, 3 * a), chest=(0, 7 * a, 0))), (.30 * T, dict(hips=(.045 * a, -.012 * a, 0), lean=(0, 3 * a, 1.6 * a))), (.42 * T, dict(head=(0, 30 * a, 3 * a), chest=(0, 7 * a, 0))),
              (.52 * T, dict(head=(-2 * a, -26 * a, -2 * a), chest=(1 * a, -5 * a, 0))), (.68 * T, dict(hips=(-.035 * a, -.010 * a, 0), lean=(0, -3 * a, -1.4 * a), head=(1 * a, -22 * a, -2 * a), chest=(1 * a, -4 * a, 0))), (.84 * T, dict(head=(0, 0, 0))), (T, dict(hips=(0, 0, 0), lean=(0, 0, 0), chest=(0, 0, 0), head=(0, 0, 0)))]
    return act(s, k, loop=True, waves=[('chest', (1.5 * b, 0, 0), 2, 0), ('hips', (0, .006 * b, 0), 2, .1), ('handL', (.012 * b, .010 * b, .010 * b), 2, .2), ('handR', (.012 * b, .010 * b, .010 * b), 2, .25)])


def eating(s, T=4.0, ahead=.50):
    """Squats, takes a bite from the ground to the mouth, chews and looks about."""
    T *= s.slow ** .5; t, o = s.eat, 'RL'[s.eat == 'R']; m = 1 if t == 'L' else -1; low = dict(hips=(0, -.52, -.16), lean=(24, 0, 0))
    at = lambda u, **q: (u * T, {k.replace('_', t).replace('9', o): v for k, v in q.items()}); down = dict(spot_=(-.04, .07, ahead, 1), mouth_=(0,), hand_=(0, -.6, .7), elbow_=(1, .1, -.4), chest=(34, -8 * m, 0), head=(30, 4 * m, 0), jaw=(0,)); up = dict(spot_=(-.04, .5, ahead * .8, 0), mouth_=(1,), hand_=(-.1, -.2, .5), elbow_=(1, -.6, 0), chest=(18, 4 * m, 0), head=(12, 0, 0))
    rest = dict(hand9=(.10, -.62, .56), elbow9=(1, .1, -.3), toeL=(0, 0), toeR=(24, 0), kneeL=(.6, 0, 1), kneeR=(.5, 0, 1), footL=(.06, 0, .06), footR=(.05, 0, -.05))
    return act(s, [at(0, **down, **low, **rest), at(.07, **down), at(.20, **up, ), at(.24, jaw=(16,)), at(.30, jaw=(2,)), at(.34, **up), at(.44, mouth_=(.55,), chest=(16, 6 * m, 0), head=(-2, 26 * m, 2)), at(.62, mouth_=(.55,), head=(-2, 20 * m, 2)), at(.72, mouth_=(1,), head=(10, -4 * m, 0), jaw=(2,)), at(.755, jaw=(14,)), at(.80, mouth_=(1,), jaw=(1,), chest=(18, 4 * m, 0)), (T, {})],
               loop=True, shake=[('jaw', (4,), 3.2, .31 * T, .72 * T), ('head', (1.2, 0, 0), 3.2, .31 * T, .72 * T)], waves=[('hips', (0, .006, 0), 2, 0)])


def leaping(s, up=None):
    """A short jump, both feet drawn up."""
    up = up or s.leap; k = s.slow ** .4; keys = [(.15 * k, dict(hips=(0, -.30, -.10), lean=(18, 0, 0), chest=(26, 0, 0), head=(8, 0, 0))), (.28 * k, dict(hips=(0, .02, .10), lean=(12, 0, 0), chest=(10, 0, 0), head=(2, 0, 0))), (.44 * k, dict(hips=(0, up, .06), lean=(24, 0, 0), chest=(26, 0, 0), head=(6, 0, 0))),
                                             (.60 * k, dict(hips=(0, -.10, -.04), lean=(14, 0, 0), chest=(20, 0, 0))), (.72 * k, dict(hips=(0, -.34, -.04), lean=(22, 0, 0), chest=(34, 0, 0), head=(8, 0, 0))), (.92 * k, dict(hips=(0, -.06, 0), lean=(3, 0, 0), chest=(5, 0, 0))), (1.1 * k, {})]
    for t, d in (('L', .05), ('R', -.05)):
        for i, q in ((0, {'hand': (.34, -.62, -.46), 'elbow': (.5, .3, -1), 'toe': (10, 0)}), (1, {'hand': (.30, -.30, .52), 'elbow': (.8, -.2, -.8), 'toe': (46, 0)}), (2, {'hand': (.48, -.24 + d, .46 + d), 'elbow': (1, .1, -.5), 'toe': (38, 0)}), (3, {'hand': (.52, -.34, .30), 'toe': (0, 0)}), (4, {'hand': (.40, -.66, .36)}), (5, {'hand': (.24, -.84, .12)})): keys[i][1].update({c + t: v for c, v in q.items()})
    return aloft(act(s, keys, [('L', .28 * k, .60 * k, 0, 0, .62 * up + .20), ('R', .30 * k, .63 * k, 0, 0, .62 * up + .16)]), s)


def casting(s, T=2.0):
    """Braced behind both hands, for as long as one likes."""
    q = dict(hips=(0, -.10, -.02), lean=(5, 0, 0), chest=(8, 0, 0), head=(4, 0, 0), handL=(.14, -.14, .76), handR=(.14, -.14, .76), elbowL=(1, -.8, -.4), elbowR=(1, -.8, -.4), footL=(.03, 0, .16), footR=(.03, 0, -.14), jaw=(6,)) | s.cast
    return act(s, [(0, q), (T, q)], loop=True, waves=[('hips', (0, .008, .006), 1, 0), ('chest', (1.2, 0, 0), 1, .1), ('handL', (.010, .014, .010), 2, 0), ('handR', (.010, .014, .010), 2, .3), ('head', (.8, 0, .6), 3, 0)])


def hurt(s):
    k = s.slow ** .6
    return act(s, [(.09 * k, dict(hips=(-.04, -.10, -.12), lean=(-6, -10, 0), chest=(-10, -26, -8), head=(-14, -20, -10), handL=(.30, -.22, .46), elbowL=(1, -.4, -.4), handR=(.60, -.50, .20), elbowR=(1, .2, -.6), jaw=(20,))),
                   (.24 * k, dict(hips=(-.03, -.16, -.14), lean=(6, -8, 0), chest=(16, -14, -4), head=(12, -6, -4), handL=(.16, -.42, .44), handR=(.46, -.62, .16), jaw=(8,))), (.56 * k, {})], [('R', .02 * k, .15 * k, .03, -.16, .06), ('R', .30 * k, .50 * k, 0, 0, .05)])


def lying(s, side=1):
    """Flat on the belly, the face to one side."""
    q = dict(hips=(0, s.down(.16), .22), lean=(84, 6, 0), chest=(90 - s.base['chest'][0], 8, 6), head=(24 - s.base['head'][0], 82, 82), jaw=(7,), handL=(.52, -.10, .62), elbowL=(1, .25, 0), handR=(.56, -.10, -.52), elbowR=(1, .3, 0), footL=(.10, 0, -.74), footR=(.06, 0, -.62), toeL=(118, 14), toeR=(126, 24), kneeL=(1, -.10, 0), kneeR=(1, -.06, 0))
    for t in 'LR':
        if s.base['aim' + t][3]: q['aim' + t] = (.35, .03, 1, 1)
    return q if side > 0 else flip(q)


def falling(s, side=1):
    """The knees give way, it comes down on them, then forward on its face."""
    k = s.slow ** .7; q = lying(s); f = lambda x: x if side > 0 else flip(x)
    return act(s, [(.10 * k, f(dict(hips=(-.02, -.06, -.10), lean=(-6, -6, 0), chest=(-14, -14, -4), head=(-16, -10, -6), jaw=(18,), handL=(.44, -.66, .26), handR=(.44, -.70, .20), toeL=(0, 0), toeR=(0, 0), footL=(0, 0, 0), footR=(0, 0, 0), kneeL=s.base['kneeL'], kneeR=s.base['kneeR']))),
                   (.36 * k, f(dict(hips=(.02, s.down(.86), .08), lean=(4, -4, 2), chest=(12, -4, 4), head=(18, 0, 6), handL=(.36, -.80, .08), handR=(.36, -.80, .04), toeL=(26, 0), toeR=(30, 0)))),
                   (.56 * k, f(dict(hips=(.03, s.down(.56), .26), lean=(12, 0, 4), chest=(24, 4, 6), head=(30, 8, 12), jaw=(8,), handL=(.34, -.82, .10), elbowL=(1, .2, -.5), handR=(.36, -.80, -.10), elbowR=(1, .2, -.5), toeL=(58, 0), toeR=(62, 0), footL=(0, 0, 0), footR=(0, 0, 0), kneeL=(.4, -.3, 1), kneeR=(.5, -.3, 1)))),
                   (.68 * k, f(dict(footL=(.02, 0, -.08), footR=(.02, 0, -.06), hips=(.03, s.down(.50), .30)))),
                   (.92 * k, f(q | dict(chest=(92 - s.base['chest'][0], 8, 6), handL=(.50, .02, .66), toeL=(100, 8), toeR=(108, 12)))), (1.06 * k, f(dict(chest=(87 - s.base['chest'][0], 8, 6), handR=(.58, -.04, -.44)))), (1.30 * k, f(q))], floor=lambda t: smooth((t / k - .12) / .24))


def rising(s, side=1, q=None):
    """q: the pose in which it lies, if it is not lying(s). Hands under the shoulders, pushes up on its knees, one foot goes ahead, then it stands up."""
    k = s.slow ** .7; q = q or lying(s); f = lambda x: x if side > 0 else flip(x); rest = lambda t: s.base['knee' + t]; mid = (s.rig.at['Chest'][1] - s.rig.high + .22 * s.rig.arm) / s.rig.leg; palm = (.34, .09, .30 + mid)
    return act(s, [(0, f(q)), (.10 * k, f(q)), (.38 * k, f(dict(hips=(0, s.down(.18), .16), chest=(80 - s.base['chest'][0], 2, 0), head=(50 - s.base['head'][0], 20, 14), handL=(.40, -.3, .25), handR=(.42, -.3, .15), elbowL=(1, .7, -.6), elbowR=(1, .7, -.6), spotL=(*palm, 1), spotR=(*palm, 1), footL=(.06, 0, -.68), footR=(.04, 0, -.60), jaw=(4,)))),
                   (.68 * k, f(dict(hips=(0, s.down(.50), -.02), lean=(62, 0, 0), chest=(60 - s.base['chest'][0], 0, 0), head=(26, 0, 0), jaw=(8,), elbowL=(1, .2, -.6), elbowR=(1, .2, -.6), spotL=(*palm, 1), spotR=(*palm, 1), footL=(.02, 0, -.46), footR=(.02, 0, -.42), toeL=(74, 0), toeR=(78, 0), kneeL=(.4, -.8, .7), kneeR=(.4, -.8, .7)))),
                   (.82 * k, f(dict(footL=(.05, .13, -.10), toeL=(40, 0), kneeL=(.6, 0, 1)))), (.96 * k, f(dict(hips=(0, s.down(.60), .04), lean=(46, 0, 0), chest=(48 - s.base['chest'][0], 6, 0), head=(16, 0, 0), spotR=(*palm, .9), spotL=(palm[0], .30, palm[2] * .9, 0), handL=(.20, -.70, .56), elbowL=(1, .1, -.4), footL=(.02, 0, .10), toeL=(0, 0)))),
                   (1.10 * k, f(dict(footR=(.03, .10, -.20), toeR=(46, 0), kneeR=rest('R')))), (1.24 * k, f(dict(hips=(0, s.down(.80), -.04), lean=(26, 0, 0), chest=(28, 2, 0), head=(6, 0, 0), handR=(.22, -.82, .36), elbowR=(.8, .1, -.6), spotR=(palm[0], .40, palm[2] * .8, 0), footR=(0, 0, 0), toeR=(0, 0), kneeL=rest('L')))),
                   (1.42 * k, f(dict(footL=(.01, .05, .05)))), (1.54 * k, f(dict(footL=(0, 0, 0), jaw=(0,)))), (1.72 * k, {})], floor=lambda t: 1. if t < .70 * k else 1 - smooth((t / k - .70) / .2))


def clips(s, strike=None):
    """The ten that every mob has. strike: entry for Striking, a claw if none is given."""
    return {'Standing': standing(s), 'Eating': eating(s), 'Walking': going(s, s.walk), 'Running': going(s, s.run), 'Leaping': leaping(s), 'Striking': strike or claw(s), 'Casting': casting(s), 'Hurt': hurt(s), 'Falling': falling(s), 'Rising': rising(s)}


# --- no arm turns over

def spin(axis, a): c, d = cos(radians(a)), sin(radians(a)); x, y, z = axis; q = np.array([[0, -z, y], [z, 0, -x], [-y, x, 0]]); return np.eye(3) + d * q + (1 - c) * q @ q
def turned(a, b): return np.degrees(np.arccos(np.clip((np.tensordot(a, b, ((1, 2), (1, 2))) - 1) / 2, -1, 1)))


def carry(rig, p):
    if p.high is not None: p.move[1] = p.high - rig.at['Hips'][1]; p.floor = 1e-9   # above 0: the feet still keep out of the ground
    return p


def ground(rig, model):
    """fn(pose): lays the lowest corner on the ground as finish.pose_all does, for poses with a floor."""
    rows = [(v, sorted(w.items(), key=lambda x: -x[1])[:4]) for n, p in model.parts.items() if n not in finish.GROUND for q in p for v, w in zip(q['v'], q['w'])]; seat = {k: i for i, k in enumerate(rig.names)}
    v = np.array([r for r, _ in rows], float); j = np.array([[seat[k] for k, _ in w] + [0] * (4 - len(w)) for _, w in rows]); w = np.array([[x for _, x in w] + [0.] * (4 - len(w)) for _, w in rows]); w /= w.sum(1, keepdims=True); rest = np.array([rig.at[k] for k in rig.names])
    def lay(p):
        carry(rig, p)
        for _ in range(12 if p.floor else 0):
            W, P = rig.world(*rig.solve(p)); T = np.array([W[k][1] for k in rig.names]); O = np.array([P[k][1] for k in rig.names]); y = (((v[:, None] - rest[j]) * T[j]).sum(2) + O[j]) * w; low = y.sum(1).min(); p.move[1] -= low * p.floor
            if abs(low * p.floor) < 1e-4: break
        rig.short.clear()
    return lay


def calm(rows, side, use, open_, step, reach, low=0.):
    """Way through all frames with the least turning: (swivel of the elbow about the line from shoulder to wrist, roll of the hand about the thing it holds) for each frame, 0 in all that are not open."""
    up, fore, hand = (b + side for b in ('UpperArm', 'Forearm', 'Hand')); A = np.arange(-reach, reach + .1, step); out = []; score = None; back = []
    for i, (W, P, _) in enumerate(rows):
        a = A if open_[i] else np.zeros(1); b = A if open_[i] and use[i] else np.zeros(1); u = unit(P[hand] - P[up]); S = [spin(u, x) for x in a]
        U = np.array([W['Chest'].T @ q @ W[up] for q in S]); M = [spin(W[hand] @ AXIS, x) @ W[hand] for x in b]
        H = np.array([W[fore].T @ q.T @ h for q in S for h in M]) if use[i] else np.array([W[fore].T @ W[hand]] * len(a)); st = [(x, y) for x in a for y in b]; k = np.repeat(np.arange(len(a)), len(b)); stay = np.array([.40 * x * x + .06 * y * y for x, y in st]); high = np.array([(P[up] + q @ (P[fore] - P[up]))[1] for q in S]); stay = stay + 4e6 * np.maximum(min(P[fore][1], low) - high, 0)[k]  # no elbow into the ground
        if score is None: score = stay
        else:
            tu, th = turned(U0, U)[np.ix_(k0, k)], turned(H0, H); hard = lambda t: t * t + 12 * np.maximum(t - 55, 0) ** 2 + 200 * np.maximum(t - 90, 0) ** 2
            total = score[:, None] + hard(tu) + hard(th); best = total.argmin(0); back.append(best); score = total[best, np.arange(len(st))] + stay
        U0, H0, k0 = U, H, k; out.append(st)
    i = int(score.argmin()); way = [i]
    for best in back[::-1]: i = int(best[i]); way.append(i)
    return [out[n][i] for n, i in enumerate(way[::-1])]


def steady(s, table, also=None, lay=None, most=60., wide=7):
    """Wraps the entries of a table: where an upper arm or a hand turns by more than `most` degrees between two frames, or jumps there and back, the elbow swivels and the hand rolls round the thing it holds so that the turn spreads over `wide` frames.
    The palm, the thing in the hand, hits, holds and both ends of the clip stay. Clips without such a frame stay as they are. also: see build, lay: see ground."""
    rig = s.rig

    def one(name):
        fn, n, loop, more = table[name]; T = (n - 1) / 30; plan = []
        def pose(i):
            t = 0. if loop and i == n - 1 else i / 30; p = fn(s, t, T)
            if plan: p.steady = plan[i]
            if also: also(p, name, t, T)
            return p
        def look():
            rows = []
            for i in range(n):
                p = pose(i)
                if lay: lay(p)
                W, P = rig.world(*rig.solve(p)); rows.append((W, P, p.q))
            rig.short.clear(); return rows
        still = {0, n - 1} | {round(h * 30) for h in more.get('hits') or []}
        if more.get('hold'): still |= set(range(round(more['hold'][0] * 30), round(more['hold'][1] * 30) + 1))
        for step, reach_ in ((15, 165), (5, 25), (5, 25)):
            rows = look(); new = [dict(q) for q in plan] or [{} for _ in range(n)]; hot = False
            for t, side, _ in SIDE:
                up, fore, hand = (b + side for b in ('UpperArm', 'Forearm', 'Hand')); use = [bool(q['aim' + t][3] > .02 or t == 'L' and q['both'][0] > .02) for *_, q in rows]; bad = np.zeros(n, bool)
                for a, b in (('Chest', up), (fore, hand)):
                    L = np.array([W[a].T @ W[b] for W, *_ in rows]); d = np.array([turned(L[i:i + 1], L[i + 1:i + 2])[0, 0] for i in range(n - 1)]); bad[1:] |= d > most
                    for i in range(n - 2): bad[i + 1] |= min(d[i], d[i + 1]) > 22 and turned(L[i:i + 1], L[i + 2:i + 3])[0, 0] < .5 * max(d[i], d[i + 1])
                if not bad.any() and not (step == 5 and any(hand in q or 'Elbow' + side in q for q in plan)): continue
                open_ = [i not in still and (bad[max(0, i - wide):i + wide + 1].any() or 'Elbow' + side in new[i]) for i in range(n)]
                if not any(open_): continue
                hot = True; way = calm(rows, side, use, open_, step, reach_, .12 * rig.arm)
                for i, (a, b) in enumerate(way):
                    if not open_[i]: continue
                    W, P, _ = rows[i]; u = unit(P[hand] - P[up]); v = P[fore] - P[up]; new[i]['Elbow' + side] = spin(u, a) @ unit(v - u * (v @ u))
                    if use[i]: new[i][hand] = spin(W[hand] @ AXIS, b) @ W[hand]; new[i]['Palm' + side] = P[hand] + W[hand] @ rig.palm[t]
            if not hot: break
            plan[:] = new
        def f(style, t, T_): return pose(round(t * 30))
        return (f, n, loop, more) if plan or also else table[name]
    return {k: one(k) for k in table}


# --- things that hang on the body

@dataclass
class Hang:
    """A joint that follows the body with a delay: ear, sack, tail, cloak. tip: end of the thing, in the place of rest. stiff: how hard it is drawn to its place on the parent (1/s2), weight: share of gravity,
    drag: how fast it comes to rest (1/s), wind: share of the speed of a gait that blows on it, most: largest turn from its place. push(W, P, point): moves a tip out of the body, see ball."""
    joint: str
    tip: tuple
    stiff: float = 150.
    weight: float = 1.
    drag: float = 7.
    wind: float = 1.
    most: float = 80.
    push: object = None


def ball(rig, joint, middle, radius):
    """push for a Hang: the tip stays out of a ball that is fixed to a joint. middle: in the place of rest."""
    d = np.array(middle, float) - rig.at[joint]
    def push(W, P, x): c = P[joint] + W[joint] @ d; v = x - c; r = np.linalg.norm(v); return c + v / r * radius if 0 < r < radius else x
    return push


def hung(s, table, hangs, also=None):
    """Wraps the entries of a table so that all hanging joints swing. Parents stand before children in hangs. also: fn(pose, clip, t, T) sets more turns first."""
    rig = s.rig; long = {h.joint: np.array(h.tip, float) - rig.at[h.joint] for h in hangs}; out = {}; state = {}; plan = {}

    def raw(name, i):
        fn, n, loop, _ = table[name]; T = (n - 1) / 30; t = 0. if loop and i == n - 1 else i / 30; p = fn(s, t, T)
        if also: also(p, name, t, T)
        return p

    def swing(name, first):
        fn, n, loop, more = table[name]; m = n - 1; body = []
        for i in range(n): p = raw(name, i); body.append((*rig.world(*rig.solve(p)), p))
        rig.short.clear(); go = np.array([0, 0, more.get('speed', 0.)]); sub = 6; dt = 1 / 30 / sub; x = {}; v = {}; set_ = [dict() for _ in range(n)]; now = first
        for h in hangs:  # where it hangs at the start
            x[h.joint] = v[h.joint] = None
        for i in range(-(3 * m) if loop else 0, m + 1):
            a, b = body[(i - 1) % m if loop else max(i - 1, 0)], body[i % m if loop else i]
            for k in range(1, sub + 1):
                f = k / sub; W = {j: a[0][j] * (1 - f) + b[0][j] * f for j in a[0]}; P = {j: a[1][j] * (1 - f) + b[1][j] * f for j in a[1]}
                for h in hangs:
                    j, up, L = h.joint, rig.parent[h.joint], np.linalg.norm(long[h.joint]); U = unit_turn(W[up]); root = P[up] + U @ (rig.at[j] - rig.at[up]); home = root + U @ long[j]
                    if x[j] is None: x[j] = root + U @ (now[j] @ long[j] if now else long[j]); v[j] = np.zeros(3)
                    acc = h.stiff * (home - x[j]) - h.drag * (v[j] - (home - v.get((j, 'h'), home)) / dt * .35) - [0, 9.81 * h.weight, 0] - h.wind * h.drag * go * .5; v[j, 'h'] = home
                    v[j] = v[j] + acc * dt; y = x[j] + v[j] * dt; d = y - root; d *= L / (np.linalg.norm(d) or 1); y = root + d
                    if h.push: y = h.push(W, P, y); d = y - root; d *= L / (np.linalg.norm(d) or 1); y = root + d
                    turn_ = arc(long[j], U.T @ (y - root)); ang = np.degrees(np.arccos(np.clip((turn_.trace() - 1) / 2, -1, 1)))
                    if ang > h.most: turn_ = between(np.eye(3), turn_, h.most / ang); y = root + U @ turn_ @ long[j]
                    v[j] = (y - x[j]) / dt; x[j] = y; W[j] = U @ turn_; P[j] = root; set_[i % m if loop else i][j] = turn_
        return set_, m

    def settle(name):
        fn, n, loop, more = table[name]; first = None if name == 'Standing' else settle(after)[-1] if name == 'Rising' and (after := 'Falling') in table else settle('Standing')[0]
        if name in state: return state[name]
        q, m = swing(name, first)
        if loop: q[m] = q[0]
        else:
            if first: q[0] = first
            if name != 'Falling' and first is not None:
                goal = settle('Charge' if name == 'ChargeStart' and 'Charge' in table else 'Standing')[0]
                for i in range(n): f = smooth((i - (m - 9)) / 9); q[i] = {j: between(q[i][j], goal[j], f) for j in q[i]}
            if 'hold' in more:
                a, b = (round(t * 30) for t in more['hold'])
                for i in range(max(a, b - 9), b + 1): f = smooth((i - (b - 9)) / 9); q[i] = {j: between(q[i][j], q[a][j], f) for j in q[i]}
        state[name] = q; return q

    def wrap(name):
        fn, n, loop, more = table[name]
        def f(style, t, T):
            i = round(t * 30); p = raw(name, i); p.set |= settle(name)[i]; return p
        return f, n, loop, more
    return {k: wrap(k) for k in table}


def unit_turn(m): u, _, v = np.linalg.svd(m); return u @ v


def build(here, kind, model, s, table, anchors, extras, bare=(), held=(), hangs=(), also=None):
    """finish.build for a table of entries. hangs: see Hang, also: fn(pose, clip, t, T) sets turns of more joints."""
    for t, side, _ in SIDE:  # the real corners of the feet
        ends = [np.array([v for q in model.parts.values() for x in q for v, w in zip(x['v'], x['w']) if w.get(j + side, 0) > .9]) for j in ('Foot', 'Toes')]
        if len(ends[0]): s.rig.block[t] = ends[0], ends[1] if len(ends[1]) else s.rig.block[t][1]
    table = steady(s, table, also, ground(s.rig, model))
    if hangs: table = hung(s, table, list(hangs))
    table = {k: ((lambda *a, fn=fn: carry(s.rig, fn(*a))), *more) for k, (fn, *more) in table.items()}
    finish.build(here, kind, model, s.rig, lambda _: table, s, anchors, extras, bare, held)
