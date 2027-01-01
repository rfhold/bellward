"""Bodies with pincers on eight legs of two joints, so that arms and tail fit into 30 joints: scorpion and crab.
Lengths in clips are shares of the height of the back, as in many.py."""
import cmath
from dataclasses import dataclass
from math import acos, atan2, cos, degrees, hypot, pi, radians, sin, tau

import numpy as np

import finish
import many
import pack
import rig
from many import about, along, each, limp, stand
from motion import K, bump, feet_cycle, smooth
from rig import Leg, Pose, between, rx, ry, turn
from shape import tube


def legs(J, pairs, parent='Hips'):
    """Adds the two joints of each leg to J and returns the legs L1 .. R4. pairs, from front to back: (base, toe as (x, z), knee as (share of the way out, height))."""
    out = {}
    for s, m in (('.L', 1), ('.R', -1)):
        for i, (base, toe, knee) in enumerate(pairs, 1):
            a = np.array([m * base[0], base[1], base[2]], float); b = np.array([m * toe[0], 0, toe[1]], float)
            J |= {f'Coxa{i}{s}': (parent, tuple(a)), f'Foot{i}{s}': (f'Coxa{i}{s}', tuple((a * (1 - knee[0]) + b * knee[0]) * [1, 0, 1] + [0, knee[1], 0]))}; out[f'{s[1]}{i}'] = Leg([f'Coxa{i}{s}', f'Foot{i}{s}'], b, (-1,))
    return out


class Rig(many.Rig):
    """As many.Rig with one knee. Pose.limp: (share, (forward, lift, knee)); a fourth entry makes the last two how steep femur and shank stand in the body, in degrees from level.
    Pose.set: {bone: matrix} replaces the turn of a bone."""

    def solve(self, pose):
        R = {k: turn(*pose.turns.get(k, (0, 0, 0))) for k in self.names} | getattr(pose, 'set', {}); W, P = self.world(R, pose.move); root = self.names[0]
        for name, leg in self.legs.items():
            d, h, (s0, s1) = self.plane(leg); top, last = leg.bones; up = self.parent[top]; m = 1 if d[0] > 0 else -1; rest = cmath.phase(s1 / s0)
            foot = dict(x=0, y=0, z=0, carry=0, lean=0) | pose.feet.get(name, {}); share, way = pose.limp.get(name, (0., None))
            if share < 1:
                on = leg.toe + [foot['x'], foot['y'], foot['z']]; goal = on * (1 - foot['carry']) + (P[root] + W[root] @ (on - self.at[root])) * foot['carry']
                g = W[up].T @ (goal - P[top]); side = hypot(g[0], g[2]); D = abs(complex(side, g[1])); a, b = abs(s0), abs(s1)
                if share == 0 and not abs(a - b) - 2e-4 < D < a + b + 2e-4: self.short.append((name, round(float(D - a - b), 4)))
                bend = degrees(-acos(max(-1, min(1, (D * D - a * a - b * b) / (2 * a * b)))) - rest); end = s0 + cmath.exp(1j * radians(bend)) * s1
                R[top] = about(g / np.linalg.norm(g), -m * foot['lean']) @ ry(degrees(atan2(g[0], g[2]) - atan2(d[0], d[2]))) @ about(h, degrees(cmath.phase(complex(side, g[1]) / end))); R[last] = about(h, bend)
            if share:
                f, l, a, *steep = way
                if steep: r = [degrees(cmath.phase(q)) for q in (s0, s1)]; l, a = l - r[0], a - l - r[1] + r[0]
                for k, q in ((top, ry(-m * f) @ about(h, l)), (last, about(h, a))): R[k] = between(R[k], q, share)
        return R, pose.move


def limbs(m, J, toes, rows, paint, thick=(1, 1, 1, 1), n=6, flat=.7, names=('Femora', 'Shanks'), claw=True):
    """Shells of all legs. rows for femur and shank: (((share of the way, radius), ..), bow up). Every second pair takes other part names, as neighbours touch at the hip."""
    for i, (toe, k) in enumerate(zip(toes, thick), 1):
        pts = [np.array(J[f'{b}{i}.L'][1]) for b in ('Coxa', 'Foot')] + [np.array([toe[0], 0, toe[1]])]
        for j, (row, bow) in enumerate(rows):
            a, b = pts[j], pts[j + 1]; d = (b - a) / np.linalg.norm(b - a); u = np.array([0, 1, 0]) - d * d[1]; u /= np.linalg.norm(u); last = j == 1
            line = lambda t: a + (b - a) * t + u * bow * sin(pi * min(1, max(0, t)))
            m.shell(names[j] + (' 2' if i % 2 else ''), tube([line(q[0]) for q in row] + ([b] if last else []), [q[1] * k for q in row], n - last, last, (0, 1, 0), flat), {f'{("Coxa", "Foot")[j]}{i}.L': 1}, paint[j], rough=.0016 * k, mirror=True, caps=(0, 0 if last else .008))


def sideways(frames, rig):
    """The same clip as if the ground ran along Z, for the tests of finish.py."""
    G = ry(-90); at = rig.at[rig.names[0]]; return [(R | {rig.names[0]: G @ R[rig.names[0]]}, G @ (at + move) - at) for R, move in frames]


HIDDEN = ('Dig', 'Emerge')


def build(here, kind, model, rig, table, style, anchors, extras, held=()):
    """finish.build for clips that travel to the side and for clips that end below the ground."""
    import json, os, pathlib
    parts = model.join(rig.names); assert len(rig.names) <= 32
    clips, poses = finish.pose_all(rig, parts, style, table(style), held); turned = {k: (sideways(f, rig) if more.get('side') and more.get('loop') else f, more) for k, (f, more) in clips.items()}
    rep = finish.test(rig, parts, turned, poses); finish.seams(rig, parts, {k: q for k, q in turned.items() if k not in HIDDEN}, extras['shoulder'])
    body = lambda k, i: np.concatenate([finish.skin(rig, p, *clips[k][0][i]) for p in parts.values()]); far = lambda a, b: round(float(np.linalg.norm(a - b, axis=1).max()) * 1000, 2)
    if 'Dig' in clips: print('HIDDEN', dict(start=far(body('Dig', 0), body('Standing', 0)), under=far(body('Dig', -1), body('Emerge', 0)), end=far(body('Emerge', -1), body('Standing', 0)), highest=round(float(body('Dig', -1)[:, 1].max()) * 1000)), 'mm')
    for k, (frames, more) in clips.items():
        for t in more.get('hits', ()):
            b, at = anchors[more['by']]; W, P = rig.world(*frames[round(t * 30)]); print('HIT', k, t, more['by'], (P[b] + W[b] @ (np.array(at) - rig.at[b])).round(3).tolist())
    more = dict(kind=kind) | extras | {c.lower() + '_stride': clips[c][1]['stride'] for c in ('Walking', 'Running')}
    out = pathlib.Path(os.environ.get('ANIMAL_OUT', here)) / f'{kind}.glb'; pack.pack(out, kind, rig, parts, clips, anchors, more); print('PARTS', {k: len(p['f']) for k, p in parts.items()})
    if 'ANIMAL_REPORT' in os.environ: pathlib.Path(os.environ['ANIMAL_REPORT'], f'{kind}.json').write_text(json.dumps(dict(triangles=sum(len(p['f']) for p in parts.values()), parts={k: len(p['f']) for k, p in parts.items()}, joints=rig.names, extras=more, clips=rep), indent=1))


def arms(p, arm, hand, finger, both=None):
    """Turns of both arms, given for the left one: arm and hand (up, out, twist), finger how far open. both(m) adds a difference between the sides."""
    for s, m in (('.L', 1), ('.R', -1)):
        a, h, f = (arm, hand, finger) if both is None else both(m, arm, hand, finger)
        p.turns['Arm' + s] = (-a[0], m * a[1], m * a[2]); p.turns['Hand' + s] = (-h[0], m * h[1], m * h[2]); p.turns['Finger' + s] = (0, m * f, 0)


# ---------------------------------------------------------------- scorpion

@dataclass
class Scorpion(many.Style):
    tail: tuple = (145, 115, 85, 45, 5, -35)   # how steep the joints of the tail stand at rest, in degrees from level, forward 0, up 90
    under: float = -.6                         # how deep it digs in


TAIL = ('Tail', 'Tail2', 'Tail3', 'Tail4', 'Tail5', 'Tail6')


def tail(p, s, now, yaw=(0,) * 6):
    """Sets the tail: how steep each joint stands, and how far it points to the left, both in the abdomen."""
    p.set = getattr(p, 'set', {}); up = np.eye(3)
    for k, a, r, y in zip(TAIL, now, s.tail, yaw): W = ry(y) @ rx(r - a); p.set[k] = up.T @ W; up = W


def curl(s, *keys):
    """Mixes tails: (share, tail) pairs on top of the tail at rest."""
    out = np.array(s.tail, float)
    for q, t in keys: out = out + q * (np.array(t) - out)
    return out


COIL, OVER, FLAT = (158, 138, 118, 92, 52, 6), (60, 44, 24, 4, -8, -46), (196, 184, 180, 180, 180, 176)
HIGH = (128, 104, 82, 58, 24, -40)


def s_standing(s, t, T):
    p = Pose(); u = t / T; h = s.size; b = sin(tau * 2 * u); k = lambda *a: K(u, *a); feel = bump(u, .18, .44); snap = bump(u, .56, .66) + bump(u, .68, .78)
    p.move += [h * k((0, 0), (.34, -.04), (.64, .03), (1, 0)), h * .018 * b, h * k((0, 0), (.36, .05), (.70, -.02), (1, 0))]
    p.add(Hips=(k((0, 0), (.36, -1.8), (.66, 1.2), (1, 0)), k((0, 0), (.34, 3.5), (.66, -3), (1, 0)), 1.2 * feel), Abdomen=(1.5 * b, k((0, 0), (.4, -3), (.7, 3), (1, 0))))
    w = [sin(tau * (u - .05 * i)) - sin(-tau * .05 * i) for i in range(6)]; y = [sin(tau * 2 * (u - .06 * i)) + sin(tau * .12 * i) for i in range(6)]
    tail(p, s, [a + q * r for a, q, r in zip(s.tail, w, (1, 2, 3, 4, 5, 8))], [q * r for q, r in zip(y, (1, 2, 3, 4, 5, 5))])
    arms(p, (2 * b, 0, 0), (2 * b, 0, 0), 0, lambda m, a, h_, f: ((a[0] + (7 * feel if m > 0 else 0), (6 * feel if m > 0 else -4 * bump(u, .5, .9)), 0), (h_[0], -8 * feel if m > 0 else 5 * bump(u, .5, .9), 0), 14 * (snap if m < 0 else feel)))
    p.feet['L1'] = dict(y=h * .16 * feel, z=h * .10 * feel)
    a = bump(u, .70, .82); p.feet['R3'] = dict(y=h * .08 * a); return p


def s_eating(s, t, T):
    """The pincers take turns: one holds the prey down, the other carries a piece to the mouth."""
    p = Pose(); u = t / T; h = s.size; w = tau * u; c = sin(2 * w)
    p.move += [h * .02 * sin(w), h * (-.12 + .012 * sin(4 * w)), h * (.06 + .02 * cos(2 * w))]; p.add(Hips=(6 + 1.2 * c, 2.5 * sin(w), 0), Abdomen=(-4 + 1.2 * c, 0))
    tail(p, s, [a + q * sin(2 * w - .5 * i) for i, (a, q) in enumerate(zip(s.tail, (1, 1, 2, 2, 3, 4)))], [2 * sin(w - .3 * i) for i in range(6)])
    def both(m, a, h_, f): q = .5 + .5 * m * c; return (-3 + 5 * q, -28 + 10 * q, 0), (-1 + 9 * q, 10 - 62 * q, 0), 6 + 12 * (1 - q) * q * 2
    arms(p, None, None, None, both); p.feet['L1'] = dict(z=h * .08); p.feet['R1'] = dict(z=h * .05); return p


def s_walking(s, t, T, way=None, high=0.):
    p = Pose(); u = t / T; h = s.size; w = tau * u; many.gait(p, s, u, way or s.walk, 1 - .4 * bool(way))
    p.move += [h * .02 * sin(w + .4), h * (-.02 - .05 * high + .02 * cos(2 * w + .5)), 0]; p.add(Hips=(-1 + 1.2 * cos(2 * w + 1.2), 2.4 * sin(w), 1.4 * sin(w + .9)), Abdomen=(1.0 * cos(2 * w), -4.5 * sin(w - .5)))
    tail(p, s, [a + q * sin(2 * w - .6 * i) for i, (a, q) in enumerate(zip(curl(s, (high * .55, COIL)), (1, 2, 2, 3, 3, 4)))], [q * sin(w - .5 * i - .6) for i, q in enumerate((3, 5, 6, 7, 8, 8))])
    arms(p, (3 + 6 * high, -4 - 8 * high, 0), (2, 3 + 8 * high, 0), 5 + 5 * high, lambda m, a, h_, f: ((a[0] + 2.5 * sin(2 * w + m), a[1] + 4 * sin(w + 1), 0), (h_[0], h_[1] - 4 * sin(w + .4), 0), f)); return p


def s_running(s, t, T): return s_walking(s, t, T, s.run, 1.)


def s_leaping(s, t, T):
    p = Pose(); h = s.size; x = t / T; k = lambda *a: K(x, *a)
    p.move += [0, h * k((0, 0), (.20, -.26), (.30, .12), (.45, s.lift), (.61, .08), (.72, -.24), (.90, .015), (1, 0)), h * k((0, 0), (.20, -.16), (.34, .16), (.60, .06), (.74, .05), (1, 0))]
    p.add(Hips=(k((0, 0), (.18, 3), (.31, -13), (.46, -2), (.62, 8), (.74, -2), (1, 0)), 0), Abdomen=(k((0, 0), (.18, -6), (.33, 10), (.62, -8), (.76, 5), (1, 0)), 0))
    tail(p, s, curl(s, (k((0, 0), (.20, .8), (.40, 0), (1, 0)), COIL), (k((0, 0), (.24, 0), (.44, .45), (.62, .2), (.74, 0), (1, 0)), HIGH), (k((0, 0), (.60, 0), (.76, .22), (1, 0)), OVER)))
    arms(p, (k((0, 0), (.18, -6), (.40, 16), (.62, 10), (.74, -8), (1, 0)), k((0, 0), (.2, 8), (.45, 14), (.74, 4), (1, 0)), 0), (0, k((0, 0), (.45, -14), (1, 0)), 0), k((0, 0), (.4, 20), (.7, 8), (1, 0)))
    air_legs(p, s, x); return p


def air_legs(p, s, x, off0=.26, on0=.60, ways=((22, 20, 18), (10, 22, 14), (-12, 22, 14), (-24, 18, 20))):
    for leg, m, i, g in each():
        off, on = off0 + .013 * i + .008 * g, on0 + (.025, .018, .012, 0)[i] - .006 * g; p.limp[leg] = (K(x, (0, 0), (off, 0), (off + .10, 1), (on - .12, 1), (on, 0), (1, 0)), ways[i]); p.feet[leg] = dict(y=1e-5 if off < x < on else 0)


def s_striking(s, t, T):
    """Pincers wide and back, then both shut on the prey ahead and hold it, tugging."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); hit, a, b = 14 / 30, 22 / 30, 46 / 30; tug = bump(t, a, (a + b) / 2) + .7 * bump(t, (a + b) / 2, b); side = bump(t, a, (a + b) / 2) - bump(t, (a + b) / 2, b)
    p.move += [h * .06 * side, h * (k((0, 0), (.36, -.12), (hit, .02), (a, -.10), (b, -.10), (T, 0)) - .03 * tug), h * (k((0, 0), (.36, -.52), (hit, .72), (a, .52), (b, .52), (T, 0)) - .16 * tug)]
    p.add(Hips=(k((0, 0), (.36, -7), (hit, 5), (a, 2), (b, 2), (T, 0)) - 3 * tug, 7 * side, 0), Abdomen=(k((0, 0), (.36, 5), (hit, -4), (a, 0), (T, 0)), -5 * side))
    tail(p, s, curl(s, (k((0, 0), (.36, .7), (hit, .2), (a, .5), (b, .5), (T, 0)), COIL)), [3 * side * i for i in range(6)])
    arms(p, (k((0, 0), (.36, 16), (hit, 5), (a, 7), (b, 7), (T, 0)) + 3 * tug, k((0, 0), (.34, 34), (.38, 34), (hit, -40), (a, -38), (b, -38), (T, 0)), 0), (k((0, 0), (.36, 6), (hit, 0), (T, 0)), k((0, 0), (.36, 4), (hit, 24), (a, 22), (b, 22), (T, 0)), 0), k((0, 0), (.30, 40), (hit - .035, 40), (hit + .03, -3), (b, -3), (T, 0)))
    for leg, m, i, g in each():
        at = .06 + .035 * i + .05 * g; q = k((0, 0), (.36, 0), (hit, 1), (b + .05 * g, 1), (T - .05 + .05 * g - 1e-3, 0), (T, 0)); step = bump(t, .36, hit + .001) + bump(t, b + .05 * g, T - .05 + .05 * g)
        if i < 2: p.feet[leg] = dict(z=h * (.44, .30)[i] * q, y=h * .22 * step)
    return p


def s_casting(s, t, T):
    """Braced low, tail high over the head, pincers open to the sides."""
    p = Pose(); u = t / T; h = s.size; b = sin(tau * u); q = sin(tau * 8 * u)
    p.move += [0, h * (-.06 + .02 * b), h * (-.12 + .01 * b)]; p.add(Hips=(-9 + b, 0, 0), Abdomen=(8 - b, 0))
    tail(p, s, [a + c * b + .5 * i * q for i, (a, c) in enumerate(zip(HIGH, (1, 2, 2, 3, 4, 5)))]); arms(p, (20 + 2 * b, 22 + 2 * b, 0), (6, -6, 0), 26 + 4 * b)
    for leg, m, i, g in each(): p.feet[leg] = dict(x=m * h * .10, z=h * (.10, .03, -.04, -.10)[i])
    return p


def s_hurt(s, t, T):
    p = Pose(); h = s.size; x = t / T; k = lambda *a: K(x, *a); q = k((0, 0), (.22, 1), (.62, -.12), (1, 0))
    p.move += [-h * .16 * q, -h * .24 * k((0, 0), (.24, 1), (.7, -.05), (1, 0)), -h * .28 * q]; p.add(Hips=(-7 * q, -10 * q, 9 * q), Abdomen=(8 * q, 12 * q))
    tail(p, s, curl(s, (max(0, q) * .8, COIL)), [r * q for r in (-6, -12, -18, -22, -22, -18)]); arms(p, (14 * q, -30 * q, 0), (8 * q, -26 * q, 0), 24 * q)
    for leg, at, y, out in (('L1', .06, .34, -.16), ('L2', .10, .22, -.10), ('R3', .44, .12, .05), ('R1', .48, .14, .04)): a = bump(x, at, at + .42); p.feet[leg] = dict(y=h * y * a, x=(1 if leg[0] == 'L' else -1) * h * out * a, z=-h * .08 * a if at < .3 else 0)
    return p


DEAD = ((28, 34, -153, 1), (10, 27, -158, 1), (-14, 32, -155, 1), (-20, 28, -156, 1))   # legs drawn in under the body


def drawn(i, q):
    """Leg i on its way under the body, over a high knee, so that the turn never takes the other way round."""
    f, l, a, e = DEAD[i]; return *along(q, (0, (f * .2, 40, -78)), (.45, (f * .5, 58, -112)), (1, (f, l, a))), e


def s_falling(s, t, T, x=None):
    """The tail lashes up and drops to the side, the legs draw in, the body lies on its belly."""
    p = Pose(); h = s.size; x = t / T if x is None else x; k = lambda *a: K(x, *a); down = k((0, 0), (.10, -.08), (.38, 1), (.46, .94), (.54, 1), (1, 1)); p.floor = smooth((x - .42) / .12); late = lambda i: k((0, 0), (.34 + .02 * i, 0), (.66 + .035 * i, 1), (1, 1))
    p.move += [-h * .12 * down, -h * .41 * down, -h * .10 * down]; p.add(Hips=(k((0, 0), (.10, -7), (.36, 5), (.5, .6), (1, .6)), k((0, 0), (.5, -9), (1, -10)), k((0, 0), (.16, 5), (.38, -7), (.56, -3), (1, -3))), Abdomen=(k((0, 0), (.12, 8), (.38, -5), (.6, 0), (1, 0)), k((0, 0), (.5, 8), (1, 9))))
    up = k((0, 0), (.16, 1), (.40, .5), (.6, 0), (1, 0)); now = curl(s, (up * .7, HIGH)); lie = (193, 185, 181, 179, 178, 183); w = [late(i) for i in range(6)]
    tail(p, s, [a + q * (b - a) for a, b, q in zip(now, lie, w)], [q * y for q, y in zip(w, (-14, -34, -58, -86, -112, -134))])
    arms(p, None, None, None, lambda m, a, h_, f: ((k((0, 0), (.14, 16), (.42, -3), (1, -3)), k((0, 0), (.16, 18), (.46, -16 - 8 * m), (1, -18 - 8 * m)), 0), (k((0, 0), (.14, 8), (.44, -1), (1, -1)), k((0, 0), (.46, 6 - 34 * (m > 0)), (1, 8 - 36 * (m > 0))), 0), k((0, 0), (.16, 34), (.5, 8), (1, 14))))
    for leg, m, i, g in each():
        lag = .025 * i + .03 * g; q = k((0, 0), (.40 + lag, 0), (.66 + lag, 1), (1, 1)); f, l, a, e = drawn(i, q); j = 7 * bump(x, .74 + lag, .92) * (1 if g else -1); d = (i * 3 + 5 * g) % 4 - 1.5
        p.limp[leg] = (min(1, 2.2 * q), (f + 5 * d, l + 6 * d * q + j, a - 3 * abs(d) * q + j, 1)); p.feet[leg] = dict(y=1e-5 * (q > 0))
    return p


def s_rising(s, t, T):
    """The way back: legs out first, then the push, the tail last."""
    x = t / T; k = lambda *a: K(x, *a); h = s.size; p = Pose(); p.floor = 1 - smooth((x - .34) / .14); q = k((0, 1), (.34, 1), (.60, .28), (.74, -.10), (.90, .02), (1, 0)); r = k((0, 1), (.30, 1), (.72, 0), (1, 0))
    p.move += [-h * .12 * r, -h * .41 * q, -h * .10 * r]; p.add(Hips=(.6 * r - 5 * bump(x, .34, .70), -10 * r, -3 * r + 4 * bump(x, .10, .5)), Abdomen=(4 * bump(x, .40, .80), 9 * r))
    w = [k((0, 1), (.30 - .03 * i, 1), (.86 - .03 * i, 0), (1, 0)) for i in range(6)]; lie = (193, 185, 181, 179, 178, 183); tail(p, s, [a + c * (b - a) for a, b, c in zip(curl(s, (.35 * bump(x, .55, .98), COIL)), lie, w)], [c * y for c, y in zip(w, (-14, -34, -58, -86, -112, -134))])
    arms(p, None, None, None, lambda m, a, h_, f: ((-3 * q + 8 * bump(x, .5, .9), (-18 - 8 * m) * r, 0), (-1 * q, (8 - 36 * (m > 0)) * r, 0), 14 * r + 12 * bump(x, .06, .30)))
    for leg, m, i, g in each():
        lag = .02 * i + .03 * g; c = k((0, 1), (.10 + lag, 1), (.32 + lag, 0), (1, 0)); f, l, a, e = drawn(i, c); j = 10 * bump(x, .02, .20 + lag) * (1 if g else -1); d = (i * 3 + 5 * g) % 4 - 1.5
        p.limp[leg] = (min(1, 2.2 * c), (f + 5 * d, l + 6 * d * c + j, a - 3 * abs(d) * c + j, 1)); p.feet[leg] = dict(y=h * .16 * bump(x, .10 + lag, .40 + lag) + 1e-5 * (c > 0))
    return p


def s_sting(s, t, T):
    """The front goes down, the tail coils back; then it shoots over the head between the open pincers."""
    p = Pose(); h = s.size; hit = 15 / 30; k = lambda *a: K(t, *a); draw = k((0, 0), (.36, 1), (.40, 1), (hit, 0), (T, 0)); out = k((0, 0), (.40, 0), (hit, 1), (.66, .97), (1.0, 0), (T, 0)); pump = bump(t, .50, .60) + bump(t, .58, .68)
    p.move += [0, h * (-.20 * draw + .16 * out), h * (-.34 * draw + .82 * out)]; p.add(Hips=(4 * draw + 13 * out, 0, 0), Abdomen=(-8 * draw + 7 * out, 0))
    now = curl(s, (draw, COIL)); w = (1, 1, 1, 1, 1, 1); tail(p, s, [a + out * (b - a) + (0, 0, 0, 0, 2, 7)[i] * pump for i, (a, b) in enumerate(zip(now, OVER))]); arms(p, (10 * draw + 4 * out, 26 * draw + 16 * out, 0), (6 * draw, -10 * draw - 4 * out, 0), 30 * draw + 22 * out)
    for leg, m, i, g in each():
        back = bump(t, .78 + .06 * g, 1.06 + .06 * g); q = k((0, 0), (.38, 0), (hit, 1), (.78 + .06 * g, 1), (1.06 + .06 * g, 0), (T, 0)); p.feet[leg] = dict(z=h * (.50, .40, 0, .20)[i] * q, y=h * (.24 * bump(t, .38, hit + .001) + .16 * back if i != 2 else 0), x=0)
    return p


def s_under(s, u, dig, down):
    """Body on its way into the sand. down 0 to 1, dig: how hard the legs shovel."""
    p = Pose(); h = s.size; w = sin(tau * 5 * u) * dig; q = down; p.move += [h * .06 * w, s.under * q, 0]
    p.add(Hips=(6 * bump(down, 0, 1) - 3 * abs(w), 7 * w, 6 * w), Abdomen=(0, -9 * w)); flat = [smooth(down * 1.7 - .10 * i) for i in range(6)]
    tail(p, s, [a + c * (b - a) for a, b, c in zip(s.tail, (180, 180, 180, 180, 180, 180), flat)], [-12 * w * c for c in flat]); arms(p, (-9 * q, -30 * q, 0), (-3 * q, 10 * q, 0), 6 * bump(down, 0, .6), lambda m, a, h_, f: ((a[0], a[1] + 9 * w * m, 0), h_, f))
    for leg, m, i, g in each():
        c = tau * (5 * u + .5 * g + .12 * i); p.feet[leg] = dict(carry=smooth(down * 1.6), y=h * (.22 * dig * (.5 - .5 * cos(c))) + 1e-5 * (down > 0) - .04 * q, x=-m * h * .55 * q + m * h * .16 * dig * sin(c), z=h * (-.05, 0, 0, .05)[i] * q)
    return p


def s_dig(s, t, T): x = t / T; return s_under(s, x, K(x, (0, 0), (.10, .9), (.70, 1), (1, 0)), K(x, (0, 0), (.16, .03), (.50, .42), (.94, 1), (1, 1)))


def s_emerge(s, t, T):
    x = t / T; p = s_under(s, x * .7, K(x, (0, 0), (.14, 1), (.45, .6), (.72, 0), (1, 0)), K(x, (0, 1), (.10, .92), (.40, .42), (.72, 0), (1, 0))); p.move[1] += s.size * .10 * bump(x, .56, .92); p.add(Hips=(-7 * bump(x, .20, .78), 0)); return p


def scorpions(s):
    go = lambda q: dict(stride=round(q[0] * s.size, 4), speed=round(q[0] * s.size * 30 / q[1], 3)); at = lambda f: round(f / 30, 3); f = stand
    return {'Standing': (f(s_standing), 121, True, {}), 'Eating': (f(s_eating), 121, True, {}), 'Walking': (s_walking, s.walk[1] + 1, True, go(s.walk)), 'Running': (s_running, s.run[1] + 1, True, go(s.run)), 'Leaping': (f(s_leaping), 31, False, dict(air=[at(9), at(18)])),
            'Striking': (f(s_striking), 61, False, dict(hits=[at(14)], by='Pincer.R', hold=[at(22), at(46)])), 'Casting': (f(s_casting), 61, True, {}), 'Hurt': (f(s_hurt), 18, False, {}), 'Falling': (f(s_falling), 46, False, {}), 'Rising': (f(s_rising), 49, False, {}),
            'Sting': (f(s_sting), 40, False, dict(hits=[at(15)], by='Sting')), 'Dig': (f(s_dig), 46, False, dict(rise=s.under)), 'Emerge': (f(s_emerge), 40, False, dict(rise=s.under))}


# ---------------------------------------------------------------- crab, whose right claw is the large one

def crab_gait(p, s, u, way, bent=1.):
    """Travels to its left: the legs of that side pull, those of the other side push."""
    h = s.size; stride, _, duty, lift, _ = way
    for leg, m, i, g in each():
        f = feet_cycle((u - .5 * g - s.crawl[i]) % 1, stride * h, duty, lift * h * (1, 1.1, 1.05, .9)[i], 0, 0); q = f['swing']; p.feet[leg] = dict(x=f['z'], y=f['y'], z=h * (.05, .02, -.02, -.05)[i] * q, lean=(6, 2, -2, -6)[i] * q * bent)


def c_standing(s, t, T):
    p = Pose(); u = t / T; h = s.size; b = sin(tau * 2 * u); k = lambda *a: K(u, *a); pick = bump(u, .16, .30) + bump(u, .30, .44); shift = bump(u, .55, .90)
    p.move += [h * (.05 * shift - .03 * pick), h * (.02 * b - .03 * shift), 0]; p.add(Hips=(.8 * b, k((0, 0), (.3, 3), (.7, -4), (1, 0)), 1.5 * shift), Head=(-2 * b, 5 * sin(tau * u)))
    arms(p, None, None, None, lambda m, a, h_, f: ((2 * b + (12 * pick if m > 0 else 5 * shift), 0, 0), (-1.5 * b + (6 * pick if m > 0 else 0), (-46 * pick if m > 0 else -6 * shift), 0), 18 * (bump(u, .12, .22) + bump(u, .27, .35)) if m > 0 else 14 * bump(u, .60, .74) + 8 * bump(u, .74, .84)))
    a = bump(u, .58, .70); p.feet['L3'] = dict(y=h * .16 * a, x=h * .05 * a); a = bump(u, .76, .88); p.feet['R2'] = dict(y=h * .14 * a); return p


def c_eating(s, t, T):
    """The claws pick from the ground in turn and carry it to the mouth."""
    p = Pose(); u = t / T; h = s.size; w = tau * 3 * u; c = sin(w)
    p.move += [h * .03 * sin(tau * u), h * (-.14 + .015 * sin(2 * w)), h * .03]; p.add(Hips=(7 + c, 3 * sin(tau * u), 1.5 * c), Head=(3 * c, 0))
    def both(m, a, h_, f): q = .5 + .5 * m * c; return ((-12 + 22 * q) if m > 0 else 1 + 10 * q, -12 - 4 * q, 0), (-4 + 10 * q if m > 0 else 1 + 5 * q, 8 - 62 * q * (1 if m > 0 else .8), 0), 22 * (1 - q) ** 2
    arms(p, None, None, None, both); return p


def c_walking(s, t, T, way=None, fast=0.):
    p = Pose(); u = t / T; h = s.size; w = tau * u; crab_gait(p, s, u, way or s.walk); p.move += [h * .02 * sin(2 * w), h * (-.03 - .07 * fast + .025 * cos(2 * w + .6)), 0]
    p.add(Hips=(1.2 * sin(w), 2 * sin(w + .5), -3 - 4 * fast + 1.6 * sin(2 * w)), Head=(0, 2 * sin(w))); arms(p, (3 + 7 * fast, -8 * fast, 0), (0, -8 * fast, 0), 3, lambda m, a, h_, f: ((a[0] + 2.5 * sin(2 * w - .7 * m), a[1], 0), (h_[0] + 2 * sin(2 * w - 1), h_[1], 0), f)); return p


def c_running(s, t, T): return c_walking(s, t, T, s.run, 1.)


def c_leaping(s, t, T):
    p = Pose(); h = s.size; x = t / T; k = lambda *a: K(x, *a)
    p.move += [0, h * k((0, 0), (.20, -.26), (.30, .12), (.45, s.lift), (.61, .06), (.72, -.26), (.90, .015), (1, 0)), 0]; p.add(Hips=(k((0, 0), (.18, 4), (.32, -9), (.62, 5), (1, 0)), 0, k((0, 0), (.32, 5), (.62, -4), (1, 0))))
    arms(p, (k((0, 0), (.18, 3), (.42, 14), (.74, 2), (1, 0)), k((0, 0), (.45, 14), (.8, 0), (1, 0)), 0), (0, k((0, 0), (.45, 10), (1, 0)), 0), k((0, 0), (.42, 16), (.75, 0), (1, 0))); air_legs(p, s, x, ways=((10, 18, 16), (4, 20, 12), (-5, 20, 12), (-10, 18, 16))); return p


def c_striking(s, t, T):
    """The body leans away and the large claw goes back and up, open; then it shoots out and shuts."""
    p = Pose(); h = s.size; hit = 14 / 30; k = lambda *a: K(t, *a); d = k((0, 0), (.33, 1), (.37, 1), (hit, 0), (T, 0)); o = k((0, 0), (.37, 0), (hit, 1), (.68, .94), (1.02, -.03), (T, 0))
    p.move += [h * (.18 * d - .10 * o), h * (-.10 * d - .02 * o), h * (-.32 * d + .42 * o)]; p.add(Hips=(-9 * d + 4 * o, -20 * d + 15 * o, 6 * d), Head=(6 * d, 14 * d - 10 * o))
    arms(p, None, None, None, lambda m, a, h_, f: ((8 * d, 8 * d, 0), (4 * d, -14 * d - 8 * o, 0), 10 * d) if m > 0 else ((26 * d + 3 * o, 24 * d - 40 * o, 20 * d), (14 * d - 2 * o, 24 * d + 38 * o, 0), k((0, 0), (.30, 38), (hit - .035, 38), (hit + .03, -5), (.72, -5), (1.0, 4), (T, 0))))
    for leg, m, i, g in each():
        a, b = .70 + .07 * g, .94 + .07 * g; q = k((0, 0), (.36, 0), (hit, 1), (a, 1), (b, 0), (T, 0)); w = (.30, .30, .20, .20)[i]; p.feet[leg] = dict(z=h * w * q, y=h * (.16 if i < 2 else .11) * (bump(t, .36, hit + .001) + bump(t, a, b)))
    return p


def c_casting(s, t, T):
    """Both claws high and wide, the front of the shell up."""
    p = Pose(); u = t / T; h = s.size; b = sin(tau * u); q = sin(tau * 8 * u); p.move += [0, h * (.10 + .02 * b), -h * .05]; p.add(Hips=(-17 + b, 0, 0), Head=(8, 0))
    arms(p, (18 + 2 * b, 8 + 2 * b, 22 + b), (16, 26 + 2 * b, 0), 28 + 3 * b, lambda m, a, h_, f: (a, (h_[0] + .6 * q, h_[1] + 2 * m, 0), f)); return p


def c_guard(s, t, T):
    """Down on the ground, the large claw across the face, the small one behind it."""
    p = Pose(); h = s.size; a, b = 10 / 30, 40 / 30; k = lambda *a_: K(t, *a_); q = k((0, 0), (.26, 1.06), (a, 1), (b, 1), (T, 0)); r = sin(tau * (t - a) / (b - a)) if a < t < b else 0.
    p.move += [-h * .10 * q, h * (-.30 * q + .012 * r), -h * .20 * q]; p.add(Hips=((-5 + .6 * r) * q, 9 * q, 0), Head=(9 * q, -8 * q))
    arms(p, None, None, None, lambda m, a, h_, f: ((6 * q, -14 * q, 0), (4 * q, -22 * q, 0), 0) if m > 0 else (((20 + r) * q, -10 * q, 4 * q), ((9 + .6 * r) * q, -44 * q, 0), 4 * q)); return p


def c_dash(s, t, T):
    """Leans to its right, then throws itself to the left on quick legs."""
    p = Pose(); h = s.size; x = t / T; k = lambda *a: K(x, *a); d = k((0, 0), (.16, 1), (.32, 0), (1, 0)); go = k((0, 0), (.16, 0), (.30, 1), (.66, 1), (.84, 0), (1, 0)); stop = bump(x, .68, .98)
    p.move += [h * (-.38 * d + .30 * go - .14 * stop), h * (-.18 * d - .06 * go - .12 * stop), 0]; p.add(Hips=(0, 0, 8 * d - 11 * go + 7 * stop), Head=(0, 6 * d - 5 * go)); arms(p, (8 * go, -10 * go, 0), (0, -14 * go, 0), 6 * d)
    for leg, m, i, g in each():
        f = feet_cycle((2.5 * smooth((x - .16) / .68) + .5 * g - s.crawl[i]) % 1, 1.3 * h, .42, .36 * h, 0, 0); on = smooth((x - .16) / .08) * smooth((.90 - x) / .10); p.feet[leg] = dict(x=f['z'] * on, y=f['y'] * on + 1e-5 * (0 < x < 1))
    return p


def c_hurt(s, t, T):
    p = Pose(); h = s.size; x = t / T; k = lambda *a: K(x, *a); q = k((0, 0), (.22, 1), (.62, -.10), (1, 0)); p.move += [-h * .10 * q, -h * .26 * k((0, 0), (.24, 1), (.7, -.05), (1, 0)), -h * .28 * q]
    p.add(Hips=(-8 * q, -8 * q, 10 * q), Head=(-10 * q, 0)); arms(p, (12 * q, -18 * q, 0), (6 * q, -26 * q, 0), 16 * q)
    for leg, at, y, out in (('L1', .06, .34, -.16), ('L2', .10, .24, -.10), ('R4', .44, .14, .05)): a = bump(x, at, at + .42); p.feet[leg] = dict(y=h * y * a, x=(1 if leg[0] == 'L' else -1) * h * out * a)
    return p


CURL = ((16, 38, -128), (6, 46, -122), (-6, 40, -130), (-16, 48, -124))


def curled(i, g, q, j=0.):
    """Leg i drawn in over the belly, past a high knee."""
    d = (3 * i + 5 * g) % 4 - 1.5; f, l, a = along(q, (0, (0, 34, -72)), (.4, (0, 50, -100)), (1, CURL[i])); return f + 5 * d * q, l + 7 * d * q + j, a + 7 * d * q + j, 1


def c_over(s, legs_in, roll, x, tip=0., j=lambda i, g: 0., spread=0.):
    """On the way to its back: how far the legs are drawn in, how far it is rolled over."""
    p = Pose(); h = s.size; back = smooth((roll - 90) / 90); p.floor = smooth(max(roll / 22, 6 * max(legs_in(i, g) for i in range(4) for g in (0, 1)))); p.move += [h * .75 * roll / 180, -h * .42 * min(1, legs_in(0, 0)), 0]; p.add(Hips=(-4 * back + tip, 7 * back, -roll), Head=(-8 * back, 0))
    arms(p, None, None, None, lambda m, a, h_, f: ((-14 * (1 - back) * smooth(roll / 40) + (13 if m < 0 else 9) * back, 6 * back + spread, 0), (8 * back, (-30 if m > 0 else -12) * smooth(roll / 60) + 22 * back, 0), 14 * back))
    for leg, m, i, g in each(): q = legs_in(i, g); p.limp[leg] = (min(1, 2.2 * q), curled(i, g, q, j(i, g))); p.feet[leg] = dict(y=1e-5 * (q > 0))
    return p


def c_falling(s, t, T):
    x = t / T; k = lambda *a: K(x, *a); roll = k((0, 0), (.22, 0), (.42, 82), (.62, 190), (.74, 171), (.86, 182), (1, 180))
    p = c_over(s, lambda i, g: k((0, 0), (.10 + .02 * i + .02 * g, 0), (.36 + .02 * i + .02 * g, .7), (.92, 1), (1, 1)), roll, x, j=lambda i, g: 16 * bump(x, .50 + .03 * i, .84 + .02 * i) * (1 if g else .4)); p.move[1] += s.size * .10 * bump(x, 0, .22); p.add(Hips=(-7 * bump(x, 0, .34), 0)); return p


def c_rising(s, t, T):
    """The legs beat the air, the large claw pushes, it tips back over."""
    x = t / T; k = lambda *a: K(x, *a); roll = k((0, 180), (.12, 184), (.22, 172), (.32, 187), (.52, 80), (.64, 0), (1, 0))
    p = c_over(s, lambda i, g: k((0, 1), (.10, .8), (.34, .7), (.60 + .015 * i, .7), (.80 + .015 * i + .02 * g, 0), (1, 0)), roll, x, j=lambda i, g: 15 * bump(x, .02, .50) * sin(tau * (5 * x + .27 * i + .5 * g)), spread=10 * bump(x, .15, .55)); p.add(Hips=(-6 * bump(x, .60, .96), 0)); p.move[1] += s.size * .05 * bump(x, .80, 1); return p


def crabs(s):
    go = lambda q: dict(stride=round(q[0] * s.size, 4), speed=round(q[0] * s.size * 30 / q[1], 3), side=1); at = lambda f: round(f / 30, 3); f = stand
    return {'Standing': (f(c_standing), 121, True, {}), 'Eating': (f(c_eating), 91, True, {}), 'Walking': (c_walking, s.walk[1] + 1, True, go(s.walk)), 'Running': (c_running, s.run[1] + 1, True, go(s.run)), 'Leaping': (f(c_leaping), 28, False, dict(air=[at(8), at(16)])),
            'Striking': (f(c_striking), 37, False, dict(hits=[at(14)], by='Claw.R')), 'Casting': (f(c_casting), 61, True, {}), 'Hurt': (f(c_hurt), 16, False, {}), 'Falling': (f(c_falling), 43, False, {}), 'Rising': (f(c_rising), 52, False, {}),
            'Guard': (f(c_guard), 52, False, dict(hold=[at(10), at(40)])), 'Dash': (f(c_dash), 23, False, dict(side=1))}
