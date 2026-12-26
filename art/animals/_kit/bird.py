"""Everything birds share: legs, wings, a neck that carries the head to a point, and the clips. Lengths in clips are shares of the height.
clips(s): the ten of a bird that stays on the ground. flyers(s), with a Flyer: those of a bird that flies, with TakeOff, Flying, Gliding, Landing and Snatch."""
from dataclasses import dataclass
from math import acos, atan2, cos, degrees, pi, sin, tau

import numpy as np

from four import angles, drop, under
from motion import K, bump, feet_cycle, smooth
from rig import Leg, Pose, Rig, between, ry, rx, rz, turn
from shape import Model


def legs(x, z):
    """x, z: tip of the middle toe."""
    return {t: Leg(['Thigh' + s, 'Shin' + s, 'Foot' + s, 'Toes' + s], (m * x, 0, z), (1, -1)) for t, s, m in (('L', '.L', 1), ('R', '.R', -1))}


@dataclass
class Style:
    size: float
    rig: Rig
    walk: tuple = (.62, 22, .62, .10)   # stride, frames, share on the ground, lift
    run: tuple = (1.55, 10, .36, .15)
    still: float = .70                  # share of a step in which the head rests in the world

    def wings(self, p, open_, flap=0., sweep=0., hand=0., back=0., twist=0., only='LR'): wings(p, open_, flap, sweep, hand, back, twist, only)


def wings(p, open_, flap=0., sweep=0., hand=0., back=0., twist=0., only='LR'):
    """open_ 0 folded to 1 spread. flap lifts the wing, sweep brings it forward, hand lifts and back trails the outer half, twist turns the top forward."""
    for s in only:
        m = 1 if s == 'L' else -1
        R = rz(m * flap) @ ry(-m * sweep) @ rx(twist) @ between(np.eye(3), turn(0, -90 * m, 90 * m), open_)
        p.turns['Wing.' + s] = angles(R); p.turns['Wing2.' + s] = (back, -m * hand, 0)


def neck(s, p, y=0., z=0., pitch=0., yaw=0., roll=0.):
    """Head joint to its rest place + (y, z) in shares of the height, head turned as given, whatever the body does.
    Out of reach the neck stretches toward it."""
    r = s.rig; at = r.at; W = turn(*p.turns.get('Hips', (0, 0, 0))); P = at['Hips'] + p.move
    P = P + W @ (at['Chest'] - at['Hips']); W = W @ turn(*p.turns.get('Chest', (0, 0, 0))); P = P + W @ (at['Neck'] - at['Chest'])
    g = W.T @ (at['Head'] + [0, y * s.size, z * s.size] - P); a, b = at['Neck2'] - at['Neck'], at['Head'] - at['Neck2']
    A, B = np.hypot(a[1], a[2]), np.hypot(b[1], b[2]); far = np.hypot(g[1], g[2]); D = min(max(far, abs(A - B) * 1.05), (A + B) * .999)
    way = lambda v: atan2(v[2], v[1])  # 0 up, a quarter turn forward
    first = way(g) + acos((A * A + D * D - B * B) / (2 * A * D)); bend = pi - acos((A * A + B * B - D * D) / (2 * A * B))
    q1 = degrees(first - way(a)); q2 = degrees(first - bend - way(b)) - q1
    q1, q2 = ((q + 180) % 360 - 180 for q in (q1, q2))
    p.turns['Neck'] = (q1, 0, 0); p.turns['Neck2'] = (q2, 0, 0); p.turns['Head'] = angles((W @ rx(q1 + q2)).T @ turn(pitch, yaw, roll))


def standing(s, t, T):
    p = Pose(); u = t / T; h = s.size; b = sin(tau * 2 * u)
    p.move += [K(u, (0, 0), (.3, .012), (.65, -.012), (1, 0)) * h, .004 * h * b, 0]
    p.add(Hips=(-.6 * b, 0, K(u, (0, 0), (.3, -1.5), (.65, 1.5), (1, 0))), Chest=(1.0 * b, 0), Tail=(2 * sin(tau * u) - 10 * bump(u, .56, .64), 5 * bump(u, .30, .40)))
    look = lambda *a: K(u, (0, 0), *a, (1, 0))  # quick turns, long rests
    neck(s, p, look((.12, 0), (.16, .02), (.40, .02), (.44, 0), (.60, 0), (.64, -.015), (.84, -.015), (.88, 0)), look((.40, 0), (.44, .025), (.60, .025), (.64, 0)), look((.12, 0), (.15, -4), (.40, -4), (.43, 6), (.60, 6), (.63, 0)),
         look((.12, 0), (.155, 42), (.40, 42), (.445, -8), (.60, -8), (.64, -46), (.84, -46), (.885, 0)), look((.26, 0), (.29, 14), (.40, 14), (.44, 0), (.72, 0), (.75, -12), (.84, -12), (.88, 0)))
    s.wings(p, .05 * bump(u, .44, .58), 0)
    return p


def eating(s, t, T):
    p = Pose(); u = t / T; h = s.size
    down = K(u, (0, 0), (.09, 1), (.62, 1), (.74, 0), (1, 0)); peck = sum(bump(u, a, a + .085) for a in (.10, .215, .33, .50))
    p.move += [0, -.075 * h * down, -.030 * h * down]
    p.add(Hips=(35 * down + 2.5 * peck, 0, 1.5 * sin(tau * u)), Chest=(9 * down, 0), Tail=(-14 * down + 5 * peck, 0))
    side_ = K(u, (0, 0), (.44, 0), (.49, 14), (.62, 14), (.74, 0), (1, 0))
    neck(s, p, -.60 * down - .125 * peck + .02 * bump(u, .74, .98), .13 * down + .035 * peck, 48 * down + 16 * peck, side_ + 26 * bump(u, .76, .97))
    p.add(Jaw=(16 * sum(bump(u, a, a + .06) for a in (.09, .205, .32, .49)) + 9 * bump(u, .70, .78) + 8 * bump(u, .78, .85), 0))
    p.feet = {'L': dict(z=.05 * h), 'R': dict(z=-.03 * h)}
    return p


def walking(s, t, T):
    p = Pose(); u = t / T; h = s.size; stride, _, duty, lift = s.walk; w = tau * u; mid = duty / 2; c = cos(w - tau * mid)
    p.move += [.045 * h * c, h * (-.050 + .014 * cos(2 * (w - tau * mid))), .012 * h * sin(2 * w)]
    p.add(Hips=(2 + 1.5 * cos(2 * w), -5 * cos(w), 3.5 * c), Chest=(-1.5 * cos(2 * w), 4 * cos(w), -2 * c), Tail=(-3 * cos(2 * w - .8), 5 * cos(w)))
    step = stride / 2; e = (2 * u - .10) % 1  # the head waits while the body passes under it, then darts ahead
    way = step * s.still; z = way / 2 - step * e if e < s.still else way / 2 - step * s.still + way * smooth((e - s.still) / (1 - s.still))
    neck(s, p, -.060 + .012 * bump(e, s.still, 1), -.025 + z, 2 + 4 * bump(e, s.still, 1))
    for leg, off, m in (('L', 0, 1), ('R', .5, -1)):
        f = feet_cycle((u - off) % 1, stride * h, duty, lift * h, heel=42, back=70, reach=.03 * h, land=4); q = f.pop('swing'); f['fold'] = -14 * q; f['x'] = -m * .035 * h; p.feet[leg] = f
    return p


def running(s, t, T):
    p = Pose(); u = t / T; h = s.size; stride, _, duty, lift = s.run; w = tau * u; mid = duty / 2; c = cos(w - tau * mid); two = 2 * (w - tau * mid)
    p.move += [.03 * h * c, h * (-.055 - .028 * cos(two)), 0]
    p.add(Hips=(15 + 2 * cos(two - .8), -7 * cos(w), 5 * c), Chest=(-3, 5 * cos(w), -3 * c), Tail=(-14 + 4 * cos(two), 0))
    neck(s, p, -.14 - .018 * cos(two), .19 + .015 * cos(two - .6), 6 + 3 * cos(two)); p.add(Jaw=(9, 0))
    s.wings(p, .80, 16 + 38 * cos(two + .9), 14 + 10 * cos(two - .4), -16 * cos(two - .3), 24)
    for leg, off, m in (('L', 0, 1), ('R', .5, -1)):
        f = feet_cycle((u - off) % 1, stride * h, duty, lift * h, heel=55, back=88, reach=.02 * h, land=4); q = f.pop('swing'); f['fold'] = -12 * q; f['x'] = -m * .03 * h; p.feet[leg] = f
    return p


def leaping(s, t, T):
    p = Pose(); x = t / T; h = s.size; k = lambda *a: K(x, *a)
    up = k((0, 0), (.20, -.13), (.32, .06), (.52, .62), (.72, .10), (.80, -.10), (.92, .006), (1, 0))
    p.move += [0, h * up, h * k((0, 0), (.2, -.04), (.5, .06), (.8, .02), (1, 0))]
    p.add(Hips=(k((0, 0), (.18, 14), (.36, -16), (.56, -4), (.72, -14), (.82, 9), (1, 0)), 0), Tail=(k((0, 0), (.2, -8), (.4, 16), (.7, -22), (1, 0)), 0))
    neck(s, p, up * 1. + k((0, 0), (.18, -.05), (.34, .03), (.6, 0), (.82, -.02), (1, 0)), k((0, 0), (.18, .06), (.4, .09), (.7, .03), (1, 0)), k((0, 0), (.2, 6), (.36, -10), (.62, 10), (1, 0)))
    beat = -52 * cos(tau * (x - .20) / .21) * k((.16, 0), (.22, 1), (.62, 1), (.80, .35), (.9, 0))
    s.wings(p, k((.10, 0), (.21, .95), (.76, .92), (.95, 0)), 12 * k((.1, 0), (.25, 1), (.8, 1), (.95, 0)) - beat, 8 * k((.1, 0), (.25, 1), (.8, 1), (.95, 0)), beat * .4, 10 * k((.1, 0), (.25, 1), (.8, 1), (.95, 0)))
    for leg, o in (('L', 0), ('R', .02)):
        a, b = .29 + o, .74 + o
        p.feet[leg] = dict(y=h * k((0, 0), (a, 0), (.54, .66), (b, 0), (1, 0)), z=h * k((0, 0), (a, 0), (.44, -.10), (.64, .08), (b, .03), (.86, .03), (1, 0)) if x < b else 0., pitch=k((0, 0), (.20, 0), (a, 34), (.42, 74), (.62, 18), (b, 0), (1, 0)))
    for f in p.feet.values():
        if not f['y']: f['z'] = 0.
    return p


def striking(s, t, T):
    p = Pose(); h = s.size; k = lambda *a: K(t / T, *a)
    p.move += [0, h * k((0, 0), (.30, -.03), (.44, -.055), (.55, -.05), (1, 0)), h * k((0, 0), (.30, -.07), (.44, .10), (.55, .08), (1, 0))]
    p.add(Hips=(k((0, 0), (.30, -11), (.44, 22), (.56, 18), (1, 0)), 0), Chest=(k((0, 0), (.3, -3), (.44, 7), (1, 0)), 0), Tail=(k((0, 0), (.3, 10), (.46, -20), (1, 0)), 0))
    neck(s, p, k((0, 0), (.30, .035), (.44, -.27), (.54, -.23), (.80, .01), (1, 0)), k((0, 0), (.30, -.12), (.44, .36), (.54, .28), (.80, .02), (1, 0)), k((0, 0), (.30, -8), (.44, 26), (.54, 20), (1, 0)))
    s.wings(p, k((0, 0), (.28, .30), (.44, .55), (.60, .35), (.9, 0)), k((0, 0), (.28, 10), (.44, 34), (.6, 10), (.9, 0)), 0, 0, 10)
    p.add(Jaw=(k((0, 0), (.32, 20), (.42, 14), (.46, 0), (1, 0)), 0))
    a = bump(t / T, .20, .43); b = bump(t / T, .68, .90); z = k((0, 0), (.22, 0), (.42, 1), (.70, 1), (.88, 0), (1, 0))
    p.feet = {'L': dict(z=.17 * h * z, y=h * (.10 * a + .06 * b), pitch=30 * a + 22 * b), 'R': dict(pitch=k((0, 0), (.32, 0), (.44, 20), (.6, 12), (.75, 0), (1, 0)))}
    return p


def casting(s, t, T):
    p = Pose(); u = t / T; h = s.size; b = sin(tau * u); q = sin(tau * 6 * u)
    p.move += [0, h * (-.055 + .006 * b), h * (-.02 + .003 * b)]
    p.add(Hips=(-10 + .8 * b, 0), Chest=(-3, 0), Tail=(24 + 2 * q, 0))
    neck(s, p, -.010 + .008 * b, -.015, -14 - 2 * b); p.add(Jaw=(13 + 3 * b, 0))
    s.wings(p, 1., 26 + 5 * b + 1.2 * q, 0, 12 + 4 * sin(tau * u - .6) + 2 * q, -4, 38)
    p.feet = {'L': dict(x=.05 * h, z=.03 * h), 'R': dict(x=-.05 * h, z=-.03 * h)}
    return p


def hurt(s, t, T):
    p = Pose(); h = s.size; k = lambda *a: K(t / T, *a); x = t / T
    p.move += [h * k((0, 0), (.24, -.04), (.6, .01), (1, 0)), h * k((0, 0), (.24, -.10), (.5, -.03), (1, 0)), h * k((0, 0), (.24, -.10), (.65, -.01), (1, 0))]
    p.add(Hips=(k((0, 0), (.24, -10), (.6, 4), (1, 0)), k((0, 0), (.24, -8), (1, 0)), k((0, 0), (.24, 9), (.6, -3), (1, 0))), Tail=(k((0, 0), (.25, 22), (.6, -6), (1, 0)), 0))
    neck(s, p, k((0, 0), (.22, -.10), (.5, -.03), (1, 0)), k((0, 0), (.22, -.13), (.5, .05), (1, 0)), k((0, 0), (.22, -20), (.5, 9), (1, 0)), k((0, 0), (.26, -30), (.7, 6), (1, 0)), k((0, 0), (.24, 16), (.6, -4), (1, 0)))
    s.wings(p, k((0, 0), (.24, .75), (.5, .5), (.62, .55), (.95, 0)), k((0, 0), (.22, 48), (.42, -14), (.6, 24), (.9, 0)), 0, k((0, 0), (.3, -14), (.5, 14), (.9, 0)), k((0, 0), (.3, 16), (.9, 0)))
    p.add(Jaw=(k((0, 0), (.2, 24), (.6, 5), (1, 0)), 0))
    a = bump(x, .06, .52); p.feet['R'] = dict(y=.10 * h * a, pitch=40 * a)
    return p


SIDE = {'L': [(-6, 0, -8), -6, 22, 46], 'R': [(-26, 0, 8), 14, 2, 58]}      # stretched on the ground, toes slack
TUCK = {'L': [(-26, 0, -4), 66, -78, 38], 'R': [(-26, 0, 4), 66, -78, 38]}
REST = dict(Neck=(26, 0, -30), Neck2=(20, 0, -8), Head=(14, 8, 10))        # neck on the ground


def limbs(a, b, t):
    z = lambda q: q if isinstance(q, tuple) else (q, 0, 0)
    return [tuple(x + (y - x) * t for x, y in zip(z(p), z(q))) for p, q in zip(a, b)]


def falling(s, t, T):
    p = Pose(); h = s.size; k = lambda *a: K(t / T, *a); p.floor = 1.
    p.move += [h * k((0, 0), (.3, .03), (.6, .18), (1, .20)), h * k((0, 0), (.18, -.10), (.36, -.22), (.58, -.32), (1, -.33)), h * k((0, 0), (.3, -.04), (.6, -.02), (1, 0))]
    p.add(Hips=(k((0, 0), (.2, -10), (.42, 6), (.62, 0), (1, 0)), k((0, 0), (.6, 8), (1, 8)), k((0, 0), (.18, 4), (.36, -26), (.58, -86), (.67, -76), (.79, -87), (1, -86))), Tail=(k((0, 0), (.2, 20), (.6, 4), (1, 8)), 0))
    for b, first in (('Neck', (-20, 0, 6)), ('Neck2', (-8, 0, 0)), ('Head', (-14, -16, 8))):
        e = REST[b]; p.turns[b] = tuple(k((0, 0), (.2, first[i]), (.62, e[i] * (.8 if i == 2 else 1.25)), (.80, e[i]), (1, e[i])) for i in range(3))
    p.add(Jaw=(k((0, 0), (.18, 24), (.6, 8), (1, 7)), 0))
    s.wings(p, k((0, 0), (.16, .8), (.34, .55), (.52, .0), (1, 0)), k((0, 0), (.16, 40), (.30, -10), (.5, 0)), only='L')
    s.wings(p, k((0, 0), (.16, .8), (.40, .75), (.62, .9), (.82, .14), (1, .10)), k((0, 0), (.16, 40), (.32, 0), (.52, 44), (.80, 3), (1, 2)), 0, k((0, 0), (.5, 14), (.8, -4), (1, -4)), k((0, 0), (.6, 20), (1, 12)), only='R')
    share = k((0, 0), (.14, 0), (.50, 1), (1, 1)); kick = bump(t / T, .50, .74) - .6 * bump(t / T, .70, .90)
    for leg in 'LR':
        a = limbs(TUCK[leg], SIDE[leg], k((0, 0), (.40, .3), (.66, 1), (1, 1))); a[1] = (a[1][0] + 26 * kick * (leg == 'R'), 0, 0)
        p.limp[leg] = (share, a)
    return p


def rising(s, t, T):
    p = Pose(); h = s.size; x = t / T; k = lambda *a: K(x, *a); p.floor = 1.; e = falling(s, 1., 1.); end = e.turns
    p.move += [h * k((0, .20), (.40, .02), (.6, 0), (1, 0)), h * k((0, -.33), (.36, -.30), (.52, -.27), (.74, -.04), (.88, .008), (1, 0)), h * k((0, 0), (.5, -.03), (.70, .04), (1, 0))]
    to = lambda b, i, *a: k((0, end[b][i]), *a, (1, 0))
    p.add(Hips=(to('Hips', 0, (.36, 4), (.52, 10), (.68, 16), (.86, -4)), to('Hips', 1, (.4, 0)), to('Hips', 2, (.08, -90), (.34, -10), (.46, 5), (.62, 0))), Tail=(to('Tail', 0, (.4, -10), (.76, -14), (.88, 9)), 0))
    g = Pose(); g.turns, g.move = dict(p.turns), p.move  # from slack to a held head
    neck(s, g, k((0, -.60), (.36, -.38), (.52, -.24), (.70, -.06), (.88, .01), (1, 0)), k((0, .10), (.4, .06), (.66, .13), (.86, 0), (1, 0)), k((0, 0), (.4, -4), (.66, 6), (1, 0)), k((0, 0), (.80, 0), (.85, 16), (.90, -14), (1, 0)))
    held = k((0, 0), (.06, 0), (.36, 1), (1, 1))
    for b in REST: p.turns[b] = angles(between(turn(*end[b]), turn(*g.turns[b]), held))
    p.add(Jaw=(to('Jaw', 0, (.15, 16), (.4, 2)), 0))
    beat = sin(tau * x / .17); on = k((0, 0), (.12, 1), (.42, 1), (.62, 0))
    s.wings(p, k((0, 0), (.26, .10), (.40, .60), (.52, .45), (.72, .10), (.78, .16), (.90, 0)), 14 * on * beat, 0, 0, 10 * on, only='L')
    s.wings(p, k((0, .10), (.14, .85), (.40, .70), (.52, .45), (.72, .10), (.78, .16), (.90, 0)), 2 * (1 - on) * (x < .1) + 34 * on * beat, 0, k((0, -4), (.1, 0)) - 12 * on * beat, k((0, 12), (.4, 14), (.6, 0)), only='R')
    share = k((0, 1), (.42, 1), (.62, 0), (1, 0))
    for leg in 'LR': p.limp[leg] = (share, limbs(SIDE[leg], TUCK[leg], k((0, 0), (.08, 0), (.34, 1), (1, 1))))
    return p


def clips(s):
    """name: (function, frames, loops, more). Frames count both ends."""
    go = lambda q: dict(stride=round(q[0] * s.size, 4), speed=round(q[0] * s.size * 30 / q[1], 3))
    return {'Standing': (standing, 121, True, {}), 'Eating': (eating, 91, True, {}), 'Walking': (walking, s.walk[1] + 1, True, go(s.walk)), 'Running': (running, s.run[1] + 1, True, go(s.run)), 'Leaping': (leaping, 27, False, {}),
            'Striking': (striking, 22, False, {}), 'Casting': (casting, 61, True, {}), 'Hurt': (hurt, 15, False, {}), 'Falling': (falling, 32, False, {}), 'Rising': (rising, 40, False, {})}


# birds that fly ---------------------------------------------------------------------------------

class Wing:
    """A wing that folds. Draw it spread and flat: points are (out, back, up) in metres from the shoulder joint; the rest pose lies folded on the flank.
    Wing carries the arm, Wing2 turns at the wrist, Wing3 at the knuckle. Feathers that share Wing2 and Wing3 close like a fan."""
    def __init__(self, shoulder, wrist, knuckle, axis, lay, turns):
        """wrist, knuckle: (out, back). axis: how steep the back stands at rest. lay: slope, inward turn and lean of the folded wing.
        turns: how far arm, hand and tip turn back in their own plane when they fold."""
        S = np.array(shoulder, float); self.body = rx(-axis); self.spread = self.body @ np.array([[1., 0, 0], [0, 0, 1], [0, -1, 0]])
        a, i, l = np.radians(lay); b = np.array([-sin(i) * cos(a), -sin(a), -cos(i) * cos(a)]); d = np.array([sin(l), -cos(l), 0]); d -= b * (d @ b); d /= np.linalg.norm(d)
        self.base = [np.stack([d, b, np.cross(d, b)], 1) @ rz(q) for q in turns]; self.gap = turns[1] - turns[0], turns[2] - turns[1]
        w, k = np.array([*wrist, 0.]), np.array([*knuckle, 0.]); at = S + self.base[0] @ w
        self.at = {'Wing.L': S, 'Wing2.L': at, 'Wing3.L': at + self.base[1] @ (k - w)}; self.flat = {'Wing.L': 0 * w, 'Wing2.L': w, 'Wing3.L': k}

    def joints(self):
        up = {'Wing': 'Chest', 'Wing2': 'Wing', 'Wing3': 'Wing2'}
        return {n + s: (up[n] + s if n != 'Wing' else 'Chest', tuple(self.at[n + '.L'] * [m, 1, 1])) for s, m in (('.L', 1), ('.R', -1)) for n in up}

    def rest(self, points, weights):
        """Places in the rest pose of flat points that ride on the joints in weights (one dict, or one per point)."""
        out = []; S = self.at['Wing.L']
        for i, q in enumerate(np.atleast_2d(np.array(points, float))):
            M, c = np.zeros((3, 3)), np.zeros(3)
            for bone, x in (weights[i] if isinstance(weights, list) else weights).items():
                if bone not in self.at: M += x * np.eye(3); continue
                A = self.spread @ self.base[('Wing.L', 'Wing2.L', 'Wing3.L').index(bone)].T; M += x * A; c += x * (S + self.spread @ self.flat[bone] - A @ self.at[bone])
            out.append(np.linalg.solve(M, S + self.spread @ q - c))
        return np.array(out)

    def open(self, p, o, flap=0., sweep=0., hand=0., back=0., twist=0., tip=0., close=0., roll=0., only='LR'):
        """o: 0 folded to 1 spread, the arm goes first. flap lifts the wing, sweep brings it forward, twist lowers its front edge; hand and tip lift the outer parts,
        back swings the hand back, close shuts the fan, roll twists the hand."""
        arm, far = smooth(o * 1.12), smooth((o - .10) / .90)
        F = lambda b, m: b @ m @ b.T
        R = [F(self.body, rz(flap) @ ry(-sweep) @ rx(twist)) @ between(np.eye(3), self.spread @ self.base[0].T, arm),
             F(self.base[0], ry(-hand) @ rx(roll) @ rz(back - self.gap[0] * far)), F(self.base[1], ry(-tip) @ rz(close - self.gap[1] * far))]
        for s in only:
            for n, m in zip(('Wing', 'Wing2', 'Wing3'), R): a, b, c = angles(m); p.turns[f'{n}.{s}'] = (a, b, c) if s == 'L' else (a, -b, -c)


class Plumage(Model):
    """Parts in hidden keep their full color: the rest pose covers them, flight shows them."""
    hidden = ()

    def join(self, names, **k):
        out = super().join(names, **k)
        for n in self.hidden: out[n]['c'] = np.concatenate([q['c'] for q in self.parts[n]])
        return out


def quill(m, part, place, root, tip, wide, layer, weights, paint, thick=.0010, at=.62, narrow=.55, mirror=True):
    """One flat feather with a ridge, from root to tip in a plane; place puts its flat points into the rest pose."""
    a, b = np.array(root, float), np.array(tip, float); d = (b - a) / np.linalg.norm(b - a); n = np.array([-d[1], d[0]]) * wide / 2
    row = lambda c, k: place([(*(c - n * k), layer), (*c, layer + thick), (*(c + n * k), layer)], weights)
    m.shell(part, [row(a, narrow), row(a + (b - a) * at, 1.), place([(*b, layer)], weights)], weights, paint, mirror=mirror)


@dataclass
class Flyer(Style):
    wing: Wing = None
    axis: float = 26                           # pitch that brings the back level
    rump: float = 23                           # slope of the tail at rest
    walk: tuple = (.77, 20, .60, .11)
    still: float = .35
    hop: tuple = (2.40, 18, 1/3, .15)          # stride and frames of two hops, share of a hop on the ground, height of a hop
    bill: tuple = (-.0165, .1205)              # tip of the bill from the head joint, up and ahead, metres
    beat: tuple = (10, 4, 40, 7)               # frames of a beat, beats a round, degrees the arm swings each way, its middle
    speed: float = 9.                          # metres a second in the air
    rise: float = 1.2                          # metres that TakeOff climbs
    ahead: tuple = (-.35, .17)                 # where the head goes in flight, up and forward
    legs: tuple = ((8, 0, 0), 64, 6, 62)       # drawn up under the tail
    fan: float = 28                            # how far the tail opens
    low: float = -.285                         # how far the hips sink when it lies on its breast
    sprawl: tuple = (-18, 20, 6)               # arm, hand and tip of the wing that lies on the ground

    def wings(self, p, open_, flap=0., sweep=0., hand=0., back=0., twist=0., only='LR'): self.wing.open(p, open_, flap, sweep, hand, back, twist, only=only)


def tail(s, p, pitch=0., yaw=0., roll=0., fan=0.):
    """fan: 0 closed to 1 open."""
    p.add(Tail=(pitch, yaw, roll)); b = rx(-s.rump) if s.rump < 0 else rx(s.rump)
    for q, m in (('L', 1), ('R', -1)): p.turns['Fan.' + q] = angles(b @ ry(-m * s.fan * fan) @ b.T)


def toward(p, e, x):
    """Bring a pose to pose e by share x."""
    if x <= 0: return p
    for b in set(p.turns) | set(e.turns): p.turns[b] = angles(between(turn(*p.turns.get(b, (0, 0, 0))), turn(*e.turns.get(b, (0, 0, 0))), x))
    p.move = p.move * (1 - x) + e.move * x; return p


def off_ground(fn, s, frames):
    """[from, to] seconds without a foot on the ground."""
    T = (frames - 1) / 30; q = [i / 30 for i in range(frames) if all(fn(s, i / 30, T).limp.get(k, (0,))[0] > 0 or fn(s, i / 30, T).feet.get(k, {}).get('y') for k in 'LR')]
    return [round(q[0], 3), round(q[-1], 3)]


def strokes(s, p, v, amp=1., o=1., mid=0., sweep=0., twist=0.):
    """One beat of both wings, v from 0 at the top. On the way down the wing is spread and the tips bend up, on the way up the hand folds and hangs."""
    w = tau * v; v %= 1; a, m = s.beat[2:]; down, up = bump(v, -.04, .54), bump(v, .44, 1.)
    s.wing.open(p, o - .06 * up, m + mid + a * amp * cos(w), 3 + sweep - 8 * cos(w), hand=amp * (12 * down - 30 * up), back=26 * amp * up, twist=twist + 7 * down - 13 * up, tip=amp * (13 * down - 12 * up), close=20 * amp * up, roll=8 * down - 14 * up)


def level(s, p, pitch=0., share=1.):
    """Back level, neck stretched, legs drawn up."""
    p.add(Hips=(s.axis + pitch, 0))
    for leg in 'LR': p.limp[leg] = (share, list(s.legs))


def flying(s, t, T):
    p = Pose(); u = t / T; h = s.size; w = tau * u; v = u * s.beat[1] % 1; q = tau * v; a = 1 + .07 * sin(w)
    p.move += [0, -.050 * h * sin(q) * a, .015 * h * sin(q)]; level(s, p, 1.6 * cos(q - .5)); p.add(Hips=(0, 0, 3.5 * sin(w)), Chest=(-1.6 * cos(q - .5), 0))
    tail(s, p, -4 + 3.5 * sin(q), -4 * sin(w), -7 * sin(w), .30 + .08 * sin(w)); neck(s, p, s.ahead[0], s.ahead[1], 2 - 4 * bump(u, .55, .85), 14 * bump(u, .10, .42) - 10 * bump(u, .55, .85))
    strokes(s, p, v, a); return p


def gliding(s, t, T):
    p = Pose(); u = t / T; h = s.size; w = tau * u; q = sin(tau * 3 * u) * .6 + .4 * sin(tau * 7 * u)
    p.move += [0, .014 * h * sin(tau * 2 * u), 0]; level(s, p, -1.5); p.add(Hips=(0, 3 * sin(w), 6 * sin(w)))
    tail(s, p, -3 + 1.5 * q, -5 * sin(w + .4) + 5 * sin(.4), -10 * sin(w), .62 + .12 * sin(2 * w)); look = K(u, (0, 0), (.12, 0), (.20, 1), (.40, 1), (.50, -1), (.74, -1), (.84, 0), (1, 0))
    neck(s, p, s.ahead[0] + .01, s.ahead[1], 4 + 7 * abs(look), 24 * look, 6 * look)
    s.wing.open(p, 1., 5 + .9 * q, 5, hand=5 - .8 * q, twist=1, tip=10 + 1.6 * q, back=3 * sin(w) ** 2); return p


def taking_off(s, t, T):
    """Crouches, throws the wings up, jumps, climbs with three deep beats and levels out into the first pose of Flying."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); go = T - 3 * s.beat[0] * 1.0 / 30; on = k((0, 0), (go + .02, 0), (go + .15, 1), (T, 1)); e = flying(s, 0, 1.)
    p.move += [0, h * k((0, 0), (go - .10, -.17), (go + .04, .05), (go + .12, .27)) if t < go + .12 else h * .27 + (s.rise - h * .27) * smooth((t - go - .12) / (T - go - .12)) ** .85, h * k((0, 0), (go - .10, -.03), (go + .10, .16), (T, 0))]
    p.add(Hips=(k((0, 0), (go - .10, 16), (go + .10, -20), (go + .45, -10), (T, s.axis)), 0)); v = (t - go) * 30 / s.beat[0]
    neck(s, p, k((0, 0), (go - .10, .02), (go + .10, .10), (T, s.ahead[0])), k((0, 0), (go - .10, .10), (go + .15, .22), (T, s.ahead[1])), k((0, 0), (go - .10, -10), (go + .15, -14), (T, 2)))
    if t < go: s.wing.open(p, k((0, 0), (.06, 0), (go, 1)), k((0, 0), (.06, 0), (go, s.beat[3] + s.beat[2] * 1.25)), k((0, 0), (go, -5)), back=16 * bump(t, .06, go))
    else: strokes(s, p, v, k((go, 1.25), (T, 1)), sweep=k((go, 0), (go + .15, 8), (T, 0)), twist=k((go, 0), (go + .2, -14), (T, 0)))
    tail(s, p, k((0, 0), (go - .08, 4), (go + .08, 17), (go + .42, -20), (T, -4)), 0, 0, k((0, 0), (go, .5), (go + .2, 1), (T, .30)))
    if on > 0:
        for leg in 'LR': p.limp[leg] = (on, limbs([(4, 0, 0), 14, -10, 40], s.legs, k((go, 0), (go + .55, 1))))
    x = smooth((t - T + .2) / .2); e.move[1] += s.rise; return toward(p, e, x)


def landing(s, t, T):
    """Swings the body up, brakes with wings and tail spread, legs ahead; both feet take the weight, then the wings fold."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); down = T - .52; e = flying(s, 0, 1.); fall = max(0., min(1, t / down))
    p.move += [0, s.rise * (1 - smooth(fall ** .80)) + h * k((down - .02, 0), (down + .10, -.17), (down + .30, .012), (T, 0)), h * k((0, 0), (down * .5, -.10), (down, -.12), (down + .12, .05), (down + .34, -.005), (T, 0))]
    p.add(Hips=(k((0, s.axis), (down * .55, -26), (down - .08, -23), (down + .12, 13), (down + .34, -2), (T, 0)), 0))
    neck(s, p, k((0, s.ahead[0]), (down * .5, .04), (down, .06), (down + .12, -.10), (down + .32, .01), (T, 0)), k((0, s.ahead[1]), (down * .5, .10), (down, .06), (down + .12, .08), (T, 0)), k((0, 2), (down * .5, 14), (down, 10), (down + .14, 2), (T, 0)))
    v = (t - .20) / .22; flaps = bump(t, .16, down + .04)
    s.wing.open(p, k((0, 1), (down, 1), (down + .14, .80), (T - .06, 0)), k((0, sum(s.beat[2:])), (.20, 24), (down, 30), (down + .14, 34), (T - .12, 4), (T, 0)) + 24 * flaps * cos(tau * v), k((0, -5), (.25, 14), (down, 16), (down + .2, 0), (T, 0)), hand=9 * flaps * sin(tau * v), tip=k((0, 0), (.3, 12), (down, 10), (down + .2, 0)), twist=k((0, 0), (.3, -16), (down, -20), (down + .2, 0), (T, 0)), back=14 * k((down, 0), (down + .2, 1), (T, 0)))
    tail(s, p, k((0, -4), (down * .42, -30), (down - .34, -18), (down - .12, 22), (down + .14, 8), (down + .36, 0), (T, 0)), 0, 0, k((0, .30), (down * .4, 1), (down, 1), (down + .30, .1), (T, 0)))
    on = 1 - smooth((t - down + .10) / .10)
    if on > 0:
        for leg in 'LR': p.limp[leg] = (on, limbs(s.legs, [(-44, 0, 0), 16, 10, -20], k((.05, 0), (down - .1, 1))))
    e.move[1] += s.rise; return toward(p, e, 1 - smooth(t / .24))


SNATCH = .62


def snatching(s, t, T):
    """Cocks its head at the thing, ducks and takes it with one grab, comes up with it held high."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); e = SNATCH; down = k((0, 0), (.34, .10), (e, 1), (e + .10, .96), (e + .36, 0), (T, 0)); eye = k((0, 0), (.10, 1), (.32, 1), (.44, 0))
    p.move += [0, h * (-.13 * down - .03 * eye), h * k((0, 0), (.34, -.05), (e, .04), (e + .36, -.04), (T, 0))]
    p.add(Hips=(46 * down + 4 * eye - 7 * bump(t, e + .22, T), 0), Tail=(-10 * down + 8 * bump(t, e + .10, e + .5), 0), Jaw=(k((0, 0), (e - .16, 0), (e - .05, 24), (e, 9), (T - .22, 9), (T, 0)), 0))
    pick(s, p, k((0, 0), (.40, 0), (e, 1), (e + .08, 1), (e + .32, 0), (T, 0)), .012, .56, 54, (k((0, 0), (.32, .03), (e, 0), (e + .34, .07), (T - .2, .05), (T, 0)), k((0, 0), (.32, -.05), (e, .05), (e + .34, .02), (T, 0)), k((0, 0), (.30, 8), (e, 20), (e + .34, -12), (T - .2, -10), (T, 0)), 34 * eye, 24 * eye))
    s.wing.open(p, k((0, 0), (.32, .05), (e, .22), (e + .34, .05), (T, 0)), k((0, 0), (e, 10), (e + .3, 0)))
    p.feet = {'L': dict(z=.10 * h * k((.30, 0), (.46, 1), (T - .28, 1), (T - .10, 0)), y=h * (.07 * bump(t, .30, .46) + .05 * bump(t, T - .28, T - .10)), pitch=24 * bump(t, .30, .46))}
    return p


def bill(s, high, far, pitch=0., yaw=0., roll=0.):
    """Where the head must be, for neck(), so that the tip of the bill comes to this height and this far ahead of the middle, in shares."""
    tip = turn(pitch, yaw, roll) @ np.array([0, *s.bill]); at = s.rig.at['Head']
    return high - (tip[1] + at[1]) / s.size, far - (tip[2] + at[2]) / s.size


def pick(s, p, down, high, far, pitch, free=(0, 0, 0, 0, 0)):
    """Mix a head that is held free (up, ahead, pitch, yaw, roll) with one whose bill touches a point; down: 0 to 1."""
    y, z, a, yaw, roll = free; a += (pitch - a) * down; yaw, roll = yaw * (1 - down), roll * (1 - down); u, v = bill(s, high, far, a, yaw, roll)
    neck(s, p, y + (u - y) * down, z + (v - z) * down, a, yaw, roll)


def glances(u, quick, *looks):
    """The eye of a bird rests on one thing, then jumps to the next. looks: (when, (up, ahead, pitch, yaw, roll)), first from the rest pose."""
    q = np.zeros(5)
    for at, v in looks: q = q + (np.array(v) - q) * smooth((u - at) / quick)
    return q


def perching(s, t, T):
    """Watches: the head jumps from look to look and is cocked, the weight goes from leg to leg, once it shakes its wings into place."""
    p = Pose(); u = t / T; h = s.size; b = sin(tau * 3 * u); way = K(u, (0, 0), (.18, 1), (.40, 1), (.52, -1), (.82, -1), (1, 0)); q = bump(u, .46, .508) + .8 * bump(u, .50, .552)
    p.move += [.018 * h * way, h * (.003 * b - .012 * q), 0]
    p.add(Hips=(-.5 * b + 2 * q, 0, -1.6 * way), Chest=(.8 * b - 3 * q, 0)); tail(s, p, .8 * b - 4 * q - 6 * bump(u, .70, .76), 5 * bump(u, .20, .29), 0, .35 * q)
    neck(s, p, *glances(u, .11 / T, (.09, (-.04, .03, 12, 32, 22)), (.30, (.035, -.01, -5, 8, -5)), (.44, (0, 0, 3, -46, 0)), (.62, (-.05, .03, 13, -32, -22)), (.80, (.02, 0, -2, -6, 4)), (.92, (0, 0, 0, 0, 0))))
    s.wing.open(p, .13 * q, 6 * q); return p


def feeding(s, t, T):
    """Holds its food with one foot, stabs, pulls with the whole body until a piece comes off, throws the head back to gulp, looks round."""
    p = Pose(); h = s.size; k = lambda *a: K(t, (0, 0), *a, (T, 0)); down = k((.20, 0), (.46, 1), (1.26, 1), (1.46, .35), (1.70, 1), (2.02, 1), (2.32, 0))
    tug = .6 * bump(t, .56, .82) + .8 * bump(t, .80, 1.06) + k((1.02, 0), (1.24, 1), (1.42, 0)); stab = bump(t, .38, .54) + bump(t, 1.62, 1.80) + bump(t, 1.84, 2.02); gulp = bump(t, 2.36, 2.66) + bump(t, 2.70, 3.0)
    p.move += [0, h * (-.19 * down + .035 * tug - .02 * gulp), h * (.01 * down - .10 * tug)]
    p.add(Hips=(39 * down - 9 * tug + 3 * stab - 5 * gulp, 0), Chest=(5 * down - 4 * tug, 0), Jaw=(12 * bump(t, .32, .52) + 7 * k((.50, 0), (.56, 1), (1.42, 1), (1.5, 0)) + 13 * bump(t, 1.60, 1.76) + 13 * bump(t, 1.82, 1.98) + 17 * gulp, 0)); tail(s, p, -3 * down + 5 * tug + 3 * gulp)
    q = glances(t, .12, (.0, (0, .03, 8, 24, 20)), (.20, (0, 0, 0, 0, 0)), (3.10, (.03, 0, -4, -42, 0)), (3.68, (0, 0, 0, 0, 0))); q += np.array([.06, -.07, -44, 0, 0]) * gulp
    pick(s, p, down, .004 + .085 * tug + .05 * bump(t, 1.72, 1.92), .55 - .10 * tug, 60 - 14 * tug, q); s.wing.open(p, .10 * tug + .05 * down, 8 * tug)
    p.feet = {'L': dict(z=.15 * h), 'R': dict(z=-.05 * h)}
    return p


def strutting(s, t, T):
    """Walks stiff and slow: the body swings over each foot, the head nods once a step."""
    p = Pose(); u = t / T; h = s.size; stride, n, duty, lift = s.walk; w = tau * u; mid = duty / 2; c = cos(w - tau * mid)
    p.move += [.050 * h * c, h * (-.036 + .012 * cos(2 * (w - tau * mid))), .010 * h * sin(2 * w)]
    p.add(Hips=(1 + 1.2 * cos(2 * w), -7 * cos(w), -4 * c), Chest=(-1.2 * cos(2 * w), 5 * cos(w), 1.5 * c)); tail(s, p, -2 * cos(2 * w - .8), 6 * cos(w), 2 * c)
    step = stride / 2; e = (2 * u - .08) % 1; way = step * s.still; z = way / 2 - step * e if e < s.still else way / 2 - step * s.still + way * smooth((e - s.still) / (1 - s.still))
    neck(s, p, -.012 - .020 * bump(e, s.still, 1), z, 3 + 5 * bump(e, s.still, 1), -1.5 * cos(w), -1.2 * c)
    for leg, off, m in (('L', 0, 1), ('R', .5, -1)):
        ph = (u - off) % 1; f = drop(feet_cycle(ph, stride * h, duty, lift * h, heel=42, back=72, reach=.02 * h, land=3), ph, duty, n, .035 * h); q = f.pop('swing'); f['fold'] = -14 * q; f['x'] = -m * .035 * h; p.feet[leg] = f
    return p


def hopping(s, t, T):
    """Two hops a round with both feet, the left one lands a frame earlier; the wings open a little with each push."""
    p = Pose(); h = s.size; stride, n, duty, high = s.hop; v = 2 * t / T % 1; one = n / 2; air = (v - duty) / (1 - duty); push = bump((v + .5) % 1, .5 + duty - .28, .5 + duty + .34)
    up = 4 * high * air * (1 - air) if air > 0 else -4 * high * duty / (pi * (1 - duty)) * sin(pi * v / duty)
    p.move += [0, h * (up - .035), .012 * h * sin(tau * (v - .2))]
    p.add(Hips=(9 - 6 * cos(tau * (v - .52)), 0), Chest=(-2, 0)); tail(s, p, -3 - 5 * cos(tau * (v - .15)), 0, 0, .12 + .2 * push); neck(s, p, .72 * up - .05, .10 + .012 * cos(tau * (v - .4)), 5 - 3 * cos(tau * (v - .5)))
    s.wing.open(p, .10 + .12 * push, 5 + 10 * push)
    for leg, lag, m in (('L', 0, 1), ('R', 1 / one, -1)):
        ph = (v - lag) % 1; f = drop(feet_cycle(ph, stride / 2 * h, duty, (high + .05) * h, heel=46, back=70, reach=(.03 - .02 * m) * h, land=0), ph, duty, one, .05 * h); q = f.pop('swing'); f['fold'] = -10 * q; f['x'] = -m * .012 * h; p.feet[leg] = f
    return p


def springing(s, t, T):
    """Jumps up with one deep beat, spreads wings and tail to brake, folds them as it stands."""
    p = Pose(); h = s.size; k = lambda *a: K(t, (0, 0), *a, (T, 0)); a, b = .25, .68; up = k((.17, -.20), (.27, .10), (.46, .72), (.66, .04), (.76, -.17), (.90, .010))
    p.move += [0, h * up, h * k((.17, -.04), (.40, .08), (.66, .02), (.76, .03))]
    p.add(Hips=(k((.16, 14), (.29, -18), (.46, 5), (.64, -14), (.77, 11), (.90, -2)), 0)); tail(s, p, k((.16, -6), (.30, 12), (.46, -8), (.64, 13), (.78, 4)), 0, 0, k((.12, 0), (.26, .8), (.66, 1), (.92, 0)))
    neck(s, p, up + k((.17, .05), (.30, .02), (.5, -.03), (.76, .04), (.9, 0)), k((.17, .10), (.32, .12), (.5, .13), (.68, .03), (.78, .09), (.92, 0)), k((.17, -8), (.30, -12), (.5, 4), (.66, 10), (.80, 2)))
    s.wing.open(p, k((.07, 0), (.24, 1), (.74, .95), (.96, 0)), k((.07, 0), (.24, 60), (.42, -26), (.56, 26), (.70, 30), (.82, 20), (.95, 0)), k((.10, 0), (.25, -6), (.42, 14), (.62, 10), (.86, 0)), hand=16 * bump(t, .24, .46) - 14 * bump(t, .42, .60), tip=12 * bump(t, .24, .48) + 8 * bump(t, .54, .80), twist=k((.24, 0), (.36, 8), (.62, -18), (.82, 0)), back=18 * bump(t, .42, .58) + 14 * bump(t, .74, .96))
    for leg, o in (('L', 0), ('R', .012)):
        on = k((a + o, 0), (a + o + .10, 1), (b + o - .13, 1), (b + o, 0)); p.limp[leg] = (on, list(TUCK[leg]))
        p.feet[leg] = dict(y=h * .60 * k((a + o, 0), (.46, 1), (b + o, 0)), pitch=k((.15, 0), (a + o, 36), (a + o + .09, 62), (b + o - .08, 8), (b + o, 0)))
    return p


PECK = .467


def hammering(s, t, T):
    """Draws up and back with half spread wings, then drives the bill forward with the whole body."""
    p = Pose(); h = s.size; k = lambda *a: K(t, (0, 0), *a, (T, 0)); e = PECK
    p.move += [0, h * k((.34, .02), (e, -.11), (.57, -.10), (.82, -.005)), h * k((.35, -.14), (e, .20), (.57, .16), (.84, 0))]
    p.add(Hips=(k((.34, -19), (e, 31), (.57, 25), (.82, -3)), 0), Chest=(k((.34, -3), (e, 5), (.6, 2)), 0), Jaw=(k((.30, 4), (e - .06, 20), (e + .01, 2), (.60, 9), (.72, 0)), 0)); tail(s, p, k((.20, 22), (.34, 27), (e, -8), (.60, -4), (.82, 4)), 0, 0, k((.30, .9), (e, .7), (.62, .3), (.84, 0)))
    pick(s, p, k((.36, 0), (e, 1), (.55, .9), (.76, 0)), .30, .97, 24, (k((.34, .10), (e, .02), (.8, .02)), k((.34, -.17), (e, .1), (.8, .02)), k((.33, -16), (e, 10), (.8, 3)), 0, 0))
    s.wing.open(p, k((.31, .60), (e, .55), (.62, .22), (.90, 0)), k((.31, 26), (e, 14), (.62, 12), (.88, 0)), k((.31, -6), (e, 4), (.8, 0)), hand=k((.31, 8), (e, -4), (.7, 0)), back=10 * bump(t, .5, .9), twist=k((.24, 30), (.36, 26), (e, -4), (.8, 0)))
    q, r = bump(t, .30, e), bump(t, .68, .88); p.feet = {'L': dict(z=.18 * h * k((.30, 0), (e, 1), (.68, 1), (.88, 0)), y=h * (.10 * q + .06 * r), pitch=30 * q + 22 * r), 'R': dict(pitch=k((.34, 0), (e, 24), (.60, 16), (.78, 0)))}
    return p


def mantling(s, t, T):
    """Makes itself large: wings raised and spread, tail open, head low and ahead, bill open."""
    p = Pose(); u = t / T; h = s.size; b = sin(tau * u); q = sin(tau * 7 * u)
    p.move += [0, h * (-.085 + .006 * b), h * (-.03 + .003 * b)]
    p.add(Hips=(9 + .8 * b, 0), Chest=(2, 0), Jaw=(15 + 3 * b, 0)); tail(s, p, 6 + 1.2 * q, 0, 0, .85); neck(s, p, -.17 + .008 * b, .13 + .004 * b, 8 - 2 * b)
    s.wing.open(p, .96, 13 + 3 * b + .8 * q, 15, hand=6 + 2 * sin(tau * u - .7) + q, twist=-20, tip=9 + 2 * q)
    p.feet = {'L': dict(x=.05 * h, z=.05 * h), 'R': dict(x=-.05 * h, z=-.04 * h)}
    return p


def flinching(s, t, T):
    p = Pose(); h = s.size; k = lambda *a: K(t / T, (0, 0), *a, (1, 0)); q = bump(t / T, .06, .55)
    p.move += [h * k((.24, -.05), (.6, .01)), h * k((.24, -.12), (.52, -.03)), h * k((.24, -.10), (.66, -.01))]
    p.add(Hips=(k((.24, -9), (.6, 4)), k((.24, -9)), k((.24, 11), (.6, -3))), Jaw=(k((.18, 26), (.6, 5)), 0)); tail(s, p, k((.25, 16), (.6, -5)), 0, 0, k((.22, .9), (.8, 0)))
    neck(s, p, k((.22, -.11), (.5, -.03)), k((.22, -.12), (.5, .05)), k((.22, -20), (.5, 9)), k((.26, -32), (.7, 6)), k((.24, 18), (.6, -4)))
    s.wing.open(p, k((.22, .80), (.46, .62), (.92, 0)), k((.20, 50), (.44, 12), (.60, 26), (.9, 0)), 0, hand=k((.26, -12), (.5, 14), (.9, 0)), twist=k((.10, 24), (.3, -8), (.55, 12), (.9, 0)), back=12 * bump(t / T, .4, .95))
    p.feet['R'] = dict(y=.10 * h * q, pitch=42 * q); return p


TRAIL = {'L': [(20, 0, -8), 62, -4, 58], 'R': [(-4, 0, 10), 66, 14, 66]}      # legs of a bird that lies on its breast


def heap(s):
    """Lies on its breast, one wing out on the ground, the other half open, the head on its cheek."""
    p = Pose(); h = s.size; p.move += [.02 * h, s.low * h, .05 * h]; p.add(Hips=(s.axis - 5, 10, 15), Jaw=(9, 0)); tail(s, p, -5, 7, -8, .30)
    neck(s, p, .10 - s.rig.at['Head'][1] / h, .30, 14, 26, 58); a = s.sprawl; s.wing.open(p, .92, a[0], -14, hand=a[1], back=16, twist=4, tip=a[2], only='R'); s.wing.open(p, .24, 6, 0, back=6, twist=6, only='L'); return p


def dropping(s, t, T):
    """The wings burst open, the legs give way, it drops on its breast; one wing slides out, twitches and lies still."""
    p = Pose(); h = s.size; k = lambda *a: K(t, (0, 0), *a); p.floor = 1.; kick = bump(t, .80, 1.06)
    p.move += [0, h * k((.12, .02), (.30, -.17), (.46, s.low), (T, s.low)), h * k((.14, -.06), (.36, .03), (T, .05))]
    p.add(Hips=(k((.14, -13), (.32, 9), (.48, s.axis), (T, s.axis - 5)), k((.3, 5), (T, 10)), k((.18, -7), (.38, 6), (.56, 19), (T, 15))), Jaw=(k((.13, 24), (.5, 7), (T, 9)), 0)); tail(s, p, k((.14, 15), (.40, 4), (T, -5)), 0, 0, k((.14, .9), (.6, .5), (T, .3)))
    neck(s, p, k((.13, -.02), (.36, -.24), (T, -.7)), k((.13, -.15), (.36, .10), (T, .30)), k((.13, -26), (.36, 4), (T, 14)), k((.2, 14), (T, 26)), k((.14, -10), (.4, 20), (T, 58)))
    s.wing.open(p, k((.15, .85), (.40, .80), (T, .9)), k((.15, 46), (.36, 24), (.52, 30), (T, 0)), hand=k((.15, -8), (.34, 14), (T, 6)), twist=k((.10, 20), (.3, 0)))
    toward(p, heap(s), k((.34, 0), (.66, 1), (T, 1))); q = 12 * bump(t, .54, .74) + 9 * kick
    if q > 0: p.turns['Wing2.R'] = tuple(x + y for x, y in zip(p.turns['Wing2.R'], (0, q, 0)))
    slip = k((.42, 0), (.80, 1), (T, 1)); folded = under(s, p) if 0 < slip < 1 else TUCK
    if slip > 0:
        for leg in 'LR':
            a = limbs(folded[leg], TRAIL[leg], slip); a[0] = (*a[0][:2], a[0][2] + (62 if leg == 'L' else -62) * bump(t, .42, .90)); a[1] = (a[1][0] + 16 * kick * (leg == 'R'), 0, 0); p.limp[leg] = (1., a)
    return p


def righting(s, t, T):
    """The head comes up, both wings press against the ground, the legs find their place, it stands, shakes itself and folds the wings."""
    p = Pose(); h = s.size; k = lambda a, *b: K(t, (0, a), *b, (T, 0)); p.floor = 1.; low = s.low; press = bump(t, .22, .46) + bump(t, .44, .70); shake = sin(tau * 9 * t) * bump(t, .98, 1.34)
    p.move += [0, h * k(low, (.30, low + .02), (.52, low + .05), (.78, -.10), (1.0, .006)), h * k(.05, (.40, .02), (.72, .03), (.95, -.005))]
    p.add(Hips=(k(s.axis - 5, (.30, 4), (.52, 8), (.76, 15), (1.0, -3)), k(10, (.45, 0)), k(15, (.34, -5), (.52, 3), (.70, 0)) + 5 * shake), Jaw=(k(9, (.22, 16), (.5, 3)), 0)); tail(s, p, k(-5, (.40, 10), (.76, -4), (1.0, 4)), 6 * shake, 0, k(.3, (.45, .8), (.8, .2)))
    neck(s, p, k(-.6, (.34, -.34), (.56, -.22), (.78, -.05), (1.0, .01)), k(.24, (.34, .08), (.60, .14), (.80, .10), (1.0, 0)), k(12, (.34, -10), (.60, 4), (.8, 0)), k(0, (.34, -14), (.5, 8), (.7, 0)), 24 * shake)
    s.wing.open(p, k(.5, (.30, .72), (.56, .62), (.84, .16), (1.16, .16), (T - .12, 0)), 16 * bump(t, .02, .34) + 20 * bump(t, .36, .54) - 7 * press + 8 * bump(t, .9, 1.4), 0, hand=9 * press, twist=k(8, (.4, 12), (.8, 4)), back=k(6, (.5, 10), (.9, 0)))
    toward(p, heap(s), 1 - smooth((t - .04) / .32))
    for leg in 'LR':
        a = limbs(TRAIL[leg], TUCK[leg], k(0, (.04, 0), (.40, 1), (T - .01, 1))); a[0] = (*a[0][:2], a[0][2] + (62 if leg == 'L' else -62) * bump(t, .0, .50)); p.limp[leg] = (k(1, (.36, 1), (.58 if leg == 'L' else .66, 0)), a)
    return p


def flyers(s):
    n = s.beat[0] * s.beat[1]; far = lambda frames: dict(stride=round(s.speed * frames / 30, 4), speed=s.speed); up = 3 * s.beat[0] + 13
    go = lambda q: dict(stride=round(q[0] * s.size, 4), speed=round(q[0] * s.size * 30 / q[1], 3))
    return clips(s) | {'Standing': (perching, 151, True, {}), 'Eating': (feeding, 121, True, {}), 'Walking': (strutting, s.walk[1] + 1, True, go(s.walk)), 'Running': (hopping, s.hop[1] + 1, True, go(s.hop)), 'Leaping': (springing, 31, False, dict(air=off_ground(springing, s, 31))),
                       'Striking': (hammering, 31, False, dict(hits=[PECK], by='Mouth')), 'Casting': (mantling, 61, True, {}), 'Hurt': (flinching, 16, False, {}), 'Falling': (dropping, 39, False, {}), 'Rising': (righting, 49, False, {}), 'TakeOff': (taking_off, up, False, dict(rise=s.rise, air=off_ground(taking_off, s, up))), 'Flying': (flying, n + 1, True, far(n)), 'Gliding': (gliding, 121, True, far(120)),
                       'Landing': (landing, 43, False, dict(rise=s.rise, air=off_ground(landing, s, 43))), 'Snatch': (snatching, 43, False, dict(hits=[SNATCH], by='Mouth'))}
