"""Long low bodies: crocodiles and lizards on legs that stand out to the side, eels without legs.
The rest pose lies on its belly. A clip lays the line from nose to tail along curves (lay); the feet stand or trail.
clips(s): the ten of every animal with legs. crocodiles(s): with Roll, Sweep, Lunge, Swimming and Dive. Lengths in clips are shares of the way from hips to shoulders."""
from dataclasses import dataclass
from math import atan, cos, degrees, radians, sin, tau

import numpy as np

from four import angles, drop, pace
from motion import K, bump, feet_cycle, smooth
from rig import Leg, Pose, Rig, between, rx, ry, rz, turn
from shape import mix


def unit(v): v = np.array(v, float); return v / np.linalg.norm(v)


def frame(d, n): return np.stack([d, n, np.cross(d, n)], 1)


def arc(a, b):
    """Shortest turn that brings direction a to direction b."""
    a, b = unit(a), unit(b); v = np.cross(a, b); X = np.array([[0, -v[2], v[1]], [v[2], 0, -v[0]], [-v[1], v[0], 0]]); return np.eye(3) + X + X @ X / (1 + a @ b)


class Side(Leg):
    """Upper bone, lower bone, foot. high: where elbow or knee points once the legs carry the body."""
    def __init__(self, bones, toe, high): super().__init__(bones, toe, (1,)); self.high = unit(high)


def legs(front, hind, high=((.55, .20, -.80), (.66, .04, .74))):
    """front, hind: (x, z) of the toe that leaves the ground last."""
    return {t + e: Side([b + s for b in bones], (m * x, 0, z), np.array(h) * [m, 1, 1]) for e, bones, (x, z), h in (('F', ('Upper', 'Fore', 'ForeFoot'), front, high[0]), ('H', ('Thigh', 'Shin', 'Foot'), hind, high[1])) for t, s, m in (('L', '.L', 1), ('R', '.R', -1))}


class Low(Rig):
    """Two bones in space with elbow or knee toward a pole. A foot has stand: 0 lies with the legs spread as at rest, 1 carries the body high."""
    def reach(self, leg, goal, stand):
        A, B, C = (self.at[b] for b in leg.bones); a, b = B - A, C - B; la, lb = np.linalg.norm(a), np.linalg.norm(b); u0 = unit(C - A); v0 = unit(a - u0 * (a @ u0))
        D = np.linalg.norm(goal); d = min(max(D, abs(la - lb) + 1e-6), la + lb - 1e-6); u = goal / D; q = v0 * (1 - stand) + leg.high * stand; v = unit(q - u * (q @ u))
        x = (la ** 2 - lb ** 2 + d ** 2) / (2 * d); e = u * x + v * max(la ** 2 - x ** 2, 0) ** .5; n, n0 = np.cross(v, u), np.cross(v0, u0)
        return frame(e / la, n) @ frame(a / la, n0).T, frame((u * d - e) / lb, n) @ frame(b / lb, n0).T, abs(D - d)

    def solve(self, pose):
        R = {k: turn(*pose.turns.get(k, (0, 0, 0))) for k in self.names}
        for name, leg in self.legs.items():
            foot = dict(x=0, y=0, z=0, pitch=0, yaw=0, stand=0) | pose.feet.get(name, {}); share, limp = pose.limp.get(name, (0., None)); top, low, last = leg.bones
            if share < 1:
                W, P = self.world(R, pose.move); up = W[self.parent[top]]; F = ry(foot['yaw']) @ rx(foot['pitch'])
                a, b, miss = self.reach(leg, up.T @ (leg.toe + [foot['x'], foot['y'], foot['z']] + F @ (self.at[last] - leg.toe) - P[top]), foot['stand'])
                if miss > 2e-4 and share == 0: self.short.append((name, round(float(miss), 4)))
                R[top], R[low], R[last] = a, a.T @ b, (up @ b).T @ F
            if share > 0:
                for b, q in zip(leg.bones, limp): R[b] = between(R[b], turn(*q), share)
        return R, pose.move


def line(rig): return [b for b in ('Hips', 'Spine', 'Chest', 'Neck', 'Neck2', 'Head') if b in rig.at], [b for b in rig.names if b.startswith('Tail')]


def along(rig, ends):
    """Weights of the skin by its place z: the middle of a bone belongs to it alone, a joint to both."""
    front, tail = line(rig); bones = tail[::-1] + front; at = [ends[0]] + [rig.at[b][2] for b in tail[::-1]] + [rig.at[b][2] for b in front[1:]] + [ends[1]]; mid = [(a + b) / 2 for a, b in zip(at, at[1:])]
    def weights(z):
        i = int(np.clip(np.searchsorted(mid, z) - 1, 0, len(mid) - 2)); return mix(bones[i], bones[i + 1], min(1, max(0, (z - mid[i]) / (mid[i + 1] - mid[i]))))
    return weights


def roof(model, part):
    """Height of the upper surface of a finished part at (x, z)."""
    from mathutils.bvhtree import BVHTree
    trees = [BVHTree.FromPolygons(s['v'].tolist(), s['f'].tolist()) for s in model.parts[part]]
    return lambda x, z: max(q[0].y for t in trees if (q := t.ray_cast((x, 9, z), (0, -1, 0)))[0])


def scute(m, part, top, x, z, wide, long, high, weights, paint, sink=.012):
    """Flat plate with a keel that rises to the rear, sunk into the back, on both sides; top: roof of the back."""
    v = np.array([[x + a * wide / 2, top(x + a * wide / 2, z + b * long / 2) - sink * (b > 0), z + b * long / 2] for a, b in ((-1, 1), (1, 1), (1, -1), (-1, -1))] + [[x, top(x, z + .30 * long) + .45 * high, z + .30 * long], [x, top(x, z - .36 * long) + high, z - .36 * long]])
    v[2:4, 1] -= sink * .6
    for k in (1, -1) if x else (1,): m.add(part, v * [k, 1, 1], [(0, 1, 4), (1, 2, 5), (1, 5, 4), (2, 3, 5), (3, 0, 4), (3, 4, 5), (0, 2, 1), (0, 3, 2)], [weights(z)] * 6, [(0, i) for i in (0, 1, 1, 2, 3, 3, 4, 4)], paint)


def fin(m, part, top, x, z, long, high, thick, lean, weights, paint, sink=.014):
    """One tooth of the crest on a tail, leaning back; lean: how far the tip stands out."""
    v = np.array([[x, top(x, z + long / 2) - sink, z + long / 2], [x - thick / 2, top(x, z - long / 2) - sink, z - long / 2], [x + thick / 2, top(x, z - long / 2) - sink, z - long / 2], [x + lean, top(x, z - .3 * long) + high, z - .52 * long]])
    for k in (1, -1) if x else (1,): m.add(part, v * [k, 1, 1], [(0, 1, 3), (1, 2, 3), (2, 0, 3), (0, 2, 1)], [weights(z)] * 4, [(0, i) for i in range(4)], paint)


def splay(m, heel, heading, toes, wide, high, web, bone, paint, claws=3, horn=None):
    """Flat foot, both sides. heel: (x, z) under the foot joint; heading: of the foot, degrees outward; toes: (angle, length) from the inner one; web: how far the skin between them reaches."""
    x, z = heel; at = lambda a, r: np.array([x + r * sin(radians(heading + a)), 0, z + r * cos(radians(heading + a))]); rim = [(at(-122, wide), 1.)]
    for i, (a, r) in enumerate(toes):
        rim.append((at(a, r), .22))
        if i + 1 < len(toes): q = toes[i + 1]; rim.append((at((a + q[0]) / 2, (r + q[1]) / 2 * web), .40))
    rim.append((at(122, wide), 1.)); c = at(0, 0); low = np.array([q for q, _ in rim]); top = np.array([c + (q - c) * .84 + [0, high * h, 0] for q, h in rim])
    m.shell('Feet', [[c], low, top, [c + [0, high * 1.1, 0]]], {bone: 1}, paint, mirror=True)
    for a, r in toes[:claws]:
        d = at(a, r) - at(a, 0); d /= np.linalg.norm(d); n = np.cross([0, 1, 0], d); p = at(a, r * .84); w = .10 * r; v = [p + n * w * .7, p - n * w * .7, p + [0, w * 1.5, 0], p + d * r * .30 + [0, w * .12, 0]]
        for k, b in ((1, bone), (-1, bone[:-1] + 'R')): m.add('Claws', [q * [k, 1, 1] + [0, .002, 0] for q in v], [(0, 1, 2), (0, 1, 3), (1, 2, 3), (2, 0, 3)], [{b: 1}] * 4, [(0, i) for i in range(4)], lambda *_: (horn, 0))


@dataclass
class Style:
    """Numbers of one kind. size: from hips to shoulders in metres. ends: where tail and nose end."""
    size: float
    rig: object
    ends: tuple
    walk: tuple = (.92, 30, 19 / 30, .055)   # stride, frames, share on the ground, lift
    run: tuple = (1.62, 12, .40, .082)
    peel: tuple = ((32, 42), (26, 50))       # how steep a foot stands when it leaves the ground and at most, in walk and run
    beat: tuple = (11 / 30, 5 / 12)          # forefoot after the hind foot of its side, in walk and run
    high: tuple = (.165, .105)               # how far the legs lift the belly
    near: tuple = (-.150, -.215)             # how far fore and hind feet stand further in when they carry the body
    step: tuple = ((-.06, .04), (-.08, .102)) # middle of the step of fore and hind feet, in walk and run
    inward: tuple = (-16, -14)               # and how far they turn in
    wave: tuple = ((10, 17, .9), (10.7, 21, .8))  # bend of the line at the hips and at the end of the tail, waves on the tail
    drop: tuple = ((.03, .03), (.065, .079))
    trail: tuple = (((.62, -.20, -1), (.16, -.20, -1), (168, 14, 0)), ((.34, -.06, -1), (-.02, -.06, -1), (170, 8, 0)))  # directions of upper and lower bone and turn of the foot of legs laid along the body
    swim: tuple = (2.0, 40, 24, 1.15)        # way of one beat, frames, bend at the end of the tail, waves on the body
    water: float = .42
    chin: tuple = (.052, 1.36, .035)         # height and place of the front end of the lower jaw, and how low it may come


def lay(s, p, way=lambda z: 0., rise=lambda z: 0., roll=lambda z: 0., x=0., z=0.):
    """Lay the line of the body along a curve. For the place z of the resting body: way is the heading in degrees to the left, rise the metres it is lifted,
    roll how far it is turned about its own line. The trunk stays over its feet, moved by x and z."""
    rig = s.rig; at = rig.at; front, tail = line(rig); W = {}
    for bones, end in ((front, s.ends[1]), (tail, s.ends[0])):
        for i, b in enumerate(bones):
            a, e = at[b][2], at[bones[i + 1]][2] if i + 1 < len(bones) else end
            if i == 0 and bones is front and tail: a = at[tail[0]][2]
            m = (a + e) / 2; W[b] = ry(way(m)) @ rx(-degrees(atan((rise(e) - rise(a)) / (e - a)))) @ rz(roll(m))
    for b in W: p.turns[b] = angles(W[rig.parent[b]].T @ W[b] if rig.parent[b] else W[b])
    _, P = rig.world({k: turn(*p.turns.get(k, (0, 0, 0))) for k in rig.names}, np.zeros(3)); c = np.mean([P[b] - at[b] for b in front[:4]], 0)
    p.move = np.array([x - c[0], rise(at['Hips'][2]), z - c[2]]); return p


def gape(s, p, wide):
    """Opens the jaws by so many degrees. Where the lower one would meet the ground, the skull goes up instead."""
    p.add(Jaw=(wide, 0)); rig = s.rig; y, z, low = s.chin; tip = np.array([0, y, z]) - rig.at['Jaw']; nape = rig.parent['Head']
    for _ in range(4):
        W, P = rig.world({k: turn(*p.turns.get(k, (0, 0, 0))) for k in rig.names}, p.move); q = P['Jaw'] + W['Jaw'] @ tip; miss = low - q[1]
        if miss <= 0: break
        a = degrees(miss / np.linalg.norm((q - P[nape])[[0, 2]])); p.add(**{nape: (-.4 * a, 0)}, Head=(-.75 * a, 0))
    return p


def laid(s, leg, spread=0.):
    """Plain turns of a leg that lies along the body. spread: how far it stands off, for limp legs."""
    g = s.rig.legs[leg]; k = 1 if leg[0] == 'L' else -1; m = np.array([k, 1, 1]); up, low, foot = s.trail[leg[1] == 'H']; A, B, C = (s.rig.at[b] for b in g.bones)
    a, b = arc(B - A, (np.array(up) + [spread, 0, 0]) * m), arc(C - B, (np.array(low) + [spread, 0, 0]) * m); f = turn(foot[0], foot[1] * k, foot[2] * k); return [angles(a), angles(a.T @ b), angles(b.T @ f)]


def tuck(s, p, share, spread=0.):
    if share > 0:
        for leg in s.rig.legs: p.limp[leg] = (min(1., share), laid(s, leg, spread))
    return p


def aloft(fn, s, frames):
    """[from, to] seconds in which no foot is planted."""
    free = [i / 30 for i in range(frames) if all(p.limp.get(k, (0,))[0] or p.feet.get(k, {}).get('y', 0) > 1e-6 for p in [fn(s, i / 30, (frames - 1) / 30)] for k in s.rig.legs)]
    return [round(free[0], 3), round(free[-1], 3)]


def marks(s):
    """Places z on the line: end and middle of the tail, hips, shoulders, head, nose."""
    at = s.rig.at; a, b = s.ends; hips, head = at['Hips'][2], at['Head'][2]; return a, (a + hips) / 2, hips, hips + s.size, head, b


def standing(s, t, T):
    """A log. Two breaths, the head finds a new place, the end of the tail creeps."""
    p = Pose(); u = t / T; h = s.size; a, m, hip, sh, hd, b = marks(s); air = bump(u, .06, .34) + bump(u, .55, .86); look = K(u, (0, 0), (.40, 0), (.50, 1), (.90, 1), (1, 0)); creep = K(u, (0, 0), (.12, 0), (.34, 1), (.66, 1), (.84, 0), (1, 0))
    lay(s, p, lambda z: K(z, (a, 9 * creep), (m, 0), (sh, 0), (hd, 3.5 * look), (b, 3.5 * look)), lambda z: h * K(z, (m, 0), (hip, .002 * air), (sh, .009 * air), (hd, .008 * air + .006 * look), (b, .012 * air + .016 * look)))
    p.add(Jaw=(1.5 * bump(u, .10, .30) + 1.5 * bump(u, .60, .82), 0)); return p


def eating(s, t, T):
    """Draws the head aside, snaps, throws the piece from side to side, then points the nose up and gulps it down."""
    p = Pose(); h = s.size; a, m, hip, sh, hd, b = marks(s); k = lambda *q: K(t, *q); shake = sin(tau * 2.1 * (t - .86)) * bump(t, .80, 2.14); up = k((0, 0), (2.05, 0), (2.55, 1), (3.72, 1), (4.30, 0), (T, 0)); gulp = sum(bump(t, x, x + .34) for x in (2.58, 2.98, 3.38))
    aside = k((0, 0), (.40, 1), (.60, -.28), (.86, 0), (T, 0)); lift = k((0, 0), (.38, .8), (.60, 0), (.90, .7), (2.0, .6), (2.3, 0), (T, 0))
    lay(s, p, lambda z: K(z, (a, 10 * aside + 8 * shake), (m, 3 * aside + 7 * shake), (hip, 2 * aside - 2 * shake), (sh, -10 * aside + 11 * shake), (hd, -30 * aside + 30 * shake), (b, -34 * aside + 34 * shake)),
        lambda z: h * K(z, (hip, 0), (sh, .055 * lift + .125 * up), (hd, .115 * lift + .27 * up + .015 * gulp), (b, .15 * lift + (.60 + .06 * gulp) * up)), lambda z: K(z, (sh, 0), (hd, 20 * shake)), z=h * k((0, 0), (.40, -.06), (.60, .10), (2.3, .06), (T, 0)))
    return gape(s, p, k((0, 0), (.38, 26), (.54, 28), (.61, 7), (2.4, 7), (T, 0)) + 17 * gulp)


def gait(s, u, i, nose, jaw):
    """i: 0 the high walk, 1 the same faster and lower. Hip and shoulder go ahead with the foot that lands, the bend runs down the tail."""
    p = Pose(); h = s.size; stride, n, duty, lift = (s.walk, s.run)[i]; beat, up = s.beat[i], s.high[i]; A, B, waves = s.wave[i]; a, m, hip, sh, hd, b = marks(s); c = lambda at: cos(tau * (u - at)); mid = duty / 2
    def way(z):
        if z < hip: q = (hip - z) / (hip - a); return -(A + (B - A) * q) * c(q * waves)
        return -A * (c(0) + (c(beat) - c(0)) * (z - hip) / (sh - hip)) if z < sh else -A * c(beat) * (1 - smooth((z - sh) / (hd - sh)))
    bob = .008 * cos(2 * tau * (u - mid)) if i == 0 else .014 * cos(2 * tau * (u - .42))
    lay(s, p, way, lambda z: h * K(z, (a, 0 if i == 0 else .06), (m - .15, 0 if i == 0 else .015), (m + .35 * (hip - m), .55 * up), (hip, up + bob), (sh, up + bob), (hd, up + nose[0]), (b, up + nose[1])),
        lambda z: K(z, (m, 0), (hip, 2.2 * c(mid)), (sh, 2.2 * c(beat + mid)), (hd, 0)), x=.012 * h * c(mid)); p.add(Jaw=(jaw, 0))
    for leg, off in (('LH', 0), ('LF', beat), ('RH', .5), ('RF', .5 + beat)):
        e = leg[1] == 'H'; k = 1 if leg[0] == 'L' else -1; ph = (u - round(off * n) / n) % 1; f = drop(feet_cycle(ph, stride * h, duty, lift * h, heel=s.peel[i][0], back=s.peel[i][1], reach=s.step[i][e] * h, land=-5), ph, duty, n, s.drop[i][e] * h)
        g = f.pop('swing'); p.feet[leg] = f | dict(x=k * (s.near[e] + .045 * g) * h, yaw=k * (s.inward[e] + 10 * g), stand=1)
    return p


def walking(s, t, T): return gait(s, t / T, 0, (.030, .020), 0)


def running(s, t, T): return gait(s, t / T, 1, (.050, .085), 5)


def flight(s, p, t, T, off, land, up, back, stand=.6):
    """Feet of a leap: pushed off, trailing, back in their places. off, land: seconds of the forefeet and the hind feet."""
    h = s.size
    for leg in s.rig.legs:
        e = leg[1] == 'H'; k = 1 if leg[0] == 'L' else -1; o = .02 * (k < 0); a, b = off[e] + o, land[e] + o; m = lambda x: a + (b - a) * x; q = lambda *r: K(t, *r)
        p.feet[leg] = dict(y=h * q((0, 0), (a, 0), (m(.45), up), (b, 0), (T, 0)), z=h * q((0, 0), (a, 0), (m(.42), -back[e]), (m(.85), .04), (b, 0), (T, 0)), x=-k * h * q((0, 0), (a, 0), (m(.4), .07), (b, 0), (T, 0)),
                           pitch=q((0, 0), (a - .10, 0), (a, 34), (m(.36), 88), (m(.80), 14), (b, 0), (T, 0)), stand=q((0, 0), (a, stand), (b, .3), (T, 0)))


def leaping(s, t, T):
    """Presses the legs under itself, bounds off the ground and comes down on its belly."""
    p = Pose(); h = s.size; a, m, hip, sh, hd, b = marks(s); k = lambda *q: K(t, *q)
    lay(s, p, lambda z: K(z, (a, 9 * bump(t, .1, .9)), (hip, 0)), lambda z: h * K(z, (a, k((0, 0), (.24, -.02), (.40, .02), (.52, .34), (.68, .14), (.84, 0), (T, 0))), (m, k((0, 0), (.20, .01), (.32, .08), (.46, .30), (.64, .06), (.78, 0), (T, 0))),
        (hip, k((0, 0), (.18, .03), (.32, .20), (.44, .33), (.60, .06), (.70, 0), (T, 0))), (sh, k((0, 0), (.14, .06), (.30, .31), (.42, .34), (.60, .03), (.68, 0), (T, 0))), (hd, k((0, 0), (.14, .10), (.30, .42), (.44, .38), (.62, .05), (.72, 0), (T, 0))), (b, k((0, 0), (.14, .13), (.30, .56), (.46, .38), (.62, .06), (.74, 0), (T, 0)))),
        z=h * k((0, 0), (.18, -.10), (.36, .10), (.56, -.04), (.74, .01), (T, 0)))
    gape(s, p, k((0, 0), (.30, 9), (.60, 5), (.80, 0), (T, 0))); flight(s, p, t, T, (.25, .29), (.61, .65), .26, (.16, .24)); return p


SNAP = .50


def striking(s, t, T):
    """Rises a little and draws the open jaws back to one side, then they come round and forward and snap shut across the front."""
    p = Pose(); h = s.size; a, m, hip, sh, hd, b = marks(s); k = lambda *q: K(t, *q); e = SNAP
    lay(s, p, lambda z: K(z, (a, k((0, 0), (.40, 26), (.58, -30), (.84, 9), (T, 0))), (m, k((0, 0), (.38, 11), (.55, -13), (.80, 3), (T, 0))), (hip, k((0, 0), (.36, 4), (e, -4), (.74, 0), (T, 0))), (sh, k((0, 0), (.37, -14), (e, 3), (.62, 10), (.86, 1), (T, 0))), (hd, k((0, 0), (.38, -46), (e, 5), (.62, 26), (.84, 5), (T, 0))), (b, k((0, 0), (.39, -52), (e, 7), (.62, 30), (.84, 6), (T, 0)))),
        lambda z: h * K(z, (hip, k((0, 0), (.36, .02), (e, .05), (.70, 0), (T, 0))), (sh, k((0, 0), (.36, .085), (e, .075), (.72, .01), (T, 0))), (hd, k((0, 0), (.36, .16), (e, .10), (.74, .02), (T, 0))), (b, k((0, 0), (.36, .27), (e, .11), (.74, .03), (T, 0)))),
        lambda z: K(z, (sh, 0), (hd, k((0, 0), (.36, -14), (e, 9), (.64, 6), (T, 0)))), z=h * k((0, 0), (.37, -.17), (e, .25), (.62, .20), (.92, .01), (T, 0)))
    return gape(s, p, k((0, 0), (.30, 26), (e - .06, 36), (e + .025, 3), (.80, 2), (T, 0)))


def casting(s, t, T):
    """The bellow: chest high on straight forelegs, nose up, jaws wide, tail arched, flanks trembling."""
    p = Pose(); u = t / T; h = s.size; a, m, hip, sh, hd, b = marks(s); w = sin(tau * u); q = sin(tau * 13 * u)
    lay(s, p, lambda z: K(z, (a, 13 * w), (m, 4 * sin(tau * u + .9)), (hip, 0)), lambda z: h * K(z, (a, .50 + .02 * w), (m, .06), (hip, 0), (sh, .150 + .004 * w + .0016 * q), (hd, .285 + .008 * w + .002 * q), (b, .560 + .014 * w)), z=-.05 * h)
    gape(s, p, 31 + 2 * w + .7 * q)
    for leg in s.rig.legs: p.feet[leg] = dict(stand=.5 if leg[1] == 'F' else 0)
    return p


def hurt(s, t, T):
    """The front recoils sideways and up, hissing; the tail lashes."""
    p = Pose(); h = s.size; a, m, hip, sh, hd, b = marks(s); k = lambda *q: K(t / T, *q)
    lay(s, p, lambda z: K(z, (a, k((0, 0), (.34, -40), (.70, 14), (1, 0))), (m, k((0, 0), (.28, -15), (.64, 4), (1, 0))), (hip, k((0, 0), (.25, 3), (1, 0))), (sh, k((0, 0), (.25, 13), (.7, -2), (1, 0))), (hd, k((0, 0), (.25, 32), (.7, -4), (1, 0))), (b, k((0, 0), (.25, 36), (.7, -4), (1, 0)))),
        lambda z: h * K(z, (hip, k((0, 0), (.3, .04), (.7, 0), (1, 0))), (sh, k((0, 0), (.25, .08), (.7, 0), (1, 0))), (hd, k((0, 0), (.25, .18), (.7, .01), (1, 0))), (b, k((0, 0), (.25, .33), (.7, .02), (1, 0)))), lambda z: K(z, (hip, 0), (sh, k((0, 0), (.25, 7), (.7, -1), (1, 0))), (hd, k((0, 0), (.25, 16), (.7, -2), (1, 0)))),
        x=h * k((0, 0), (.27, .045), (.75, 0), (1, 0)), z=h * k((0, 0), (.27, -.10), (.8, 0), (1, 0)))
    return gape(s, p, k((0, 0), (.2, 25), (.6, 8), (1, 0)))


OVER = -166  # how far a dead one has turned over


def falling(s, t, T):
    """Rears once more, turns over and stays on its back, the pale belly up."""
    p = Pose(); h = s.size; a, m, hip, sh, hd, b = marks(s); k = lambda *q: K(t, *q)
    over = lambda late: K(t - late, (0, 0), (.26, 6), (.60, -62), (.86, -152), (.98, OVER - 7), (1.16, OVER), (T, OVER))
    lay(s, p, lambda z: K(z, (a, k((0, 0), (.30, -34), (.70, 30), (1.05, -34), (T, -30))), (m, k((0, 0), (.28, -10), (.70, 16), (1.05, -14), (T, -12))), (hip, 0), (sh, k((0, 0), (.24, 6), (.80, -8), (T, -6))), (hd, k((0, 0), (.24, 16), (.70, -24), (1.05, -20), (T, -22))), (b, k((0, 0), (.24, 18), (.70, -30), (1.05, -26), (T, -28)))),
        lambda z: h * K(z, (hip, k((0, 0), (.26, .05), (.50, .03), (.72, 0), (T, 0))), (sh, k((0, 0), (.24, .17), (.52, .06), (.75, 0), (T, 0))), (hd, k((0, 0), (.24, .32), (.56, .10), (.86, -.03), (T, -.03))), (b, k((0, 0), (.24, .58), (.58, .12), (.90, -.06), (T, -.06)))),
        lambda z: K(z, (a, over(.13)), (hip, over(.05)), (hd, over(0))))
    p.add(Jaw=(k((0, 0), (.20, 30), (.60, 20), (.90, 9), (1.05, 15), (T, 13)), 0)); p.floor = 1.; tuck(s, p, k((0, 0), (.24, 0), (.44, 1), (T, 1)), k((0, 0), (.80, 0), (1.10, .55), (T, .50))); return p


def rising(s, t, T):
    """The tail lashes, the trunk follows it round and the belly slaps down."""
    p = Pose(); h = s.size; a, m, hip, sh, hd, b = marks(s); k = lambda *q: K(t, *q)
    over = lambda late: K(t - late, (0, OVER), (.22, OVER + 4), (.50, -84), (.78, 5), (.92, -2), (1.06, 0), (T, 0))
    lay(s, p, lambda z: K(z, (a, k((0, -30), (.26, 44), (.62, -40), (1.0, 12), (T, 0))), (m, k((0, -12), (.24, 24), (.60, -18), (.95, 4), (T, 0))), (hip, 0), (sh, k((0, -6), (.30, 10), (.75, -3), (T, 0))), (hd, k((0, -22), (.30, 20), (.75, -6), (T, 0))), (b, k((0, -28), (.30, 24), (.75, -7), (T, 0)))),
        lambda z: h * K(z, (hip, 0), (sh, k((0, 0), (.80, .02), (1.1, 0), (T, 0))), (hd, k((0, -.03), (.60, .02), (.90, .09), (1.25, .02), (T, 0))), (b, k((0, -.06), (.60, .03), (.90, .17), (1.25, .03), (T, 0)))), lambda z: K(z, (a, over(0)), (hip, over(.05)), (hd, over(.12))))
    p.add(Jaw=(k((0, 13), (.30, 4), (.80, 12), (1.2, 0), (T, 0)), 0)); p.floor = 1.; tuck(s, p, k((0, 1), (.62, 1), (.94, 0), (T, 0)), k((0, .50), (.24, 0), (T, 0))); return p


def rolling(s, t, T):
    """One round about its own length: the line keeps its bend while the body turns in it, legs laid along, jaws shut on something."""
    p = Pose(); u = t / T; h = s.size; a, m, hip, sh, hd, b = marks(s); over = lambda late: -360 * (u - late) - 7 * sin(2 * tau * (u - late)); w = lambda at: sin(tau * (u - at))
    lay(s, p, lambda z: K(z, (a, -50 + 16 * w(.15)), (m, -20 + 6 * w(.05)), (hip, 0), (sh, -7), (hd, -20 + 4 * w(.3)), (b, -24 + 5 * w(.3))), lambda z: h * K(z, (a, .10 + .08 * w(.4)), (m, .02), (hip, 0), (sh, .01), (hd, .035 + .02 * w(.6)), (b, .05 + .03 * w(.6))), lambda z: K(z, (a, over(.045)), (hip, over(.015)), (sh, over(.01)), (hd, over(0))))
    p.add(Jaw=(9 + 1.5 * w(.2), 0)); p.floor = 1.; return tuck(s, p, 1.)


LASH = .56


def sweeping(s, t, T):
    """Winds up with the tail far round to one side, then the whole line turns against it: the tail whips across, last at its tip, and the head turns away."""
    p = Pose(); h = s.size; a, m, hip, sh, hd, b = marks(s); e = LASH; go = lambda late, x, y, z: K(t - late, (.02, 0), (e - .16, x), (e + .10, y), (e + .34, z), (T - .07, 0))
    lay(s, p, lambda z: K(z, (a, go(.07, 118, -92, -30)), ((a + m) / 2, go(.05, 84, -66, -20)), (m, go(.03, 48, -40, -10)), (hip, go(0, 17, -16, -2)), (sh, go(-.01, 10, -14, 0)), (hd, go(-.02, 14, -34, -4)), (b, go(-.02, 16, -42, -5))),
        lambda z: h * K(z, (a, go(.05, .10, .16, .02)), (m, go(.03, .07, .10, .01)), (hip, go(0, .05, .06, 0)), (sh, go(0, .04, .05, 0)), (hd, go(0, .07, .09, 0)), (b, go(0, .09, .13, 0))), lambda z: K(z, (a, 0), (hip, go(0, 5, -7, 0)), (hd, 0)))
    gape(s, p, go(0, 6, 16, 0))
    for leg in s.rig.legs: p.feet[leg] = dict(stand=.25 * bump(t, .1, 1.0))
    return p


GRAB = .74


def lunging(s, t, T):
    """Draws back flat with the jaws ajar, then the hind legs throw it forward, stretched out and jaws wide; they shut as it comes down on its chest."""
    p = Pose(); h = s.size; a, m, hip, sh, hd, b = marks(s); k = lambda *q: K(t, *q); e = GRAB; tail = 13 * sin(tau * 2.4 * t) * bump(t, .02, .60)
    lay(s, p, lambda z: K(z, (a, 4 * tail + 10 * bump(t, .7, 1.3)), (m, tail), (hip, 0), (sh, 0), (hd, 5 * bump(t, .78, 1.25))), lambda z: h * K(z, (a, k((0, 0), (.44, .02), (.60, .02), (.76, .30), (.92, .20), (1.06, 0), (T, 0))), (m, k((0, 0), (.44, .0), (.58, .10), (.72, .30), (.90, .05), (1.0, 0), (T, 0))),
        (hip, k((0, 0), (.38, .075), (.54, .13), (.66, .33), (.88, .06), (.98, 0), (T, 0))), (sh, k((0, 0), (.38, .02), (.53, .30), (.64, .46), (e, .32), (.86, .02), (.92, 0), (T, 0))), (hd, k((0, 0), (.42, .02), (.53, .46), (.64, .60), (e, .36), (.88, .03), (1.0, .03), (T, 0))), (b, k((0, 0), (.42, .05), (.53, .66), (.64, .72), (e, .34), (.88, .04), (1.0, .05), (T, 0)))),
        z=h * k((0, 0), (.41, -.24), (.56, .16), (.66, .22), (e, .10), (.92, 0), (T, 0)))
    gape(s, p, k((0, 0), (.34, 20), (.48, 18), (.60, 41), (e - .05, 43), (e + .02, 4), (T - .2, 2), (T, 0))); flight(s, p, t, T, (.50, .56), (.87, .92), .34, (.30, .36)); return p


def swim(s, p, u, nose=1., power=1., roll=0.):
    """Legs along the body; the bend grows from the shoulders to the end of the tail and runs to the rear. nose: eyes and nostrils held above the water."""
    h = s.size; a, m, hip, sh, hd, b = marks(s); bend, waves = s.swim[2:]
    def way(z): q = (sh - z) / (sh - a); return bend * power * (.10 + .90 * max(0, q) ** 1.25) * cos(tau * (u - waves * q)) if z < sh else .10 * bend * power * cos(tau * u) * (1 - 1.6 * (z - sh) / (b - sh))
    lay(s, p, way, lambda z: h * K(z, (a, -.02), (m, -.03), (hip, -.015), (sh, .015), (hd, .135 * nose), (b, .285 * nose)), lambda z: K(z, (a, 0), (hip, 2.5 * cos(tau * (u - .3)) * power + roll), (hd, 0))); return tuck(s, p, 1.)


def swimming(s, t, T): return swim(s, Pose(), t / T)


def diving(s, t, T, deep=1.2):
    """Nose down and under; the tail drives it into the deep, where it levels out."""
    p = Pose(); k = lambda *q: K(t / T, *q); down = k((0, 0), (.10, 0), (.40, 1), (.62, .8), (.95, 0), (1, 0)); swim(s, p, k((0, 0), (1, 1)) * .4 + 1.6 * t / T, 1 - 1.1 * down, 1 + .5 * bump(t / T, .1, .9))
    a = p.turns['Hips']; p.turns['Hips'] = (a[0] + 24 * down, a[1], a[2]); p.move[1] += -deep * k((0, 0), (.12, .01), (.86, .985), (1, 1)); return p


def clips(s):
    """name: (function, frames, loops, more). Frames count both ends."""
    return {'Standing': (standing, 181, True, {}), 'Eating': (eating, 136, True, {}), 'Walking': (walking, s.walk[1] + 1, True, pace(s, s.walk)), 'Running': (running, s.run[1] + 1, True, pace(s, s.run)), 'Leaping': (leaping, 31, False, dict(air=aloft(leaping, s, 31))),
            'Striking': (striking, 34, False, dict(hits=[SNAP], by='Mouth')), 'Casting': (casting, 61, True, {}), 'Hurt': (hurt, 16, False, {}), 'Falling': (falling, 46, False, {}), 'Rising': (rising, 49, False, {})}


def crocodiles(s):
    return clips(s) | {'Roll': (rolling, 28, True, {}), 'Sweep': (sweeping, 40, False, dict(hits=[LASH], by='TailTip')), 'Lunge': (lunging, 43, False, dict(air=aloft(lunging, s, 43), hits=[GRAB], by='Mouth')),
                       'Swimming': (swimming, s.swim[1] + 1, True, pace(s, s.swim) | dict(water=s.water)), 'Dive': (diving, 61, False, dict(rise=-1.2, water=s.water))}
