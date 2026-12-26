"""Everything animals on four hooves share: legs, hooves and the clips. Lengths in clips are shares of the shoulder height.
clips(s): the ten of deer, sheep, goats and cattle. equids(s): donkeys and horses, with Kick, Brace and Bray."""
from dataclasses import dataclass
from math import asin, atan2, cos, degrees, pi, radians, sin, tau

import numpy as np

from motion import K, bump, feet_cycle, smooth
from rig import Leg, Pose, between, turn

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


def hoof(m, front, hind, half, length, high, paint, slope=.5):
    """One solid hoof under each foot. slope: how far its front wall leans back over its height."""
    for (x, z), bone in ((front, 'ForeFoot.L'), (hind, 'Foot.L')):
        half_ring = lambda q, y, a: [(q * .44 * half, y[0], a[0]), (q * half, y[1], a[1]), (q * .74 * half, y[2], a[2])]
        rows = []
        for wide, y, a in ((1, (0, 0, 0), (z, z - length * .42, z - length)), (.80, (high, high * .84, high * .60), (z - high * slope, z - length * .56, z - length * .97))):
            r = half_ring(wide, y, a); rows.append(np.array([(x + p, y, z) for p, y, z in r] + [(x - p, y, z) for p, y, z in r[::-1]]))
        m.shell('Hooves', rows, {bone: 1}, paint, mirror=True)


def wall(model, part, y, z):
    """How far to the left the surface of a finished part lies at this height and depth: a place for eyes and nostrils."""
    from mathutils.bvhtree import BVHTree
    return max(hit[0].x for s in model.parts[part] if (hit := BVHTree.FromPolygons(s['v'].tolist(), s['f'].tolist()).ray_cast((9, y, z), (-1, 0, 0)))[0])


def patch(model, part, on, rim, out, tone, tint=0, name=None):
    """Thin plate that lies on a part: rim gives its corners in the plane of on(s, h, x), out lifts edge and middle."""
    pts = [np.array(on(s, h, 0.)) for s, h in rim]; x = [wall(model, part, p[1], p[2]) for p in pts]; mid = np.mean(pts, 0)
    top = [p + [q + out[0], 0, 0] for p, q in zip(pts, x)]; deep = [mid + (p - mid) * .9 + [q - .012, 0, 0] for p, q in zip(pts, x)]
    c = np.mean(top, 0) + [out[1], 0, 0]; model.shell(name or part, [np.array(deep), np.array(top), np.array([c])], {'Head': 1}, lambda *_: (tone, tint), mirror=True)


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
    tall: bool = False                   # ears stand up: turned back they twist and lie down along the neck
    calm: float = 1.                     # how much the back moves in a walk and a canter; less for a rider
    nod: float = 1.                      # how much the head nods in a walk
    carry: tuple = (9, 4, -8)            # neck, neck2, head in a walk
    tugs: tuple = (.08, .30, .66)        # when it tears at the grass
    long: float = .71                    # from the hips to the shoulders
    tail: float = 1.                     # a long tail swings the other way: -.5
    reach: tuple = (-.02, .02)           # middle of the step of front and hind feet in a walk
    drop: tuple = (.05, .05)             # canter and gallop: height of fore and hind foot one frame before they land
    flop: tuple = (0, 0)                 # how far Tail and Tail2 sink to the ground when it lies on its side
    # getting up from the chest (rising_front):
    prop: tuple = (.08, .02)             # how far ahead of their places the forefeet are set, left first
    back: float = -.18                   # how far the body lies behind its place, so that the folded feet lie where they stand later
    sit: float = -.555                   # how deep the hips are when the front is up and the rear still lies
    heave: float = -24                   # pitch of the back when it sits up; short forelegs need less
    nest: tuple = ((.02, .015, -.20, 97, 126, 80), (.07, .08, .25, -17, -2, 0))  # folded fore and hind foot: x, y, z from the rest place, pitch, fold; fold once the foot is set but the chest still low
    # the legs give way (buckling):
    rig: object = None
    sag: float = -.42                    # how deep the hips are when the body starts to roll over the folded legs


def ears(p, s, l, r=None):
    """Turn the ears back, in degrees."""
    l = s.ear * l; r = l if r is None else s.ear * r
    if s.tall: p.add(Ear_L=(-.9 * l, .7 * l, 0), Ear_R=(-.9 * r, -.7 * r, 0))
    else: p.add(Ear_L=(0, l, 0), Ear_R=(0, -r, 0))


def standing(s, t, T):
    p = Pose(); u = t / T; h = s.size; b = sin(tau * 2 * u)
    p.move += [K(u, (0, 0), (.3, .012), (.62, -.010), (1, 0)) * h, -.004 * h + .0035 * h * b, 0]
    p.add(Spine=(-.7 * b, 0), Chest=(.9 * b, 0), Neck=(K(u, (0, 0), (.22, -2.5), (.45, 1), (.75, 4), (1, 0)) - .8 * b, K(u, (0, 0), (.14, 0), (.26, 13), (.46, 13), (.60, -9), (.84, -9), (1, 0))),
          Neck2=(0, K(u, (0, 0), (.13, 0), (.24, 12), (.47, 12), (.60, -9), (.85, -9), (1, 0))), Head=(K(u, (0, 0), (.24, -3), (.5, 2), (.75, 3), (1, 0)), K(u, (0, 0), (.12, 0), (.22, 9), (.48, 9), (.59, -8), (.86, -8), (1, 0)), K(u, (0, 0), (.3, 3), (.7, -3), (1, 0))),
          Tail=(4 * sin(tau * u) * s.tail, 16 * bump(u, .52, .72) * sin(tau * 9 * u)), Hips=(0, 0, .5 * sin(tau * u)))
    ears(p, s, 30 * bump(u, .30, .40) + 34 * bump(u, .43, .50) - 8 * bump(u, .6, .9), -8 * bump(u, .2, .5) + 36 * bump(u, .66, .75))
    return p


def eating(s, t, T):
    p = Pose(); u = t / T; h = s.size; c, n, n2, hd = s.graze
    tug = sum(bump(u, a, a + .13) for a in s.tugs); side_ = 10 * sin(tau * u)
    p.move += [.008 * h * sin(tau * u), -.018 * h, .015 * h]
    p.add(Hips=(2, 0), Spine=(2, 0), Chest=(c - 4, side_ * .25), Neck=(n - 5 * tug, side_), Neck2=(n2 - 4 * tug, side_ * .5), Head=(hd + 13 * tug, 0, side_ * .5),
          Jaw=(4 + 5 * sin(tau * 10 * u) * (1 - .7 * tug), 0, 2.5 * sin(tau * 10 * u)), Tail=(0, 20 * bump(u, .45, .7) * sin(tau * 9 * u)))
    ears(p, s, 12 + 26 * bump(u, .50, .58), 12 + 26 * bump(u, .84, .93))
    p.feet = {'LF': dict(z=.13 * h, blade=-5), 'RF': dict(z=-.07 * h, blade=3), 'LH': dict(z=-.03 * h), 'RH': dict(z=.04 * h)}
    return p


def walking(s, t, T):
    p = Pose(); u = t / T; h = s.size; stride, _, duty, lift = s.walk; w = tau * u; mid = duty / 2
    rear, front = cos(2 * (w - tau * mid)), cos(2 * (w - tau * (mid + .25)))
    p.move += [.012 * h * cos(w - tau * mid), h * (-.041 + .010 * rear * s.calm), .006 * h * sin(2 * w)]
    pitch = -.75 * (front - rear) * s.calm; q = s.calm; a, b, c = s.carry
    p.add(Hips=(pitch, -3.2 * cos(w) * q, 2.2 * cos(w - tau * mid) * q), Spine=(0, 2.6 * cos(w) * q, -1.2 * cos(w - tau * mid) * q), Chest=(-.4 * pitch, 2.6 * cos(w - pi / 2) * q, (1.8 * cos(w - tau * (mid + .25)) - 1.0 * cos(w - tau * mid)) * q),
          Neck=(a + 3.2 * s.nod * front - pitch, -1.6 * cos(w - pi / 2)), Neck2=(b + 1.8 * s.nod * cos(2 * (w - tau * (mid + .29))), -1.2 * cos(w - pi / 2)), Head=(c - 3.6 * s.nod * cos(2 * (w - tau * (mid + .31))), .6 * cos(w)),
          Tail=(-3 * s.tail, 5 * sin(w)), Tail2=(0, 7 * sin(w - .9)))
    ears(p, s, 6 + 4 * sin(2 * w))
    for leg, off in (('LH', 0), ('LF', .25), ('RH', .5), ('RF', .75)):
        f = feet_cycle((u - off) % 1, stride * h, duty, lift * h, heel=24 if leg[1] == 'F' else 20, back=46 if leg[1] == 'F' else 34, reach=s.reach[leg[1] == 'H'] * h)
        q = f.pop('swing'); f['fold'] = (52 if leg[1] == 'F' else -10) * q; f['blade'] = -f['z'] / (stride * h / 2) * 7; f['x'] = (-1 if leg[0] == 'L' else 1) * .028 * h; p.feet[leg] = f
    return p


def running(s, t, T):
    p = Pose(); u = t / T; h = s.size; stride, _, duty, lift = s.run; c = lambda at: cos(tau * (u - at))
    p.move += [0, h * (-.055 + .050 * c(.88) + .010 * cos(2 * tau * (u - .38))), 0]
    pitch = 2.5 + 5 * c(.66); arch = c(.93)
    p.add(Hips=(pitch - 9 * arch, 0, 1.5 * c(.1)), Spine=(9 * arch, 0), Chest=(7 * arch, 0, -1.5 * c(.1)), Neck=(21 - .9 * pitch - 5 * arch + 3 * c(.55), 0), Neck2=(9 - 3 * c(.72), 0), Head=(-22 - .4 * pitch - 3 * c(.6), 0), Tail=((-32 + 10 * c(.2)) * s.tail, 0))
    ears(p, s, 38 + 6 * c(.5))
    for leg, off, reach in (('LH', 0, .05), ('RH', .10, .07), ('LF', .39, .02), ('RF', .50, .05)):
        f = feet_cycle((u - off) % 1, stride * h, duty, lift * h, heel=34, back=70, reach=reach * h)
        q = f.pop('swing'); f['fold'] = (72 if leg[1] == 'F' else -16) * q; f['blade'] = -f['z'] / (stride * h * duty / 2) * 11; f['x'] = (-1 if leg[0] == 'L' else 1) * .035 * h; p.feet[leg] = f
    return p


def leaping(s, t, T):
    p = Pose(); h = s.size; k = lambda *a: K(t / T, *a); top = s.lift
    p.move += [0, h * k((0, 0), (.19, -.13), (.36, .06), (.52, top), (.68, .04), (.79, -.10), (.92, .004), (1, 0)), h * k((0, 0), (.19, -.05), (.38, .06), (.6, .03), (.8, .03), (1, 0))]
    p.add(Hips=(k((0, 0), (.17, -2), (.35, -19), (.52, -3), (.66, 13), (.80, 3), (1, 0)), 0), Spine=(k((0, 0), (.19, 7), (.38, -5), (.55, 4), (.78, 6), (1, 0)), 0), Chest=(k((0, 0), (.19, 6), (.38, -4), (.6, 3), (.80, 4), (1, 0)), 0),
          Neck=(k((0, 0), (.17, 16), (.36, 10), (.55, 12), (.70, -9), (.82, 11), (1, 0)), 0), Neck2=(k((0, 0), (.19, 5), (.4, 6), (.7, -5), (.84, 5), (1, 0)), 0), Head=(k((0, 0), (.17, -12), (.38, -6), (.58, -14), (.70, 2), (.84, -9), (1, 0)), 0),
          Tail=(s.tail * k((0, 0), (.2, 5), (.4, -48), (.65, -36), (1, 0)), 0), Tail2=(s.tail * k((0, 0), (.24, 8), (.48, -30), (.8, 16), (1, 0)), 0))
    ears(p, s, k((0, 0), (.15, 30), (.7, 34), (1, 0)))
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
    ears(p, s, k((0, 0), (.2, 44), (.6, 44), (1, 0))); p.add(Tail=(s.tail * k((0, 0), (.3, 8), (.45, -30), (1, 0)), 0))
    for leg, z in (('LF', .15), ('RF', 0)):  # one foreleg steps into the blow
        p.feet[leg] = dict(z=h * z * k((0, 0), (.24, 0), (.42, 1), (.70, 1), (.88, 0), (1, 0)), y=h * (z > 0) * .11 * (bump(t / T, .24, .42) + .6 * bump(t / T, .70, .88)), fold=(z > 0) * 50 * (bump(t / T, .24, .42) + .5 * bump(t / T, .70, .88)),
                           pitch=(z > 0) * 40 * (bump(t / T, .22, .42) + .5 * bump(t / T, .70, .88)), blade=k((0, 0), (.28, -7), (.42, 6), (1, 0)))
    for leg in ('LH', 'RH'): p.feet[leg] = dict(pitch=k((0, 0), (.3, 0), (.43, 22), (.55, 18), (.75, 0), (1, 0)))
    return p


def casting(s, t, T):
    p = Pose(); u = t / T; h = s.size; b = sin(tau * u); q = sin(tau * 7 * u)
    p.move += [0, h * (-.075 + .006 * b), h * (-.03 + .004 * b)]
    p.add(Hips=(-6 + .5 * b, 0), Spine=(-1, 0), Chest=(-2 + .3 * q, 0), Neck=(-9 + 1.4 * b + .5 * q, 0), Neck2=(-4 + 1.0 * b, 0), Head=((9 if not s.ram else 4) - 1.5 * b + .5 * q, 0), Jaw=(6 + 2 * b, 0), Tail=(s.tail * (-26 + 3 * q), 0))
    ears(p, s, 26 + 3 * q)
    for leg in FEET:
        m = 1 if leg[0] == 'L' else -1
        p.feet[leg] = dict(x=m * (.055 if leg[1] == 'F' else .035) * h, z=(.10 + .03 * m if leg[1] == 'F' else -.07 + .03 * m) * h, blade=-5 if leg[1] == 'F' else 0)
    return p


def hurt(s, t, T):
    p = Pose(); h = s.size; k = lambda *a: K(t / T, *a)
    p.move += [h * k((0, 0), (.24, -.030), (.6, .008), (1, 0)), h * k((0, 0), (.24, -.075), (.5, -.03), (.75, .003), (1, 0)), h * k((0, 0), (.24, -.075), (.65, -.01), (1, 0))]
    p.add(Hips=(k((0, 0), (.24, -4), (.6, 1), (1, 0)), 0, k((0, 0), (.24, 6), (.6, -2), (1, 0))), Spine=(k((0, 0), (.24, 6), (1, 0)), k((0, 0), (.24, -7), (1, 0))), Chest=(0, k((0, 0), (.24, -6), (.65, 2), (1, 0)), k((0, 0), (.24, 4), (1, 0))),
          Neck=(k((0, 0), (.22, -13), (.5, 7), (1, 0)), k((0, 0), (.26, -16), (.7, 4), (1, 0))), Neck2=(k((0, 0), (.22, -8), (.5, 5), (1, 0)), k((0, 0), (.26, -10), (1, 0))), Head=(k((0, 0), (.2, -16), (.45, 9), (1, 0)), k((0, 0), (.3, -12), (1, 0)), k((0, 0), (.24, 14), (.6, -4), (1, 0))),
          Jaw=(k((0, 0), (.2, 14), (.6, 2), (1, 0)), 0), Tail=(s.tail * k((0, 0), (.25, 16), (1, 0)), 0), Tail2=(s.tail * k((0, 0), (.4, 14), (1, 0)), 0))
    ears(p, s, k((0, 0), (.16, 48), (.6, 40), (1, 0)))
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
          Head=(k((0, 0), (.18, -14), (.5, 4), (1, hd[0])), k((0, 0), (.5, hd[1]), (1, hd[1])), k((0, 0), (.6, hd[2]), (1, hd[2]))), Jaw=(k((0, 0), (.2, 10), (.6, 4), (1, 5)), 0), Tail=(s.tail * k((0, 0), (.3, -20), (.7, 6), (1, 6)), 0, s.flop[0] * k((0, 0), (.56, -.4), (.76, 1), (.83, .8), (.90, 1), (1, 1))), Tail2=(0, 0, s.flop[1] * k((0, 0), (.60, -1), (.82, 1), (1, 1))))
    ears(p, s, k((0, 0), (.2, 40), (1, 22)))
    fly = bump(t / T, .55, .82)
    for leg in FEET:
        a = limbs(TUCK[leg], SIDE[leg], k((0, 0), (.42, .45), (.66, 1), (1, 1)))
        if leg[0] == 'R': i = 1 if leg[1] == 'F' else 0; a[i] = (a[i][0] - 8 * fly, 0, a[i][2] - 20 * fly)
        p.limp[leg] = (share, a); p.feet[leg] = dict(fold=(40 if leg[1] == 'F' else 0) * share)
    return p


def angles(m):
    """Pitch, yaw and roll of a turn."""
    return degrees(asin(max(-1, min(1, -m[1, 2])))), degrees(atan2(m[0, 2], m[2, 2])), degrees(atan2(m[1, 0], m[1, 1]))


def under(s, p):
    """Turns of all legs, blade first, while the feet stand and the body is held as in p: from here a leg can give way."""
    q = Pose(); q.turns, q.move, q.feet = dict(p.turns), p.move, p.feet; R = s.rig.solve(q)[0]
    return {k: [angles(R[b]) for b in ([g.blade] if g.blade else []) + g.bones] for k, g in s.rig.legs.items()}


GIVE = .46
def buckling(s, t, T):
    """The legs give way: the forelegs fold under the chest, the rear sinks after them, then the body rolls over the folded legs on its side. It never rises again. Ends as falling does."""
    h = s.size

    def trunk(u):
        k = lambda *a: K(u, *a); p = falling(s, float(np.interp(u, (0, GIVE, .70, 1), (0, .40, .60, 1))) * T, T); p.limp, p.floor = {}, 0.
        p.turns['Hips'] = (k((0, 0), (.16, 2), (.34, 10), (.56, 2), (.70, 0), (1, 0)), 0, k((0, 0), (.18, -3), (.32, -9), (GIVE, -24), (.70, -90), (.78, -85), (.88, -88), (1, -88)))
        p.move[:] = h * k((0, 0), (.20, .01), (GIVE, .07), (.72, .15), (1, .12)), h * k((0, 0), (.10, -.02), (.22, -.11), (GIVE, s.sag), (.58, s.sag - .18), (1, s.sag - .20)), h * k((0, 0), (.16, 0), (.42, .06), (1, 0))
        x, y, z, tilt, bend, _ = s.nest[0]; w = k((0, 0), (.10, 0), (.40, 1), (1, 1)); sink = k((0, 0), (.14, 0), (GIVE, 1), (1, 1))
        p.add(Neck=(0, -3 * bump(u, .62, .90)))
        for leg in FEET: p.feet[leg] = dict(x=(x if leg[0] == 'L' else -x) * h * w, y=y * h * w, z=z * h * w + p.move[2] * w, pitch=tilt * w, fold=bend * w) if leg[1] == 'F' else dict(pitch=22 * sink)
        return p

    u = t / T; p = trunk(u)
    if u <= GIVE: return p
    p.floor = 1.
    q = K(u, (0, 0), (GIVE + .06, 0), (.82, 1), (1, 1)); fly = bump(u, .66, .90); tilt = -88 - p.turns['Hips'][2]
    for leg, a in under(s, trunk(GIVE)).items():
        b = limbs(SIDE[leg], SIDE[leg], 0); i = leg[1] == 'F'; up = fly if leg[0] == 'R' else 0; b[i] = (b[i][0] - 8 * up, b[i][1], b[i][2] + tilt - 20 * up)
        if len(a) < len(b): a.insert(2, (0, 0, 0))  # no hock
        p.limp[leg] = (1., [angles(between(turn(*x), turn(*y), q)) for x, y in zip(a, b)])
    return p


def rising(s, t, T):
    p = Pose(); h = s.size; k = lambda *a: K(t / T, *a); p.floor = 1.; n, n2, hd = s.dead
    e = falling(s, 1., 1.).turns
    p.move += [h * k((0, .12), (.28, .02), (.45, 0), (1, 0)), h * k((0, -.68), (.28, -.62), (.40, -.54), (.60, -.10), (.80, -.05), (.92, .003), (1, 0)), h * k((0, 0), (.4, -.02), (.6, .08), (.85, .01), (1, 0))]
    to = lambda b, i, *a: k((0, e[b][i]), *a, (1, 0))
    p.add(Hips=(to('Hips', 0, (.28, -3), (.42, 6), (.60, 24), (.80, 4), (.91, -2)), 0, to('Hips', 2, (.08, -90), (.28, -14), (.42, 3), (.6, -2))), Spine=(to('Spine', 0, (.42, 5), (.6, 4)), to('Spine', 1, (.4, 0))), Chest=(to('Chest', 0, (.42, 2), (.62, 3)), to('Chest', 1, (.4, 0))),
          Neck=(to('Neck', 0, (.12, -8), (.30, -16), (.45, 12), (.60, -12), (.78, 8)), to('Neck', 1, (.10, n[1] - 16), (.30, -4)), to('Neck', 2, (.28, 0))), Neck2=(to('Neck2', 0, (.30, -8), (.46, 8), (.62, -10), (.78, 4)), to('Neck2', 1, (.10, n2[1] - 14), (.30, -3)), to('Neck2', 2, (.28, 0))),
          Head=(to('Head', 0, (.28, 0), (.46, -8), (.60, -6), (.78, -5)), to('Head', 1, (.28, 0)), to('Head', 2, (.28, 0), (.84, 0), (.89, 7), (.94, -6))), Jaw=(to('Jaw', 0, (.3, 2)), 0), Tail=(to('Tail', 0, (.5, -14)), 0))
    ears(p, s, k((0, 22), (.5, 30), (.8, 8), (.88, 34), (1, 0)))
    for leg in FEET:
        front = leg[1] == 'F'; a = limbs(SIDE[leg], TUCK[leg], k((0, 0), (.06, 0), (.28, 1), (1, 1)))
        share = k((0, 1), (.62, 1), (.79 if leg[0] == 'L' else .84, 0), (1, 0)) if front else k((0, 1), (.36, 1), (.54, 0), (1, 0))
        p.limp[leg] = (share, a); p.feet[leg] = dict(fold=60 * share if front else 0)
    return p


def aloft(fn, s, frames):
    """[from, to] seconds in which no foot is planted."""
    free = [i / 30 for i in range(frames) if all(fn(s, i / 30, (frames - 1) / 30).feet.get(k, {}).get('y', 0) > 1e-6 for k in FEET)]
    return [round(free[0], 3), round(free[-1], 3)]


def lean(p, s, pitch):
    """Turn the hips but leave the shoulders in their place: positive throws the croup up."""
    a = radians(pitch); y, z = -.13 * s.size, s.long * s.size
    p.add(Hips=(pitch, 0)); p.move += [0, y * (1 - cos(a)) + z * sin(a), z * (1 - cos(a)) - y * sin(a)]


def drop(f, ph, duty, n, high):
    """Bring a foot of feet_cycle down from above: it still is high one frame before it lands. The game mixes two frames along a straight line,
    and a flat approach would drag the foot through the ground."""
    if f['y']: f['y'] += high * K((1 - ph) * n, (0, 0), (1, 1), (.5 * (1 - duty) * n, 0))
    return f


def step(t, a, b, high, fold=40, pitch=30):
    """One foot lifted between a and b; add x and z."""
    q = bump(t, a, b); return dict(y=high * q, fold=fold * q, pitch=pitch * bump(t, a, b - .25 * (b - a)))


def resting(s, t, T):
    """Standing of a patient animal: one hind leg rests on its toe, the belly breathes, the ears turn one by one."""
    p = Pose(); u = t / T; h = s.size; b = sin(tau * 2 * u); a = K(u, (0, 0), (.14, 0), (.24, 1), (.70, 1), (.79, 0), (1, 0))
    p.move += [.016 * h * a, -.011 * h * a + .002 * h * b, 0]
    p.add(Hips=(0, 0, 3.4 * a), Spine=(-.4 * b, 0, -2.4 * a), Chest=(.6 * b, 0, -.9 * a), Belly=(-2.2 * b, 0),
          Neck=(K(u, (0, 0), (.30, 5), (.52, 8), (.57, 5), (.68, 7), (.80, -3), (1, 0)) - .6 * b, K(u, (0, 0), (.74, 0), (.82, -9), (.92, -8), (1, 0))), Neck2=(K(u, (0, 0), (.30, 3), (.52, 5), (.57, 2), (.80, -2), (1, 0)), K(u, (0, 0), (.73, 0), (.81, -9), (.92, -8), (1, 0))),
          Head=(K(u, (0, 0), (.30, -2), (.53, 2), (.58, -4), (.80, 2), (1, 0)), K(u, (0, 0), (.72, 0), (.80, -8), (.93, -7), (1, 0)), 3 * bump(u, .1, .5)),
          Jaw=(2.5 * bump(u, .34, .40) + 2.5 * bump(u, .41, .47), 0), Tail=(2 * b, 13 * bump(u, .46, .70) * sin(tau * 7 * u)), Tail2=(0, 26 * bump(u, .47, .73) * sin(tau * 7 * u - 1.1)))
    ears(p, s, 26 * bump(u, .08, .30) + 12 * bump(u, .36, .70) - 6 * bump(u, .74, .96), 14 * bump(u, .16, .62) + 26 * bump(u, .50, .66) - 6 * bump(u, .72, .96))
    p.feet['RH'] = dict(pitch=36 * a)
    return p


def cantering(s, t, T):
    """Three beats: hind leg, other hind leg with the foreleg across, foreleg. The back rocks little."""
    p = Pose(); u = t / T; h = s.size; stride, n, duty, lift = s.run; c = lambda at: cos(tau * (u - at)); q = s.calm
    p.move += [0, h * (-.050 + .030 * c(.90) + .005 * cos(2 * tau * (u - .40))), .010 * h * c(.65)]
    pitch = .5 + 5.5 * q * c(.64); arch = c(.95)
    p.add(Hips=(pitch - 6 * arch * q, 0, 1.2 * c(.15)), Spine=(5 * arch * q, 0), Chest=(3 * arch * q, 0, -1.2 * c(.15)), Belly=(-2 * c(.55), 0), Neck=(s.carry[0] + 2 - 1.1 * pitch + 5 * c(.62), 0), Neck2=(s.carry[1] + 2 - 3 * c(.72), 0), Head=(s.carry[2] - 1 - .3 * pitch - 4 * c(.70), 0),
          Tail=(17 + 8 * c(.22), 0), Tail2=(8 + 13 * c(.42), 0))
    ears(p, s, 24 + 7 * c(.75))
    for leg, off, reach in (('LH', 0, .05), ('RH', .27, .06), ('LF', .27, .01), ('RF', .52, .03)):
        front = leg[1] == 'F'; ph = (u - round(off * n) / n) % 1; f = drop(feet_cycle(ph, stride * h, duty, lift * h, heel=30 if front else 28, back=66 if front else 56, reach=reach * h), ph, duty, n, s.drop[not front] * h)
        q = f.pop('swing'); f['fold'] = (66 if front else -14) * q; f['blade'] = -f['z'] / (stride * h * duty / 2) * 9; f['x'] = (-1 if leg[0] == 'L' else 1) * .026 * h; p.feet[leg] = f
    return p


BITE = .44
def biting(s, t, T):
    """Ears back, it sinks on its haunches, throws the head up and aside and lifts a foreleg; then forehead and teeth go forward and low, snap and tear."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); e = BITE; a, b = .24, e - .11
    p.move += [0, h * k((0, 0), (a, -.075), (b, -.080), (e, -.060), (.62, -.045), (T, 0)), h * k((0, 0), (a, -.140), (b, -.150), (e, .120), (.56, .100), (.80, .015), (T, 0))]
    p.add(Hips=(k((0, 0), (a, -7), (b, -7), (e, 3), (.6, 2), (T, 0)), 0), Spine=(k((0, 0), (a, 4), (b, 4), (e, 0), (T, 0)), 0), Chest=(k((0, 0), (b, -1), (e, 6), (.6, 4), (T, 0)), k((0, 0), (b, -3), (e, 0), (.60, -4), (.72, 3), (T, 0))),
          Neck=(k((0, 0), (a, -24), (b, -26), (e, 27), (.56, 24), (.80, 4), (T, 0)), k((0, 0), (a, -11), (b, -11), (e, 0), (.60, -8), (.70, 6), (T, 0))), Neck2=(k((0, 0), (a, 9), (b, 9), (e, 6), (.56, 8), (T, 0)), 0),
          Head=(k((0, 0), (a, 27), (b, 28), (e - .06, 8), (e, -40), (e + .06, -34), (.62, -22), (.80, 0), (T, 0)), k((0, 0), (a, -8), (b, -8), (e, 0), (T, 0)), k((0, 0), (a, 6), (b, 6), (e, 0), (.60, 12), (.70, -8), (T, 0))), Jaw=(k((0, 0), (b, 3), (e - .04, 32), (e, 24), (e + .05, 3), (.62, 5), (T, 0)), 0),
          Belly=(k((0, 0), (b, 4), (e, -4), (T, 0)), 0), Tail=(k((0, 0), (a, 14), (b, -6), (e + .06, 26), (T, 0)), 0), Tail2=(k((0, 0), (a, 16), (b + .03, -8), (e + .12, 30), (.75, -10), (T, 0)), 0))
    ears(p, s, k((0, 0), (.13, 62), (.62, 62), (T, 0)))
    p.feet['LF'] = step(t, .07, e + .02, .19 * h, 62) | dict(z=.17 * h * k((0, 0), (b, 0), (e, 1), (.68, 1), (.86, 0), (T, 0)))
    if t > .6: p.feet['LF'] |= step(t, .68, .88, .06 * h)
    for leg in ('LH', 'RH'): p.feet[leg] = dict(pitch=k((0, 0), (b, 0), (e, 20), (.58, 16), (.80, 0), (T, 0)))
    return p


KICK = .53
def kicking(s, t, T):
    """Both hind legs to the rear: the croup sinks and the head drops, then the croup flies up over the forelegs and the hooves strike."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); e = KICK
    lean(p, s, k((0, 0), (.30, -6), (.42, 14), (e, 31), (e + .07, 30), (.80, 10), (.96, -3), (1.14, 0), (T, 0)))
    p.move += [0, h * k((0, 0), (.29, -.075), (.42, -.066), (e, -.060), (.66, -.062), (.80, -.060), (.98, -.085), (1.18, -.010), (T, 0)), h * k((0, 0), (.29, -.02), (e, .06), (.66, .055), (.96, .0), (T, 0))]
    p.add(Spine=(k((0, 0), (.30, 7), (e, -5), (.90, 4), (T, 0)), 0), Chest=(k((0, 0), (.30, 3), (e, -7), (.90, 2), (T, 0)), 0), Belly=(k((0, 0), (.30, 4), (e, -5), (T, 0)), 0),
          Neck=(k((0, 0), (.27, 26), (e, 34), (.66, 30), (.96, 10), (T, 0)), 0), Neck2=(k((0, 0), (.27, 12), (e, 4), (.96, 6), (T, 0)), 0), Head=(k((0, 0), (.27, -6), (e, -18), (.96, -12), (T, 0)), 0), Jaw=(k((0, 0), (e, 7), (.7, 2), (T, 0)), 0),
          Tail=(k((0, 0), (.27, -9), (e, 40), (.72, 52), (1.0, -8), (T, 0)), 0), Tail2=(k((0, 0), (.32, -8), (e - .03, -24), (.68, 44), (.92, 18), (1.1, -14), (T, 0)), 0))
    ears(p, s, k((0, 0), (.16, 64), (.80, 60), (T, 0)))
    for leg, o in (('LH', 0), ('RH', .012)):
        q = lambda *a: k(*((x + o * (0 < x < T), v) for x, v in a)); m = 1 if leg[0] == 'L' else -1
        p.feet[leg] = dict(x=m * h * q((0, 0), (.36, 0), (e, -.02), (T, 0)), y=h * q((0, 0), (.345, 0), (.44, .37), (e, .80), (e + .06, .79), (.76, .34), (.93, 0), (T, 0)), z=h * q((0, 0), (.345, 0), (.42, .10), (e, -.66), (e + .06, -.63), (.76, -.10), (.93, 0), (T, 0)),
                           pitch=q((0, 0), (.27, 0), (.345, 30), (.44, 82), (e, 112), (e + .06, 108), (.76, 64), (.93, -4), (.98, 0), (T, 0)), fold=q((0, 0), (.345, 0), (.44, -12), (e, 0), (.76, -14), (.93, 0), (T, 0)))
    return p


STAND = (11 / 30, 71 / 30)
def bracing(s, t, T):
    """Legs wide, weight on the haunches, head low, ears back. Between the times of STAND it only breathes and strains."""
    p = Pose(); h = s.size; a, b = STAND; k = lambda x: K(t, (0, 0), (a, x), (b, x), (T, 0)); w = tau * (t - a) / (b - a); on = K(t, (0, 0), (a - .08, 0), (a, 1), (b, 1), (b + .08, 0), (T, 0)) if a <= t <= b else 0.
    b2 = sin(2 * w) * on; q = sin(9 * w) * on
    p.move += [.004 * h * sin(w) * on, k(-.105 * h) + .003 * h * b2 - .012 * h * bump(t, a - .18, a), k(-.075 * h) + .004 * h * sin(w) * on]
    p.add(Hips=(k(-3) + .4 * b2, 0), Spine=(k(3), 0), Chest=(k(2) - .4 * b2, 0), Belly=(-2.4 * b2, 0), Neck=(k(31) - .8 * b2, 2 * sin(w) * on), Neck2=(k(16), 0), Head=(k(-22) + .5 * q, 2 * sin(w) * on), Tail=(k(-7), 0), Tail2=(k(-6) + 2 * q, 0))
    ears(p, s, k(70))
    out = {'LF': (.055, .13, .06, .22), 'RH': (.050, -.10, .06, .22), 'RF': (.055, .10, .18, .35), 'LH': (.050, -.07, .18, .35)}
    for leg, (x, z, i, j) in out.items():
        m = 1 if leg[0] == 'L' else -1; f = step(t, i, j, .07 * h, *((44, 30) if leg[1] == 'F' else (-6, 24)))
        if t > b: f = step(t, T - j, T - i, .07 * h, *((44, 30) if leg[1] == 'F' else (-6, 24)))
        g = K(t, (0, 0), (i, 0), (j - .02, 1), (T - j + .02, 1), (T - i, 0), (T, 0)); p.feet[leg] = f | dict(x=m * x * h * g, z=z * h * g, blade=k(-6) if leg[1] == 'F' else 0)
    return p


CALL = (.50, 1.12)
def braying(s, t, T):
    """The neck stretches, the mouth opens twice, belly and tail pump with it."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); a, b = CALL
    one, two = k((0, 0), (a - .14, 0), (a, 1), (a + .20, .85), (a + .36, 0), (T, 0)), k((0, 0), (b - .16, 0), (b, 1), (b + .26, .85), (b + .46, 0), (T, 0)); pump = one + two; q = sin(tau * 11 * t) * pump
    up = k((0, 0), (.20, -.25), (a, 1), (b + .28, 1), (T - .06, 0), (T, 0))
    p.move += [0, h * (-.030 * pump - .012 * up), h * (.035 * up - .020 * one + .020 * two)]
    p.add(Hips=(-2.0 * two + 1.2 * one, 0), Spine=(3.5 * pump, 0), Chest=(-2.5 * pump - 1.5 * up, 0), Belly=(9 * pump + .6 * q, 0), Neck=(10 * up - 5 * one + 4 * two + .5 * q, 0), Neck2=(-6 * up + 3 * two, 0), Head=(-34 * up - 6 * one + 5 * two + .6 * q, 0),
          Jaw=(25 * one + 29 * two + .8 * q, 0), Tail=(24 * pump, 0), Tail2=(18 * k((0, 0), (a, .3), (a + .14, 1), (a + .45, 0), (b + .10, 1), (T - .1, 0), (T, 0)), 0))
    ears(p, s, 20 * up + 16 * pump)
    return p


# lying on the chest: forelegs folded under the elbows, hind legs beside the belly
FOLD = {'LF': [4, (26, 0, 4), -113, 140, 40], 'RF': [4, (26, 0, -4), -113, 140, 40], 'LH': [(-49, 0, 12), 96, -98, 34], 'RH': [(-49, 0, -12), 96, -98, 34]}


def rising_front(s, t, T, fold=FOLD):
    """The way of horses and dogs: the legs fold, the body rolls over them onto the chest, the forefeet are set, the front comes up first, then the hind legs heave."""
    p = Pose(); h = s.size; u = t / T; k = lambda *a: K(u, *a); p.floor = 1.; n, n2, hd = s.dead
    e = falling(s, 1., 1.).turns
    p.move += [h * k((0, .12), (.30, .02), (.44, 0), (1, 0)), h * k((0, -.68), (.30, -.66), (.50, s.sit), (.54, s.sit), (.66, -.25), (.78, -.03), (.90, .003), (1, 0)), h * k((0, 0), (.04, 0), (.30, s.back), (.56, s.back), (.72, .02), (.84, .01), (1, 0))]
    to = lambda b, i, *a: k((0, e.get(b, (0, 0, 0))[i]), *a, (1, 0))
    p.add(Hips=(to('Hips', 0, (.28, -2), (.42, -6), (.54, s.heave), (.62, s.heave * 19 / 24), (.76, 6), (.88, -1)), 0, to('Hips', 2, (.07, -90), (.29, -10), (.42, 2), (.54, -1))), Spine=(to('Spine', 0, (.42, 3), (.6, 7), (.8, 3)), to('Spine', 1, (.4, 0))), Chest=(to('Chest', 0, (.42, 2), (.62, 3)), to('Chest', 1, (.4, 0))),
          Neck=(to('Neck', 0, (.12, -6), (.28, -14), (.40, 16), (.53, -4), (.66, 26), (.80, 8)), to('Neck', 1, (.10, n[1] - 14), (.30, -3)), to('Neck', 2, (.28, 0))), Neck2=(to('Neck2', 0, (.28, -8), (.41, 8), (.54, -4), (.68, 12), (.82, 3)), to('Neck2', 1, (.10, n2[1] - 12), (.30, -2)), to('Neck2', 2, (.28, 0))),
          Head=(to('Head', 0, (.28, 0), (.41, -6), (.54, 10), (.68, -8), (.80, -4)), to('Head', 1, (.28, 0)), to('Head', 2, (.28, 0), (.86, 0), (.90, 7), (.95, -6))), Jaw=(to('Jaw', 0, (.3, 2)), 0), Tail=(to('Tail', 0, (.10, 4), (.24, 42), (.34, 51), (.42, 60), (.50, 86), (.56, 87), (.68, 28), (.86, -4)), 0, to('Tail', 2, (.06, e['Tail'][2]), (.22, 0))),
          Tail2=(k((0, 0), (.20, 0), (.30, -10), (.46, -10), (.54, -3), (.74, 16), (.9, -8), (1, 0)), 0, to('Tail2', 2, (.06, e['Tail2'][2]), (.22, 0))))
    ears(p, s, k((0, 22), (.5, 34), (.80, 10), (.88, 34), (1, 0)))
    for leg in FEET:
        front = leg[1] == 'F'; first = leg[0] == 'L'; x, y, z, tilt, bend, low = s.nest[not front]
        i, j = ((.33, .44) if first else (.38, .50)) if front else ((.57, .70) if first else (.55, .68)); o = .84 if first else .90
        q = k((0, 0), (i, 0), (j, 1), (1, 1)); step = bump(u, o - .08, o) * front; high = y * (1 - q) + (.05 if front else .02) * bump(u, i, j) + .04 * step; prop = s.prop[not first] * k((0, 1), (o - .08, 1), (o, 0), (1, 0)) * front
        p.feet[leg] = dict(x=(x if first else -x) * h * (1 - q), y=h * high if high > 1e-6 else 0, z=h * ((z + s.back) * (1 - q) + prop * q), pitch=tilt * (1 - q) + 24 * step + (0 if front else 24 * k((0, 0), (.6, 0), (.68, 1), (.80, 0), (1, 0))), fold=bend * (1 - q) + low * q * k((0, 1), (.46, 1), (.64, 0), (1, 0)) + 34 * step)
        p.limp[leg] = (k((0, 1), (i - .05, 1), (i + .01, 0), (1, 0)), limbs(SIDE[leg], fold[leg], k((0, 0), (.02, 0), (.24, 1), (1, 1))))
    return p


def pace(s, q): return dict(stride=round(q[0] * s.size, 4), speed=round(q[0] * s.size * 30 / q[1], 3))


def clips(s):
    """name: (function, frames, loops, more). Frames count both ends."""
    w, r = s.walk, s.run; go = lambda q: pace(s, q)
    return {'Standing': (standing, 121, True, {}), 'Eating': (eating, 121, True, {}), 'Walking': (walking, w[1] + 1, True, go(w)), 'Running': (running, r[1] + 1, True, go(r)), 'Leaping': (leaping, 31, False, {}), 'Striking': (striking, 35, False, {}),
            'Casting': (casting, 61, True, {}), 'Hurt': (hurt, 17, False, {}), 'Falling': (falling, 40, False, {}), 'Rising': (rising, 58, False, {})}


def equids(s):
    return clips(s) | {'Standing': (resting, 151, True, {}), 'Running': (cantering, s.run[1] + 1, True, pace(s, s.run)), 'Leaping': (leaping, 31, False, dict(air=aloft(leaping, s, 31))), 'Striking': (biting, 33, False, dict(hits=[BITE], by='Mouth')), 'Falling': (buckling, 40, False, {}), 'Rising': (rising_front, 70, False, {}),
                       'Kick': (kicking, 43, False, dict(hits=[KICK], by='Hoof.L')), 'Brace': (bracing, 83, False, dict(hold=[round(x, 4) for x in STAND])), 'Bray': (braying, 58, False, dict(hits=list(CALL), by='Mouth'))}
