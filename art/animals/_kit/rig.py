"""Skeleton, poses and legs that reach a point on the ground. Bones have no rest rotation. Angles in degrees:
pitch lowers what points forward, yaw turns to the left, roll lowers the right side."""
import cmath
import math

import numpy as np


def rx(a): c, s = math.cos(math.radians(a)), math.sin(math.radians(a)); return np.array([[1, 0, 0], [0, c, -s], [0, s, c]])
def ry(a): c, s = math.cos(math.radians(a)), math.sin(math.radians(a)); return np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]])
def rz(a): c, s = math.cos(math.radians(a)), math.sin(math.radians(a)); return np.array([[c, -s, 0], [s, c, 0], [0, 0, 1]])
def turn(pitch=0, yaw=0, roll=0): return ry(yaw) @ rx(pitch) @ rz(roll)


def quat(m):
    """Rotation matrix to x y z w."""
    k = np.array([[m[0, 0] - m[1, 1] - m[2, 2], 0, 0, 0], [m[0, 1] + m[1, 0], m[1, 1] - m[0, 0] - m[2, 2], 0, 0],
                  [m[0, 2] + m[2, 0], m[1, 2] + m[2, 1], m[2, 2] - m[0, 0] - m[1, 1], 0], [m[2, 1] - m[1, 2], m[0, 2] - m[2, 0], m[1, 0] - m[0, 1], m.trace()]]) / 3
    q = np.linalg.eigh(k)[1][:, -1]
    return q if q[3] >= 0 else -q


def unquat(q):
    x, y, z, w = q / np.linalg.norm(q)
    return np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)], [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)], [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])


def between(a, b, t):
    if t <= 0: return a
    if t >= 1: return b
    p, q = quat(a), quat(b); d = p @ q
    if d < 0: q, d = -q, -d
    o = math.acos(min(1, d))
    return a if o < 1e-6 else unquat((math.sin((1 - t) * o) * p + math.sin(t * o) * q) / math.sin(o))


class Leg:
    """bones: from the one that turns at the top to the foot. bend: how much each joint below the top gives when the leg shortens."""
    def __init__(self, bones, toe, bend, blade=None):
        self.bones, self.toe, self.bend, self.blade = bones, np.array(toe, float), bend, blade


class Pose:
    """turns: {bone: (pitch, yaw, roll)}. move: of the hips. feet: {leg: dict(x, y, z, pitch, fold, blade)} from the rest place of the toe.
    limp: {leg: (share, [turns])} replaces the planted leg by plain turns, blade first when there is one."""
    def __init__(self):
        self.turns, self.move, self.feet, self.limp, self.floor = {}, np.zeros(3), {}, {}, 0.

    def add(self, **k):
        for n, a in k.items():
            n = n.replace('_', '.'); self.turns[n] = tuple(x + y for x, y in zip(self.turns.get(n, (0, 0, 0)), tuple(a) + (0,) * (3 - len(a))))
        return self


class Rig:
    def __init__(self, joints, legs, head=None):
        self.parent = {k: p for k, (p, _) in joints.items()}; self.at = {k: np.array(x, float) for k, (_, x) in joints.items()}
        self.names, self.legs, self.short = list(joints), legs, []
        self.steady = False   # True: a leg whose foot comes level with its top joint does not turn over there

    def world(self, R, move):
        W, P = {}, {}
        for k in self.names:
            p = self.parent[k]
            if p is None: W[k], P[k] = R[k], self.at[k] + move
            else: W[k] = W[p] @ R[k]; P[k] = P[p] + W[p] @ (self.at[k] - self.at[p])
        return W, P

    def chain(self, bones, end, extra, bend, goal):
        """Turns of a chain in its own plane so that end meets goal; both relative to the first joint. Returns roll, pitches, miss."""
        pts = [self.at[b] for b in bones] + [end]
        off = [complex(b[1] - a[1], b[2] - a[2]) for a, b in zip(pts, pts[1:])]
        x0 = pts[-1][0] - pts[0][0]; side = math.hypot(goal[0], goal[1]); y = -math.sqrt(max(side ** 2 - x0 ** 2, 1e-9))
        roll = math.degrees(math.atan2(goal[1], goal[0]) - math.atan2(y, x0)); want = complex(y, goal[2]); D = abs(want)
        def tip(f):
            e, a = 0, 0.
            for i, o in enumerate(off):
                if i: a += extra[i - 1] + bend[i - 1] * f
                e += o * cmath.exp(1j * math.radians(a))
            return e
        grid = np.arange(-70, 150, 2.); L = np.array([abs(tip(f)) for f in grid]); top = int(np.argmax(L[:60]))
        if D >= L[top]: f, miss = grid[top], D - L[top]
        else:
            hit = top + int(np.argmax(L[top:] < D)) if (L[top:] < D).any() else len(L) - 1
            lo, hi, miss = grid[hit - 1], grid[hit], 0.
            for _ in range(40):
                m = (lo + hi) / 2; lo, hi = (m, hi) if abs(tip(m)) > D else (lo, m)
            f = (lo + hi) / 2
        first = math.degrees(cmath.phase(want / tip(f)))
        return roll, [first] + [e + b * f for e, b in zip(extra, bend)], miss

    def top(self, leg, goal, roll, pitch):
        """Turn of the first joint of a leg. The roll about the way ahead has no answer for a foot straight ahead of the joint: near there the shortest turn out of the plane of the leg takes over. The foot is at the same place either way."""
        a = rz(roll) @ rx(pitch); far = np.linalg.norm(goal); w = min(1., max(0., (.50 + goal[1] / far) / .30))
        if not self.steady or not w: return a
        x0 = self.at[leg.bones[-1]][0] - self.at[leg.bones[0]][0]; side = math.hypot(goal[0], goal[1]); down = complex(-math.sqrt(max(side ** 2 - x0 ** 2, 1e-9)), goal[2]); way = complex(goal[1], goal[2]); way *= abs(down) / abs(way)
        u, v = np.array([x0, way.real, way.imag]) / far, goal / far; x = np.cross(u, v); k = np.array([[0, -x[2], x[1]], [x[2], 0, -x[0]], [-x[1], x[0], 0]])
        return between(a, (np.eye(3) + k + k @ k / (1 + u @ v)) @ rx(pitch + math.degrees(cmath.phase(way / down))), w * w * (3 - 2 * w))

    def solve(self, pose):
        """Local turns of all bones and the way of the hips."""
        R = {k: turn(*pose.turns.get(k, (0, 0, 0))) for k in self.names}
        for name, leg in self.legs.items():
            foot = dict(x=0, y=0, z=0, pitch=0, fold=0, blade=0, yaw=0) | pose.feet.get(name, {}); share, limp = pose.limp.get(name, (0., None))
            if leg.blade: R[leg.blade] = rx(foot['blade'])
            if share < 1:
                W, P = self.world(R, pose.move); up = self.parent[leg.bones[0]]; F = ry(foot['yaw']) @ rx(foot['pitch']); last = leg.bones[-1]
                goal = leg.toe + [foot['x'], foot['y'], foot['z']] + F @ (self.at[last] - leg.toe)
                extra = [0.] * (len(leg.bones) - 2); extra[-1] = foot['fold']
                goal = W[up].T @ (goal - P[leg.bones[0]]); roll, a, miss = self.chain(leg.bones[:-1], self.at[last], extra, leg.bend, goal)
                if miss > 2e-4 and share == 0: self.short.append((name, round(float(miss), 4)))
                R[leg.bones[0]] = self.top(leg, goal, roll, a[0]); M = W[up] @ R[leg.bones[0]]
                for b, q in zip(leg.bones[1:-1], a[1:]): R[b] = rx(q); M = M @ R[b]
                R[last] = M.T @ F
            if share > 0:
                for b, q in zip(([leg.blade] if leg.blade else []) + leg.bones, limp): R[b] = between(R[b], turn(*q) if isinstance(q, tuple) else rx(q), share)
        return R, pose.move


def skin(rig, part, R, move):
    W, P = rig.world(R, move); out = np.zeros_like(part['v'])
    for i in range(4):
        for j in np.unique(part['j'][:, i]):
            q = part['j'][:, i] == j; b = rig.names[j]
            out[q] += part['w'][q, i:i + 1] * ((part['v'][q] - rig.at[b]) @ W[b].T + P[b])
    return out
