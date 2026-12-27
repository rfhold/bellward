"""Bats: wings of skin on finger bones, and a build for a mob that has only Flying, Gliding, Hanging and Falling.
Wing is the upper arm, Wing2 the forearm, Wing3 to Wing5 the fingers. They fold in the plane of the wing. Lengths in clips are metres times s.size."""
import json
import os
import pathlib
from dataclasses import dataclass
from math import cos, sin, tau

import numpy as np

import finish
import pack
from motion import K, bump, smooth
from rig import Pose, Rig, rx, ry, rz, skin
from four import angles

FOLD = 62, -98, 104, 60, 28     # upper arm, forearm, three fingers
WRAP = 4, -49, 116, 74, 43      # the same when it hangs: low wrists, the skin lies round the body


@dataclass
class Style:
    size: float
    rig: Rig
    beat: tuple = (8, 5, 48, 6)   # frames of a beat, beats a round, degrees each way, middle
    speed: float = 6.
    grip: float = .16             # height of the feet when it hangs
    low: float = .0               # how far the hips sink when it lies


def wing(p, fold=0., flap=0., sweep=0., twist=0., bend=0., spread=0., only='LR', by=FOLD):
    """fold 0 open to 1 shut. flap lifts, sweep brings forward, twist lowers the front edge, bend lifts the outer half, spread opens the fingers wider."""
    f = by; R = [rz(flap) @ ry(f[0] * fold - sweep) @ rx(twist), rz(bend) @ ry(f[1] * fold), rz(bend * .6) @ ry(f[2] * fold - spread), rz(bend * .5) @ ry(f[3] * fold), rz(bend * .3) @ ry(f[4] * fold + spread)]
    for s in only:
        for n, m in zip(('Wing', 'Wing2', 'Wing3', 'Wing4', 'Wing5'), R): a, b, c = angles(m); p.turns[f'{n}.{s}'] = (a, b, c) if s == 'L' else (a, -b, -c)


def flying(s, t, T):
    """Never quite straight: it bobs with each beat and tips from side to side."""
    p = Pose(); u = t / T; n, beats, amp, mid = s.beat; w = tau * u; v = u * beats % 1; q = tau * v; up = bump(v, .46, 1.); a = 1 + .10 * sin(w); h = s.size
    p.move += [.05 * h * sin(w), h * (-.10 * sin(q) + .05 * sin(2 * w)), 0]; p.add(Hips=(-5 + 5 * cos(q - .6), 7 * cos(w), 12 * sin(w)), Chest=(-3 * cos(q - .6), 0), Neck=(3, 5 * sin(w)), Head=(4 - 3 * cos(q), 4 * sin(2 * w), -7 * sin(w)), Tail=(8 * sin(q), 0), Jaw=(5, 0))
    wing(p, .46 * up, mid + amp * a * cos(q), 9 - 12 * cos(q), 8 * bump(v, -.04, .5) - 14 * up, 13 * bump(v, .02, .52) - 26 * up, 5 * bump(v, 0, .5))
    for x, m in (('.L', 1), ('.R', -1)): p.turns['Thigh' + x] = (6 * sin(q), m * 8, 0)
    return p


def gliding(s, t, T):
    p = Pose(); u = t / T; w = tau * u; h = s.size; q = sin(tau * 5 * u); p.move += [0, .05 * h * sin(2 * w), 0]
    p.add(Hips=(-2, 4 * sin(w), 13 * sin(w)), Neck=(2, 0), Head=(3, 12 * sin(w), -8 * sin(w)), Tail=(2 * q, 0)); wing(p, .05 + .04 * sin(2 * w), 9 + 1.5 * q, 4, 2, 4 + 2 * q, 3); return p


def pin(s, p, at):
    """Moves the hips so that the feet hold on at this height."""
    R = {k: np.eye(3) for k in s.rig.names} | {k: ry(b) @ rx(a) @ rz(c) for k, (a, b, c) in p.turns.items()}; W, P = s.rig.world(R, np.zeros(3))
    p.move = np.array([0, at, 0]) - (P['Foot.L'] + W['Foot.L'] @ s.toe + P['Foot.R'] + W['Foot.R'] @ (s.toe * [-1, 1, 1])) / 2; return p


def hanging(s, t, T):
    """Head down, wrapped in its wings, sways, looks up once and settles its wings."""
    p = Pose(); u = t / T; b = sin(tau * 3 * u); look = K(u, (0, 0), (.30, 0), (.38, 1), (.60, 1), (.70, 0), (1, 0)); shrug = bump(u, .66, .78) + .6 * bump(u, .76, .88)
    p.add(Hips=(90 + 3 * sin(tau * 2 * u), 180 + 5 * sin(tau * u), 0), Chest=(4 + .8 * b, 0), Neck=(12 - 34 * look, 0), Head=(18 - 30 * look, 26 * bump(u, .40, .52) - 26 * bump(u, .50, .64), 0), Jaw=(12 * bump(u, .42, .56), 0), Tail=(20, 0))
    wing(p, 1 - .10 * shrug, -95 + 1.2 * b + 20 * shrug, 0, 0, 0, by=WRAP); return pin(s, p, s.grip)


def falling(s, t, T):
    """A wing gives way, it tumbles over its side and drops flat with its wings half shut. Starts from the first pose of Flying at rest height."""
    p = Pose(); k = lambda *a: K(t, *a); e = flying(s, 0, 1.); h = s.size; twitch = bump(t, .72, .90)
    p.move += [0, h * k((0, 0), (.14, .10), (.44, .30), (.62, s.low), (.70, s.low + .04), (.78, s.low), (T, s.low)), h * k((0, 0), (.6, -.10), (T, -.10))]
    p.add(Hips=(k((0, 0), (.2, -28), (.46, 24), (.62, 0), (T, 0)), k((0, 0), (.62, 34), (T, 36)), k((0, 0), (.20, 60), (.60, 366), (T, 366))), Neck=(k((0, 3), (.2, -20), (.62, 10), (T, 6)), 0), Head=(k((0, 1), (.2, -16), (.62, 8), (T, 4)), k((0, 0), (.6, 24), (T, 24)), 0), Jaw=(k((0, 5), (.12, 26), (.6, 10), (T, 9)), 0))
    wing(p, k((0, 0), (.16, .15), (.44, .62), (.62, .20), (T, .30)), k((0, 54), (.20, 44), (.44, 36), (.62, 8), (.74, -2), (T, -4)), 0, 0, k((0, 0), (.3, 16), (.62, 6), (.8, -1), (T, 0)) + 5 * twitch, only='L')
    wing(p, k((0, 0), (.14, .55), (.44, .72), (.62, .42), (T, .50)), k((0, 54), (.18, -20), (.44, 30), (.62, 12), (.74, -2), (T, -4)), 0, 0, k((0, 0), (.3, -14), (.62, 8), (.8, 0), (T, 0)), only='R')
    x = 1 - smooth(t / .12)
    if x > 0:
        import bird
        bird.toward(p, e, x)
    return p


def bats(s):
    n = s.beat[0] * s.beat[1]; far = lambda f: dict(stride=round(s.speed * f / 30, 4), speed=s.speed)
    return {'Flying': (flying, n + 1, True, far(n)), 'Gliding': (gliding, 91, True, far(90)), 'Hanging': (hanging, 181, True, dict(grip=s.grip)), 'Falling': (falling, 34, False, {})}


def build(here, kind, model, rig, table, style, anchors, extras, bare=()):
    parts = model.join(rig.names, bare=bare); assert len(rig.names) <= 30; clips, poses = finish.pose_all(rig, parts, style, table(style)); rep = finish.test(rig, parts, clips, poses)
    body = lambda f: np.concatenate([skin(rig, p, *f) for p in parts.values()]); gap = np.linalg.norm(body(clips['Flying'][0][0]) - body(clips['Falling'][0][0]), axis=1).max() * 1000
    print('SEAM' if gap > 1 else 'seam', 'Falling', round(float(gap), 2), 'mm'); more = dict(kind=kind) | extras
    out = pathlib.Path(os.environ.get('ANIMAL_OUT', here)) / f'{kind}.glb'; pack.pack(out, kind, rig, parts, clips, anchors, more); print('PARTS', {k: len(p['f']) for k, p in parts.items()})
    if 'ANIMAL_REPORT' in os.environ: pathlib.Path(os.environ['ANIMAL_REPORT'], f'{kind}.json').write_text(json.dumps(dict(triangles=sum(len(p['f']) for p in parts.values()), parts={k: len(p['f']) for k, p in parts.items()}, joints=rig.names, extras=more, clips=rep), indent=1))
