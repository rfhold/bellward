"""Everything a dragon needs: wings of skin that fold over three joints, plates along the body, paws with claws, and the
clips of a heavy body that walks, flies and fights. Lengths in clips are shares of the height of the shoulder."""
from dataclasses import dataclass
from math import asin, cos, degrees, exp, hypot, pi, radians, sin, tau

import numpy as np

import rig
import shape
from many import about, along
from motion import tread, K, bump, feet_cycle, smooth
from rig import Leg, Pose, between, turn
from shape import ring
from upright import rod, sheet

WING = ('Wing', 'Wing2', 'Wing3')


def unit(v): v = np.array(v, float); return v / np.linalg.norm(v)
def lerp(a, b, t): return np.array(a, float) * (1 - t) + np.array(b, float) * t


def spike(path, sizes, n=4, up=(0, 1, 0)):
    """Rings of a rod whose last point is one corner."""
    return rod(path, [*sizes, sizes[-1]], n, up)[:-1] + [np.array([path[-1]], float)]


def blend(a, b, t):
    """Weights between two sets of weights."""
    return {k: x for k in {**a, **b} if (x := a.get(k, 0) * (1 - t) + b.get(k, 0) * t) > 0}


def legs(front, hind):
    """front, hind: (x, z) of the toes."""
    out = {}
    for t, s, m in (('L', '.L', 1), ('R', '.R', -1)):
        out[t + 'F'] = Leg(['Upper' + s, 'Fore' + s, 'ForeFoot' + s], (m * front[0], 0, front[1]), (-1,))
        out[t + 'H'] = Leg(['Thigh' + s, 'Shin' + s, 'Foot' + s], (m * hind[0], 0, hind[1]), (1,))
    return out


class Model(shape.Model):
    """Shade reaches further on a body of this size."""
    def join(self, names, deepest=.6, reach=.7, bare=()): return super().join(names, deepest, reach, bare)


class Trunk:
    """The long body from the tip of the tail to the nape. rows: back (z, y), belly (z, y), half width, outline.
    chain: joints from the tail to the head, at: their places. u counts the rows, with fractions between them."""
    def __init__(self, rows, chain, at, soft=.9):
        self.rows, self.soft, self.place = rows, soft, at; mid = np.array([lerp(a, b, .5) for a, b, *_ in rows]); fine = np.linspace(0, len(rows) - 1, 40 * len(rows)); line = np.stack([np.interp(fine, range(len(rows)), mid[:, k]) for k in (0, 1)], 1)
        near = lambda k: fine[np.argmin(np.linalg.norm(line - [at[k][2], at[k][1]], axis=1))]
        self.chain = [(a, near(a if a[:4] == 'Tail' else b)) for a, b in zip(chain, chain[1:])] + [(chain[-1], 99.)]

    def weights(self, u):
        out, left = {}, 1.
        for k, p in self.chain:
            t = min(1, max(0, (u - p) / (2 * self.soft) + .5))
            if left * (1 - t) > 1e-6: out[k] = left * (1 - t)
            left *= t
        return out

    def rings(self): return [ring(a, b, w, o) for a, b, w, o in self.rows]

    def at(self, u, t, side=1, out=0.):
        """Corner on the skin: t runs from the back (0) over the flank to the belly (1). out: away from the skin."""
        i = min(int(u), len(self.rows) - 2); f = u - i; p = []
        for a, b, w, o in self.rows[i:i + 2]: c = lerp(a, b, t); p.append(np.array([side * w * np.interp(t, *zip(*o)), c[1], c[0]]))
        q = lerp(*p, f); c = np.array([0, *lerp(lerp(self.rows[i][0], self.rows[i][1], .5), lerp(self.rows[i + 1][0], self.rows[i + 1][1], .5), f)[::-1]]); return q + unit(q - c) * out if out else q

    def way(self, u, t=0., side=1): return unit(self.at(min(u + .3, len(self.rows) - 1), t, side) - self.at(max(u - .3, 0), t, side))

    def ground(self, plates=.10, to=5.5):
        """What can lie on the ground: corners under the trunk, and the middle and the radius of each row of tail and neck.
        A row close to its joint hangs on the joint before it, which alone can lift it. plates: how thick the belly plates are, to: the row where they end."""
        belly, low, names = [], {k: [] for k, _ in self.chain}, [k for k, _ in self.chain]
        for u, (a, b, w, o) in enumerate(self.rows):
            f = self.weights(u); k = max(f, key=f.get); c = lerp(a, b, .5)
            if k not in ('Hips', 'Chest') and np.hypot(c[0] - self.place[k][2], c[1] - self.place[k][1]) < .36: k = names[names.index(k) + (1 if k[:4] == 'Tail' else -1)]
            if k in ('Hips', 'Chest'): belly += [(k, self.at(u, t, side), plates if t > .75 else .02) for t in (.4, .6, .8, .92, 1.) for side in (1, -1)]
            else: low[k].append(({k: 1}, (0, c[1], c[0]), np.linalg.norm(np.subtract(a, b)) / 2 + (plates if u > to else .02)))
        return belly, low


def scutes(m, part, trunk, cuts, across, paint, low=.045, high=.085):
    """Belly plates that overlap to the rear. cuts: borders from the throat to the tail in rows of the trunk, across: places from the flank to the belly."""
    rings, w = [], []
    for a, b in zip(cuts, cuts[1:]):
        for u, out in ((a, low), (b + (a - b) * .08, high)):
            q = [trunk.at(u, t, 1, out) for t in across] + [trunk.at(u, 1, 1, out * 1.2)] + [trunk.at(u, t, -1, out) for t in across[::-1]] + [trunk.at(u, .62, 1) * [0, 1, 1]]
            rings.append(np.array(q)); w.append(trunk.weights(u))
    m.shell(part, rings, w, paint, rough=.006)


def plate(m, part, at, way, up, size, weights, paint, sweep=.45):
    """Keeled plate on the skin. size: length, half width, height; the tip leans back by sweep of the length."""
    way, up = unit(way), unit(np.array(up) - unit(way) * (np.array(up) @ unit(way))); s = np.cross(way, up); long, wide, high = size; at = np.array(at, float)
    v = np.array([at + way * long * .5, at + s * wide - way * long * .06, at - way * long * .5, at - s * wide - way * long * .06, at + up * high - way * long * sweep]) + m.rng.uniform(-.04, .04, (5, 3)) * wide
    m.add(part, v, np.array([(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4), (0, 2, 1), (0, 3, 2)]), [weights] * 5, [(0, 0), (0, 1), (0, 1), (0, 0), (0, 2), (0, 2)], paint)


def pair(m, part, at, way, up, size, weights, paint, sweep=.45):
    """A plate on the left and its twin on the right."""
    for k, s in ((1, '.L'), (-1, '.R')): f = np.array([k, 1, 1]); plate(m, part, at * f, way * f, up * f, size, {shape.side(b, s): x for b, x in weights.items()}, paint, sweep)


def paw(m, at, bone, toes, size, paint, claw):
    """Toes and claws on the ground. toes: (degrees to the outside, length)."""
    at = np.array(at, float)
    for i, (a, l) in enumerate(toes):
        d = np.array([sin(radians(a)), 0, cos(radians(a))]); k = size; p = lambda f, y: at * [1, 0, 1] + d * l * f + [0, y * k, 0]
        m.shell(part='Toes' + ' %d' % (i + 1) * (i > 0), rings=rod([p(.32, .115), p(.68, .098), p(1., .055)], [(.112 * k, .088 * k), (.094 * k, .082 * k), (.05 * k, .052 * k)], 6, (0, 1, 0)), weights={bone: 1}, paint=paint, rough=.004, mirror=True, caps=(0, .01))
        m.shell(part='Claws', rings=spike([p(.94, .075), p(1.22, .080), p(1.55, .004)], [(.036 * k, .030 * k), (.030 * k, .022 * k)]), weights={bone: 1}, paint=claw, mirror=True)


class Fan:
    """The skin of one wing as rows from the arm to the hem and columns from the first finger to the body.
    tips: of the fingers, share: how much of the turn of the wrist each finger takes. body: (upper, lower) end on the flank."""
    def __init__(self, J, tips, share, body, trunk, bow=.05, hem=.17, sag=.05, steps=3):
        S, E, W = (np.array(J[k + '.L'][1], float) for k in WING); self.S, self.E, self.W = S, E, W; tips = [np.array(t, float) for t in tips]; self.tips, self.bow = tips, bow
        n = unit(np.cross(tips[-1] - W, tips[0] - W)); self.n = n if n[1] > 0 else -n
        self.own = [{k: x for k, x in (('Wing.L', a), ('Wing2.L', 1 - a - t), ('Wing3.L', t)) if x > 1e-9} for a, t in (q if isinstance(q, tuple) else (0, q) for q in share)]; self.cols = []; self.fingers = []
        for k in range(len(tips)):
            self.fingers.append(len(self.cols)); self.cols.append((lambda s, k=k: self.finger(k, s), lambda s, k=k: self.held(k, s)))
            if k + 1 == len(tips): break
            for j in range(1, steps):
                t = j / steps; cut = 1 - hem * sin(pi * t); wide = np.linalg.norm(tips[k + 1] - tips[k])
                self.cols.append((lambda s, k=k, t=t, c=cut, w=wide: lerp(self.finger(k, s * c), self.finger(k + 1, s * c), t) + self.n * sag * w * sin(pi * t) * s ** .7, lambda s, k=k, t=t: blend(self.held(k, s), self.held(k + 1, s), t)))
        top, low = (np.array(q, float) for q in body); arm = [(W, {'Wing2.L': 1}), (lerp(W, E, .5), {'Wing2.L': 1}), (E, {'Wing.L': .5, 'Wing2.L': .5}), (lerp(E, S, .55), {'Wing.L': 1}), (top, None)]; last = len(arm) - 1
        for c in range(1, len(arm)):
            t = c / last; a, wa = arm[c]; b = lerp(tips[-1], low, t); b = b + (a - b) * hem * sin(pi * t) * .8; wide = np.linalg.norm(low - tips[-1])
            place = lambda s, a=a, b=b, t=t, w=wide: lerp(a, b, s) + self.n * sag * w * sin(pi * t) * sin(pi * min(1, s) * .6)
            flank = lambda s: trunk.weights(np.interp(lerp(top, low, s)[2], [q[0][0] for q in trunk.rows], range(len(trunk.rows))))
            self.cols.append((place, (lambda s, w=wa, t=t: blend(w, blend(self.own[-1], flank(1.), t), s)) if wa else flank))

    def held(self, k, s):
        """The outer half of the first two fingers hangs on the tip of the wing, which comes later than the hand."""
        q = (.95, .75, 0, 0)[k] * smooth((s - .38) / .40); w = dict(self.own[k]); x = w.get('Wing3.L', 0) * q
        if x > .01: w['Wing3.L'] -= x; w['WingTip.L'] = x
        return {b: v for b, v in w.items() if v > 1e-9}

    def finger(self, k, s):
        a = self.W + unit(self.tips[k] - self.W) * .22; b = self.tips[k]; return lerp(a, b, s) + self.n * self.bow * np.linalg.norm(b - a) * sin(pi * s)

    def skin(self, m, part, cuts, paint, thick=.012, rough=.012, torn={}):
        """torn: how much of a column is left, {('.L', column): share}."""
        w = [[w(s) for _, w in self.cols] for s in cuts]; noise = m.rng.uniform(-rough, rough, (len(cuts), len(self.cols), 3)); noise[0] = 0
        for k in ('.L', '.R'): grid = np.array([[p(s * torn.get((k, i), 1)) for i, (p, _) in enumerate(self.cols)] for s in cuts]) + noise; sheet(m, part, grid * [1 if k == '.L' else -1, 1, 1], [[{shape.side(b, k): x for b, x in q.items()} for q in r] for r in w], paint, [thick * (.4 if s == 0 else 1) for s in cuts], alike=True)

    def bones(self, m, parts, radii, paint, knots=(-.04, .28, .50, .76), mirror=True):
        """Finger bones, thickest at the knuckle."""
        for k, r in enumerate(radii):
            m.shell(parts[k % len(parts)], spike([self.finger(k, s) for s in (*knots, 1.03)], [(r * q, r * q * .9) for q in (1, .72, .86, .50)], 5, self.n), [self.held(k, s) for s in (*knots, 1.03)], paint, rough=.004, mirror=mirror)

    def ground(self):
        """What the joints of both wings hold up."""
        out = {}
        for k, s in ((1, '.L'), (-1, '.R')):
            f = np.array([k, 1, 1]); own = [{shape.side(b, s): x for b, x in w.items()} for w in self.own]
            out |= {'Wing' + s: [({'Wing' + s: 1}, self.E * f, .17)], 'Wing2' + s: [({'Wing2' + s: 1}, self.W * f, .13)], 'Wing3' + s: [(w, lerp(self.W, t, q) * f, r) for w, t in zip(own, self.tips) for q, r in ((1.03, .04), (.65, .08), (.35, .12))]}
        return out


def folded(J, first, elbow, wrist, tip, normal, hand):
    """Local turns that fold an open left wing: where elbow, wrist and tip of the first finger go, and where the upper side of arm and hand looks."""
    S, E, W = (np.array(J[k + '.L'][1], float) for k in WING); first = np.array(first, float)
    def frame(d, n): d = unit(d); n = unit(np.array(n) - d * (np.array(n) @ d)); return np.stack([d, n, np.cross(d, n)], 1)
    flat = unit(np.cross(W - E, E - S)); flat = flat if flat[1] > 0 else -flat; elbow, wrist, tip = (np.array(q, float) for q in (elbow, wrist, tip)); a = np.linalg.norm(E - S); b = np.linalg.norm(W - E)
    M = [frame(elbow - S, normal) @ frame(E - S, flat).T, frame(wrist - elbow, normal) @ frame(W - E, flat).T, frame(tip - wrist, hand) @ frame(first - W, (0, 1, 0)).T]
    return dict(zip(WING, (M[0], M[0].T @ M[1], M[1].T @ M[2])))


class Rig(rig.Rig):
    """Pose.fold: how far shoulder, elbow and wrist of the wings are folded, 0 open to 1 on the back, one entry for both or {'.L': .., '.R': ..}.
    The turns of the three joints come on top of it. Belly, tail, neck and wings lie down on the ground and do not go through it, unless Pose.air.
    Pose.aim: {joint: (share, (pitch, yaw, roll))} turns against the world instead of the joint before, in the order of the chain.
    belly: (joint, place, radius) of the trunk. low: {joint: [(weights, place, radius)]}, what each joint of a chain holds up, in the order of the chain."""
    def __init__(self, joints, legs, folded, belly=(), low={}):
        super().__init__(joints, legs); self.folded, self.belly, self.low = folded, [(b, np.array(q, float), r) for b, q, r in belly], {k: [(w, np.array(q, float), r) for w, q, r in v] for k, v in low.items()}

    def lay(self, R, W, P, b):
        """Lifts joint b until all that it holds up is above the ground, but never far beyond level."""
        up = self.parent[b]; W[b] = W[up] @ R[b]; P[b] = P[up] + W[up] @ (self.at[b] - self.at[up]); deep = False
        for _ in range(40):
            worst, best = -1e-4, None
            for w, q, r in self.low.get(b, ()):
                y = sum(x * (P[j] + W[j] @ (q - self.at[j]))[1] for j, x in w.items()) - r; d = W[b] @ (q - self.at[b]); room = (27 - degrees(asin(min(1, max(-1, (y + r - P[b][1]) / np.linalg.norm(d)))))) / w[b]
                if y < worst and room > .01: worst, best = y, (d, w[b], room)
            if best is None: break
            d, x, room = best; flat = max(.15, hypot(d[0], d[2])); W[b] = about((-d[2] / flat, 0, d[0] / flat), min(9, room, degrees(-worst / flat / x))) @ W[b]; deep = True
        if deep: R[b] = W[up].T @ W[b]

    def near(self, pose):
        """A foot in the air comes along before its leg is straight, so that no knee snaps."""
        P = self.world({k: turn(*pose.turns.get(k, (0, 0, 0))) for k in self.names}, pose.move)[1]
        for name, leg in self.legs.items():
            f = pose.feet.get(name, {})
            if not f.get('y'): continue
            a, b, c = (self.at[k] for k in leg.bones); long = hypot(hypot(*(b - a)[1:]) + hypot(*(c - b)[1:]), (c - a)[0]); give = .06 * long; at = np.array([f.get('x', 0), f['y'], f.get('z', 0)])
            d = leg.toe + at + turn(f.get('pitch', 0), f.get('yaw', 0)) @ (c - leg.toe) - P[leg.bones[0]]; far = np.linalg.norm(d)
            if far > long - give: f['x'], f['y'], f['z'] = at + d * ((long - give * exp((long - give - far) / give)) / far - 1)

    def solve(self, pose):
        air = getattr(pose, 'air', False)
        if self.belly and not air:
            W, P = self.world({k: turn(*pose.turns.get(k, (0, 0, 0))) for k in self.names}, pose.move); y = min((P[b] + W[b] @ (q - self.at[b]))[1] - r for b, q, r in self.belly)
            if y < 0: pose.move[1] -= y
        self.near(pose)
        R, move = super().solve(pose); D = np.diag([-1., 1., 1.]); fold = getattr(pose, 'fold', (1., 1., 1.))
        for s in ('.L', '.R'):
            for b, q in zip(WING, fold[s] if isinstance(fold, dict) else fold): F = between(np.eye(3), self.folded[b], q); R[b + s] = R[b + s] @ (F if s == '.L' else D @ F @ D)
        W, P = self.world(R, move)
        for b, (q, a) in getattr(pose, 'aim', {}).items(): up = self.parent[b]; W[b] = between(W[up] @ R[b], turn(*a), q); R[b] = W[up].T @ W[b]
        if not air:
            W, P = self.world(R, move)
            for b in self.low: self.lay(R, W, P, b)
        return R, move


@dataclass
class Style:
    size: float = 2.4                      # height of the shoulder
    walk: tuple = (1.19167, 39, .65, .11)  # stride, frames, share on the ground, lift
    run: tuple = (2.13889, 22, .37, .12)
    beat: tuple = (33, 12.)                # frames of one beat of the wings, metres a second
    glide: tuple = (96, 12.)
    rise: float = 6.                       # metres of TakeOff, Landing and Dive, whose heights are those of the Black dragon times near and far
    tuck: tuple = ((35, -89, 74), (66, -32, 92))  # fore and hind legs in the air
    bow: tuple = (-9, -2, 9, 6)            # neck of Standing
    stance: tuple = ((.0, -.05), (.02, .06), (.02, .05), (.0, -.06))  # x out, z of the feet LH LF RH RF at rest


FOOT = (('LH', 1, 0, 0.), ('LF', 1, 1, .23), ('RH', -1, 0, .5), ('RF', -1, 1, .73))  # name, side, front, when it lands in a walk
LONG = ('Neck', 'Neck2', 'Neck3', 'Head'); BACK = ('Tail', 'Tail2', 'Tail3', 'Tail4')


def neck(p, pitch, yaw=(0, 0, 0, 0), q=1.):
    for b, a, y in zip(LONG, pitch, yaw): p.add(**{b: (q * a, q * y)})


def tail(p, pitch, yaw=(0, 0, 0, 0), q=1.):
    for b, a, y in zip(BACK, pitch, yaw): p.add(**{b: (q * a, q * y)})


def wings(p, up=0., ahead=0., pitch=0., elbow=0., hand=0., open=(0, 0, 0)):
    """Both alike. up and ahead: the whole wing, pitch: front edge down, elbow and hand: what follows them up, open: shoulder, elbow, wrist."""
    for s, m in (('_L', 1), ('_R', -1)): p.add(**{'Wing' + s: (pitch, -m * ahead, m * up), 'Wing2' + s: (0, 0, m * elbow), 'Wing3' + s: (0, 0, m * hand)})
    p.fold = tuple(1 - q for q in open)


def flap(p, u, open=(1, 1, 1), deep=1.):
    """A beat: down and ahead from 0 to a half with the wing wide open, up again half folded."""
    w = tau * u; c, d = cos(w), sin(w); up = (.5 - .5 * sin(w - .3)) ** 3; a, b, e = open
    wings(p, a * (9 + 36 * deep * c), a * (-3 - 11 * deep * c), a * 10 * deep * d, b * (-3 + 9 * deep * sin(w - .25)), e * (-6 + 17 * deep * sin(w - .5)), (a * (1 - .10 * up), b * (1 - .30 * up), e * (1 - .28 * up)))


def soar(p, s, u, q=1.):
    """Body in the air, stretched, carried by the beat."""
    w = tau * u; d = sin(w); p.move[1] -= .10 * s.size * d * q; p.add(Hips=(q * (-3 + 2.2 * cos(w + .6)), 0), Chest=(q * 2 * cos(w + .9), 0))
    neck(p, (30 - 5 * d, 14 - 4 * sin(w - .5), -14 + 2 * sin(w - .9), -20 + 6 * sin(w - .3)), q=q); tail(p, (10 + 4 * sin(w - .3), 5 + 4 * sin(w - 1.), 4 + 5 * sin(w - 1.7), 2 + 6 * sin(w - 2.4)), q=q)


def tucked(p, s, q=1., sway=0.):
    for leg, m, front, _ in FOOT: p.limp[leg] = (q, [a + b * sway for a, b in zip(s.tuck[0 if front else 1], (1, -.6, 1))])


def standing(s, t, T):
    """He watches: the weight goes slowly over to one side, the free forepaw scrapes the rock, the end of the tail flicks, the throat swallows; the wings settle once."""
    p = Pose(); u = t / T; h = s.size; k = lambda *a: K(u, *a); b = sin(tau * 2 * u); shrug = bump(u, .54, .74); w = tau * u
    over = k((0, 0), (.08, 0), (.22, 1), (.46, 1), (.60, -.8), (.86, -.8), (1, 0)); late = k((0, 0), (.12, 0), (.28, 1), (.50, 1), (.66, -.8), (.89, -.8), (1, 0)); flick = bump(u, .70, .77) - .6 * bump(u, .76, .85) + .7 * bump(u, .33, .39) - .4 * bump(u, .38, .46)
    p.feet['RF'] = dict(y=h * .075 * bump(u, .26, .345), z=h * .085 * k((.26, 0), (.335, 1), (.36, 1), (.46, 0)), pitch=14 * bump(u, .26, .33)); p.feet['LF'] = dict(y=h * .05 * bump(u, .68, .76))
    p.move += [h * .040 * over, h * (.007 * b - .012 * abs(over)), h * .012 * late]; p.add(Throat=(-3 - 3 * b + 3 - 9 * bump(u, .50, .60), 0), Hips=(0, 1.2 * over, 1.8 * over), Chest=(-1.6 * b, 1.8 * late - 1.2 * over, .6 * late - 1.8 * over), Jaw=(2 + 2.5 * sin(tau * 2 * u - 1.9) - (2 - 2.5 * sin(1.9)), 0))
    look = k((0, 0), (.10, 0), (.26, 1), (.40, .9), (.64, -.8), (.80, -.7), (1, 0)); nod = k((0, 0), (.3, 3), (.5, -3), (.7, 4), (1, 0))
    neck(p, (1.2 * b + nod * .4, .4 * b, .6 * sin(tau * 2 * u - .5) + .6 * sin(.5), nod), [look * a for a in (8, 10, 10, 12)])
    tail(p, (.5 * b, .5 * sin(tau * 2 * u - .6) + .5 * sin(.6), 0, 1.5 * sin(w - 1) + 1.5 * sin(1)), [a * (sin(w - g) + sin(g)) + q * flick for a, g, q in ((2, .2, 0), (3.5, .8, 2), (5, 1.5, 9), (8, 2.3, 18))])
    wings(p, 1.2 * b + 11 * shrug, 0, 0, 0, 0, (.02 * b * (1 - shrug) + .24 * shrug, .20 * shrug, .14 * shrug)); return p


def eating(s, t, T):
    """One forefoot holds the prey, the head tears at it."""
    p = Pose(); u = t / T; h = s.size; k = lambda *a: K(u, *a); pull = sum(k((a, 0), (a + .10, 1), (a + .16, .8), (a + .30, 0)) for a in (.10, .52)); bite = sum(bump(u, a, a + .14) for a in (.0, .42)); side = sin(tau * u); b = sin(tau * 2 * u)
    p.move += [0, h * (-.09 + .02 * pull + .005 * b), h * (.06 - .08 * pull)]; p.add(Hips=(4 - 3 * pull, 0, 0), Chest=(2 - 4 * pull, 2 * side), Jaw=(4 + 16 * bite, 0))
    neck(p, (18 - 9 * pull, 35 - 4 * pull, 12 - 2 * pull, -38 + 5 * pull), [(3, 4, 4, 6)[i] * side + (0, 2, 3, 6)[i] * pull * sin(tau * 5 * u) for i in range(4)]); p.add(Head=(0, 0, 9 * side * pull))
    tail(p, (-2, 1 + b, 2, 3), [a * sin(tau * u - g) for a, g in ((3, .2), (4, .9), (6, 1.6), (9, 2.4))]); wings(p, 2 * b, 0, 0, 0, 0, (.05, .02, .02)); p.feet['LF'] = dict(z=h * .17, x=-h * .03); p.feet['RF'] = dict(z=-h * .03, x=-h * .02); return p


def gait(p, s, u, way, when, ahead, heel=20, back=(26, 30)):
    """when: landing of each foot, ahead: how far the fore feet step beyond their place, heel: its lift at the push off, back: in the air."""
    h = s.size; stride, _, duty, lift = way
    for (leg, m, front, _), at in zip(FOOT, when):
        ph = (u - at) % 1; f = feet_cycle(ph, stride * h, duty, lift * h * (1.1 if front else .9), heel, 0, ahead * h if front else 0); q = f.pop('swing')
        p.feet[leg] = f | dict(x=-m * h * .02 * q, pitch=K(ph, (.4 * duty, 0), (duty, heel), (.72 * duty + .28, back[1 - front]), (.14 * duty + .86, -4), (1, 0)))


def walking(s, t, T):
    """The head swings to the side of the next fore foot before that lands, then the weight arrives, and the tail comes last."""
    p = Pose(); u = t / T; h = s.size; w = tau * u; when = [f[3] for f in FOOT]; gait(p, s, u, s.walk, when, -.065); step = sum((1.3 if f[2] else 1) * K((u - f[3]) % 1, (0, 0), (.10, 1), (.27, 0)) for f in FOOT)
    p.move += [h * .034 * sin(w - .5), h * (-.062 - .020 * step), 0]; c = lambda a: cos(tau * (u - a)); hip, chest, roll, tip = -5 * c(0), -5 * c(.23), -3.6 * c(.83), -3.4 * c(.06)
    p.add(Hips=(.8 * sin(2 * w), hip, roll), Chest=(-1.2 * sin(2 * w + .6), chest - hip, tip - roll))
    p.add(Throat=(-3 - 3 * sin(2 * w), 0)); neck(p, (14 + 1.6 * sin(2 * w), 6, -6, -14 + 3.2 * sin(2 * w - .9)), [-chest * a + b * c(-.14) for a, b in ((.30, 4.5), (.32, 5), (.25, 4), (.13, 2.5))]); tail(p, (1 + .8 * sin(2 * w), .8 * sin(2 * w - .8), 0, 1), [a * c(g) for a, g in ((6, .16), (8, .28), (10, .42), (13, .57))])
    wings(p, 1.0 + 2.6 * step, 0, 0, 0, 0, (.03 + .03 * step, .02 * step, .0)); return p


def running(s, t, T):
    """A heavy gallop, one short moment off the ground."""
    p = Pose(); u = t / T; h = s.size; c = lambda a, n=1: cos(tau * n * (u - a)); gait(p, s, u, s.run, (0, .42, .10, .54), -.08, 28, (34, 36)); tilt, bend = -5.5 * c(.20), 7 * c(.0)
    p.move += [0, h * (-.055 + .035 * c(.97) + .012 * c(.97, 2)), h * .02 * c(.4)]; p.add(Hips=(tilt, 1.5 * c(.3), 1.5 * c(.1)), Chest=(bend, -2 * c(.3), -1.5 * c(.1)))
    neck(p, (21 - .55 * (tilt + bend), 9 - .3 * (tilt + bend), -10 + 2 * c(.5), -20 - .4 * (tilt + bend) + 2 * c(.6))); tail(p, (5 + 5 * c(.42), 3 + 6 * c(.55), 2 + 7 * c(.70), 1 + 8 * c(.86)), [a * c(g) for a, g in ((2, .3), (3, .4), (4, .5), (5, .6))])
    wings(p, 5 + 5 * c(.62), 0, 0, 0, 0, (.08 + .03 * c(.62), .03, .03)); return p


def leaping(s, t, T):
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); q = k((.42, 0), (.62, 1), (.84, 1), (1.02, 0)); y = k((0, 0), (.30, -.17), (.54, .05), (.74, .36), (.95, .02), (1.10, -.17), (1.40, .01), (T, 0)); p.move += [0, h * y, h * k((0, 0), (.36, -.10), (.60, .10), (.95, .06), (1.1, .07), (T, 0))]
    p.add(Hips=(k((0, 0), (.34, 2), (.54, -15), (.76, -2), (.95, 11), (1.09, 4), (1.34, -1.5), (T, 0)), 0), Chest=(k((0, 0), (.34, 5), (.56, -7), (.80, 3), (1.1, 4), (T, 0)), 0))
    neck(p, along(t, (0, (0, 0, 0, 0)), (.34, (-10, -4, 12, 6)), (.60, (20, 8, -6, -8)), (.90, (4, -4, -2, -4)), (1.10, (14, 6, 2, -6)), (T, (0, 0, 0, 0)))); tail(p, along(t, (0, (0, 0, 0, 0)), (.36, (4, 2, 0, 0)), (.56, (-4, -3, -3, -3)), (.74, (-7, -6, -6, -6)), (1.04, (9, 8, 9, 10)), (1.30, (1, 3, 5, 7)), (T, (0, 0, 0, 0))))
    flap(p, k((.40, 0), (.80, .5), (1.2, .8)), (k((.10, 0), (.50, .85), (.82, .85), (1.42, 0)), k((.20, 0), (.56, .75), (.82, .75), (1.34, 0)), k((.26, 0), (.60, .65), (.82, .6), (1.24, 0))), .8)
    for leg, m, front, _ in FOOT:
        off, on = (.45, .93) if front else (.54, .99); share = k((off, 0), (off + .16, 1), (on - .18, 1), (on, 0)); p.limp[leg] = (share, (12, -60, 44) if front else (4, 34, 44)); air = off < t < on; p.feet[leg] = dict(pitch=24 * bump(t, off - .16, off + .16), y=h * max(.0005, (y - .02) * (.6 if front else 1)) if air else 0)
    return p


COIL = (14, -34, 26, -2), (52, 16, -46, -22)   # the neck before a bite, pitch and yaw: a bow beside him, so that the head comes back and the throat is hidden


def striking(s, t, T):
    """The wings press shut, he sinks low and lays the neck in a bow beside him, the jaws open, the glowing throat hidden: only fire shows it. Then the body throws the head ahead. It stays down there for a moment, the jaw open, and is drawn back along the ground."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); shake = bump(t, .88, 1.44) * sin(tau * 3.2 * (t - .88)); p.move += [0, h * k((0, 0), (.30, -.15), (.62, -.20), (.76, -.21), (.86, -.10), (1.10, -.105), (1.6, .005), (T, 0)), h * k((0, 0), (.30, -.11), (.62, -.19), (.76, -.21), (.86, .28), (1.10, .26), (1.62, -.01), (T, 0))]
    near = k((.76, 0), (.86, 1), (1.10, 1), (1.6, 0)); p.move += [0, -.116 * near, -.226 * near]
    p.add(Hips=(k((0, 0), (.30, 3), (.62, 4), (.76, 4), (.86, 5), (1.1, 4.5), (1.6, -1), (T, 0)), 0), Chest=(k((0, 0), (.30, 5), (.62, 6), (.76, 6), (.87, 3), (1.1, 3), (1.6, -1), (T, 0)), 2 * shake), Jaw=(k((0, 0), (.22, 20), (.45, 34), (.70, 36), (.80, 40), (.865, -1), (1.06, 0), (1.22, 15), (1.45, 4), (T, 0)), 0), Head=(0, 0, 8 * shake), Throat=(k((0, 0), (.3, 5), (.6, 6), (.86, 4), (1.3, -6), (T, 0)), 0))
    neck(p, along(t, (0, (0, 0, 0, 0)), (.26, tuple(.8 * x for x in COIL[0])), (.60, COIL[0]), (.76, tuple(1.06 * x for x in COIL[0])), (.86, (29, 6, -11, -37)), (1.08, (27, 7, -9, -33)), (1.20, (31, 9, -6, -26)), (1.36, (27, 7, -4, -24)), (1.66, (-5, -3, 5, 4)), (T, (0, 0, 0, 0))), [a * shake + b * k((0, 0), (.28, .8), (.60, 1), (.76, 1.06), (.86, 0)) for a, b in zip((1, 2, 3, 6), COIL[1])])
    tail(p, along(t, (0, (0, 0, 0, 0)), (.64, (-1, -1, 3, 5)), (.88, (7, 6, 5, 4)), (1.2, (1, 2, 5, 8)), (T, (0, 0, 0, 0)))); wings(p, k((0, 0), (.30, -3), (.74, -4), (.88, 9), (1.1, 4), (1.4, 7), (T, 0)), 0, 0, 0, 0, (k((0, 0), (.74, -.02), (.90, .20), (1.15, .12), (T, 0)), k((0, 0), (.76, 0), (.94, .12), (1.2, .06), (T, 0)), k((0, 0), (.78, 0), (.98, .08), (T, 0))))   # shut: open wings tell of fire and wind
    p.feet['LF'] = dict(z=h * .28 * k((.60, 0), (.85, 1), (1.26, 1), (1.62, 0)), y=h * (.13 * bump(t, .60, .85) + .09 * bump(t, 1.26, 1.62)))
    for leg in ('LH', 'RH'): p.feet[leg] = dict(pitch=15 * k((.74, 0), (.87, 1), (1.1, .9), (1.45, 0)))
    return p


def casting(s, t, T):
    p = Pose(); u = t / T; h = s.size; b = sin(tau * u); q = sin(tau * 11 * u); p.move += [0, h * (-.15 + .006 * b), -h * .05]; p.add(Hips=(-7.5 + .8 * b, 0), Chest=(-5 - .8 * b, 0), Jaw=(9 + 2 * q, 0))
    neck(p, (-22 - 1.5 * b, -8, 24 + b, 18 + .5 * q)); tail(p, (-1, 2 + b, 4, 6), [a * sin(tau * u - g) for a, g in ((2, 0), (3, .8), (5, 1.6), (8, 2.4))]); wings(p, 30 + 2 * b + .4 * q, 16 + .5 * q, 0, 6, 4 + .8 * q, (.62, .60, .42 + .02 * b))
    for leg, m, front, _ in FOOT: p.feet[leg] = dict(x=m * h * .05, z=-h * .03)
    return p


def hurt(s, t, T):
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); p.move += [-h * .045 * bump(t, 0, .55), -h * .040 * bump(t, .02, .46), -h * .055 * bump(t, .0, .5)]; p.feet['RF'] = dict(x=-h * .07 * k((.05, 0), (.16, 1), (.40, 1), (.56, 0)), y=h * .06 * (bump(t, .05, .16) + bump(t, .40, .56))); p.add(Hips=(0, 0, 1.2 * bump(t, 0, .5)), Chest=(-2.5 * bump(t, 0, .4), 2 * bump(t, .0, .5)), Jaw=(k((0, 0), (.14, 26), (.34, 12), (T, 0)), 0), Head=(0, 0, k((0, 0), (.14, 18), (.36, -6), (T, 0))))
    neck(p, along(t, (0, (0, 0, 0, 0)), (.08, (-20, -14, -9, -24)), (.16, (-17, -13, -12, -14)), (.34, (7, 5, 7, 13)), (.52, (-2, -1, -3, -3)), (T, (0, 0, 0, 0))), along(t, (0, (0, 0, 0, 0)), (.09, (-13, -17, -18, -20)), (.18, (-11, -16, -19, -14)), (.38, (4, 6, 8, 10)), (T, (0, 0, 0, 0)))); tail(p, along(t, (0, (0, 0, 0, 0)), (.18, (2, 3, 4, 6)), (.45, (-1, -1, -2, -3)), (T, (0, 0, 0, 0))), along(t, (0, (0, 0, 0, 0)), (.24, (3, 5, 6, 8)), (.5, (-1, -2, -3, -5)), (T, (0, 0, 0, 0)))); a = bump(t, 0, .55); wings(p, 15 * a, 0, 0, 0, 0, (.26 * a, .20 * a, .12 * a)); return p


def falling(s, t, T):
    """The legs give way one after the other, the left fore leg first; the neck falls last."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); p.move += [h * k((0, 0), (.35, -.05), (.95, .07), (1.7, .12), (T, .12)), h * k((0, 0), (.22, -.03), (.62, -.07), (.90, -.075), (1.12, -.135), (1.34, -.21), (1.78, -.52), (T, -.52)), h * k((0, 0), (.25, -.03), (1.1, .12), (1.8, .10), (T, .10))]
    p.add(Hips=(k((0, 0), (.22, -2), (.66, 4), (1.10, 11), (1.36, 9), (1.80, -7), (T, -7)), k((0, 0), (1.1, 5), (1.8, 8), (T, 8)), k((0, 0), (.26, 2), (.70, -7), (1.12, -5), (1.76, -13), (1.95, -9), (T, -10))), Chest=(k((0, 0), (.25, -2), (.7, 4), (1.12, 6), (1.3, 3), (1.8, -2), (T, -2)), k((0, 0), (1.1, 3), (T, 5)), k((0, 0), (.7, -5), (1.15, -2), (T, 0))), Jaw=(k((0, 0), (.24, 24), (.9, 9), (1.75, 16), (2.30, 3), (2.42, 15), (T, 9)), 0), Head=(0, 0, k((0, 0), (.24, 10), (1.5, -8), (T, -8))))
    neck(p, along(t, (0, (0, 0, 0, 0)), (.24, (-14, -9, -3, -12)), (.70, (5, 5, -5, -8)), (1.14, (-11, 0, 5, -13)), (1.40, (-18, -8, 6, 2)), (1.78, (-26, -8, 14, 12)), (2.02, (0, 4, 8, 10)), (2.36, (76, -6, -42, -42)), (T, (76, -6, -42, -42))), along(t, (0, (0, 0, 0, 0)), (.24, (-5, -6, -8, -8)), (.8, (4, 5, 6, 6)), (1.5, (-6, -8, -10, -8)), (2.05, (4, 6, 8, 8)), (T, (4, 6, 8, 8))))
    on = k((2.02, 0), (2.36, 1)); jolt = bump(t, 2.36, 2.62); p.aim = {b: (on, (a - j * jolt, y, r)) for b, (a, y, r), j in zip(LONG, ((72, 16, -8), (64, 24, -8), (31, 36, -12), (-6, 50, -20)), (0, 2, 5, 9))}
    tail(p, along(t, (0, (0, 0, 0, 0)), (.3, (6, 5, 6, 8)), (1.1, (-4, 0, 4, 10)), (1.9, (-14, -10, -8, -4)), (T, (-14, -12, -10, -10))), along(t, (0, (0, 0, 0, 0)), (.5, (8, 8, 8, 10)), (1.3, (-6, -8, -10, -12)), (1.9, (-10, -12, -4, 8)), (2.3, (-10, -14, -12, 14)), (T, (-10, -14, -14, -10))))
    a, b, e = k((.10, 0), (.55, .55), (1.2, .70), (2.1, .82), (T, .82)), k((.16, 0), (.62, .50), (1.2, .55), (2.2, .62), (T, .62)), k((.24, 0), (.70, .40), (1.2, .45), (2.2, .60), (T, .60)); wings(p, k((0, 0), (.55, 26), (1.05, 12), (1.45, 24), (2.15, -34), (T, -36)), k((0, 0), (1.4, 0), (2.1, -8), (T, -8)), 0, k((0, 0), (1.5, -6), (2.2, -10), (T, -12)), k((0, 0), (1.5, -10), (2.2, -14), (T, -16)), (a, b, e))
    for (leg, m, front, _), at in zip(FOOT, (1.30, .30, 1.42, .72)): q = k((at, 0), (at + .42, 1)); p.feet[leg] = dict(x=m * h * (.25 if front else .20) * q, z=h * ((.12 if m > 0 else .02) if front else (.08 if m > 0 else -.02)) * q, yaw=m * (34 if front else 26) * q, y=1e-6 if t > at else 0)
    return p


def rising(s, t, T):
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); e = falling(s, FALL, FALL); to = lambda b, i, *a: k((0, e.turns[b][i]), *a, (T, 0))
    x, y, z = e.move / h; p.move += [h * k((0, x), (.9, .08), (1.6, -.02), (T, 0)), h * k((0, y), (.62, y), (1.05, -.30), (1.35, -.26), (1.80, -.05), (2.10, .012), (T, 0)), h * k((0, z), (.9, .02), (1.4, .10), (T, 0))]
    p.add(Hips=(to('Hips', 0, (.70, 0), (1.10, -9), (1.42, -3), (1.84, 4), (2.12, -1)), to('Hips', 1, (1.2, 3)), to('Hips', 2, (.6, -8), (1.05, 5), (1.5, -3), (1.9, 1.5))), Chest=(to('Chest', 0, (.6, -6), (1.1, -4), (1.6, 3)), to('Chest', 1, (1., 0)), to('Chest', 2, (1., 2))), Jaw=(to('Jaw', 0, (.42, 5), (.8, 15), (1.2, 4)), 0), Head=(0, 0, to('Head', 2, (.42, 4), (.62, -9), (.8, 7), (1., -3), (1.2, 0))))
    pick = lambda c, i: tuple(e.turns[b][i] for b in c); zero = (0, 0, 0, 0)
    neck(p, along(t, (0, pick(LONG, 0)), (.40, (4, 0, 18, 20)), (.75, (-26, -10, 22, 16)), (1.15, (-12, -4, 12, 8)), (1.6, (12, 6, 2, 0)), (2.1, (-3, -2, 2, 2)), (T, zero)), along(t, (0, pick(LONG, 1)), (.45, (3, 5, 8, 8)), (.9, (-3, -4, -6, -6)), (1.4, (2, 2, 2, 2)), (T, zero)))
    tail(p, along(t, (0, pick(BACK, 0)), (.9, (-8, -6, -4, 0)), (1.5, (-2, 2, 4, 6)), (2., (3, 2, 1, 0)), (T, zero)), along(t, (0, pick(BACK, 1)), (.8, (-6, -8, -4, 6)), (1.5, (3, 5, 6, 6)), (2.05, (-1, -2, -4, -6)), (T, zero)))
    p.aim = {b: (q * k((0, 1), (.50, 0)), a) for b, (q, a) in e.aim.items()}; a, b, c = (1 - q for q in e.fold); g = lambda b, i, *q: k((0, b), *q, (T, 0)); w = lambda n, i: e.turns[n + '.L'][i]
    wings(p, g(w('Wing', 2), 0, (.45, -14), (1.0, 26), (1.7, 8)), g(-w('Wing', 1), 0, (.8, 0)), 0, g(w('Wing2', 2), 0, (.8, 0)), g(w('Wing3', 2), 0, (.8, 0)), (g(a, 0, (.6, .70), (1.1, .50), (1.9, .06)), g(b, 0, (.6, .5), (1.1, .36), (1.8, .03)), g(c, 0, (.6, .42), (1.05, .22), (1.7, .02))))
    for (leg, m, front, _), on in zip(FOOT, (1.12, .62, 1.30, .82)): f = e.feet[leg]; q = k((on - .12, 1), (on + .22, 0)); p.feet[leg] = dict(x=f['x'] * q, z=f['z'] * q, yaw=f['yaw'] * q, y=h * .10 * bump(t, on - .12, on + .22) + 1e-6 * (t < on + .22))
    return p


def breath(s, t, T):
    """Neck back and the chest full, then the jaws open and the head goes from left to right and back."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); a, b = HOLD; v = min(1, max(0, (t - a) / (b - a))); on = k((.80, 0), (a, 1), (b, 1), (b + .55, 0)); draw = k((0, 0), (.70, 1), (.82, 1), (a, 0)); q = sin(tau * 14 * v) * (a < t < b); swing = cos(tau * v) * k((0, 0), (.72, 1), (b, 1), (b + .7, 0))
    p.move += [0, h * (-.115 * draw - .055 * on), h * (-.09 * draw + .05 * on)]; p.add(Hips=(-4 * draw + 2.5 * on, 0), Chest=(-8 * draw + 3 * on + .3 * q, 4 * swing), Jaw=(20 * draw + 34 * on + 1.2 * q, 0))
    neck(p, [x * draw + y * on for x, y in zip((-36, -20, 36, 24), (8, 7, -8, -22))], [x * swing * (.5 + .5 * on) for x in (7.8, 11.2, 12.1, 10.4)]); p.move += [0, -.10 * on, -.16 * on]; p.add(Throat=(k((0, 0), (.24, -13), (.34, -9), (.58, -21), (.66, -18), (.90, -25), (a, -12), (b, -12), (b + .3, 3), (T, 0)) - 3 * q, 0)); tail(p, [x * draw + y * on for x, y in zip((-1, 0, 2, 4), (3, 3, 3, 3))], [x * (cos(tau * v - g) - cos(g) * (1 - on)) * -on for x, g in ((3, .4), (4, .9), (5, 1.5), (7, 2.2))])
    wings(p, 24 * draw + 15 * on + .4 * q, 0, 0, 0, 0, (.60 * draw + .46 * on, .54 * draw + .40 * on, .40 * draw + .30 * on))
    return p


def flying(s, t, T): p = Pose(); u = t / T; soar(p, s, u); flap(p, u); tucked(p, s, 1., 3 * (sin(tau * u - 1) + sin(1))); p.air = True; return p


def gliding(s, t, T):
    p = Pose(); u = t / T; w = tau * u; b = sin(w); q = sin(tau * 5 * u); soar(p, s, .0, 1.); p.move[1] += .04 * s.size * sin(2 * w); p.add(Hips=(-1, 0, 4 * b), Chest=(0, 2 * b, 0)); look = sin(w + .6)
    neck(p, (-4, -2, 0, 4), [a * look for a in (4, 6, 7, 9)]); p.add(Head=(0, 0, -4 * b)); tail(p, (-6, -4, 0, 2 * sin(2 * w)), [a * sin(w - g) for a, g in ((3, .4), (4, 1.), (5, 1.6), (6, 2.2))]); tucked(p, s, 1., 2 * b)
    wings(p, 9 + 1.6 * sin(2 * w - .4), -2, 1.5 * b, 1 + .8 * sin(2 * w - .8), 4 + 2 * sin(2 * w - 1.2) + .5 * q, (1, .94, .95)); p.air = True; return p


def takeoff(s, t, T):
    """Crouches first, flat like a cat, head low ahead and wings still shut; then they snap up and he jumps after them."""
    p = Pose(); h = s.size; near, far = h / 2.4, s.rise / 6; k = lambda *a: K(t, *a); u = k((.54, 0), (.90, .5), (1.28, 1), (1.63, 1.5), (2.02, 2), (2.40, 2.5), (T, 3), (T + .55, 3.5)); q = k((.70, 0), (1.5, 1)); y = k((0, 0), (.26, -.40 * near), (.42, -.45 * near), (.60, -.46 * near), (.84, .22 * near), (1.30, 1.75 * far), (1.9, 3.8 * far), (2.5, 5.6 * far), (T, s.rise)); p.move += [0, y, h * k((0, 0), (.46, -.10), (.90, .16), (1.6, .06), (T, 0))]
    soar(p, s, u, q); flap(p, u, (k((.24, 0), (.54, 1), (T, 1)), k((.30, 0), (.60, 1), (T, 1)), k((.36, 0), (.66, 1), (T, 1))), 1 + .15 * k((.6, 1), (T, 0)))
    p.add(Hips=(k((0, 0), (.50, 3), (.88, -25), (1.7, -17), (T, 0)), 0), Chest=(k((0, 0), (.50, 5), (.86, -9), (1.4, -2), (T, 0)), 0)); neck(p, along(t, (0, (0, 0, 0, 0)), (.28, (24, 8, -8, -22)), (.50, (22, 6, -8, -24)), (.90, (6, 2, 4, 4)), (1.6, (2, 2, 6, 8)), (T, (0, 0, 0, 0)))); tail(p, along(t, (0, (0, 0, 0, 0)), (.5, (-2, -2, 0, 2)), (.95, (6, 0, -6, -8)), (1.6, (8, 4, 0, -2)), (T, (0, 0, 0, 0))))
    for leg, m, front, _ in FOOT:
        off = .63 if front else .86; push = K(t, (off - .22, 0), (off, 1)); f = s.tuck[0 if front else 1]; long = (10, -30, 40) if front else (18, 6, 60); g = k((off + .15, 0), (off + .75, 1)); p.limp[leg] = (k((off, 0), (off + .30, 1), (T, 1)), [a + (b - a) * g for a, b in zip(long, f)])
        p.feet[leg] = dict(pitch=push * (20 if front else 34), y=max(1e-6, y - K(off, (.60, -.46 * near), (.84, .22 * near), (1.3, 1.75 * far))) if t > off else 0)
    return p


def landing(s, t, T):
    p = Pose(); h = s.size; near, far = h / 2.4, s.rise / 6; k = lambda *a: K(t, *a); hit = TOUCH; u = k((-.55, -.5), (0, 0), (.52, .5), (.94, 1), (1.24, 1.5), (1.54, 2), (1.92, 2.42)); q = k((0, 1), (.5, .9), (1.4, .25), (1.8, 0)); y = k((0, s.rise), (.55, 4.5 * far), (1.15, 1.75 * far), (hit, .16 * near), (hit + .24, -.44 * near), (hit + .42, -.40 * near), (T - .22, .03 * near), (T, 0)); p.move += [0, y, h * k((0, 0), (1.2, -.12), (hit + .2, -.04), (T, 0))]
    soar(p, s, u, q); flap(p, u, (k((0, 1), (1.98, 1), (2.62, 0)), k((0, 1), (1.88, 1), (2.50, 0)), k((0, 1), (1.78, 1), (2.36, 0))))
    p.add(Hips=(k((0, 0), (.5, -5), (1.15, -32), (hit, -25), (hit + .28, 5), (hit + .6, -1), (T, 0)), 0), Chest=(k((0, 0), (1.15, -6), (hit + .26, 6), (T - .2, -1), (T, 0)), 0)); neck(p, along(t, (0, (0, 0, 0, 0)), (1.15, (12, 10, 12, 14)), (hit, (8, 8, 10, 12)), (hit + .3, (18, 10, 0, -4)), (T - .25, (-3, -1, 2, 2)), (T, (0, 0, 0, 0)))); tail(p, along(t, (0, (0, 0, 0, 0)), (1.15, (10, 6, 2, -2)), (hit, (14, 10, 6, 4)), (hit + .3, (4, 6, 8, 8)), (T, (0, 0, 0, 0))))
    for leg, m, front, _ in FOOT:
        on = hit + .24 if front else hit; f = s.tuck[0 if front else 1]; down = (-28, -34, 30) if front else (-30, 22, 22); g = k((.45, 0), (on - .25, 1)); p.limp[leg] = (k((0, 1), (on - .26, 1), (on, 0)), [a + (b - a) * g for a, b in zip(f, down)]); p.feet[leg] = dict(y=(max(1e-6, y - .16 * near if not front else k((on - .3, 1.3 * near), (on, 0))) if t < on else 0))
    return p


def dive(s, t, T):
    p = Pose(); h = s.size; near = h / 2.4; k = lambda *a: K(t, *a); hit = CRASH; go = .26; low = .34 * near; top = s.rise + .12 * near; y = s.rise + .12 * near * smooth(t / go) if t < go else top - (top - low) * ((t - go) / (hit - go)) ** 2 if t < hit else k((hit, low), (hit + .16, -.46 * near), (hit + .34, -.42 * near), (T - .3, .03 * near), (T, 0)); q = k((0, 1), (hit - .1, .8), (hit + .15, 0)); p.move += [0, y, h * k((0, 0), (hit, .05), (hit + .2, .06), (T, 0))]
    soar(p, s, 0, q); shut = k((0, 0), (.42, .80), (hit - .52, .84), (hit, 0)); a, b, e = (1 - shut * x for x in (.85, .9, .95)); close = lambda x, y: k((hit + x, 1), (hit + y, 0)); flap(p, k((hit - .34, 0), (hit + .12, .42), (hit + .42, .5)), (a * close(.55, 1.22), b * close(.42, 1.10), e * close(.30, .96)))
    p.add(Hips=(k((0, 0), (.26, -9), (.66, 36), (hit - .22, 33), (hit, 13), (hit + .16, 7), (hit + .5, -2), (T, 0)), 0), Chest=(k((0, 0), (.3, -4), (hit, 0), (hit + .16, 9), (T - .4, -1), (T, 0)), 0)); neck(p, along(t, (0, (0, 0, 0, 0)), (.3, (-8, -4, 0, 4)), (.7, (0, 0, -2, -6)), (hit - .1, (-16, -10, -2, -2)), (hit + .1, (14, 10, 4, -8)), (hit + .5, (-6, -2, 6, 6)), (T, (0, 0, 0, 0)))); tail(p, along(t, (0, (0, 0, 0, 0)), (.6, (-12, -8, -6, -4)), (hit, (6, 8, 8, 8)), (hit + .2, (-4, 0, 6, 10)), (T, (0, 0, 0, 0))))
    for leg, m, front, _ in FOOT:
        on = hit if front else hit + .11; f = s.tuck[0 if front else 1]; down = (-46, -14, 20) if front else (-18, 20, 26); g = k((hit - .45, 0), (hit - .12, 1)); p.limp[leg] = (k((0, 1), (on - .14, 1), (on, 0)), [a + (b - a) * g for a, b in zip(f, down)]); out = k((hit, 1), (hit + .55, 1), (hit + .85, 0)) if front else 0; p.feet[leg] = dict(y=max(1e-6, y - low) if t < on else h * .08 * bump(t, hit + .55, hit + .85) if front else 0, z=h * .10 * out, x=m * h * .04 * out)
    return p


def sweep(s, t, T):
    """The tail coils to the right, then the hips throw it round to the left."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); lag = lambda i, *a: K(t - .035 * i, *a); turn_ = k((0, 0), (.66, 13), (.80, 14), (1.12, -17), (1.36, -14), (T, 0)); p.move += [h * k((0, 0), (.70, -.11), (.82, -.11), (1.14, .16), (1.4, .13), (T, 0)), h * k((0, 0), (.72, -.07), (1.1, -.04), (1.35, -.07), (T, 0)), h * k((0, 0), (.7, .04), (1.1, .06), (T, 0))]
    p.add(Hips=(k((0, 0), (.7, 2), (1.1, 4), (T, 0)), turn_, k((0, 0), (.7, 4), (1.12, -6), (T, 0))), Chest=(-2 * bump(t, .2, 1.6), -turn_ * 1.25, k((0, 0), (.7, -3), (1.12, 5), (T, 0))), Jaw=(k((0, 0), (.7, 8), (1.0, 20), (1.4, 4), (T, 0)), 0))
    neck(p, along(t, (0, (0, 0, 0, 0)), (.7, (2, 4, 8, 6)), (1.1, (8, 4, 0, -2)), (T, (0, 0, 0, 0))), along(t, (0, (0, 0, 0, 0)), (.66, (-18, -22, -24, -18)), (.84, (-18, -22, -24, -18)), (1.2, (8, 10, 12, 12)), (T, (0, 0, 0, 0))))
    tail(p, [lag(i, (0, 0), (.70, a), (1.08, b), (1.5, a), (T - .12, 0)) for i, (a, b) in enumerate(((-3, 4), (1, 3), (5, 2), (8, 1)))], [lag(i, (0, 0), (.68, a), (.80, a), (1.16, b), (1.36, b * .9), (T - .12, 0)) for i, (a, b) in enumerate(((25, -26), (28, -30), (30, -34), (28, -34)))])
    wings(p, k((0, 0), (.7, 10), (1.1, 16), (T, 0)), 0, 0, 0, 0, (k((0, 0), (.7, .22), (1.1, .44), (1.5, .30), (T, 0)), k((0, 0), (.7, .14), (1.1, .36), (T, 0)), k((0, 0), (.7, .08), (1.1, .24), (T, 0))))
    q = k((.80, 0), (1.02, 1), (1.56, 1), (1.86, 0)); p.feet['LH'] = dict(x=h * .15 * q, y=h * (.09 * bump(t, .80, 1.02) + .07 * bump(t, 1.56, 1.86))); return p


def gust(s, t, T):
    """Bows over planted feet: breast to the ground, neck drawn in, head low between the shoulders, so that nothing glows. Both wings open at once as wide as they go, back and up, and stand there like two sails; then they strike ahead and down together, twice."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); one, two = GUST; bow = k((.02, 0), (.30, 1), (one - .24, 1.08), (one + .03, .25), (two - .34, .85), (two + .05, .25), (two + .50, .35), (T - .15, 0), (T, 0))
    hit = k((one - .24, 0), (one + .03, 1), (one + .24, .6), (two - .34, 0), (two + .05, 1), (two + .34, .7), (T - .2, 0)); u = k((one - .36, 0), (one + .07, .5), (two - .34, 1), (two + .07, 1.5), (two + .55, 1.8))
    p.move += [0, h * (-.085 * bow - .03 * hit), h * (-.075 * bow + .085 * hit)]; p.add(Hips=(8 * bow + 2 * hit, 0), Chest=(9 * bow - 2 * hit, 0), Jaw=(k((one - .2, 0), (one, 20), (two, 22), (two + .5, 4), (T, 0)), 0), Throat=(6 * bow, 0))
    neck(p, [a * bow + b * hit for a, b in zip((16, -40, 30, 8), (6, 2, -6, -6))]); tail(p, [a * bow + b * hit for a, b in zip((-10, -6, 0, 4), (4, 3, 0, -3))], [a * sin(tau * u * .5 - g) * (bow + hit) * .5 for a, g in ((3, 0), (4, .5), (5, 1.), (6, 1.5))])
    flap(p, u, (k((.03, 0), (.28, 1), (two + .3, 1), (T - .22, 0)), k((.06, 0), (.36, 1), (two + .2, 1), (T - .34, 0)), k((.10, 0), (.44, 1), (two + .1, 1), (T - .48, 0))), 1.1)
    back = k((.03, 0), (.32, 1), (one - .24, 1.12), (one, 0), (two - .46, 0), (two - .30, .8), (two, 0)); wings(p, -12 * back, -30 * back, 0, -4 * back, -8 * back, [1 - q for q in p.fold]); return p


def after(fn, loop, still=(), before=None, next=None):
    """The tips of the wings come after the arms, the last half of the tail after the first one. Both ends of a clip are at rest, or as the flight before or after it has them."""
    def trail(f, s, t, T, round_):
        g = lambda x: f(s, x % T if round_ else min(T, max(0., x)), T).turns; p, a, b = g(t), g(t - .07), g(t - .11); get = lambda q, n, i: q.get(n, (0, 0, 0))[i]; up = lambda q, c: sum(get(q, n + c, 2) for n in WING)
        return np.array([.9 * (up(a, '.L') - up(p, '.L'))] + [get(b, 'Hips', i) + get(b, 'Tail', i) - get(p, 'Hips', i) - get(p, 'Tail', i) for i in (0, 1)])
    def go(s, t, T):
        p = fn(s, t, T); v = trail(fn, s, t, T, loop); x, y = (0., 0.) if loop else (1 - smooth(t / .14), 1 - smooth((T - t) / .14)); v = v * (1 - x) * (1 - y) * min([1.] + [abs(t - q) / .12 for q in still])
        fly = lambda: trail(flying, s, 0., s.beat[0] / 30, True)
        if before and x: v = v + x * fly()
        if next and y: v = v + y * fly()
        soft = lambda v, most: most * float(np.tanh(v / most)); p.add(WingTip_L=(0, 0, soft(v[0], 20)), WingTip_R=(0, 0, -soft(v[0], 20)), Tail3=(soft(.35 * v[1], 7), soft(.35 * v[2], 7)), Tail4=(soft(.5 * v[1], 10), soft(.5 * v[2], 10))); return p
    return go


# --- for the fight: how he waits, goes about his foe, turns on the spot, and the second bite
def mix(a, b, w):
    """Two poses on planted feet, mixed."""
    p = Pose(); w = float(w); p.move = a.move * (1 - w) + b.move * w; g = lambda q, n: np.array(tuple(q.turns.get(n, ())) + (0,) * (3 - len(q.turns.get(n, ()))), float)
    for n in {*a.turns, *b.turns}: p.turns[n] = tuple(g(a, n) * (1 - w) + g(b, n) * w)
    for leg in {*a.feet, *b.feet}: x, y = a.feet.get(leg, {}), b.feet.get(leg, {}); p.feet[leg] = {c: x.get(c, 0) * (1 - w) + y.get(c, 0) * w for c in {*x, *y}}
    p.fold = tuple((1 - w) * i + w * j for i, j in zip(getattr(a, 'fold', (1, 1, 1)), getattr(b, 'fold', (1, 1, 1)))); return p


def crouch(p, h, b=0.):
    """Low, the head ahead, the wings a little open, embers in the throat."""
    p.move += [0, -.075 * h, .03 * h]; p.add(Hips=(2, 0), Chest=(1, 0), Throat=(-9 - 4 * b, 0), Jaw=(6 + 3 * b, 0)); neck(p, (15 + b, 7, -6, -15 + 2 * b))


def ready(s, t, T):
    """The whole beast rocks low from paw to paw and the head hardly moves: whoever does nothing is next."""
    p = Pose(); h = s.size; w = tau * t / T; a = sin(w); late = sin(w - .6) + sin(.6); b = sin(2 * w); crouch(p, h, b)
    p.move += [h * .050 * a, -h * .012 * abs(a) ** 1.5, h * .012 * b]; p.add(Hips=(0, 2 * a, 2.2 * a), Chest=(-.8 * b, -2.5 * a, -1.5 * a)); neck(p, (0, 0, 0, 0), [-x * a for x in (3, 2, 1, -3)])
    tail(p, (1, 1, 2, 3), [x * (sin(w - g) + sin(g)) for x, g in ((5, .4), (7, 1.), (9, 1.7), (13, 2.4))]); wings(p, 13 + 2 * b, 0, 0, 0, 0, (.40 + .03 * b, .32 + .02 * b, .20)); return p


def round_feet(p, s, u, when, duty, lift, S=0., way=(0, 0), turn_=0., pivot=.35, heel=12, toes=((.80, -.96), (.88, 1.94))):
    """Feet of a round of S heights to where way (to the left, ahead) points, or of turn_ degrees to the left on the spot."""
    h = s.size
    for (leg, m, front, _), at in zip(FOOT, when):
        ph = (u - at) % 1; v, y, w, _n = tread(ph, 1., [(0., duty, duty / 2)], lift * h); a = radians(turn_ * v); x, z = m * toes[front][0], toes[front][1] - pivot
        q = K(ph, (0, 0), (.6 * duty, 0), (duty, heel), (duty + .35 * (1 - duty), heel * 1.6), (1 - .12 * (1 - duty), -3), (1, 0))
        p.feet[leg] = dict(x=S * h * way[0] * v + x * cos(a) + z * sin(a) - x, z=S * h * way[1] * v + z * cos(a) - x * sin(a) - z, y=y if w is None else max(y, 1e-5), pitch=q, yaw=turn_ * v)


def beside(s, t, T):
    """Like a cat round its prey: the fore paw goes first, the hind one follows, the weight arrives after them; the head stays where the foe is, the tail swings against it."""
    p = Pose(); h = s.size; u = t / T; when = (.20, 0., .70, .50); round_feet(p, s, u, when, .64, .10, .56, (1, 0)); crouch(p, h, sin(2 * tau * u)); c = lambda a, n=1: cos(tau * n * (u - a)); step = sum(K((u - a) % 1, (0, 0), (.10, 1), (.28, 0)) for a in when)
    p.move += [h * .035 * c(.12, 2), -h * .018 * step, 0]; p.add(Hips=(0, 3 * c(.30), 2.5 * c(.25)), Chest=(0, 4 - 3 * c(.05), -2.5 * c(.05))); neck(p, (0, 0, 0, 0), [-4 + 2 * c(.05), -2 + c(.05), 0, 2])
    tail(p, (1, 1, 1, 2), [b + a * c(g) for b, a, g in ((6, 4, .30), (7, 6, .42), (7, 9, .55), (6, 12, .70))]); wings(p, 5 + 2.5 * step, 0, 0, 0, 0, (.14 + .03 * step, .10, .06)); return p


def backward(s, t, T):
    """No flight: short steps, the head stays low before him and the teeth are shown."""
    p = Pose(); h = s.size; u = t / T; when = (0., .30, .50, .80); round_feet(p, s, u, when, .64, .10, .56, (0, -1), heel=8); crouch(p, h); c = lambda a, n=1: cos(tau * n * (u - a)); step = sum(K((u - a) % 1, (0, 0), (.10, 1), (.28, 0)) for a in when)
    p.move += [h * .030 * c(.1), -h * .018 * step, -h * .05]; p.add(Hips=(-1, 3 * c(0), -3 * c(.9)), Chest=(-2, -4 * c(.1), 3 * c(.05)), Jaw=(14 + 5 * c(.2, 2), 0), Throat=(-5, 0)); neck(p, (3 + 1.5 * c(.1, 2), 2, -2, -2 - 2 * c(.15, 2)), [x * c(.15) for x in (3, 2, 0, -2)])
    tail(p, (2, 2, 2, 2), [a * c(g) for a, g in ((6, .2), (8, .35), (10, .5), (13, .65))]); wings(p, 7 + 2 * step, 0, 0, 0, 0, (.18, .13, .08)); return p


def turning(s, t, T):
    """Round on the spot, two short steps of every paw; neck and head lead, the tail is dragged along."""
    p = Pose(); h = s.size; u = t / T; v = 2 * u; when = (.10, .0, .60, .50); round_feet(p, s, v, when, .60, .10, turn_=45.); crouch(p, h); c = lambda a, n=1: cos(tau * n * (v - a)); step = sum(K((v - a) % 1, (0, 0), (.14, 1), (.34, 0)) for a in when)
    p.move += [h * .03 * c(.1), -h * .016 * step, 0]; p.add(Hips=(0, 3 * c(.25), 2 * c(.1)), Chest=(0, 8 - 2 * c(.25), 3)); neck(p, (0, 0, 0, 0), (9 + c(.2), 9, 8, 7)); tail(p, (2, 2, 2, 2), [a + b * c(g) for a, b, g in ((10, 2, .2), (13, 3, .4), (15, 4, .6), (17, 5, .8))])
    wings(p, 7 + 2 * step, 0, 0, 0, 0, (.16, .11, .07)); return p


def bite_back(s, t, T):
    """The head does not go home: it swings aside along the ground, low and with an open jaw, and comes back from there."""
    h = s.size; k = lambda *a: K(t, *a); side = Pose(); side.move += [h * .07, -h * .17, h * .02]; side.add(Hips=(1, 3, 2), Chest=(1, 6, 3), Jaw=(36, 0), Head=(0, 0, 16), Throat=(-6, 0)); neck(side, (6, 2, 2, -8), (33, 31, 16, -40)); tail(side, (1, 1, 3, 5), (9, 12, 14, 16)); wings(side, 0); side.feet['LF'] = dict(z=h * .28)
    for leg in ('LH', 'RH'): side.feet[leg] = dict(pitch=12)
    start = striking(s, 1.10, 1.9); aside = mix(start, side, k((0, 0), (.32, .94), (.46, 1.06), (T, 1.06))); hit = striking(s, float(np.interp(t, (19 / 30, 20 / 30, T), (26 / 30, 26 / 30, 1.9))), 1.9); p = mix(aside, hit, k((.47, 0), (19 / 30, 1), (T, 1)))
    on = k((20 / 30, 0), (.84, 1), (1.12, .8), (1.50, 0), (T, 0)); neck(p, (0, 0, 0, 0), [-x * on for x in (6, 8, 8, 5)]); p.add(Chest=(0, -5 * on, -3 * on)); return p


HOLD = 1.0, 3.4; TOUCH, CRASH, GUST, FALL = 1.6, 1.3, (1.2, 2.), 3.1


def stand(fn, feet=True):
    """The clip on neck and feet of Standing."""
    def go(s, t, T):
        p = fn(s, t, T); neck(p, s.bow)
        if feet:
            for (leg, m, front, _), (x, z) in zip(FOOT, s.stance): f = p.feet.setdefault(leg, {}); f['x'] = f.get('x', 0) + m * x * s.size; f['z'] = f.get('z', 0) + z * s.size
        return p
    return go


def clips(s):
    """name: (function, frames, loops, more). Frames count both ends."""
    go = lambda q: dict(stride=round(q[0] * s.size, 4), speed=round(q[0] * s.size * 30 / q[1], 3)); air = lambda q: dict(stride=round(q[1] * q[0] / 30, 4), speed=q[1]); n = lambda sec: round(sec * 30) + 1
    hits = lambda q: tuple(q[2].get('hits', ())) + tuple(q[2].get('hold', ()))
    return {k: (after(stand(f, k not in ('Walking', 'Running')), q[1] and k != 'Standing', hits(q), k in ('Landing', 'Dive'), k == 'TakeOff'), *q) for k, (f, *q) in {
        'Standing': (standing, n(5), True, {}), 'Eating': (eating, n(5), True, {}), 'Walking': (walking, s.walk[1] + 1, True, go(s.walk)), 'Running': (running, s.run[1] + 1, True, go(s.run)), 'Leaping': (leaping, n(1.6), False, dict(air=[.5, .933])),
        'Striking': (striking, n(1.9), False, dict(hits=[.867], by='Mouth')), 'Casting': (casting, n(2.4), True, {}), 'Hurt': (hurt, n(.7), False, {}), 'Falling': (falling, n(FALL), False, {}), 'Rising': (rising, n(2.5), False, {}),
        'Breath': (breath, n(4.2), False, dict(hits=[HOLD[0]], by='Mouth', hold=list(HOLD))), 'TakeOff': (takeoff, n(2.9333), False, dict(rise=s.rise, air=[.867, 2.933])), 'Flying': (flying, s.beat[0] + 1, True, air(s.beat)), 'Gliding': (gliding, s.glide[0] + 1, True, air(s.glide)),
        'Landing': (landing, n(2.8), False, dict(hits=[TOUCH], by='Back', rise=s.rise, air=[0, TOUCH])), 'Dive': (dive, n(2.8), False, dict(hits=[CRASH], by='Crash', rise=s.rise, air=[0, CRASH])), 'Sweep': (sweep, n(2.2), False, dict(hits=[1.033], by='TailTip')), 'Gust': (gust, n(3.4), False, dict(hits=list(GUST), by='Back')),
        'BiteBack': (bite_back, n(1.7), False, dict(hits=[.65], by='Mouth')), 'Ready': (ready, n(3), True, {}), 'SideStep': (beside, 43, True, go((.56, 42))), 'BackStep': (backward, 43, True, go((.56, 42))), 'Turning': (turning, 31, True, dict(stride=0., speed=0., turn=90))}.items()}
