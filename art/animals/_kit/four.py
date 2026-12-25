"""Everything animals on four hooves share: legs, hooves and the ten clips. Lengths in clips are shares of the shoulder height."""
from dataclasses import dataclass
from math import cos, pi, sin, tau

import numpy as np

from motion import K, bump, feet_cycle, smooth
from rig import Leg, Pose

FEET = ('LF', 'RF', 'LH', 'RH')


def legs(front, hind):
    """front, hind: (x, z) of the toe tips."""
    out = {}
    for t, s, m in (('L', '.L', 1), ('R', '.R', -1)):
        out[t + 'F'] = Leg(['Upper' + s, 'Fore' + s, 'Cannon' + s, 'ForeFoot' + s], (m * front[0], 0, front[1]), (-1, .12), 'Shoulder' + s)
        out[t + 'H'] = Leg(['Thigh' + s, 'Shin' + s, 'Hock' + s, 'Foot' + s], (m * hind[0], 0, hind[1]), (1, -1))
    return out


def hooves(m, front, hind, half, length, high, paint):
    """Two claws under each foot; front, hind: (x, z of the toe tip)."""
    for (x, z), bone in ((front, 'ForeFoot.L'), (hind, 'Foot.L')):
        for s in (-1, 1):
            a, b, o = x + s * half * .07, x + s * half * 1.12, s * half * .12
            low = [(a, 0, z), (b - o, 0, z - length * .18), (b, 0, z - length * .72), (a, 0, z - length)]
            top = [(a, high * .86, z - length * .52), (b - 2 * o, high * .84, z - length * .58), (b - 2 * o, high, z - length * .98), (a, high, z - length * 1.10)]
            m.shell('Hooves', [np.array(low), np.array(top)], {bone: 1}, paint, mirror=True)


@dataclass
class Style:
    size: float
    walk: tuple = (1.12, 34, .62, .11)   # stride, frames, share on the ground, lift
    run: tuple = (2.56, 16, .24, .20)
    graze: tuple = (15, 82, 46, -84)     # chest, neck, neck2, head
    ram: bool = False                    # butts with the forehead instead of tossing antlers
    dead: tuple = ((0, 8, 0), (0, 4, 0), (20, 0, 30))  # neck, neck2, head on the side
    lift: float = .24                    # height of the leap
    ear: float = 1.


def ears(p, l, r=None):
    """Turn the ears back, in degrees."""
    p.add(Ear_L=(0, l, 0), Ear_R=(0, -(l if r is None else r), 0))


def standing(s, t, T):
    p = Pose(); u = t / T; h = s.size; b = sin(tau * 2 * u)
    p.move += [K(u, (0, 0), (.3, .012), (.62, -.010), (1, 0)) * h, -.004 * h + .0035 * h * b, 0]
    p.add(Spine=(-.7 * b, 0), Chest=(.9 * b, 0), Neck=(K(u, (0, 0), (.22, -2.5), (.45, 1), (.75, 4), (1, 0)) - .8 * b, K(u, (0, 0), (.14, 0), (.26, 13), (.46, 13), (.60, -9), (.84, -9), (1, 0))),
          Neck2=(0, K(u, (0, 0), (.13, 0), (.24, 12), (.47, 12), (.60, -9), (.85, -9), (1, 0))), Head=(K(u, (0, 0), (.24, -3), (.5, 2), (.75, 3), (1, 0)), K(u, (0, 0), (.12, 0), (.22, 9), (.48, 9), (.59, -8), (.86, -8), (1, 0)), K(u, (0, 0), (.3, 3), (.7, -3), (1, 0))),
          Tail=(4 * sin(tau * u), 16 * bump(u, .52, .72) * sin(tau * 9 * u)), Hips=(0, 0, .5 * sin(tau * u)))
    ears(p, s.ear * (30 * bump(u, .30, .40) + 34 * bump(u, .43, .50) - 8 * bump(u, .6, .9)), s.ear * (-8 * bump(u, .2, .5) + 36 * bump(u, .66, .75)))
    return p


def eating(s, t, T):
    p = Pose(); u = t / T; h = s.size; c, n, n2, hd = s.graze
    tug = sum(bump(u, a, a + .13) for a in (.08, .30, .66)); side_ = 10 * sin(tau * u)
    p.move += [.008 * h * sin(tau * u), -.018 * h, .015 * h]
    p.add(Hips=(2, 0), Spine=(2, 0), Chest=(c - 4, side_ * .25), Neck=(n - 5 * tug, side_), Neck2=(n2 - 4 * tug, side_ * .5), Head=(hd + 13 * tug, 0, side_ * .5),
          Jaw=(4 + 5 * sin(tau * 10 * u) * (1 - .7 * tug), 0, 2.5 * sin(tau * 10 * u)), Tail=(0, 20 * bump(u, .45, .7) * sin(tau * 9 * u)))
    ears(p, s.ear * (12 + 26 * bump(u, .50, .58)), s.ear * (12 + 26 * bump(u, .84, .93)))
    p.feet = {'LF': dict(z=.13 * h, blade=-5), 'RF': dict(z=-.07 * h, blade=3), 'LH': dict(z=-.03 * h), 'RH': dict(z=.04 * h)}
    return p


def walking(s, t, T):
    p = Pose(); u = t / T; h = s.size; stride, _, duty, lift = s.walk; w = tau * u; mid = duty / 2
    rear, front = cos(2 * (w - tau * mid)), cos(2 * (w - tau * (mid + .25)))
    p.move += [.012 * h * cos(w - tau * mid), h * (-.041 + .010 * rear), .006 * h * sin(2 * w)]
    pitch = -.75 * (front - rear)
    p.add(Hips=(pitch, -3.2 * cos(w), 2.2 * cos(w - tau * mid)), Spine=(0, 2.6 * cos(w), -1.2 * cos(w - tau * mid)), Chest=(-.4 * pitch, 2.6 * cos(w - pi / 2), 1.8 * cos(w - tau * (mid + .25)) - 1.0 * cos(w - tau * mid)),
          Neck=(9 + 3.2 * front - pitch, -1.6 * cos(w - pi / 2)), Neck2=(4 + 1.8 * cos(2 * (w - tau * (mid + .29))), -1.2 * cos(w - pi / 2)), Head=(-8 - 3.6 * cos(2 * (w - tau * (mid + .31))), .6 * cos(w)),
          Tail=(-3, 5 * sin(w)))
    ears(p, s.ear * (6 + 4 * sin(2 * w)))
    for leg, off in (('LH', 0), ('LF', .25), ('RH', .5), ('RF', .75)):
        f = feet_cycle((u - off) % 1, stride * h, duty, lift * h, heel=24 if leg[1] == 'F' else 20, back=46 if leg[1] == 'F' else 34, reach=-.02 * h if leg[1] == 'F' else .02 * h)
        q = f.pop('swing'); f['fold'] = (52 if leg[1] == 'F' else -10) * q; f['blade'] = -f['z'] / (stride * h / 2) * 7; f['x'] = (-1 if leg[0] == 'L' else 1) * .028 * h; p.feet[leg] = f
    return p


def running(s, t, T):
    p = Pose(); u = t / T; h = s.size; stride, _, duty, lift = s.run; c = lambda at: cos(tau * (u - at))
    p.move += [0, h * (-.055 + .050 * c(.88) + .010 * cos(2 * tau * (u - .38))), 0]
    pitch = 2.5 + 5 * c(.66); arch = c(.93)
    p.add(Hips=(pitch - 9 * arch, 0, 1.5 * c(.1)), Spine=(9 * arch, 0), Chest=(7 * arch, 0, -1.5 * c(.1)), Neck=(21 - .9 * pitch - 5 * arch + 3 * c(.55), 0), Neck2=(9 - 3 * c(.72), 0), Head=(-22 - .4 * pitch - 3 * c(.6), 0), Tail=(-32 + 10 * c(.2), 0))
    ears(p, s.ear * (38 + 6 * c(.5)))
    for leg, off, reach in (('LH', 0, .05), ('RH', .10, .07), ('LF', .39, .02), ('RF', .50, .05)):
        f = feet_cycle((u - off) % 1, stride * h, duty, lift * h, heel=34, back=70, reach=reach * h)
        q = f.pop('swing'); f['fold'] = (72 if leg[1] == 'F' else -16) * q; f['blade'] = -f['z'] / (stride * h * duty / 2) * 11; f['x'] = (-1 if leg[0] == 'L' else 1) * .035 * h; p.feet[leg] = f
    return p


def leaping(s, t, T):
    p = Pose(); h = s.size; k = lambda *a: K(t / T, *a); top = s.lift
    p.move += [0, h * k((0, 0), (.19, -.13), (.36, .06), (.52, top), (.68, .04), (.79, -.10), (.92, .004), (1, 0)), h * k((0, 0), (.19, -.05), (.38, .06), (.6, .03), (.8, .03), (1, 0))]
    p.add(Hips=(k((0, 0), (.17, -2), (.35, -19), (.52, -3), (.66, 13), (.80, 3), (1, 0)), 0), Spine=(k((0, 0), (.19, 7), (.38, -5), (.55, 4), (.78, 6), (1, 0)), 0), Chest=(k((0, 0), (.19, 6), (.38, -4), (.6, 3), (.80, 4), (1, 0)), 0),
          Neck=(k((0, 0), (.17, 16), (.36, 10), (.55, 12), (.70, -9), (.82, 11), (1, 0)), 0), Neck2=(k((0, 0), (.19, 5), (.4, 6), (.7, -5), (.84, 5), (1, 0)), 0), Head=(k((0, 0), (.17, -12), (.38, -6), (.58, -14), (.70, 2), (.84, -9), (1, 0)), 0),
          Tail=(k((0, 0), (.2, 5), (.4, -48), (.65, -36), (1, 0)), 0))
    ears(p, s.ear * k((0, 0), (.15, 30), (.7, 34), (1, 0)))
    for i, leg in enumerate(FEET):
        o = .018 * (i % 2)
        if leg[1] == 'F':
            a, b = .20 + o, .68 + o
            p.feet[leg] = dict(y=h * k((0, 0), (a, 0), (.30, .30), (.42, .42), (.57, .25), (b, 0), (1, 0)), z=h * k((0, 0), (a, 0), (.38, .06), (.57, .24), (b, 0), (1, 0)), pitch=k((0, 0), (a - .04, 0), (.38, 96), (.57, 20), (b, 0), (1, 0)), fold=k((0, 0), (a, 0), (.38, 74), (.58, 8), (b, 0), (1, 0)), blade=k((0, 0), (.2, 2), (.4, -12), (.6, -10), (.8, 3), (1, 0)))
        else:
            a, b = .345 + o, .76 + o
            p.feet[leg] = dict(y=h * k((0, 0), (a, 0), (.52, .27), (.64, .27), (b, 0), (1, 0)), z=h * k((0, 0), (a, 0), (.47, -.24), (.64, .10), (b, 0), (1, 0)), pitch=k((0, 0), (.22, 0), (a, 38), (.47, 88), (.64, 40), (b, 0), (1, 0)), fold=k((0, 0), (a, 0), (.6, -14), (b, 0), (1, 0)))
    return p


def striking(s, t, T):
    p = Pose(); h = s.size; k = lambda *a: K(t / T, *a)
    if s.ram:  # rear back, then drive the forehead in
        p.move += [0, h * k((0, 0), (.30, -.05), (.44, -.045), (.60, -.03), (1, 0)), h * k((0, 0), (.30, -.17), (.44, .17), (.52, .15), (.75, .02), (1, 0))]
        p.add(Hips=(k((0, 0), (.30, -7), (.44, 5), (.6, 2), (1, 0)), 0), Spine=(k((0, 0), (.3, 5), (.44, -3), (1, 0)), 0), Chest=(k((0, 0), (.3, 4), (.44, 5), (.6, 2), (1, 0)), 0),
              Neck=(k((0, 0), (.28, 14), (.44, 54), (.52, 44), (.75, 12), (1, 0)), 0), Neck2=(k((0, 0), (.28, 18), (.44, 6), (.52, 12), (1, 0)), 0), Head=(k((0, 0), (.28, 30), (.44, 14), (.52, 22), (.78, -6), (1, 0)), 0))
    else:  # lower the antlers, thrust, hook upward
        p.move += [0, h * k((0, 0), (.28, -.07), (.42, -.065), (.62, -.050), (.78, -.025), (1, 0)), h * k((0, 0), (.28, -.10), (.42, .13), (.60, .07), (.78, .01), (1, 0))]
        p.add(Hips=(k((0, 0), (.28, -3), (.42, 6), (.64, -1), (1, 0)), 0), Spine=(k((0, 0), (.28, 5), (.42, 2), (.64, -1), (1, 0)), 0), Chest=(k((0, 0), (.28, 8), (.42, 9), (.64, -2), (1, 0)), k((0, 0), (.42, 0), (.64, 6), (1, 0))),
              Neck=(k((0, 0), (.27, 40), (.41, 62), (.64, 0), (.76, -8), (1, 0)), k((0, 0), (.42, 0), (.64, 10), (1, 0))), Neck2=(k((0, 0), (.27, 22), (.41, 14), (.66, -10), (1, 0)), 0), Head=(k((0, 0), (.26, 34), (.40, 24), (.66, -10), (.82, 3), (1, 0)), 0, k((0, 0), (.42, 0), (.64, -14), (1, 0))))
    ears(p, s.ear * k((0, 0), (.2, 44), (.6, 44), (1, 0))); p.add(Tail=(k((0, 0), (.3, 8), (.45, -30), (1, 0)), 0))
    for leg, z in (('LF', .15), ('RF', 0)):  # one foreleg steps into the blow
        p.feet[leg] = dict(z=h * z * k((0, 0), (.24, 0), (.42, 1), (.70, 1), (.88, 0), (1, 0)), y=h * (z > 0) * .11 * (bump(t / T, .24, .42) + .6 * bump(t / T, .70, .88)), fold=(z > 0) * 50 * (bump(t / T, .24, .42) + .5 * bump(t / T, .70, .88)),
                           pitch=(z > 0) * 40 * (bump(t / T, .22, .42) + .5 * bump(t / T, .70, .88)), blade=k((0, 0), (.28, -7), (.42, 6), (1, 0)))
    for leg in ('LH', 'RH'): p.feet[leg] = dict(pitch=k((0, 0), (.3, 0), (.43, 22), (.55, 18), (.75, 0), (1, 0)))
    return p


def casting(s, t, T):
    p = Pose(); u = t / T; h = s.size; b = sin(tau * u); q = sin(tau * 7 * u)
    p.move += [0, h * (-.075 + .006 * b), h * (-.03 + .004 * b)]
    p.add(Hips=(-6 + .5 * b, 0), Spine=(-1, 0), Chest=(-2 + .3 * q, 0), Neck=(-9 + 1.4 * b + .5 * q, 0), Neck2=(-4 + 1.0 * b, 0), Head=((9 if not s.ram else 4) - 1.5 * b + .5 * q, 0), Jaw=(6 + 2 * b, 0), Tail=(-26 + 3 * q, 0))
    ears(p, s.ear * (26 + 3 * q))
    for leg in FEET:
        m = 1 if leg[0] == 'L' else -1
        p.feet[leg] = dict(x=m * (.055 if leg[1] == 'F' else .035) * h, z=(.10 + .03 * m if leg[1] == 'F' else -.07 + .03 * m) * h, blade=-5 if leg[1] == 'F' else 0)
    return p


def hurt(s, t, T):
    p = Pose(); h = s.size; k = lambda *a: K(t / T, *a)
    p.move += [h * k((0, 0), (.24, -.030), (.6, .008), (1, 0)), h * k((0, 0), (.24, -.075), (.5, -.03), (.75, .003), (1, 0)), h * k((0, 0), (.24, -.075), (.65, -.01), (1, 0))]
    p.add(Hips=(k((0, 0), (.24, -4), (.6, 1), (1, 0)), 0, k((0, 0), (.24, 6), (.6, -2), (1, 0))), Spine=(k((0, 0), (.24, 6), (1, 0)), k((0, 0), (.24, -7), (1, 0))), Chest=(0, k((0, 0), (.24, -6), (.65, 2), (1, 0)), k((0, 0), (.24, 4), (1, 0))),
          Neck=(k((0, 0), (.22, -13), (.5, 7), (1, 0)), k((0, 0), (.26, -16), (.7, 4), (1, 0))), Neck2=(k((0, 0), (.22, -8), (.5, 5), (1, 0)), k((0, 0), (.26, -10), (1, 0))), Head=(k((0, 0), (.2, -16), (.45, 9), (1, 0)), k((0, 0), (.3, -12), (1, 0)), k((0, 0), (.24, 14), (.6, -4), (1, 0))),
          Jaw=(k((0, 0), (.2, 14), (.6, 2), (1, 0)), 0), Tail=(k((0, 0), (.25, 16), (1, 0)), 0))
    ears(p, s.ear * k((0, 0), (.16, 48), (.6, 40), (1, 0)))
    a = bump(t / T, .08, .5); p.feet['LF'] = dict(y=.09 * h * a, fold=44 * a, pitch=34 * a); a = bump(t / T, .42, .85); p.feet['RH'] = dict(y=.04 * h * a, pitch=18 * a)
    return p


SIDE = {'LF': [0, (-10, 0, 3), -22, 42, 30], 'RF': [-3, (-26, 0, 15), -34, 62, 34], 'LH': [(-6, 0, 3), 16, -18, 24], 'RH': [(-20, 0, 14), 30, -30, 30]}
TUCK = {'LF': [4, (22, 0, -4), -108, 128, 40], 'RF': [4, (22, 0, 4), -108, 128, 40], 'LH': [(-46, 0, -5), 92, -92, 30], 'RH': [(-46, 0, 5), 92, -92, 30]}


def limbs(a, b, t):
    z = lambda q: q if isinstance(q, tuple) else (q, 0, 0)
    return [tuple(x + (y - x) * t for x, y in zip(z(p), z(q))) for p, q in zip(a, b)]


def falling(s, t, T):
    p = Pose(); h = s.size; k = lambda *a: K(t / T, *a); p.floor = 1.; n, n2, hd = s.dead
    share = k((0, 0), (.18, 0), (.58, 1), (1, 1))
    p.move += [h * k((0, 0), (.3, .02), (.62, .12), (1, .12)), h * k((0, 0), (.18, -.10), (.40, -.36), (.62, -.66), (1, -.68)), h * k((0, 0), (.3, .03), (.6, .02), (1, 0))]
    p.add(Hips=(k((0, 0), (.2, 7), (.40, -3), (.62, 0), (1, 0)), 0, k((0, 0), (.18, -5), (.40, -30), (.60, -86), (.69, -80), (.80, -88), (1, -88))), Spine=(k((0, 0), (.25, 5), (.6, 0), (1, 2)), k((0, 0), (.6, 4), (1, 2))), Chest=(k((0, 0), (.25, 5), (1, 2)), k((0, 0), (.6, 3), (1, 1))),
          Neck=(k((0, 0), (.2, -12), (.45, 4), (.64, 20), (1, 14)), k((0, 0), (.4, -26), (.62, n[1] * 1.0), (.70, n[1] - 5), (.84, n[1]), (1, n[1])), k((0, 0), (.6, n[2]), (1, n[2]))),
          Neck2=(k((0, 0), (.2, -6), (.62, 6), (1, 4)), k((0, 0), (.4, -20), (.64, n2[1]), (.72, n2[1] - 5), (.86, n2[1]), (1, n2[1])), k((0, 0), (.6, n2[2]), (1, n2[2]))),
          Head=(k((0, 0), (.18, -14), (.5, 4), (1, hd[0])), k((0, 0), (.5, hd[1]), (1, hd[1])), k((0, 0), (.6, hd[2]), (1, hd[2]))), Jaw=(k((0, 0), (.2, 10), (.6, 4), (1, 5)), 0), Tail=(k((0, 0), (.3, -20), (.7, 6), (1, 6)), 0))
    ears(p, s.ear * k((0, 0), (.2, 40), (1, 22)))
    fly = bump(t / T, .55, .82)
    for leg in FEET:
        a = limbs(TUCK[leg], SIDE[leg], k((0, 0), (.42, .45), (.66, 1), (1, 1)))
        if leg[0] == 'R': i = 1 if leg[1] == 'F' else 0; a[i] = (a[i][0] - 8 * fly, 0, a[i][2] - 20 * fly)
        p.limp[leg] = (share, a); p.feet[leg] = dict(fold=(40 if leg[1] == 'F' else 0) * share)
    return p


def rising(s, t, T):
    p = Pose(); h = s.size; k = lambda *a: K(t / T, *a); p.floor = 1.; n, n2, hd = s.dead
    e = falling(s, 1., 1.).turns
    p.move += [h * k((0, .12), (.28, .02), (.45, 0), (1, 0)), h * k((0, -.68), (.28, -.62), (.40, -.54), (.60, -.10), (.80, -.05), (.92, .003), (1, 0)), h * k((0, 0), (.4, -.02), (.6, .08), (.85, .01), (1, 0))]
    to = lambda b, i, *a: k((0, e[b][i]), *a, (1, 0))
    p.add(Hips=(to('Hips', 0, (.28, -3), (.42, 6), (.60, 24), (.80, 4), (.91, -2)), 0, to('Hips', 2, (.08, -90), (.28, -14), (.42, 3), (.6, -2))), Spine=(to('Spine', 0, (.42, 5), (.6, 4)), to('Spine', 1, (.4, 0))), Chest=(to('Chest', 0, (.42, 2), (.62, 3)), to('Chest', 1, (.4, 0))),
          Neck=(to('Neck', 0, (.12, -8), (.30, -16), (.45, 12), (.60, -12), (.78, 8)), to('Neck', 1, (.10, n[1] - 16), (.30, -4)), to('Neck', 2, (.28, 0))), Neck2=(to('Neck2', 0, (.30, -8), (.46, 8), (.62, -10), (.78, 4)), to('Neck2', 1, (.10, n2[1] - 14), (.30, -3)), to('Neck2', 2, (.28, 0))),
          Head=(to('Head', 0, (.28, 0), (.46, -8), (.60, -6), (.78, -5)), to('Head', 1, (.28, 0)), to('Head', 2, (.28, 0), (.84, 0), (.89, 7), (.94, -6))), Jaw=(to('Jaw', 0, (.3, 2)), 0), Tail=(to('Tail', 0, (.5, -14)), 0))
    ears(p, s.ear * k((0, 22), (.5, 30), (.8, 8), (.88, 34), (1, 0)))
    for leg in FEET:
        front = leg[1] == 'F'; a = limbs(SIDE[leg], TUCK[leg], k((0, 0), (.06, 0), (.28, 1), (1, 1)))
        share = k((0, 1), (.62, 1), (.79 if leg[0] == 'L' else .84, 0), (1, 0)) if front else k((0, 1), (.36, 1), (.54, 0), (1, 0))
        p.limp[leg] = (share, a); p.feet[leg] = dict(fold=60 * share if front else 0)
    return p


def clips(s):
    """name: (function, frames, loops, more). Frames count both ends."""
    w, r = s.walk, s.run
    go = lambda q: dict(stride=round(q[0] * s.size, 4), speed=round(q[0] * s.size * 30 / q[1], 3))
    return {'Standing': (standing, 121, True, {}), 'Eating': (eating, 121, True, {}), 'Walking': (walking, w[1] + 1, True, go(w)), 'Running': (running, r[1] + 1, True, go(r)), 'Leaping': (leaping, 31, False, {}), 'Striking': (striking, 35, False, {}),
            'Casting': (casting, 61, True, {}), 'Hurt': (hurt, 17, False, {}), 'Falling': (falling, 40, False, {}), 'Rising': (rising, 58, False, {})}
