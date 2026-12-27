"""Birds beside the raven: more clips on top of bird.flyers, for a pigeon, a parrot and an owl. Lengths in clips are shares of the height."""
from dataclasses import dataclass, replace
from math import cos, pi, sin, tau

import numpy as np

import bird
from bird import angles, bump, drop, feet_cycle, flyers, flying, glances, level, limbs, neck, strokes, tail, toward
from motion import K, smooth
from rig import Pose


@dataclass
class Percher(bird.Flyer):
    dash: tuple = (1.45, 12, .42, .13)   # stride, frames, share on the ground, lift of the run
    down: tuple = (-.60, .16, 52)        # head at the food: up, ahead, pitch
    stoop: float = 38                    # how far the body tips for it


def go(s, q): return dict(stride=round(q[0] * s.size, 4), speed=round(q[0] * s.size * 30 / q[1], 3))


def pecking(s, t, T):
    """Quick pecks at grain, a step to the side, a look round."""
    p = Pose(); u = t / T; h = s.size; a, b, c = s.down
    dip = K(u, (0, 0), (.07, 1), (.40, 1), (.48, .25), (.55, 1), (.74, 1), (.84, 0), (1, 0)); peck = sum(bump(u, x, x + .07) for x in (.06, .145, .23, .315, .55, .635))
    p.move += [.012 * h * sin(tau * u), -.095 * h * dip, -.02 * h * dip]
    p.add(Hips=(s.stoop * dip + 3 * peck, 0, 1.5 * sin(tau * u)), Chest=(5 * dip, 0), Jaw=(15 * sum(bump(u, x - .02, x + .04) for x in (.06, .145, .23, .315, .55, .635)), 0)); tail(s, p, -9 * dip + 4 * peck)
    q = glances(u, .03, (.0, (0, 0, 0, 0, 0)), (.86, (.02, 0, -3, 34, 8)), (.95, (0, 0, 0, 0, 0))); aside = K(u, (0, 0), (.42, 0), (.50, 14), (.72, 14), (.84, 0), (1, 0))
    neck(s, p, a * dip + .13 * (1 - peck) * dip + q[0], b * dip + .03 * peck + q[1], c * dip + 14 * peck + q[2], aside + q[3], q[4])
    p.feet = {'L': dict(z=.07 * h), 'R': dict(z=-.05 * h)}; return p


def scurrying(s, t, T):
    """Runs with quick steps, body low and level, the head held ahead."""
    p = Pose(); u = t / T; h = s.size; stride, n, duty, lift = s.dash; w = tau * u; mid = duty / 2; c = cos(w - tau * mid); two = 2 * (w - tau * mid)
    p.move += [.028 * h * c, h * (-.060 - .020 * cos(two)), 0]; p.add(Hips=(9 + 1.5 * cos(two - .8), -6 * cos(w), -3.5 * c), Chest=(-2, 4 * cos(w), 2 * c)); tail(s, p, -4 + 2.5 * cos(two), 4 * cos(w))
    neck(s, p, -.06 - .010 * cos(two), .08 + .020 * cos(two - .9), 5 + 2 * cos(two)); s.wing.open(p, .05, 3)
    for leg, off, m in (('L', 0, 1), ('R', .5, -1)):
        ph = (u - off) % 1; f = drop(feet_cycle(ph, stride * h, duty, lift * h, heel=48, back=76, reach=.02 * h, land=2), ph, duty, n, .045 * h); q = f.pop('swing'); f['fold'] = -12 * q; f['x'] = -m * .035 * h; p.feet[leg] = f
    return p


def pigeons(s):
    t = flyers(s) | {'Eating': (pecking, 121, True, {}), 'Running': (scurrying, s.dash[1] + 1, True, go(s, s.dash))}; del t['Snatch']; return t


def talking(s, t, T):
    """Bows twice, sways from foot to foot with its shoulders raised, the bill opens and shuts as in speech."""
    p = Pose(); u = t / T; h = s.size; bow = bump(u, .02, .20) + .8 * bump(u, .19, .36); say = K(u, (0, 0), (.38, 0), (.46, 1), (.90, 1), (1, 0)); way = sin(tau * 2 * u) * (.45 + .55 * say)
    jaw = sum(a * bump(u, x, x + d) for x, d, a in ((.03, .06, 16), (.21, .06, 14), (.42, .05, 22), (.48, .04, 13), (.53, .06, 25), (.62, .04, 15), (.67, .04, 12), (.72, .07, 26), (.83, .05, 16)))
    p.move += [.085 * h * way, h * (-.11 * bow - .02 * say + .008 * sin(tau * 4 * u) * say), 0]
    p.add(Hips=(34 * bow - 8 * say, 0, 10 * way), Chest=(6 * bow, 0, 3 * way), Jaw=(jaw, 0)); tail(s, p, -6 * bow + .16 * jaw, 0, -3 * way, .55 * say)
    neck(s, p, -.36 * bow + .06 * say, .16 * bow + .02 * say, 36 * bow - 8 * say + .18 * jaw, 22 * way * say, 20 * way)
    s.wing.open(p, .30 * say + .10 * bow, 14 * say + 5 * bow); return p


def fanning(s, t, T):
    """mantling for a bird that stands upright: it bows until the wings lie open to the sky."""
    p = Pose(); u = t / T; h = s.size; b = sin(tau * u); g = sin(tau * 7 * u); lean = s.axis - 17
    p.move += [0, h * (-.070 + .006 * b), h * (-.05 + .003 * b)]; p.add(Hips=(lean + .8 * b, 0), Jaw=(15 + 3 * b, 0)); tail(s, p, 12 + 1.2 * g, 0, 0, .9)
    neck(s, p, -.30 + .008 * b, .17 + .004 * b, 6 - 2 * b); s.wing.open(p, .97, 12 + 3 * b + .8 * g, 12, hand=6 + 2 * sin(tau * u - .7) + g, twist=-8, tip=9 + 2 * g)
    p.feet = {'L': dict(x=.05 * h, z=.05 * h), 'R': dict(x=-.05 * h, z=-.04 * h)}; return p


def parrots(s):
    t = flyers(s) | {'Running': (scurrying, s.dash[1] + 1, True, go(s, s.dash)), 'Casting': (fanning, 61, True, {}), 'Talk': (talking, 121, True, {})}; del t['Snatch']; return t


def tearing(s, t, T):
    """Stands on its prey, bends far down, tears upward, swallows with the head up, looks round."""
    p = Pose(); h = s.size; k = lambda *a: K(t, (0, 0), *a, (T, 0)); down = k((.20, 0), (.55, 1), (1.30, 1), (1.55, .45), (1.80, 1), (2.10, 1), (2.50, 0))
    tug = bump(t, .66, .96) + k((1.02, 0), (1.26, 1), (1.46, 0)) + .8 * bump(t, 1.84, 2.10); gulp = bump(t, 2.52, 2.84) + .7 * bump(t, 2.84, 3.10); a, b, c = s.down
    p.move += [0, h * (-.17 * down + .03 * tug), -.07 * h * down]
    p.add(Hips=(s.stoop * down - 9 * tug - 4 * gulp, 0), Chest=(12 * down - 4 * tug, 0), Jaw=(9 * tug + 18 * gulp, 0)); tail(s, p, -6 * down + 5 * tug)
    q = glances(t, .14, (.0, (0, .02, 6, 20, 12)), (.20, (0, 0, 0, 0, 0)), (3.20, (0, 0, 0, -60, 0)), (3.66, (0, 0, 0, 0, 0)))
    neck(s, p, a * down + .07 * tug + .02 * gulp + q[0], b * down - .06 * tug + q[1], c * down - 16 * tug - 30 * gulp + q[2], q[3], q[4]); s.wing.open(p, .16 * down + .06 * tug, 10 * down)
    p.feet = {'L': dict(z=.03 * h), 'R': dict(z=-.02 * h)}; return p


def turning(s, t, T):
    """The body stays, the head goes slowly far round to its back, rests there, comes home and past the other shoulder."""
    p = Pose(); u = t / T; h = s.size; b = sin(tau * 3 * u); k = lambda *a: K(u, (0, 0), *a, (1, 0)); yaw = k((.06, 0), (.30, 165), (.50, 165), (.70, -70), (.82, -70), (.97, 0))
    p.move += [0, .003 * h * b, 0]; p.add(Hips=(-.5 * b, 0), Chest=(.8 * b, 4 * yaw / 165)); tail(s, p, .8 * b); neck(s, p, .015 * abs(yaw) / 165, 0, 4 * k((.32, 0), (.38, 1), (.46, 1), (.52, 0)), yaw, 0); s.wing.open(p, 0); return p


STOOP = .80


def diving(s, t, T):
    """Tips over, falls without a beat on half closed wings, throws the feet ahead at the last moment, strikes, stands over it with wings up."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); e = flying(s, 0, 1.); d = STOOP
    p.move += [0, s.rise * (1 - min(1, t / d) ** 1.7) + h * k((d, 0), (d + .09, -.17), (d + .34, -.10), (T, 0)), h * k((0, 0), (.3, .06), (d, -.10), (d + .12, .02), (T, 0))]
    p.add(Hips=(k((0, s.axis), (.28, s.axis + 24), (.46, s.axis + 14), (d - .08, -20), (d + .10, 12), (d + .40, 8), (T, 0)), 0), Jaw=(12 * bump(t, d + .1, d + .5), 0))
    neck(s, p, k((0, s.ahead[0]), (.45, s.ahead[0] - .05), (d - .08, .0), (d + .10, -.10), (d + .4, -.05), (T, 0)), k((0, s.ahead[1]), (.45, .20), (d - .08, .10), (d + .10, .10), (T, 0)), k((0, 2), (.3, 10), (d, 26), (d + .5, 14), (T, 0)))
    s.wing.open(p, k((0, 1), (.26, .72), (.48, .74), (d - .10, 1), (d + .42, .92), (T - .06, 0)), k((0, sum(s.beat[2:])), (.24, 22), (.48, 20), (d - .06, 52), (d + .10, 34), (d + .42, 26), (T - .10, 4), (T, 0)), k((0, -5), (.26, -14), (.5, -10), (d, 16), (T, 0)), hand=k((0, 0), (d - .1, 0), (d + .06, 14), (T - .2, 0)), twist=k((0, 0), (.5, 0), (d, -20), (d + .4, -8), (T, 0)), tip=k((0, 0), (.3, 8), (d, 14), (T - .1, 0)))
    tail(s, p, k((0, -4), (.4, -6), (d - .1, 14), (d + .14, 6), (T, 0)), 0, 0, k((0, .30), (.3, .1), (d - .2, 1), (d + .4, .7), (T, 0))); on = 1 - smooth((t - d + .05) / .06)
    if on > 0:
        for leg in 'LR': p.limp[leg] = (on, limbs(s.legs, [(-58, 0, 0), 18, 12, -34], k((.34, 0), (d - .10, 1))))
    e.move[1] += s.rise; return toward(p, e, 1 - smooth(t / .20))


def hacking(s, t, T):
    """hammering, a little deeper in the knees as it draws back."""
    p = bird.hammering(s, t, T); p.move[1] -= .035 * s.size * bump(t, .10, .50); return p


def shallow(fn):
    """A crouch that short legs can fold to."""
    def go(s, t, T):
        p = fn(s, t, T); low = -.07 * s.size
        if p.move[1] < low: p.move[1] = low + .25 * (p.move[1] - low)
        return p
    return go


def owls(s):
    t = flyers(s); t |= {k: (shallow(t[k][0]), *t[k][1:]) for k in ('Leaping', 'Landing')} | {'Eating': (tearing, 121, True, {}), 'Striking': (hacking, 31, False, dict(hits=[bird.PECK], by='Mouth')), 'Casting': (fanning, 61, True, {}), 'Turn': (turning, 181, False, {}), 'Dive': (diving, 52, False, dict(rise=s.rise, air=bird.off_ground(diving, s, 52), hits=[STOOP], by='Claws'))}; del t['Snatch']; return t
