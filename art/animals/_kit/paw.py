"""Animals on paws: legs, paws, fur and the clips of hunters. Lengths in clips are shares of the shoulder height.
clips(s): the ten of every hunter. wolves(s): with Pounce and Howl. A bear walks on its whole hind foot: legs(flat=True), Style(flat=True)."""
from dataclasses import dataclass
from math import cos, pi, sin, tau

import numpy as np

import four
from four import FEET, aloft, drop, ears, limbs, pace, step
from motion import K, bump, feet_cycle
from rig import Leg, Pose
from shape import ring


def legs(front, hind, flat=False):
    """front, hind: (x, z) of the toe tips. flat: heel and toes of the hind foot lie on the ground; such a leg has no Hock."""
    out = four.legs(front, hind)
    if flat: out |= {t + 'H': Leg(['Thigh' + s, 'Shin' + s, 'Foot' + s], (m * hind[0], 0, hind[1]), (1,)) for t, s, m in (('L', '.L', 1), ('R', '.R', -1))}
    return out


# a paw from above, share of half width and of length behind the toe tips, height of the upper edge
PAW = ((-.62, -1, 1), (-1, -.55, .72), (-.90, -.17, .44), (-.61, -.185, .50), (-.32, 0, .46), (0, -.19, .54), (.32, 0, .46), (.61, -.185, .50), (.90, -.17, .44), (1, -.55, .72), (.62, -1, 1))


def paws(m, front, hind, size, paint, claw=.008, horn=None):
    """Four toes under each foot. front, hind: (x, z) of the toe tips; size: (half width, length, height) of the fore and the hind paw. claw: how far claws stand out."""
    for (x, z), (half, length, high), bone in ((front, size[0], 'ForeFoot.L'), (hind, size[1], 'Foot.L')):
        low = [(x + a * half * .96, 0, z + b * length) for a, b, _ in PAW]; top = [(x + a * half * .80, high * c, z + length * (b * .82 - .16)) for a, b, c in PAW]
        m.shell('Paws', [np.array(low), np.array(top)], {bone: 1}, paint, mirror=True, caps=(0, high * .12))
        for a, b, _ in (PAW[2], PAW[4], PAW[6], PAW[8]) if claw else ():
            p = np.array([x + a * half * .90, high * .20, z + (b - .09) * length]); r = high * .11; v = [p + [r, -r, 0], p + [0, r, 0], p + [-r, -r, 0], p + [0, -high * .16, claw + .09 * length]]
            for k, bone_ in ((1, bone), (-1, bone[:-1] + 'R')): m.add('Claws', [q * [k, 1, 1] for q in v], [(0, 1, 2)[::-1], (0, 1, 3), (1, 2, 3), (2, 0, 3)], [{bone_: 1}] * 4, [(0, i) for i in range(4)], lambda *_: (horn, 0))


LOCKS = ((0, 0), (.05, .42), (.16, .74), (.32, .95), (.50, 1), (.68, .93), (.84, .70), (.95, .38), (1, 0))


def fur(m, part, rows, weights, paint, hang=(0, -.55, -.80), rough=.004, outline=LOCKS):
    """A coat that lies over neck or trunk. rows: (back, belly, half width, length of the locks, how far they stand out). length: one number, or one for each lock from back to belly."""
    out = []; hang = np.array(hang)
    for back, belly, width, long, fold in rows:
        r = ring(back, belly, width, outline); c = r.mean(0); n = len(r) // 4; long = np.broadcast_to(long, n)
        for i in range(len(r)): r[i] += (r[i] - c) * fold * (1 if i % 2 else -1) + hang * float(long[min(min(i, len(r) - i) // 2, n - 1)]) * ((1 if i % 2 else .1) * m.rng.uniform(.75, 1.2))
        out.append(r)
    m.shell(part, out, weights, paint, rough=rough, hold=(0,))


@dataclass
class Style(four.Style):
    walk: tuple = (1.339, 20, .60, .112)     # stride, frames, share on the ground, lift; feet should land on whole frames
    run: tuple = (4.50, 12, .1554, .1877)
    beat: float = .35                        # walk: the forefoot lands so long after the hind foot of its side
    beats: tuple = (1/6, 1/3, 1/2)           # gallop: second hind foot, forefeet
    step: tuple = (-.026, -.016)             # middle of the step of fore and hind feet; the hind paw meets the print of the forepaw
    bound: tuple = (-.10, .1052)             # the same in a gallop
    bob: tuple = (.0363, .72)                # gallop: how far the back goes up and down, when it is highest
    rock: tuple = (5.30, .46)                # gallop: how far the back rocks, when the front is lowest
    drop: tuple = (.0982, .0965)
    blade: tuple = (10, 13)                  # how far the shoulder blades swing in walk and gallop
    bend: float = 13                         # how much the back arches and stretches in a gallop
    carry: tuple = (12, 4, -14)              # neck, neck2, head in a walk
    meat: tuple = (9, 7, 46, 24, -36)        # eating: hips, chest, neck, neck2, head
    sky: tuple = (-2, -26, -16, -26)         # howl: chest, neck, neck2, head
    dead: tuple = ((0, 8, 0), (0, 4, 0), (12, 0, 24))
    lift: float = .30
    prop: tuple = (.17, .13)
    sit: float = -.60
    nest: tuple = ((.006, .035, .35, 4, -8, -8), (.055, .09, .20, 0, -24, 0))
    sag: float = -.36
    tall: bool = True
    long: float = .90
    flat: bool = False


def steady(p, neck, neck2, head, firm=1.):
    """Turn neck and head against the back, so that the eyes stay on their mark. The angles count from the rest pose, not from the chest."""
    back = sum(p.turns.get(b, (0, 0, 0))[0] for b in ('Hips', 'Spine', 'Chest')) * firm
    p.add(Neck=(neck - back, 0), Neck2=(neck2, 0), Head=(head, 0))


def soles(s, p):
    """A hind leg without a hock: the foot takes over its turn."""
    if s.flat:
        for k in ('LH', 'RH'):
            if k in p.limp: a = p.limp[k][1]; p.limp[k] = (p.limp[k][0], [a[0], a[1], tuple(x + y for x, y in zip(*limbs(a[2:], a[2:], 0)))])
    return p


def standing(s, t, T):
    """Hardly moves, but watches: scans to one side, tests the air, turns single ears."""
    p = Pose(); u = t / T; h = s.size; b = sin(tau * 3 * u); look = K(u, (0, 0), (.10, 0), (.19, 1), (.40, 1), (.52, -.7), (.74, -.7), (.86, 0), (1, 0)); sniff = bump(u, .53, .74)
    p.move += [K(u, (0, 0), (.32, .012), (.66, -.010), (1, 0)) * h, .0025 * h * b, 0]
    p.add(Hips=(0, 0, .8 * look), Spine=(-.5 * b, 2.0 * look), Chest=(.9 * b, 2.5 * look), Neck=(-.7 * b - 7 * sniff, 13 * look), Neck2=(-4 * sniff, 11 * look), Head=(-7 * sniff + 1.6 * sin(tau * 14 * u) * sniff, 9 * look, 3.5 * look),
          Jaw=(2.5 * bump(u, .56, .70), 0), Tail=(1.2 * b, 5 * sin(tau * u)), Tail2=(1.0 * b, 8 * (sin(tau * u - .8) + sin(.8) * cos(pi * u) ** 2)))
    ears(p, s, 20 * bump(u, .44, .56) - 7 * bump(u, .08, .40), 24 * bump(u, .14, .30) - 7 * bump(u, .52, .80))
    return p


def eating(s, t, T):
    """A forepaw holds the meat, the teeth grip it, body and neck pull back until a piece comes off, then it gulps."""
    p = Pose(); u = t / T; h = s.size; a, c, n, n2, hd = s.meat
    grip = K(u, (0, 0), (.06, 0), (.50, 1), (.55, 0), (1, 0)); jerk = sum(bump(u, x, x + .11) for x in (.08, .19, .30, .41)); up = bump(u, .50, .86); gulp = up * sin(tau * 9 * u); shake = sin(tau * 9 * u) * bump(u, .10, .50)
    pull = .35 * grip + .5 * jerk
    p.move += [.010 * h * sin(tau * u), h * (-.050 - .020 * pull), h * (.030 - .055 * pull)]
    p.add(Hips=(a - 2.5 * pull, 0), Spine=(2 + 2 * pull, 0), Chest=(c - 3 * up - 2 * pull, 3 * shake), Neck=(n - 7 * pull - 17 * up, 7 * shake + 5), Neck2=(n2 - 5 * pull - 8 * up, 6 * shake), Head=(hd + 9 * pull + 13 * up - 5 * gulp, 5 * shake, 11 * shake + 7 * up),
          Jaw=(9 - 4 * pull + 9 * abs(gulp) + 4 * bump(u, .92, 1.0) + 4 * bump(u, 0, .08), 0), Tail=(3 + 5 * pull, 6 * sin(tau * u)), Tail2=(3 * pull, 9 * sin(tau * u - .8)))
    ears(p, s, 24 + 14 * grip - 10 * up, 24 + 14 * grip - 16 * bump(u, .56, .74))
    p.feet = {'LF': dict(x=-.045 * h, z=.20 * h, blade=-7), 'RF': dict(x=-.035 * h, z=-.05 * h, blade=4), 'LH': dict(x=.02 * h, z=-.02 * h), 'RH': dict(x=-.03 * h, z=.07 * h)}
    return p


def walking(s, t, T):
    p = Pose(); u = t / T; h = s.size; stride, _, duty, lift = s.walk; w = tau * u; mid = duty / 2; q = s.calm
    rear, front = cos(2 * (w - tau * mid)), cos(2 * (w - tau * (mid + s.beat)))
    p.move += [.013 * h * cos(w - tau * mid), h * (-.052 + .008 * rear * q), .006 * h * sin(2 * w)]; pitch = -.8 * (front - rear) * q
    p.add(Hips=(pitch, -4.2 * cos(w) * q, 3.0 * cos(w - tau * mid) * q), Spine=(0, 3.4 * cos(w) * q, -1.6 * cos(w - tau * mid) * q), Chest=(-.4 * pitch, 3.2 * cos(w - tau * s.beat) * q, (2.4 * cos(w - tau * (mid + s.beat)) - 1.4 * cos(w - tau * mid)) * q),
          Neck=(0, -1.8 * cos(w - tau * s.beat)), Neck2=(0, -1.4 * cos(w - tau * s.beat)), Tail=(4 * s.tail, 6 * sin(w)), Tail2=(2, 9 * sin(w - .9)))
    a, b, c = s.carry; steady(p, a + 2.4 * s.nod * front, b + 1.2 * s.nod * cos(2 * (w - tau * (mid + s.beat + .04))), c - 3.0 * s.nod * cos(2 * (w - tau * (mid + s.beat + .06))))
    ears(p, s, 5 + 3 * sin(2 * w))
    for leg, off in (('LH', 0), ('LF', s.beat), ('RH', .5), ('RF', .5 + s.beat)):
        fore = leg[1] == 'F'; f = feet_cycle((u - off) % 1, stride * h, duty, lift * h, heel=30 if fore else 26, back=66 if fore else 50, reach=s.step[not fore] * h, land=-5)
        g = f.pop('swing'); f['fold'] = (58 if fore else -10) * g; f['blade'] = -f['z'] / (stride * h / 2) * s.blade[0]; f['x'] = (-1 if leg[0] == 'L' else 1) * .034 * h; p.feet[leg] = f
    return p


def running(s, t, T):
    """Gallop: hind feet, forefeet, then one flight with all legs gathered under the arched back."""
    p = Pose(); u = t / T; h = s.size; stride, n, duty, lift = s.run; c = lambda at: cos(tau * (u - at)); q = s.calm
    p.move += [0, h * (-.080 + s.bob[0] * c(s.bob[1]) + .008 * cos(2 * tau * (u - .30))), .012 * h * c(.60)]
    pitch = 1.5 + s.rock[0] * c(s.rock[1]) * q; arch = c(.93); a, b, d = s.carry; e = s.bend
    p.add(Hips=(pitch - e * arch, 0, 1.6 * c(.05)), Spine=(e * 1.05 * arch, 0), Chest=(.62 * e * arch, 0, -1.6 * c(.05)), Tail=(58 + 13 * c(.22), 3 * c(.1)), Tail2=(10 + 15 * c(.44), 4 * c(.25)))
    steady(p, a - 1 + 3.5 * c(.60), b - 2 * c(.72), d + 3 - 2.5 * c(.64), firm=.85); ears(p, s, 34 + 5 * c(.5))
    for leg, off in (('LH', 0), ('RH', s.beats[0]), ('LF', s.beats[1]), ('RF', s.beats[2])):
        fore = leg[1] == 'F'; ph = (u - round(off * n) / n) % 1; f = drop(feet_cycle(ph, stride * h, duty, lift * h, heel=40 if fore else 34, back=92 if fore else 76, reach=s.bound[not fore] * h, land=-5), ph, duty, n, s.drop[not fore] * h)
        g = f.pop('swing'); f['fold'] = (74 if fore else -14) * g; f['blade'] = -f['z'] / (stride * h * duty / 2) * s.blade[1]; f['x'] = (-1 if leg[0] == 'L' else 1) * .036 * h; p.feet[leg] = f
    return p


def flight(p, s, k, t, T, fore, hind, up, ahead, behind):
    """Feet of a jump: first tucked, then the forelegs reach out and the hind legs trail. They land in their places; the body comes after them.
    fore, hind: (leaves, lands) in seconds; up: how far the body rises; ahead, behind: how far the feet go out."""
    h = s.size
    for i, leg in enumerate(FEET):
        o = .022 * (i % 2)
        if leg[1] == 'F':
            a, b = fore[0] + o, fore[1] + o; m = lambda x: a + (b - a) * x
            p.feet[leg] = dict(y=h * k((0, 0), (a, 0), (m(.32), .75 * up + .25), (m(.62), .85 * up + .20), (b, 0), (T, 0)), z=h * k((0, 0), (a, 0), (m(.30), .05), (m(.66), ahead), (b, 0), (T, 0)), pitch=k((0, 0), (a - .06, 0), (m(.28), 84), (m(.66), 16), (m(.90), -6), (b, 0), (T, 0)),
                               fold=k((0, 0), (a, 0), (m(.30), 66), (m(.66), 4), (b, 0), (T, 0)), blade=k((0, 0), (a, 4), (m(.62), -20), (b, -8), (b + .22, 0), (T, 0)))
        else:
            a, b = hind[0] + o, hind[1] + o; m = lambda x: a + (b - a) * x
            p.feet[leg] = dict(y=h * k((0, 0), (a, 0), (m(.36), .72 * up + .12), (m(.70), .55 * up + .20), (b, 0), (T, 0)), z=h * k((0, 0), (a, 0), (m(.34), -behind), (m(.80), .05), (b, 0), (T, 0)), pitch=k((0, 0), (a - .16, 0), (a, 42), (m(.34), 104), (m(.78), 38), (b, 0), (T, 0)), fold=k((0, 0), (a, 0), (m(.66), -18), (b, 0), (T, 0)))


def leaping(s, t, T):
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); up = s.lift
    p.move += [0, h * k((0, 0), (.17, -.17), (.31, .05), (.46, up), (.61, .01), (.75, -.14), (.90, -.010), (T, 0)), h * k((0, 0), (.17, -.07), (.34, .08), (.50, .02), (.62, -.12), (.72, -.08), (.88, .008), (T, 0))]
    p.add(Hips=(k((0, 0), (.16, 3), (.31, -22), (.45, -5), (.60, 14), (.74, 2), (T, 0)), 0), Spine=(k((0, 0), (.17, 9), (.36, -9), (.54, 6), (.74, 9), (T, 0)), 0), Chest=(k((0, 0), (.17, 5), (.36, -7), (.54, 4), (.74, 4), (T, 0)), 0),
          Tail=(k((0, 0), (.18, -8), (.40, 52), (.58, 58), (.80, 12), (T, 0)), 0), Tail2=(k((0, 0), (.22, -8), (.46, 18), (.66, 30), (.86, -6), (T, 0)), 0))
    steady(p, k((0, 0), (.17, 17), (.34, 8), (.60, 13), (.75, 18), (T, 0)), k((0, 0), (.18, 4), (T, 0)), k((0, 0), (.17, -14), (.36, -8), (.60, -12), (.76, -13), (T, 0)), .8); ears(p, s, k((0, 0), (.14, 26), (.62, 30), (T, 0)))
    flight(p, s, k, t, T, (.20, .60), (.33, .71), up, .32, .36); return p


BITE = .42


def striking(s, t, T):
    """The weight sinks onto the haunches and the head draws in; then it goes forward and low, the jaws snap and shake."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); e = BITE; shake = sin(tau * 4.5 * (t - e - .02)) * bump(t, e + .02, e + .40)
    p.move += [.010 * h * shake, h * k((0, 0), (.30, -.125), (e, -.110), (.58, -.095), (.80, -.020), (T, 0)), h * k((0, 0), (.31, -.190), (e, .255), (.52, .185), (.64, .150), (.84, .015), (T, 0))]
    p.add(Hips=(k((0, 0), (.31, -3), (e, 4), (.6, 3), (T, 0)), 0), Spine=(k((0, 0), (.31, 9), (e, -4), (.6, 0), (T, 0)), 0), Chest=(k((0, 0), (.31, 2), (e, 4), (.6, 4), (T, 0)), 4 * shake), Jaw=(k((0, 0), (.22, 5), (e - .11, 24), (e - .035, 46), (e + .03, 5), (.62, 5), (.76, 2), (T, 0)), 0),
          Tail=(k((0, 0), (.28, 26), (e, 58), (.60, 44), (.84, 10), (T, 0)), 0), Tail2=(k((0, 0), (.33, 6), (e + .06, 24), (.70, 8), (T, 0)), 0))
    steady(p, k((0, 0), (.30, -24), (e, 22), (.62, 11), (.80, 3), (T, 0)), k((0, 0), (.30, 32), (e, -1), (.58, 6), (T, 0)), k((0, 0), (.30, -8), (e, -26), (e + .06, -17), (.60, -14), (.80, -3), (T, 0)), .8)
    p.add(Neck=(0, 7 * shake), Neck2=(0, 7 * shake), Head=(0, 5 * shake, 13 * shake)); ears(p, s, k((0, 0), (.18, 46), (.62, 46), (T, 0)))
    p.feet['LF'] = step(t, .27, e, .075 * h, 46, 34) | dict(z=.28 * h * k((0, 0), (.27, 0), (e, 1), (.70, 1), (.88, 0), (T, 0)), blade=k((0, 0), (.30, 5), (e, -14), (.7, -8), (T, 0)))
    if t > .66: p.feet['LF'] |= step(t, .70, .88, .05 * h, 36, 26)
    p.feet['RF'] = dict(blade=k((0, 0), (.30, -8), (e, 12), (.6, 10), (T, 0)), pitch=k((0, 0), (.33, 0), (e, 16), (.60, 12), (.76, 0), (T, 0)))
    for leg, x in (('LH', 26), ('RH', 20)): p.feet[leg] = dict(pitch=k((0, 0), (.31, 0), (e, x), (.58, x * .8), (.80, 0), (T, 0)))
    return p


LAND = .74


def pouncing(s, t, T):
    """Deep crouch with a trembling tail, a long flight stretched out with the forelegs ahead; the jaws close as the paws come down on the prey."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); e = LAND; up = 1.35 * s.lift; wag = sin(tau * 5 * t) * bump(t, .10, .36)
    p.move += [0, h * k((0, 0), (.24, -.215), (.35, -.235), (.46, .04), (.60, up), (e, .13), (.90, -.165), (1.06, -.09), (1.26, -.008), (T, 0)), h * k((0, 0), (.33, -.14), (.47, .12), (.62, .10), (e, -.05), (.90, -.10), (1.14, .012), (T, 0))]
    p.add(Hips=(k((0, 0), (.30, 3), (.37, 2), (.47, -26), (.59, -8), (e, 14), (.90, 5), (1.06, -3), (T, 0)), 0), Spine=(k((0, 0), (.32, 8), (.50, -13), (.64, -8), (e, 4), (.94, 10), (T, 0)), 0), Chest=(k((0, 0), (.32, 2), (.50, -8), (.64, -4), (e, 5), (.94, 5), (T, 0)), 0),
          Jaw=(k((0, 0), (.36, 3), (.52, 15), (e - .06, 42), (e + .01, 6), (1.0, 5), (T, 0)), 0), Tail=(k((0, 0), (.32, 20), (.52, 58), (.72, 70), (.94, 22), (T, 0)), 2.5 * wag), Tail2=(k((0, 0), (.34, 8), (.56, 14), (.80, 26), (1.02, -6), (T, 0)), 5 * sin(tau * 5 * t - .8) * bump(t, .10, .36)))
    steady(p, k((0, 0), (.30, 27), (.48, 8), (.60, 8), (e, 27), (.92, 20), (T, 0)), k((0, 0), (.32, 5), (.5, -2), (e, 2), (T, 0)), k((0, 0), (.30, -25), (.50, -10), (e - .06, -24), (e, -12), (.92, -8), (T, 0)), .8)
    ears(p, s, k((0, 0), (.20, -4), (.36, 6), (.52, 44), (.90, 40), (T, 0))); flight(p, s, k, t, T, (.36, .78), (.47, .90), up, .52, .46)
    return p


CALL = .58


def howling(s, t, T):
    """Draws breath, throws the neck up, the call swells, wavers and falls; then the head comes down slowly."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); e = CALL; up = k((0, 0), (.24, -.16), (e, 1), (1.98, 1), (T, 0)); call = k((0, 0), (e - .05, 0), (e + .34, 1), (1.45, .92), (1.98, .30), (2.12, 0), (T, 0)); q = sin(tau * 5.5 * t) * call; c, n, n2, hd = s.sky
    p.move += [0, h * (-.060 * up - .008 * call), h * (-.030 * up)]
    p.add(Hips=(-3 * up, 0), Spine=(-1.0 * up + 1.2 * call, 0), Chest=(c * up + .3 * q, 0), Neck=(n * up - 3 * call + .7 * q, 0), Neck2=(n2 * up - 2 * call, 0), Head=(hd * up - 4 * call + .5 * q, 0), Jaw=(5 * up + 15 * call + .6 * q if up > 0 else 0, 0), Tail=(-3 * up, 3 * sin(tau * t / T)), Tail2=(5 * up, 4 * sin(tau * t / T)))
    ears(p, s, 50 * max(0, up))
    for leg in FEET: p.feet[leg] = dict(blade=-4 * up) if leg[1] == 'F' else {}
    return p


def casting(s, t, T):
    """Growls at its mark: forelegs wide, back low in front, neck stretched, tail stiff."""
    p = Pose(); u = t / T; h = s.size; b = sin(tau * u); q = sin(tau * 9 * u)
    p.move += [0, h * (-.085 + .005 * b), h * (-.05 + .004 * b)]
    p.add(Hips=(4 + .4 * b, 0), Spine=(5, 0), Chest=(1 + .3 * q, 0), Jaw=(13 + 1.5 * b + .5 * q, 0), Tail=(50 + 1.2 * q, 2 * b), Tail2=(16 + 1.5 * q, 0)); steady(p, 13 + 1.0 * b, 3, -19 + .5 * q); ears(p, s, 40 + 3 * q)
    for leg in FEET:
        m = 1 if leg[0] == 'L' else -1; p.feet[leg] = dict(x=m * (.055 if leg[1] == 'F' else .035) * h, z=(.12 + .04 * m if leg[1] == 'F' else -.07 + .05 * m) * h, blade=-7 if leg[1] == 'F' else 0)
    return p


def hurt(s, t, T):
    p = Pose(); h = s.size; k = lambda *a: K(t / T, *a)
    p.move += [h * k((0, 0), (.24, -.05), (.6, .010), (1, 0)), h * k((0, 0), (.26, -.13), (.55, -.04), (.8, .002), (1, 0)), h * k((0, 0), (.24, -.10), (.65, -.01), (1, 0))]
    p.add(Hips=(k((0, 0), (.24, -5), (.6, 1), (1, 0)), 0, k((0, 0), (.24, 8), (.6, -2), (1, 0))), Spine=(k((0, 0), (.24, 12), (.7, 1), (1, 0)), k((0, 0), (.24, -10), (.7, 1), (1, 0))), Chest=(k((0, 0), (.24, 4), (1, 0)), k((0, 0), (.24, -8), (.65, 2), (1, 0)), k((0, 0), (.24, 5), (1, 0))),
          Neck=(k((0, 0), (.22, 9), (.5, 6), (1, 0)), k((0, 0), (.26, -22), (.7, 5), (1, 0))), Neck2=(k((0, 0), (.22, 9), (.5, 3), (1, 0)), k((0, 0), (.26, -16), (.7, 3), (1, 0))), Head=(k((0, 0), (.2, -14), (.45, 4), (1, 0)), k((0, 0), (.3, -14), (1, 0)), k((0, 0), (.24, 20), (.6, -5), (1, 0))),
          Jaw=(k((0, 0), (.16, 24), (.5, 5), (1, 0)), 0), Tail=(k((0, 0), (.28, -24), (.7, -12), (1, 0)), 0), Tail2=(k((0, 0), (.34, -34), (.75, -12), (1, 0)), 0)); ears(p, s, k((0, 0), (.16, 58), (.6, 44), (1, 0)))
    a = bump(t / T, .06, .52); p.feet['LF'] = dict(y=.12 * h * a, fold=52 * a, pitch=40 * a); a = bump(t / T, .42, .85); p.feet['RH'] = dict(y=.05 * h * a, pitch=20 * a)
    return p


def falling(s, t, T): return soles(s, four.buckling(s, t, T))


# lying on the chest: forearms flat on the ground, hind feet beside the belly
DOWN = {'LF': [4, (10, 0, 5), -96, 4, 82], 'RF': [4, (10, 0, -5), -96, 4, 82], 'LH': [(-44, 0, 10), 88, -112, 68], 'RH': [(-44, 0, -10), 88, -112, 68]}


def rising(s, t, T): return soles(s, four.rising_front(s, t, T, DOWN))


def clips(s):
    """name: (function, frames, loops, more). Frames count both ends."""
    return {'Standing': (standing, 151, True, {}), 'Eating': (eating, 121, True, {}), 'Walking': (walking, s.walk[1] + 1, True, pace(s, s.walk)), 'Running': (running, s.run[1] + 1, True, pace(s, s.run)), 'Leaping': (leaping, 31, False, dict(air=aloft(leaping, s, 31))),
            'Striking': (striking, 31, False, dict(hits=[BITE], by='Mouth')), 'Casting': (casting, 61, True, {}), 'Hurt': (hurt, 16, False, {}), 'Falling': (falling, 37, False, {}), 'Rising': (rising, 49, False, {})}


def wolves(s):
    return clips(s) | {'Pounce': (pouncing, 43, False, dict(air=aloft(pouncing, s, 43), hits=[LAND], by='Mouth')), 'Howl': (howling, 79, False, dict(hits=[CALL], by='Mouth'))}
