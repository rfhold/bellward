"""Everything birds share: legs, wings, a neck that carries the head to a point, and the ten clips. Lengths in clips are shares of the height."""
from dataclasses import dataclass
from math import acos, asin, atan2, cos, degrees, pi, sin, tau

import numpy as np

from motion import K, bump, feet_cycle, smooth
from rig import Leg, Pose, Rig, between, ry, rx, rz, turn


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


def angles(m):
    return degrees(asin(max(-1, min(1, -m[1, 2])))), degrees(atan2(m[0, 2], m[2, 2])), degrees(atan2(m[1, 0], m[1, 1]))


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
    wings(p, .05 * bump(u, .44, .58), 0)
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
    wings(p, .80, 16 + 38 * cos(two + .9), 14 + 10 * cos(two - .4), -16 * cos(two - .3), 24)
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
    wings(p, k((.10, 0), (.21, .95), (.76, .92), (.95, 0)), 12 * k((.1, 0), (.25, 1), (.8, 1), (.95, 0)) - beat, 8 * k((.1, 0), (.25, 1), (.8, 1), (.95, 0)), beat * .4, 10 * k((.1, 0), (.25, 1), (.8, 1), (.95, 0)))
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
    wings(p, k((0, 0), (.28, .30), (.44, .55), (.60, .35), (.9, 0)), k((0, 0), (.28, 10), (.44, 34), (.6, 10), (.9, 0)), 0, 0, 10)
    p.add(Jaw=(k((0, 0), (.32, 20), (.42, 14), (.46, 0), (1, 0)), 0))
    a = bump(t / T, .20, .43); b = bump(t / T, .68, .90); z = k((0, 0), (.22, 0), (.42, 1), (.70, 1), (.88, 0), (1, 0))
    p.feet = {'L': dict(z=.17 * h * z, y=h * (.10 * a + .06 * b), pitch=30 * a + 22 * b), 'R': dict(pitch=k((0, 0), (.32, 0), (.44, 20), (.6, 12), (.75, 0), (1, 0)))}
    return p


def casting(s, t, T):
    p = Pose(); u = t / T; h = s.size; b = sin(tau * u); q = sin(tau * 6 * u)
    p.move += [0, h * (-.055 + .006 * b), h * (-.02 + .003 * b)]
    p.add(Hips=(-10 + .8 * b, 0), Chest=(-3, 0), Tail=(24 + 2 * q, 0))
    neck(s, p, -.010 + .008 * b, -.015, -14 - 2 * b); p.add(Jaw=(13 + 3 * b, 0))
    wings(p, 1., 26 + 5 * b + 1.2 * q, 0, 12 + 4 * sin(tau * u - .6) + 2 * q, -4, 38)
    p.feet = {'L': dict(x=.05 * h, z=.03 * h), 'R': dict(x=-.05 * h, z=-.03 * h)}
    return p


def hurt(s, t, T):
    p = Pose(); h = s.size; k = lambda *a: K(t / T, *a); x = t / T
    p.move += [h * k((0, 0), (.24, -.04), (.6, .01), (1, 0)), h * k((0, 0), (.24, -.10), (.5, -.03), (1, 0)), h * k((0, 0), (.24, -.10), (.65, -.01), (1, 0))]
    p.add(Hips=(k((0, 0), (.24, -10), (.6, 4), (1, 0)), k((0, 0), (.24, -8), (1, 0)), k((0, 0), (.24, 9), (.6, -3), (1, 0))), Tail=(k((0, 0), (.25, 22), (.6, -6), (1, 0)), 0))
    neck(s, p, k((0, 0), (.22, -.10), (.5, -.03), (1, 0)), k((0, 0), (.22, -.13), (.5, .05), (1, 0)), k((0, 0), (.22, -20), (.5, 9), (1, 0)), k((0, 0), (.26, -30), (.7, 6), (1, 0)), k((0, 0), (.24, 16), (.6, -4), (1, 0)))
    wings(p, k((0, 0), (.24, .75), (.5, .5), (.62, .55), (.95, 0)), k((0, 0), (.22, 48), (.42, -14), (.6, 24), (.9, 0)), 0, k((0, 0), (.3, -14), (.5, 14), (.9, 0)), k((0, 0), (.3, 16), (.9, 0)))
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
    wings(p, k((0, 0), (.16, .8), (.34, .55), (.52, .0), (1, 0)), k((0, 0), (.16, 40), (.30, -10), (.5, 0)), only='L')
    wings(p, k((0, 0), (.16, .8), (.40, .75), (.62, .9), (.82, .14), (1, .10)), k((0, 0), (.16, 40), (.32, 0), (.52, 44), (.80, 3), (1, 2)), 0, k((0, 0), (.5, 14), (.8, -4), (1, -4)), k((0, 0), (.6, 20), (1, 12)), only='R')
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
    wings(p, k((0, 0), (.26, .10), (.40, .60), (.52, .45), (.72, .10), (.78, .16), (.90, 0)), 14 * on * beat, 0, 0, 10 * on, only='L')
    wings(p, k((0, .10), (.14, .85), (.40, .70), (.52, .45), (.72, .10), (.78, .16), (.90, 0)), 2 * (1 - on) * (x < .1) + 34 * on * beat, 0, k((0, -4), (.1, 0)) - 12 * on * beat, k((0, 12), (.4, 14), (.6, 0)), only='R')
    share = k((0, 1), (.42, 1), (.62, 0), (1, 0))
    for leg in 'LR': p.limp[leg] = (share, limbs(SIDE[leg], TUCK[leg], k((0, 0), (.08, 0), (.34, 1), (1, 1))))
    return p


def clips(s):
    """name: (function, frames, loops, more). Frames count both ends."""
    go = lambda q: dict(stride=round(q[0] * s.size, 4), speed=round(q[0] * s.size * 30 / q[1], 3))
    return {'Standing': (standing, 121, True, {}), 'Eating': (eating, 91, True, {}), 'Walking': (walking, s.walk[1] + 1, True, go(s.walk)), 'Running': (running, s.run[1] + 1, True, go(s.run)), 'Leaping': (leaping, 27, False, {}),
            'Striking': (striking, 22, False, {}), 'Casting': (casting, 61, True, {}), 'Hurt': (hurt, 15, False, {}), 'Falling': (falling, 32, False, {}), 'Rising': (rising, 40, False, {})}
