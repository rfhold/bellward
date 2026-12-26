"""Everything bodies on many legs share: legs that stand out to the side, hairy shells and the clips of a hunting spider.
Lengths in clips are shares of the height of the back."""
import cmath
from dataclasses import dataclass
from math import atan2, cos, degrees, hypot, pi, radians, sin, tau

import numpy as np

import rig
from motion import K, bump, feet_cycle
from rig import Leg, Pose, between, rx, ry, turn
from shape import tube


def about(axis, a):
    """Turn by a degrees about an axis of length 1."""
    x, y, z = axis; c, s = cos(radians(a)), sin(radians(a)); t = 1 - c
    return np.array([[t * x * x + c, t * x * y - s * z, t * x * z + s * y], [t * x * y + s * z, t * y * y + c, t * y * z - s * x], [t * x * z - s * y, t * y * z + s * x, t * z * z + c]])


def legs(J, pairs, parent='Hips', bend=(-1, -.35)):
    """Adds the three joints of each leg to J and returns the legs L1 .. R4. pairs, from front to back: (base, toe as (x, z), knee, foot), the last two as (share of the way out, height)."""
    out = {}
    for s, m in (('.L', 1), ('.R', -1)):
        for i, (base, toe, knee, foot) in enumerate(pairs, 1):
            a = np.array([m * base[0], base[1], base[2]], float); b = np.array([m * toe[0], 0, toe[1]], float)
            at = lambda q: tuple((a * (1 - q[0]) + b * q[0]) * [1, 0, 1] + [0, q[1], 0])
            names = [f'{k}{i}{s}' for k in ('Coxa', 'Knee', 'Foot')]
            J |= {names[0]: (parent, tuple(a)), names[1]: (names[0], at(knee)), names[2]: (names[1], at(foot))}; out[f'{s[1]}{i}'] = Leg(names, b, bend)
    return out


class Rig(rig.Rig):
    """Each leg bends in the upright plane through its base and its toe.
    Pose.feet: x, y, z from the rest place of the toe; carry: share in which the toe goes with the body, not with the ground; fold: more bend at the last joint; lean: turn of the plane about the line from base to toe, to the front.
    Pose.limp: (share, (forward, lift, knee, foot)), plain turns from the pose of rest; with a fifth entry the last three are how steep femur, tibia and foot stand in the body, in degrees from level.
    Pose.ground: (turn, way) of the ground the feet stand on, such as a wall."""

    def plane(self, leg):
        pts = [self.at[k] for k in leg.bones] + [leg.toe]; d = (pts[-1] - pts[0]) * [1, 0, 1]; d /= np.linalg.norm(d)
        return d, np.cross(d, [0, 1, 0]), [complex((q - p) @ d, q[1] - p[1]) for p, q in zip(pts, pts[1:])]

    def reach(self, seg, bend, fold, D):
        """Bend of the lower joints so that the chain spans D, the end of the chain, and what is missing."""
        def tip(f):
            a, b = bend[0] * f, bend[1] * f + fold
            return a, b, seg[0] + cmath.exp(1j * radians(a)) * (seg[1] + cmath.exp(1j * radians(b)) * seg[2])
        grid = np.arange(-130, 110, 2.); L = np.array([abs(tip(f)[2]) for f in grid]); top = int(np.argmax(L[:80]))
        if D >= L[top]: return *tip(grid[top]), D - L[top]
        below = L[top:] < D; hit = top + int(np.argmax(below)) if below.any() else len(L) - 1; lo, hi = grid[hit - 1], grid[hit]
        for _ in range(40):
            m = (lo + hi) / 2; lo, hi = (m, hi) if abs(tip(m)[2]) > D else (lo, m)
        return *tip((lo + hi) / 2), 0.

    def solve(self, pose):
        R = {k: turn(*pose.turns.get(k, (0, 0, 0))) for k in self.names}; W, P = self.world(R, pose.move); root = self.names[0]; G, way = getattr(pose, 'ground', (np.eye(3), np.zeros(3)))
        for name, leg in self.legs.items():
            d, h, seg = self.plane(leg); top, knee, last = leg.bones; up = self.parent[top]; m = 1 if d[0] > 0 else -1
            foot = dict(x=0, y=0, z=0, carry=0, fold=0, lean=0) | pose.feet.get(name, {}); share, limp = pose.limp.get(name, (0., None))
            if share < 1:
                goal = leg.toe + [foot['x'], foot['y'], foot['z']]; on = G @ goal + way; along = P[root] + W[root] @ (goal - self.at[root])
                g = W[up].T @ (on + (along - on) * foot['carry'] - P[top]); side = hypot(g[0], g[2])
                a, b, end, miss = self.reach(seg, leg.bend, foot['fold'], abs(complex(side, g[1])))
                if miss > 2e-4 and share == 0: self.short.append((name, round(float(miss), 4)))
                first = degrees(cmath.phase(complex(side, g[1]) / end)); yaw = degrees(atan2(g[0], g[2]) - atan2(d[0], d[2]))
                R[top] = about(g / np.linalg.norm(g), -m * foot['lean']) @ ry(yaw) @ about(h, first); R[knee] = about(h, a); R[last] = about(h, b)
            for share, limp in ((share, limp), pose.open.get(name, (0., None)) if hasattr(pose, 'open') else (0., None)):
                if not share: continue
                f, l, a, b, *steep = limp
                if steep: r = [degrees(cmath.phase(q)) for q in seg]; l, a, b = l - r[0], a - l - r[1] + r[0], b - a - r[2] + r[1]
                for k, q in ((top, ry(-m * f) @ about(h, l)), (knee, about(h, a)), (last, about(h, b))): R[k] = between(R[k], q, share)
        return R, pose.move


def hem(ring, way, long=.05, flare=.12, back=.35, odd=0):
    """Pulls every second corner of a ring out into a point of hair."""
    c = ring.mean(0)
    for k in range(len(ring)):
        far = k % 2 == odd; ring[k] = ring[k] + np.array(way) * long * (1 if far else -back) + (ring[k] - c) * (flare if far else -flare * .5)
    return ring


def limbs(m, J, toes, rows, paint, thick=(1, 1, 1, 1), n=6, flat=.88, hair=()):
    """Shells of all legs. rows: for each of the three segments (part, ((share of the way, radius, how ragged the ring is), ..), length of the hair at its end, bow); the last segment ends in a tip.
    hair: locks that lie on the legs, (segment, share, angle from the ridge, length, color)."""
    for i, (toe, k) in enumerate(zip(toes, thick), 1):
        pts = [np.array(J[f'{b}{i}.L'][1]) for b in ('Coxa', 'Knee', 'Foot')] + [np.array([toe[0], 0, toe[1]])]
        for j, (part, row, long, bow) in enumerate(rows):
            a, b = pts[j], pts[j + 1]; d = b - a; D = np.linalg.norm(d); d /= D; u = np.array([0, 1, 0]) - d * d[1]; u /= np.linalg.norm(u); last = j == 2; bone = f'{("Coxa", "Knee", "Foot")[j]}{i}.L'
            line = lambda t: a + (b - a) * t + u * bow * sin(pi * min(1, max(0, t)))
            rings = tube([line(q[0]) for q in row] + ([b] if last else []), [q[1] * k for q in row], n if j < 2 else 5, last, (0, 1, 0), flat)
            for r, q in zip(rings, row): hem(r, d, q[2], .05, 1, (i + j) % 2)
            if long: hem(rings[-1], d, long, .10, .3, i % 2)
            m.shell(part, rings, {bone: 1}, paint[j], rough=.0022 * k, mirror=True, caps=(0, 0) if last else (0, -.01), hold=(len(rings) - 1,) if last else ())
            for seg, t, angle, size, rgb in hair:
                if seg != j: continue
                t += .05 * ((i * 7 + round(angle)) % 5 - 2) / 2; angle += 14 * ((i * 3 + round(t * 40)) % 3 - 1); out = u * cos(radians(angle)) + np.cross(d, u) * sin(radians(angle)) * flat; r = np.interp(t, [q[0] for q in row], [q[1] * k for q in row])
                tuft(m, part + ' hair', line(t) + out * r * .90, (d * .95 + out * .25) * size, out, size * .52, bone, rgb)


def tuft(m, part, root, way, out, wide, bone, rgb, tint=1, mirror=True):
    """Flat lock of hair, four facets: way from root to tip, out: away from the skin."""
    root, way, out = (np.array(q, float) for q in (root, way, out)); s = np.cross(way, out); s /= np.linalg.norm(s); f = np.array([(0, 1, 3), (1, 2, 3), (2, 0, 3), (0, 2, 1)])
    for flip in (1, -1) if mirror else (1,):
        v = np.array([root + s * wide / 2, root + out * wide * .30, root - s * wide / 2, root + way]) + m.rng.uniform(-.05, .05, (4, 3)) * wide; v[:, 0] *= flip
        m.add(part, v, f, [{bone[:-2] + ('.L' if flip > 0 else '.R') if bone[-2:] == '.L' else bone: 1}] * 4, [(0, 1), (0, 2), (0, 3), (0, 3)], lambda c, n, i: (rgb, tint))


@dataclass
class Style:
    size: float                           # height of the back
    walk: tuple = (1.7455, 16, .58, .22, (.10, .10, -.06, .04))  # stride, frames, share on the ground, lift, how far ahead of its place each pair steps
    run: tuple = (2.9091, 8, .36, .28, (.18, .19, -.16, .10))
    climb: tuple = (1.6, 24, .60, .20)
    wall: float = .37 / .55               # z of the wall it climbs, or of the thread
    crawl: tuple = (0, .06, .12, .18)     # how much later the legs of a group follow, from the last pair to the first
    curl: tuple = ((14, -67, 0, -56), (6, -74, 3, -48), (-3, -70, -1, -52), (8, -64, -3, -58))  # legs of a dead one, turns from the pose of rest: forward, lift, knee, foot
    tuck: tuple = ((26, 14, -150, -186), (51, -8, -165, -190), (-41, -8, -165, -190), (-8, 12, -155, -186))  # and of the side it rolls over, folded along the body: forward, then degrees from level
    lift: float = .75                     # height of the leap
    rise: float = 1.5                     # metres and seconds of the fall in Drop
    fall: float = .35
    stance: tuple = ((.05, .07), (-.02, -.06), (.03, .05), (-.05, -.02), (-.03, .03), (.02, -.06), (.02, -.05), (.06, .03))  # x out, z of the feet L1 R1 L2 .. at rest, so that no two legs stand alike


def each():
    """name, side (+1 left), pair 0 to 3, group."""
    for i in range(4):
        for s, m in (('L', 1), ('R', -1)): yield f'{s}{i + 1}', m, i, (i + (m < 0)) % 2


def standing(s, t, T):
    p = Pose(); u = t / T; h = s.size; b = sin(tau * 2 * u); k = lambda *a: K(u, *a); feel = bump(u, .24, .52); tap = bump(u, .56, .92) * sin(tau * 9 * u)
    p.move += [h * k((0, 0), (.32, -.035), (.62, .02), (1, 0)), h * (.012 * b - .018 * feel), h * k((0, 0), (.36, .045), (.70, -.015), (1, 0))]
    p.add(Hips=(k((0, 0), (.36, -2.6), (.66, 1.2), (1, 0)), k((0, 0), (.34, 4.5), (.64, -3), (1, 0)), 1.6 * feel), Abdomen=(2.0 * b + 3 * feel, k((0, 0), (.4, -4), (.72, 4), (1, 0))),
          Head=(k((0, 0), (.3, -3), (.66, 3), (1, 0)), k((0, 0), (.3, 7), (.62, -6), (1, 0))), Palps=(2 * b - 5 * bump(u, .5, .95), 0, 9 * tap), Fang_L=(-6 * bump(u, .56, .74), 0), Fang_R=(-6 * bump(u, .64, .84), 0))
    p.feet['L1'] = dict(y=h * (.30 * feel - .10 * bump(u, .34, .42)), z=h * .12 * feel, x=-h * .10 * feel, fold=-10 * feel)
    a = bump(u, .66, .80); p.feet['R2'] = dict(y=h * .10 * a, z=h * .03 * a); a = bump(u, .80, .92); p.feet['L4'] = dict(y=h * .08 * a, x=h * .03 * a)
    return p


def eating(s, t, T):
    """The first legs and the feelers hold the prey off the ground, the fangs work in turn."""
    p = Pose(); u = t / T; h = s.size; w = tau * 4 * u; pull = sum(bump(u, a, a + .16) for a in (.16, .58)); b = sin(tau * 2 * u)
    p.move += [h * .012 * sin(tau * u), h * (-.09 + .03 * pull + .008 * b), h * (.10 - .07 * pull)]
    p.add(Hips=(9 - 5 * pull, 2.5 * sin(tau * u), 1.2 * sin(w)), Head=(6 - 6 * pull, 0, 3 * sin(w)), Fang_L=(-46 + 18 * sin(w), 0), Fang_R=(-46 - 18 * sin(w), 0), Palps=(-25 + 4 * sin(2 * w), 0, 9 * sin(w + .6)), Abdomen=(-3 + 2.5 * b + 5 * pull, 3 * sin(tau * u + 1)))
    for leg, m, i, g in each(): p.feet[leg] = [dict(x=-m * h * (.22 + .04 * m * sin(w)), z=-h * (.10 + .14 * pull), y=h * (.10 + .04 * m * sin(w) + .10 * pull)), dict(x=-m * h * .02, z=h * .10), dict(), dict(z=h * .04)][i]
    return p


def gait(p, s, u, way, w=1.):
    """Four legs carry while four swing; within a group they follow each other from the back."""
    h = s.size; stride, _, duty, lift, ahead = way
    for leg, m, i, g in each():
        f = feet_cycle((u - .5 * g - s.crawl[3 - i] * w) % 1, stride * h, duty + (.02, -.02, .01, -.01)[i], lift * h * (1.15, 1, .85, .95)[i] * (1 + .06 * m * (-1) ** i), 0, 0, reach=h * ahead[i]); q = f.pop('swing'); del f['pitch']
        f |= dict(x=-m * h * (.05, .02, .02, .05)[i] * q, fold=-14 * q, lean=(8, 4, -3, -8)[i] * q); p.feet[leg] = f


def walking(s, t, T):
    p = Pose(); u = t / T; h = s.size; w = tau * u; gait(p, s, u, s.walk)
    p.move += [h * .022 * sin(w + .4), h * (.01 + .018 * cos(2 * w + .5)), h * .02 * sin(2 * w)]
    p.add(Hips=(-1.5 + 1.2 * cos(2 * w + 1.2), 2.4 * sin(w), 1.8 * sin(w + .9)), Abdomen=(3 + 1.8 * cos(2 * w - .4), -4.0 * sin(w - .5), -1.6 * sin(w)), Head=(1.0 * sin(2 * w), -1.8 * sin(w)), Palps=(-7 + 3 * sin(2 * w), 0, 8 * sin(w + 1)))
    return p


def running(s, t, T):
    p = Pose(); u = t / T; h = s.size; w = tau * u; gait(p, s, u, s.run, .6)
    p.move += [h * .03 * sin(w + .4), h * (-.07 + .04 * cos(2 * w + .9)), 0]
    p.add(Hips=(-1 + 2.0 * cos(2 * w + 1.6), 3.0 * sin(w), 2.4 * sin(w + .9)), Abdomen=(6 + 3.2 * cos(2 * w - .2), -5.5 * sin(w - .5), -2 * sin(w)), Head=(-2 + 1.4 * sin(2 * w), -2.4 * sin(w)), Palps=(-22 + 4 * sin(2 * w), 0, 7 * sin(w + 1)), Fang_L=(-10, 0), Fang_R=(-10, 0))
    return p


def leaping(s, t, T):
    p = Pose(); h = s.size; k = lambda *a: K(t / T, *a)
    p.move += [0, h * k((0, 0), (.20, -.25), (.30, .12), (.45, s.lift), (.61, .10), (.72, -.22), (.90, .015), (1, 0)), h * k((0, 0), (.20, -.14), (.34, .14), (.60, .06), (.74, .05), (1, 0))]
    p.add(Hips=(k((0, 0), (.18, -3), (.31, -17), (.46, -3), (.62, 8), (.74, -4), (1, 0)), 0), Abdomen=(k((0, 0), (.18, 9), (.33, -14), (.5, 6), (.63, 12), (.74, -9), (.88, 3), (1, 0)), 0), Head=(k((0, 0), (.3, 5), (.6, -7), (1, 0)), 0), Palps=(k((0, 0), (.18, -12), (.3, -22), (.6, -34), (.74, -16), (1, 0)), 0))
    for leg, m, i, g in each():
        off, on = (.26, .27, .285, .30)[i] + .008 * g, (.60, .612, .618, .625)[3 - i] - .006 * g; share = k((0, 0), (off, 0), (off + .10, 1), (on - .12, 1), (on, 0), (1, 0))
        p.limp[leg] = (share, ((26, 24, 16, 14), (12, 24, 14, 12), (-14, 22, 18, 12), (-24, 10, 40, 20))[i]); p.feet[leg] = dict(y=h * .001 if off < t / T < on else 0)
    return p


def striking(s, t, T):
    p = Pose(); h = s.size; x = t / T; k = lambda *a: K(x, *a)
    p.move += [0, h * k((0, 0), (.12, -.07), (.36, .28), (.45, -.12), (.56, -.10), (.80, .03), (1, 0)), h * k((0, 0), (.12, .03), (.36, -.32), (.45, .52), (.56, .47), (.82, -.02), (1, 0))]
    p.add(Hips=(k((0, 0), (.12, 2), (.36, -40), (.45, 7), (.56, 6), (.80, -3), (1, 0)), 0), Abdomen=(k((0, 0), (.34, 4), (.45, -14), (.56, 9), (.74, -4), (1, 0)), 0), Head=(k((0, 0), (.34, -14), (.45, 9), (.56, 7), (1, 0)), 0),
          Fang_L=(k((0, 0), (.20, -20), (.36, -74), (.43, -60), (.47, -24), (.62, -20), (1, 0)), 0), Fang_R=(k((0, 0), (.22, -20), (.37, -70), (.43, -58), (.47, -24), (.62, -20), (1, 0)), 0), Palps=(k((0, 0), (.36, -44), (.46, -20), (.60, -18), (.84, 0), (1, 0)), 0))
    for leg, m, i, g in each():
        if i == 0:  # the first legs go up and come down ahead of the prey
            a = k((0, 0), (.08, 0), (.33, 1), (.35, 1), (.45, 0), (1, 0)); hit = k((0, 0), (.35, 0), (.45, 1), (.62, 1), (.84, 0), (1, 0)); back = bump(x, .62, .84)
            p.limp[leg] = (a, (22, 44, 32, 20)); p.feet[leg] = dict(z=h * .50 * hit, x=-m * h * .10 * hit, y=h * (.16 * back + .001 * (a > 0)))
        elif i == 1:
            a = bump(x, .16, .45); b = bump(x, .60, .82); hit = k((0, 0), (.30, 0), (.45, 1), (.60, 1), (.82, 0), (1, 0)); p.feet[leg] = dict(z=h * .34 * hit, y=h * (.62 * a + .12 * b), x=m * h * .10 * a)
    return p


def casting(s, t, T):
    p = Pose(); u = t / T; h = s.size; b = sin(tau * u); q = sin(tau * 9 * u)
    p.move += [0, h * (.02 + .012 * b), h * (-.16 + .012 * b)]
    p.add(Hips=(-23 + 1.2 * b + .4 * q, 0), Abdomen=(10 + 1.5 * b, 0), Head=(4 - 1.5 * b, 0), Fang_L=(-44 + 3 * q, 0), Fang_R=(-44 - 3 * q, 0), Palps=(-26 + 2 * q, 0, 2 * b))
    for leg, m, i, g in each():
        if i == 0: p.limp[leg] = (1., (20 + 1.2 * m * q, 34 + 3 * b, 40 - 3 * b, 26 + 1.5 * q))
        else: p.feet[leg] = [dict(z=h * .10, x=m * h * .06), dict(x=m * h * .08), dict(z=-h * .10, x=m * h * .10)][i - 1]
    return p


def hurt(s, t, T):
    p = Pose(); h = s.size; x = t / T; k = lambda *a: K(x, *a)
    p.move += [h * k((0, 0), (.22, -.13), (.62, .02), (1, 0)), h * k((0, 0), (.22, -.24), (.55, -.05), (.78, .02), (1, 0)), h * k((0, 0), (.22, -.24), (.66, -.03), (1, 0))]
    p.add(Hips=(k((0, 0), (.20, -9), (.55, 3), (1, 0)), k((0, 0), (.24, -9), (.7, 2), (1, 0)), k((0, 0), (.22, 11), (.6, -3), (1, 0))), Abdomen=(k((0, 0), (.18, 15), (.45, -8), (.72, 3), (1, 0)), k((0, 0), (.24, 10), (.6, -4), (1, 0))), Head=(k((0, 0), (.2, -8), (.5, 6), (1, 0)), 0), Palps=(k((0, 0), (.2, -30), (.6, -6), (1, 0)), 0), Fang_L=(k((0, 0), (.2, -34), (1, 0)), 0), Fang_R=(k((0, 0), (.2, -34), (1, 0)), 0))
    for leg, at, y, out in (('L1', .06, .42, -.22), ('L2', .10, .26, -.14), ('R3', .44, .14, .05), ('R1', .48, .16, .04)):
        a = bump(x, at, at + .42); p.feet[leg] = dict(y=h * y * a, x=(1 if leg[0] == 'L' else -1) * h * out * a, z=-h * .10 * a if at < .3 else 0)
    return p


def limp(a, b, t): return tuple(x + (y - x) * t for x, y in zip(a, b))


def along(x, *keys):
    """Way of a leg through (place, angles), one K for each angle."""
    return tuple(K(x, *[(q, v[j]) for q, v in keys]) for j in range(len(keys[0][1])))


def folded(s, i, q=1.):
    """Leg i folded flat beside the body. On the way there the knee stands high, so that the foot passes under it: q 0 to .3 to .5 to 1."""
    f = s.tuck[i][0]; return along(q, (0, (f * .2, 78, -60, -165)), (.3, (f * .4, 84, -78, -182)), (.5, (f * .6, 82, -100, -190)), (1, s.tuck[i])) + (1,)


def falling(s, t, T):
    """It sinks, folds the left legs and rolls over them, pushed by the right ones; on its back all of them curl."""
    p = Pose(); h = s.size; x = t / T; k = lambda *a: K(x, *a); p.floor = 1.
    p.move += [h * k((0, 0), (.30, .10), (.62, .52), (1, .56)), h * k((0, 0), (.08, .04), (.26, -.24), (.5, -.36), (1, -.4)), h * k((0, 0), (.12, -.08), (.4, -.12), (1, -.14))]
    p.add(Hips=(k((0, 0), (.10, -8), (.34, 5), (.58, -5), (.68, -1), (.80, -4), (1, -4)), k((0, 0), (.4, 9), (.65, 15), (1, 16)), k((0, 0), (.08, 4), (.26, -12), (.38, -58), (.47, -118), (.57, -186), (.67, -172), (.78, -178), (1, -177))),
          Abdomen=(k((0, 0), (.12, 13), (.38, -10), (.58, 6), (.68, -5), (.80, 1), (1, 0)), k((0, 0), (.4, 9), (.62, -5), (1, -3))), Head=(k((0, 0), (.2, -9), (.6, 6), (1, 5)), 0), Fang_L=(k((0, 0), (.2, -32), (.7, -12), (1, -22)), 0), Fang_R=(k((0, 0), (.2, -30), (.7, -14), (1, -14)), 0), Palps=(k((0, 0), (.3, -26), (.8, 14), (1, 22)), 0))
    for leg, m, i, g in each():
        lag = .015 * i + .02 * g; twitch = 9 * bump(x, .80 + lag, .96) * (1 if g else -.6); wild = ((22, 4, 30, 12), (8, 10, 22, 16), (-8, 8, 30, 12), (-22, 4, 32, 14))[i]; f, l, a, b = limp(wild, s.curl[i], k((0, 0), (.40 + lag, 0), (.56 + lag, .85), (.82 + lag, 1), (1, 1)))
        if m < 0: p.limp[leg] = (k((0, 0), (.22 + lag, 0), (.44 + lag, 1), (1, 1)), (f, l + twitch, a + twitch, b)); p.feet[leg] = dict(y=h * .22 * bump(x, .20 + lag, .56 + lag) + 1e-6 * (x > .02))
        elif x < .58 + lag: q = k((0, 0), (.02 + lag, 0), (.12 + lag, 1), (1, 1)); p.limp[leg] = (k((0, 0), (.05 + lag, 0), (.15 + lag, 1), (1, 1)), folded(s, i, k((0, 0), (.09 + lag, 0), (.34 + lag, 1), (1, 1)))); p.feet[leg] = dict(y=h * .20 * q + 1e-6, x=-h * .12 * q, fold=-70 * q)
        else: p.limp[leg] = (1., (f, l + twitch, a + twitch, b)); p.open = getattr(p, 'open', {}) | {leg: (k((0, 1), (.58 + lag, 1), (.80 + lag, 0), (1, 0)), folded(s, i))}
    return p


def rising(s, t, T):
    p = Pose(); h = s.size; x = t / T; k = lambda *a: K(x, *a); p.floor = 1.; e = falling(s, 1., 1.); to = lambda b, i, *a: k((0, e.turns[b][i]), *a, (1, 0))
    p.move += [h * k((0, .56), (.28, .54), (.56, .06), (1, 0)), h * k((0, -.4), (.5, -.4), (.62, -.24), (.74, -.12), (.90, .02), (1, 0)), h * k((0, -.14), (.6, -.04), (1, 0))]
    p.add(Hips=(to('Hips', 0, (.3, 4), (.55, -4), (.75, 2)), to('Hips', 1, (.35, 12), (.62, 0)), to('Hips', 2, (.10, -181), (.24, -166), (.36, -140), (.47, -70), (.58, 4), (.67, -3), (.76, 0))),
          Abdomen=(to('Abdomen', 0, (.2, -9), (.46, 11), (.60, -8), (.74, 5)), to('Abdomen', 1, (.4, -10), (.6, 3))), Head=(to('Head', 0, (.3, -6), (.6, 4)), 0), Fang_L=(to('Fang.L', 0, (.3, -30), (.7, -16)), 0), Fang_R=(to('Fang.R', 0, (.3, -26), (.7, -16)), 0), Palps=(to('Palps', 0, (.3, -14), (.6, -8)), 0))
    for leg, m, i, g in each():
        lag = .015 * i + .02 * g; w = 13 * bump(x, .06 + lag, .36 + lag) * sin(tau * (4.2 * x + .3 * i + .5 * g)); wild = ((24, 8, 34, 14), (8, 14, 28, 16), (-8, 12, 32, 14), (-24, 6, 34, 16))[i]; f, l, a, b = limp(s.curl[i], wild, k((0, 0), (.04 + lag, 0), (.24 + lag, 1), (1, 1)))
        if m < 0: on = .44 + lag; p.limp[leg] = (k((0, 1), (on, 1), (on + .16, 0), (1, 0)), (f + w * .6, l + w, a - w, b)); p.feet[leg] = dict(y=h * .30 * bump(x, on - .04, on + .24) + 1e-6 * (x < .99))
        elif x < .40: p.limp[leg] = (1., (f + w * .6, l + w, a - w, b)); p.open = getattr(p, 'open', {}) | {leg: (k((0, 0), (.18 + lag, 0), (.34 + lag, 1), (1, 1)), folded(s, i))}
        else: q = k((0, 1), (.72 + lag, 1), (.88 + lag, 0), (1, 0)); p.limp[leg] = (k((0, 1), (.70 + lag, 1), (.82 + lag, 0), (1, 0)), folded(s, i, k((0, 1), (.52 + lag, 1), (.76 + lag, 0), (1, 0)))); p.feet[leg] = dict(y=h * .20 * q + 1e-6 * (x < .99), x=-h * .12 * q, fold=-70 * q)
    return p


def web(s, t, T):
    """Abdomen up and over the back, the last legs guide the silk."""
    p = Pose(); h = s.size; x = t / T; k = lambda *a: K(x, *a)
    p.move += [0, h * k((0, 0), (.32, .08), (.46, .12), (.62, .10), (.88, .01), (1, 0)), h * k((0, 0), (.30, -.24), (.46, .14), (.60, .08), (.88, -.01), (1, 0))]
    p.add(Hips=(k((0, 0), (.32, 24), (.46, 36), (.60, 32), (.86, -2), (1, 0)), 0), Abdomen=(k((0, 0), (.10, -7), (.34, 62), (.46, 99), (.58, 90), (.86, -3), (1, 0)), 0), Head=(k((0, 0), (.32, -16), (.60, -18), (1, 0)), 0), Palps=(k((0, 0), (.32, -22), (.6, -20), (1, 0)), 0), Fang_L=(k((0, 0), (.3, -14), (.6, -12), (1, 0)), 0), Fang_R=(k((0, 0), (.3, -14), (.6, -12), (1, 0)), 0))
    for leg, m, i, g in each():
        if i == 3: a = k((0, 0), (.06, 0), (.34, 1), (.60, 1), (.84, 0), (1, 0)); p.limp[leg] = (a, limp((-6, 34, 6, -30), (28, 62, 14, -6), k((0, 0), (.36, 0), (.47, 1), (1, 1)))); p.feet[leg] = dict(y=h * .001 * (a > 0))
        elif i == 0: p.feet[leg] = dict(x=m * h * .10 * k((0, 0), (.24, 1), (.66, 1), (.9, 0), (1, 0)), y=h * .10 * (bump(x, .02, .24) + bump(x, .66, .90)))
    return p


def climb(s, t, T):
    """Head up, the belly to a wall or a thread ahead of it; the first and the last legs work near the middle, where the thread runs."""
    p = Pose(); u = t / T; h = s.size; w = tau * u; stride, _, duty, lift = s.climb
    p.add(Hips=(-90 + 1.5 * cos(2 * w), 0, 5 * sin(w)), Abdomen=(-8 + 3 * cos(2 * w - .5), 0, 0), Head=(-10 + 2 * sin(2 * w), 0, -4 * sin(w)), Palps=(-6, 0, 9 * sin(w + 1)))
    p.move += [h * .05 * sin(w), h * 1.30 + h * .03 * sin(2 * w), -h * .10 / .55]; p.ground = (rx(-90), np.array([0, h * (1.30 + .37 / .55), h * s.wall]))
    for leg, m, i, g in each():
        f = feet_cycle((u - .5 * g - s.crawl[3 - i]) % 1, stride * h, duty, lift * h, 0, 0); q = f.pop('swing'); del f['pitch']
        f['y'] = max(f['y'], 1e-6); f['x'] = m * h * (-.95, -.62, -.42, -.36)[i]; f['z'] += h * (.16, .10, 0, .30)[i]; f['fold'] = -14 * q; p.feet[leg] = f
    return p


def drop(s, t, T):
    """From above with spread legs, down deep into the knees."""
    p = Pose(); h = s.size; k = lambda *a: K(t, *a); high, land = s.rise, s.fall; v = high / land - 4.9 * land; y = high - v * t - 4.9 * t * t if t < land else 0
    sink = k((0, 0), (land, 0), (land + .11, -.31), (land + .20, -.29), (T - .16, .02), (T, 0)); vy = -(v + 9.8 * land)
    if t < land: p.move += [0, y, 0]
    else:  # keep the speed of the fall into the first frames
        d = t - land; p.move += [0, vy * d * max(0, 1 - d / .10) ** 2 + h * sink, 0]
    p.add(Hips=(k((0, -7), (land, -4), (land + .12, -3), (T - .2, -2), (T, 0)), 0), Abdomen=(k((0, 14), (land - .03, 17), (land + .10, 3), (land + .22, 8), (land + .36, -3), (T, 0)), 0), Head=(k((0, -8), (land, -7), (land + .12, 2), (land + .3, -5), (T, 0)), 0), Palps=(k((0, -30), (land, -34), (land + .12, -26), (T - .2, -8), (T, 0)), 0), Fang_L=(k((0, -30), (land, -44), (land + .15, -40), (T - .1, 0), (T, 0)), 0), Fang_R=(k((0, -30), (land, -44), (land + .15, -40), (T - .1, 0), (T, 0)), 0))
    for leg, m, i, g in each():
        share = k((0, 1), (land - .16, 1), (land - .012 * i, 0), (T, 0)) if t < land else 0.; w = 3 * sin(tau * (5 * t + .27 * i + .5 * g))
        p.limp[leg] = (share, (((22, 6, -10, -6)[i]), 33 + w, 44 + w, 18)); p.feet[leg] = dict(y=y if t < land else 0)
    return p


def stand(fn):
    """The clip on the feet of Standing."""
    def go(s, t, T):
        p = fn(s, t, T)
        for (leg, m, i, g), (x, z) in zip(each(), s.stance): f = p.feet.setdefault(leg, {}); f['x'] = f.get('x', 0) + m * x * s.size; f['z'] = f.get('z', 0) + z * s.size
        return p
    return go


def clips(s):
    """name: (function, frames, loops, more). Frames count both ends."""
    go = lambda q: dict(stride=round(q[0] * s.size, 4), speed=round(q[0] * s.size * 30 / q[1], 3)); at = lambda f: round(f / 30, 3)
    return {'Standing': (stand(standing), 121, True, {}), 'Eating': (stand(eating), 121, True, {}), 'Walking': (walking, s.walk[1] + 1, True, go(s.walk)), 'Running': (running, s.run[1] + 1, True, go(s.run)), 'Leaping': (stand(leaping), 31, False, dict(air=[at(9), at(18)])),
            'Striking': (stand(striking), 35, False, dict(hits=[at(15)], by='Mouth')), 'Casting': (stand(casting), 61, True, {}), 'Hurt': (stand(hurt), 18, False, {}), 'Falling': (stand(falling), 43, False, {}), 'Rising': (stand(rising), 52, False, {}),
            'Web': (stand(web), 40, False, dict(hits=[at(18)], by='Spinner')), 'Climb': (climb, s.climb[1] + 1, True, go(s.climb) | dict(wall=round(s.wall * s.size, 4))), 'Drop': (stand(drop), 43, False, dict(hits=[round(s.fall, 3)], by='Belly', rise=s.rise, air=[0, round(s.fall, 3)]))}
