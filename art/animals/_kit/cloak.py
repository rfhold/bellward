"""People of the grave: head, hands, limbs, boots, skirts and cloaks for bodies on the joints of the humans, on top of two.py.
Places are those of a human of 1.75 m; Body moves them to the body at hand. A cloak hangs on columns of joints: side, middle, side, each in an upper and a lower half."""
from math import asin, atan2, cos, degrees, pi, radians, sin

import numpy as np

import two
from motion import K, smooth
from rig import between, rx, ry, turn
from shape import mix, ring
from two import AXIS, Hang, act
from upright import arc, rod, sheet

SIDES = (('.L', 1), ('.R', -1))
# half rings of a head from the face to the back of it, from the mouth to the crown
HEAD = [[(0, 1.603, .133), (.017, 1.601, .129), (.033, 1.594, .115), (.047, 1.586, .088), (.056, 1.586, .054), (.059, 1.590, .008), (.046, 1.600, -.047), (0, 1.604, -.064)],
        [(0, 1.622, .138), (.017, 1.621, .133), (.036, 1.624, .118), (.052, 1.627, .094), (.062, 1.631, .056), (.066, 1.634, .006), (.055, 1.630, -.058), (0, 1.628, -.080)],
        [(0, 1.648, .135), (.015, 1.646, .130), (.036, 1.646, .121), (.059, 1.650, .098), (.069, 1.654, .058), (.070, 1.658, .004), (.061, 1.656, -.064), (0, 1.656, -.089)],
        [(0, 1.669, .131), (.013, 1.668, .122), (.031, 1.665, .107), (.057, 1.670, .094), (.068, 1.674, .056), (.072, 1.680, .002), (.064, 1.682, -.066), (0, 1.684, -.093)],
        [(0, 1.684, .131), (.013, 1.683, .120), (.031, 1.683, .105), (.057, 1.688, .094), (.067, 1.693, .056), (.072, 1.700, .000), (.063, 1.704, -.065), (0, 1.706, -.092)],
        [(0, 1.695, .137), (.014, 1.694, .137), (.034, 1.698, .132), (.057, 1.703, .107), (.067, 1.709, .057), (.071, 1.719, -.002), (.061, 1.724, -.062), (0, 1.726, -.087)],
        [(0, 1.737, .130), (.015, 1.737, .129), (.033, 1.740, .120), (.052, 1.744, .094), (.061, 1.748, .050), (.063, 1.754, -.006), (.052, 1.758, -.054), (0, 1.760, -.073)],
        [(0, 1.774, .092), (.011, 1.775, .090), (.022, 1.778, .080), (.033, 1.781, .060), (.039, 1.784, .032), (.039, 1.786, -.004), (.030, 1.786, -.034), (0, 1.786, -.044)]]
JAW = [[(0, 1.566, .120), (.014, 1.567, .116), (.027, 1.572, .096), (.037, 1.580, .064), (.043, 1.590, .034), (0, 1.590, .020)], [(0, 1.584, .134), (.020, 1.584, .128), (.036, 1.586, .106), (.045, 1.589, .068), (.049, 1.594, .032), (0, 1.598, .012)],
       [(0, 1.6005, .130), (.018, 1.6005, .126), (.032, 1.601, .108), (.041, 1.603, .074), (.047, 1.606, .034), (0, 1.606, .008)]]
#        ridge y z, half width, side y z, inside y z
NOSE = ((1.694, .136, .0075, 1.690, .124, 1.686, .110), (1.670, .148, .0095, 1.665, .130, 1.660, .110), (1.648, .162, .0145, 1.641, .136, 1.634, .112), (1.634, .158, .0105, 1.630, .142, 1.627, .122))
same = lambda x, y, z: (x, y, z)


def hinge(J, k):
    """The jaw turns under the ear."""
    J['Jaw'] = 'Head', np.array(J['Head'][1]) + np.array([0, .086, .004]) * k; return J


class Body:
    """m: shape.Model, R: two.Rig, k: height against 1.75 m, head: size of the head on top of that."""
    def __init__(self, m, R, k, head=1.): self.m, self.R, self.at, self.k, self.head = m, R, R.at, k, head

    def p(self, x, y, z): return np.array([x, y, z], float) * self.k
    def h(self, x, y, z): return self.at['Head'] + (np.array([x, y, z], float) - [0, 1.54, .016]) * self.k * self.head

    def face(self, paint, jaw, inside, shape=same, nose=same, chin=same, rough=.0014, part='Face', ears=.034):
        both = lambda q, f: np.array([self.h(*f(*p)) for p in q] + [self.h(*(np.array(f(*p)) * [-1, 1, 1])) for p in q[-2:0:-1]]); m = self.m; g = self.k * self.head
        m.shell(part, [both(q, shape) for q in HEAD], {'Head': 1}, paint, rough=rough, hold=(0, 3, 4), caps=(-.004, .004))
        m.shell('Nose', [np.array([self.h(*nose(*p)) for p in ((0, y1, z1), (w, y0, z0), (w * .8, y2, z2), (-w * .8, y2, z2), (-w, y0, z0))]) for y1, z1, w, y0, z0, y2, z2 in NOSE], {'Head': 1}, lambda c, n, i: (paint(c, n, 9)[0] * (.62 if n[1] < -.4 else 1), 1), rough=rough * .6, caps=(0, .002))
        m.shell('Jaw', [both(q, chin) for q in JAW], {'Jaw': 1}, lambda c, n, i: (inside, 0) if n[1] > .8 else jaw(c, n, i), rough=rough * .7)
        if ears:
            for _, s in SIDES: m.shell('Ears', [np.array([self.h(s * (x + .010 * (z < 0)), 1.668 + y * q, -.006 + z * q) for y, z in ((ears, .003), (ears * .5, .013), (-ears * .75, .008), (-ears * .6, -.006), (ears * .55, -.020))]) for x, q in ((.060, .75), (.079, 1.))], {'Head': 1}, lambda c, n, i: (jaw(c, n, 1)[0], 1), rough=.001, caps=(0, -.004))

    def eyes(self, white, pit, y=1.6765, size=1., z=.1075, x=.034, iris=None):
        for _, k in SIDES:
            e = lambda x, y, z: self.h(k * x, y, z); mid = e(x, y, z); u = np.array([k * .84, .03, -.54]); u /= np.linalg.norm(u); v = np.array([0, 1, 0.]); w = np.cross(u, v) * k; g = size * self.k * self.head * 1.12
            row = lambda q, d, dx=0.: np.array([mid + g * (u * (a * q + dx) + v * b * q + w * d) for a, b in ((-.013, -.001), (-.004, .0058), (.008, .0060), (.014, .001), (.006, -.0056), (-.006, -.0054))])
            self.m.shell('Eyes', [row(1, -.004), row(.92, .0030), row(.42, .0052)], {'Head': 1}, lambda c, n, i: (white if i or iris is None else pit, 0), caps=(0, .0004))
            if iris is not None: self.m.shell('Irises', [np.array([mid + g * (u * a * .0048 + v * b * .0050 + w * d) for a, b in ((1, 0), (.3, .95), (-.8, .6), (-.8, -.6), (.3, -.95))]) for d in (.0030, .0070)], {'Head': 1}, lambda c, n, i: (iris, 0), caps=(0, .0002))

    def strand(self, part, path, width, thick, paint, weights, flat=(1, 0, 0), rough=.0015):
        """A lock of hair, a flat wedge along a path. width: half of it, one for each point; flat: the way of the width."""
        P = [self.h(*q) for q in path]; g = self.k * self.head; f = np.array(flat, float); f /= np.linalg.norm(f); rows = []
        for i, c in enumerate(P):
            d = P[min(i + 1, len(P) - 1)] - P[max(i - 1, 0)]; d /= np.linalg.norm(d); q = f - d * (f @ d); q /= np.linalg.norm(q); o = np.cross(d, q); mid = self.h(0, 1.68, .0) * [1, 0, 1] + [0, min(c[1], self.h(0, 1.70, 0)[1]), 0]; o *= np.sign(o @ (c - mid)) or 1
            rows.append([c + q * width[i] * g, c + o * thick * g * (1 if i < len(P) - 1 else .4), c - q * width[i] * g, c - o * thick * g * .5])
        self.m.shell(part, [np.array(r) for r in rows], weights, paint, rough=rough)

    def hair(self, part, rows, paint, weights, rough=.0016):
        """Hair combed back, one closed shell from the brow over the crown to the nape. rows: half rings (x, y, z) from the middle down to the side."""
        self.m.shell(part, [np.array([self.h(*p) for p in q] + [self.h(-x, y, z) for x, y, z in q[:0:-1]]) for q in rows], weights, paint, rough=rough)

    def limb(self, part, s, arm, rows, paint, n=6, rough=.0022, caps=(0, 0), base=None):
        """rows: (u, (out, up, ahead), (half ahead, half across)); u from 0 to 1 along the upper bone, to 2 along the lower one."""
        A, B, C = (('UpperArm', 'Forearm', 'Hand') if arm else ('Thigh', 'Shin', 'Foot')); a, b, c = (self.at[q + s] for q in (A, B, C)); A, B, C = A + s, B + s, C + s; base = base or ('Chest' if arm else 'Hips'); k = 1 if s == '.L' else -1; path, w = [], []
        for u, o, _ in rows:
            path.append((a + (b - a) * max(u, 0) if u <= 1 else b + (c - b) * (u - 1)) + np.array([k * o[0], o[1], o[2]]) * self.k)
            w.append({base: 1.} if u < 0 else {base: .4, A: .6} if u < .16 else {A: 1.} if u < .8 else mix(A, B, round((u - .8) / .4, 3)) if u < 1.2 else {B: 1.} if u < 1.88 else mix(B, C, .35) if u < 1.98 else {C: 1.})
        self.m.shell(part, rod(path, [(x * self.k, y * self.k) for _, _, (x, y) in rows], n), w, paint, rough=rough, caps=caps)

    def hand(self, s, skin, nail, size=1., curl=1.35, long=1., claw=0., thick=1., rough=.0010):
        """Palm, four fingers and a thumb round a grip. curl: how open the grip is, claw: length of the nails in metres."""
        k = 1 if s == '.L' else -1; H = 'Hand' + s; c = self.at[H]; q0 = self.R.palm[s[1]]; p = c + q0; g = self.k * size; inn = -abs(q0[0]) / g; o = lambda out, up, z: p + np.array([k * out, up, z]) * g; slope = AXIS[1] / AXIS[2]; m = self.m; t = thick; up = q0[1] / g + .09
        m.shell('Hands', rod([o(inn, .088 - up, 0), o(inn + .006, .056, .001), o(.022, .018, .001), o(.026, .003, .001)], [(.025 * t, .0175 * t), (.037 * t, .0185 * t), (.043 * t, .0155 * t), (.040 * t, .011 * t)], 6), {H: 1}, skin, rough=rough, caps=(.004, 0))
        for z, links in ((.0310, (.042, .029, .022)), (.0105, (.046, .032, .024)), (-.0100, (.043, .030, .022)), (-.0300, (.034, .024, .019))):
            q = np.array([.027, .016 + .25 * abs(z)]); mid = np.array([-.012 * (curl - 1), slope * z * .55]); rad = np.array([.0325, .0255]) * curl; path = [o(*q, z * t)]
            for l in links:
                u = (q - mid) / rad; d = np.linalg.norm(u); f = asin(min(1, 1 / d)); v = -u / d; v = np.array([v[0] * cos(f) - v[1] * sin(f), v[0] * sin(f) + v[1] * cos(f)]) * rad; q = q + v / np.linalg.norm(v) * l * long; path.append(o(*q, z * t))
            size_ = [.0098 * t * g, .0094 * t * g, .0084 * t * g, .0054 * t * g]
            if claw: d = path[-1] - path[-2]; path.append(path[-1] + d / np.linalg.norm(d) * claw + [-k * claw * .15, 0, 0]); size_.append(.0014 * g)
            m.shell('Fingers', rod(path, size_, 4), {'Fingers' + s: 1}, lambda c, n, i: (nail, 0) if i == (3 if claw else 2) else skin(c, n, 5 if i else 4), rough=.0004, caps=(0, .002 if not claw else 0))
        m.shell('Thumbs', rod([o(inn - .004, .060, .018), o(-.031, .032, .042), o(-.032, -.004, .053), o(-.022, -.026, .056)], [.0130 * t * g, .0128 * t * g, .0104 * t * g, .0056 * t * g], 4), {H: 1}, lambda c, n, i: skin(c, n, 5) if i < 2 else (nail if claw or n[1] > .2 else skin(c, n, 5)[0], 0), rough=.0006, caps=(0, .001))

    def ground(self, s, out=21):
        """Places on a foot: (to the outside, up, ahead of the ankle)."""
        k = 1 if s == '.L' else -1; t = radians(out) * k; a, o = np.array([sin(t), 0, cos(t)]), np.array([cos(t), 0, -sin(t)]) * k; c = self.at['Foot' + s] * [1, 0, 1]; return lambda x, y, z: c + (o * x + a * z + [0, y, 0]) * self.k

    def barefoot(self, s, skin, nail, thin=1.):
        g = self.ground(s); F, T = 'Foot' + s, 'Toes' + s; sect = lambda z, w, h, x=0.: np.array([g(x - w, 0, z), g(x - w * 1.05, h * .45, z), g(x - w * .5, h, z), g(x + w * .45, h * .92, z), g(x + w * 1.05, h * .38, z), g(x + w, 0, z)])
        self.m.shell('Feet', [sect(-.058, .021, .045), sect(-.036, .030 * thin, .080), sect(.018, .032 * thin, .090), sect(.092, .045 * thin, .040), sect(.112, .045 * thin, .031)], [{F: 1}, {F: 1}, {F: 1}, mix(F, T, .5), {T: 1}], skin, rough=.0010, caps=(.005, 0))
        for x, z0, z1, w in ((-.030, .106, .168, .0128), (-.0068, .110, .164, .0088), (.0110, .108, .154, .0074), (.0270, .104, .143, .0068), (.0410, .098, .130, .0060)):
            self.m.shell('Toes', [np.array([g(x - w * q, y0, z), g(x - w * .8 * q, h, z), g(x + w * .8 * q, h, z), g(x + w * q, y0, z)]) for z, h, q, y0 in ((z0 - .012, .022, .9, .002), (z0 + (z1 - z0) * .62, .021, 1, 0), (z1, .006, .45, .001))], {T: 1}, lambda c, n, i: (nail, 0) if i == 1 and n[1] > .2 else skin(c, n, 5), rough=.0004)

    def boot(self, s, leather, sole, top=1.42, wide=1., cuff=1.):
        """A boot with a shaft up to top, counted as in limb."""
        g = self.ground(s); F, T, S = 'Foot' + s, 'Toes' + s, 'Shin' + s; w_ = wide; sect = lambda z, w, h, x=0., y=0.: np.array([g(x - w * w_, y, z), g(x - w * 1.06 * w_, y + (h - y) * .45, z), g(x - w * .5 * w_, h, z), g(x + w * .45 * w_, h * .95, z), g(x + w * 1.06 * w_, y + (h - y) * .42, z), g(x + w * w_, y, z)])
        W = [{F: 1}, {F: 1}, {F: 1}, mix(F, T, .5), {T: 1}, {T: 1}]
        self.m.shell('Boots', [sect(-.066, .026, .066, 0, .018), sect(-.040, .036, .105, 0, .018), sect(.022, .038, .108, 0, .018), sect(.090, .049, .064, .002, .016), sect(.140, .044, .046, .002, .016), sect(.176, .023, .030, -.002, .018)], W, leather, rough=.0012, caps=(.004, .003))
        self.m.shell('Soles', [np.array([g(x - w * w_, y, z), g(x - w * w_, .021, z), g(x + w * w_, .021, z), g(x + w * w_, y, z)]) for z, w, x, y in ((-.070, .027, 0, 0), (-.040, .038, 0, 0), (.020, .036, 0, 0), (.090, .051, .002, 0), (.142, .046, .002, 0), (.181, .023, -.002, .004))], W, sole, rough=.0005)
        self.limb('Shafts', s, 0, [(top, (0, 0, -.006), (.058 * cuff, .056 * cuff)), (top + .06, (0, 0, -.006), (.060 * cuff, .057 * cuff)), (1.72, (0, 0, -.004), (.049, .046)), (1.93, (0, 0, .002), (.046, .043)), (2, (0, -.030, .008), (.045, .040))], leather, rough=.0020, caps=(-.012, 0))

    def skirt(self, part, rows, low, paint, thick=(.006, .005, .0035), follow=(0, .35, .72), last=None, open_=0., rough=.003, back=.8, knee=0.):
        """Cloth round hips and thighs. rows: (half width, height, half depth, lower in front, middle); low: heights of the hem; last: half width, half depth of the hem; open_: half the slit in front, in degrees."""
        n = len(low); a = np.arange(n) / n * 2 * pi if not open_ else np.linspace(radians(open_), 2 * pi - radians(open_), n); k = self.k
        g = [[(x * sin(t) * k, (y + dy * cos(t)) * k, (z * cos(t) + mid) * k) for t in a] for x, y, z, dy, mid in rows]; X, Z, mid = last
        g.append([(X * sin(t) * k, y * k, (Z * cos(t) * (1 if cos(t) > 0 else back) + mid) * k) for t, y in zip(a, low)])
        def part_(t, q):
            e = q * abs(sin(t)) ** .5 if abs(sin(t)) > .01 else 0.; s = '.L' if sin(t) > 0 else '.R'
            return {'Hips': 1 - e, 'Thigh' + s: e} if e else {'Hips': 1.}
        W = [[part_(t, q) for t in a] for q in follow]
        if knee: W[-1] = [{j: x * (1 - knee) for j, x in w.items()} | {'Shin' + ('.L' if sin(t) > 0 else '.R'): knee} if abs(sin(t)) > .01 else w for w, t in zip(W[-1], a)]
        sheet(self.m, part, g, W, paint, thick, loop=not open_, rough=rough)


# --- cloaks

def columns(J, wide, top, mid, back, deep, middle=True):
    """Adds the joints of a cloak: Cloak.L .R (and Cloak) at the shoulders, Hem.L .R (and Hem) half way down. In metres."""
    for s, k in SIDES: J['Cloak' + s] = 'Chest', np.array([k * wide, top, back])
    if middle: J['Cloak'] = 'Chest', np.array([0, top, deep])
    for s, k in SIDES: J['Hem' + s] = 'Cloak' + s, np.array([k * wide * 1.05, mid, back * 1.2])
    if middle: J['Hem'] = 'Cloak', np.array([0, mid, deep * 1.15])
    return J


def cape(m, part, J, rows, low, paint, middle=True, folds=.012, thick=.004, rough=.003, top='Chest', bend=(.07, .16), train=None, alike=False):
    """A cloak that falls from the shoulders. rows: (height, half width, z at the sides, z behind); the last one takes its heights from low, one for each column. Weights follow the joints of columns(). bend: how far above the joint Hem the cloth begins to follow it, and over which height.
    train: (heights, one for each column, and span): below them the cloth follows the middle joint Hem, and Hem.L and Hem.R carry what is between; so it bends twice."""
    n = len(low); u = np.linspace(-1, 1, n); g, W = [], []; hi, half = J['Cloak.L'][1][1], J['Hem.L'][1][1]; end = min(low)
    for i, (y, x, side, back) in enumerate(rows):
        f = folds * min(1, i / 2) ; now = i == len(rows) - 1
        g.append([(x * sin(a * pi / 2 * .94), (low[j] if now else y + (0 if i else .012 * (1 - a * a))), side + (back - side) * cos(a * pi / 2) ** .8 + f * (1 if j % 2 else -1) * (1 + i * .12)) for j, a in enumerate(u)])
        w = []
        for j, a in enumerate(u):
            yy = low[j] if now else y; q = min(1, max(0, (hi - yy) / .10)); h = min(1, max(0, (half + bend[0] - yy) / bend[1])); s = '.L' if a > 0 else '.R'; e = min(1, abs(a) * 1.25) if middle else None
            cols = {'': 1 - e, s: e} if middle else ({'.L': .5 + a * .5, '.R': .5 - a * .5} if abs(a) < 1 else {s: 1.}); z = {top: 1 - q}
            for c, v in cols.items(): z['Cloak' + c] = z.get('Cloak' + c, 0) + q * (1 - h) * v; z['Hem' + c] = z.get('Hem' + c, 0) + q * h * v
            if train:
                g_ = min(1, max(0, (train[0][j] - yy) / train[1])); e_ = z.pop('Hem', 0.); r_ = .5 + .5 * max(-1, min(1, a * 1.6)); z['Hem.L'] = z.get('Hem.L', 0) + e_ * r_; z['Hem.R'] = z.get('Hem.R', 0) + e_ * (1 - r_); z = {b: v * (1 - g_) for b, v in z.items()}; z['Hem'] = g_
            w.append({b: v for b, v in z.items() if v > .02})
        W.append([{b: v / sum(q_.values()) for b, v in q_.items()} for q_ in w])
    sheet(m, part, g, W, paint, thick, rough=rough, alike=alike)


def outer(c, n, middle=(0, .02)):
    """True for the outer face of cloth round the body."""
    return n[0] * (c[0] - middle[0]) + n[2] * (c[2] - middle[1]) > 0


def behind(rig, pads, floor=.03, soft=9.):
    """push for a Hang: the point stays behind the body and above the ground. pads: (joint, from, to, radius), all in the place of rest.
    soft: most that one step of the swing moves it, in metres, so that a leg does not throw the cloth."""
    pads = [(j, np.array(a, float) - rig.at[j], np.array(b, float) - rig.at[j], r) for j, a, b, r in pads]
    def push(W, P, x):
        x = x.copy(); back = -W['Hips'][:, 2]
        for j, a, b, r in pads:
            a, b = P[j] + W[j] @ a, P[j] + W[j] @ b; d = b - a; f = min(1, max(0, (x - a) @ d / (d @ d))); v = x - a - d * f; along = v @ back; side = v - back * along; q = r * r - side @ side
            if q > 0 and along < q ** .5: x = x + back * min(q ** .5 - along, soft)
        x[1] = max(x[1], floor); return x
    return push


def hang(R, J, low, stiff=60, drag=7, wind=.6, most=70, middle=True, pads=(), floor=.03, soft=9.):
    """The Hangs of the joints of columns(), parents first. low: height of the hem."""
    push = behind(R, pads, floor, soft); names = ['.L', '.R'] + [''] * middle; out = []
    for c in names: out.append(Hang('Cloak' + c, tuple(J['Hem' + c][1]), stiff=stiff, drag=drag, wind=wind, most=most, push=push))
    for c in names: x = J['Hem' + c][1]; out.append(Hang('Hem' + c, (x[0] * 1.03, low, x[2] * 1.1), stiff=stiff * .7, drag=drag, wind=wind, most=most, push=push))
    return out


def drape(s, table, J, low, model, part='Cloak', pads=(), also=None, trail=5., fall=(20., 15.), hold=(4., 1.5), drag=5., wind=(2.2, 3.2), wave=(1.2, 3.), floor=.03, spread=(0., 0.), most=3.5, drop=1., kink=180., flow={}, begins={}):
    """Wraps a table so that the cloak of columns() hangs in the world and not on the turn of the chest: when the body bends it falls over the back, bends at the joints Hem and trails on the ground.
    Pairs are (upper, lower half). trail: degrees that it hangs behind the plumb line, fall: pull to its hang (1/s2), hold: pull to its place on the chest, wind: push for each m/s of a gait, wave: how much a gait shakes it, the lower half later;
    spread: how far the side columns part, with the bend of the body; most: m/s; drop: share of the lower half of the side columns that the cloth uses, see train of cape(), the rest may point into the ground. kink: largest angle between the middle Hem and each side one, in degrees, so that the cloth does not turn over. In the end the corners of the mesh are held above the ground."""
    # flow: {clip: (to the left, ahead)}, where the air comes from in a loop that does not go ahead, for each m/s; begins: {clip: (other clip, seconds)}, whose cloth a clip starts with.
    R = s.rig; at = R.at; cols = ('.L', '.R', ''); sgn = {'.L': 1, '.R': -1, '': 0}; tip = {c: np.array([at['Hem' + c][0] * 1.03, low, at['Hem' + c][2] * 1.1]) for c in cols}
    d1 = {c: at['Hem' + c] - at['Cloak' + c] for c in cols}; d2 = {c: tip[c] - at['Hem' + c] for c in cols}; L1, L2 = ({c: np.linalg.norm(d[c]) for c in cols} for d in (d1, d2)); caps_ = [(j, np.array(a, float) - at[j], np.array(b, float) - at[j], r) for j, a, b, r in pads]
    verts = np.concatenate([x['v'] for x in model.parts[part]]); wts = [w for x in model.parts[part] for w in x['w']]; share = {j: np.array([w.get(j, 0.) for w in wts]) for j in {j for w in wts for j in w}}
    unit = lambda v: v / (np.linalg.norm(v) or 1)

    def base(W):  # turn of the body round the plumb line, and the hang that belongs to it
        x = W['Chest'][:, 0]; return ry(degrees(atan2(-x[2], x[0]))) @ rx(trail)

    def out(W, P, x):  # out of the body, along its back
        back = -W['Hips'][:, 2]; most_ = 0.
        for j, a, b, r in caps_:
            a, b = P[j] + W[j] @ a, P[j] + W[j] @ b; d = b - a; f = min(1, max(0, (x - a) @ d / (d @ d))); v = x - a - d * f; along = v @ back; w = v - back * along; q = r * r - w @ w
            if q > 0 and along < q ** .5: most_ = max(most_, q ** .5 - along)
        return back * most_

    def lie(root, y, L, lo, back):  # the end of a stiff piece, lifted to the height lo without a change of its length
        if y[1] >= lo: return y
        h = min(L, max(-L, lo - root[1])); g = (y - root) * [1, 0, 1]; g = unit(g) if np.linalg.norm(g) > .05 * L else unit(back * [1, 0, 1]); return root + [0, h, 0] + g * (L * L - h * h) ** .5

    def settle_(W, P, c, a, b, lo=floor):
        root = P['Cloak' + c]; back = -base(W)[:, 2]
        for _ in range(3):
            for f in (.5, 1.): a = a + out(W, P, root + (a - root) * f) / f
            a = lie(root, root + unit(a - root) * L1[c], L1[c], lo + .03, back)
            e = drop if c else 1.
            for f in (.5, e): b = b + out(W, P, a + (b - a) * f)
            b = a + unit(lie(a, a + unit(b - a) * L2[c] * e, L2[c] * e, lo, back) - a) * L2[c]
        return a, b

    def frames(W, c, a, b, root):  # world turns of both joints
        Y = base(W); return arc(Y @ d1[c], a - root) @ Y, arc(Y @ d2[c], b - a) @ Y

    def body(name, i):
        fn, n, loop, _ = table[name]; T = (n - 1) / 30; p = fn(s, 0. if loop and i == n - 1 else i / 30, T); W, P = R.world(*R.solve(p)); R.short.clear(); return W, P

    done = {}; state = {}

    def swing(name, first):
        fn, n, loop, more = table[name]; m = n - 1; B = [body(name, i) for i in range(n)]; go = more.get('speed', 0.); sub = 8; dt = 1 / 30 / sub; x = None; res = [None] * n
        for i in range(-(4 * m) if loop else 0, m + 1):
            A, C = B[(i - 1) % m if loop else max(i - 1, 0)], B[i % m if loop else i]
            for q in range(1, sub + 1):
                f = q / sub; W = {j: A[0][j] * (1 - f) + C[0][j] * f for j in A[0]}; P = {j: A[1][j] * (1 - f) + C[1][j] * f for j in A[1]}; Y = base(W); U = W['Chest']; bent = max(0., min(1., (1 - U[1, 1]) / .5)); ph = 2 * pi * ((i - 1 + f) / m) if loop else 0.
                if x is None: x = {c: [np.array(v) for v in first[c]] if first else [P['Cloak' + c] + Y @ d1[c], P['Cloak' + c] + Y @ (d1[c] + d2[c]), np.zeros(3), np.zeros(3)] for c in cols}
                for c in cols:
                    a, b, va, vb = x[c]; root = P['Cloak' + c]; ahead = Y[:, 2] * [1, 0, 1]; sidew = Y[:, 0] * sgn[c]; w = -ahead * go if name not in flow else -(Y[:, 0] * [1, 0, 1] * flow[name][0] + ahead * flow[name][1]) * go; g = ph * 2 - .9 * (c == '') - .5 * (c == '.R')
                    fa = fall[0] * (root + Y @ d1[c] + sidew * spread[0] * bent - a) + hold[0] * (root + U @ d1[c] - a) - drag * va + w * wind[0] + np.array([0, wave[0] * go * sin(g), 0])
                    fb = fall[1] * (a + Y @ d2[c] + sidew * spread[1] * bent - b) + hold[1] * (a + U @ d2[c] - b) - drag * vb + w * wind[1] * (.45 if c and drop < 1 else 1) + np.array([0, wave[1] * go * sin(g - 1.5), 0]) * (.5 if c and drop < 1 else 1)
                    va, vb = va + fa * dt, vb + fb * dt; na, nb = settle_(W, P, c, a + va * dt, b + vb * dt); va, vb = (v * min(1, most / (np.linalg.norm(v) or 1)) for v in ((na - a) / dt, (nb - b) / dt)); x[c] = [na, nb, va, vb]
            if i >= 0: res[i] = {c: [np.array(v) for v in x[c]] for c in cols}
        if loop: res[m] = res[0]
        return res, B

    def turns(W, P, x):  # turns against the chest
        o = {}
        F = {c: frames(W, c, x[c][0], x[c][1], P['Cloak' + c]) for c in cols}
        for c in cols:
            a, b = F[c]
            if c: ang = degrees(np.arccos(np.clip((np.trace(F[''][1].T @ b) - 1) / 2, -1, 1))); b = between(F[''][1], b, kink / ang) if ang > kink else b
            o['Cloak' + c] = W['Chest'].T @ a; o['Hem' + c] = a.T @ b
        return o

    def place(W, P, o):
        W, P = dict(W), dict(P)
        for c in cols: W['Cloak' + c] = W['Chest'] @ o['Cloak' + c]; W['Hem' + c] = W['Cloak' + c] @ o['Hem' + c]; P['Hem' + c] = P['Cloak' + c] + W['Cloak' + c] @ d1[c]
        return W, P

    def above(W, P, o, least=.003):  # no corner of the cloth below the ground
        lift = dict.fromkeys(cols, 0.)
        for _ in range(12):
            V, Q = place(W, P, o); y = sum(w * ((verts - at[j]) @ V[j][1] + Q[j][1]) for j, w in share.items()); bad = False
            for c in cols:
                hem, up_ = (max(0., least - y[g].min()) if g.any() else 0. for g in (share['Hem' + c] > .3, share['Cloak' + c] > .5))
                if hem or up_:
                    bad = True; a = Q['Hem' + c]; b = a + V['Hem' + c] @ d2[c]; root = Q['Cloak' + c]; back = -base(W)[:, 2]; na = lie(root, a, L1[c], min(a[1] + (up_ + .001 if up_ > hem * .5 else hem * .15), root[1]), back); nb = lie(na, b, L2[c], b[1] + hem + .001 + (na - a)[1], back); X = arc(a - root, na - root) @ V['Cloak' + c]; Z = arc(b - a, nb - na) @ V['Hem' + c]; o['Cloak' + c] = W['Chest'].T @ X; o['Hem' + c] = X.T @ Z
            if not bad: break
        return o

    def bake(name):
        if name in done: return done[name]
        fn, n, loop, more = table[name]; m = n - 1; after = 'Falling' if name == 'Rising' and 'Falling' in table else 'Standing'
        if name != after: bake(after)
        first = None if name == 'Standing' else state[after][-1] if after == 'Falling' else state[after][0]
        if name in begins: after, at_ = begins[name]; bake(after); first = state[after][round(at_ * 30)]
        x, B = swing(name, None if loop else first); state[name] = x; q = [turns(*B[i], x[i]) for i in range(n)]
        if loop: q[m] = q[0]
        else:
            q[0] = dict(done[after][1][round(begins[name][1] * 30) if name in begins else -1 if after == 'Falling' else 0])
            if name != 'Falling':
                goal = done['Standing'][1][0]
                for i in range(n): f = smooth((i - (m - 12)) / 12); q[i] = {j: between(q[i][j], goal[j], f) for j in q[i]}
            if 'hold' in more:
                a, b = (round(t * 30) for t in more['hold'])
                for i in range(max(a, b - 9), b + 1): f = smooth((i - (b - 9)) / 9); q[i] = {j: between(q[i][j], q[a][j], f) for j in q[i]}
        plain = [dict(o) for o in q]; T = m / 30
        for i in range(n):
            if also:
                p = fn(s, i / 30, T); p.turns = {}; also(p, name, i / 30, T)
                for j, t in p.turns.items(): q[i][j] = q[i][j] @ turn(*t)
            q[i] = above(*B[i], q[i], .013 if name in ('Falling', 'Rising') else .003)
        done[name] = q, plain; return done[name]

    def wrap(name):
        fn, n, loop, more = table[name]
        def f(style, t, T): p = fn(style, t, T); p.set = p.set | bake(name)[0][round(t * 30)]; return p
        return f, n, loop, more
    return {name: wrap(name) for name in table}


# --- moves

def sweep(plan):
    """also for two.build: moves cloaks by hand on top of their swing. plan: {clip: [(seconds, {column: (pitch, yaw, roll)})]}, for the left side; pitch below 0 swings ahead, roll to the outside. Column 'Cloak' or 'Hem' moves both sides, 'Cloak.' or 'Hem.' the middle."""
    def f(p, clip, t, T):
        rows = plan.get(clip)
        if not rows: return
        for c in {c for _, q in rows for c in q}:
            keys = [(x, q[c]) for x, q in rows if c in q]; keys = [(0., (0, 0, 0))] * (keys[0][0] > 0) + keys + [(T, (0, 0, 0))] * (keys[-1][0] < T); a, b, r = (K(t, *((x, v[i]) for x, v in keys)) for i in range(3))
            if c[-1] == '.': p.turns[c[:-1]] = a, b, r
            else: p.turns[c + '.L'] = a, b, r; p.turns[c + '.R'] = a, -b, -r
    return f


class Rig(two.Rig):
    """A body that may lie in the ground: with pose.deep the hands are not held above it."""
    def solve(self, pose):
        keep = self.flat; self.flat = -9. if getattr(pose, 'deep', False) else keep
        try: return super().solve(pose)
        finally: self.flat = keep


def deep(entry):
    fn, *more = entry
    def f(*a): p = fn(*a); p.deep = True; return p
    return f, *more


def at_hit(s, entry, joint='Chest'):
    """Place at rest, on a joint, of the middle between both palms at the first hit: for the anchor Hands."""
    fn, n, _, more = entry; R = s.rig; i = round(more['hits'][0] * 30); W, P = R.world(*R.solve(fn(s, i / 30, (n - 1) / 30))); R.short.clear()
    mid = sum(P['Hand.' + t] + W['Hand.' + t] @ R.palm[t] for t in 'LR') / 2; return joint, R.at[joint] + W[joint].T @ (mid - P[joint])


def drink(s, wind=.62, hold=1.6):
    """Both hands grip shoulders ahead, pull them in, and the mouth goes down to the neck."""
    h = round((wind + .28) * 30) / 30; e = h + hold; bite = dict(hips=(0, -.13, .20), lean=(16, 0, 0), chest=(38, -8, -6), head=(24, 22, -20), jaw=(20,), toeR=(24, 0), handL=(-.02, -.12, .60), handR=(.02, -.02, .62), elbowL=(1, -.2, -.2), elbowR=(1, .1, -.2), openL=(10,), openR=(10,))
    return act(s, [(wind * .62, dict(hips=(0, -.06, -.06), chest=(-8, 0, 0), head=(-6, 0, 0), handL=(.34, .06, .62), handR=(.34, .12, .62), elbowL=(1, 0, -.4), elbowR=(1, 0, -.4), openL=(40,), openR=(40,))),
                   (wind, dict(hips=(0, -.08, .10), lean=(6, 0, 0), chest=(4, 0, 0), head=(-14, 10, -8), handL=(.02, -.06, .90), handR=(.02, .02, .90), openL=(14,), openR=(14,), jaw=(26,))),
                   (h, bite), (e, bite), (e + .24, dict(chest=(4, 0, 0), head=(-14, 0, 0), jaw=(4,), handL=(.24, -.30, .60), handR=(.24, -.24, .60), openL=(34,), openR=(34,))), (e + .70, {})],
               [('L', .30, wind, .02, .32, .06), ('L', e + .20, e + .46, 0, 0, .05)], hits=[h], by='Mouth', hold=[h, e], waves=[('jaw', (-5,), 3, .0), ('head', (2.2, 0, 0), 3, .1), ('chest', (1.2, 0, 0), 3, .2), ('hips', (0, .006, 0), 3, 0)])


FOLD = dict(hips=(0, -.50, -.12), lean=(34, 0, 0), chest=(72, 0, 0), head=(70, 0, 0), handL=(-.32, -.30, .34), handR=(-.32, -.38, .30), elbowL=(1, -.6, .3), elbowR=(1, -.6, .3), toeL=(18, 0), toeR=(26, 0), kneeL=(.05, 0, 1), kneeR=(.05, 0, 1))


def mist(s, a=16 / 30, b=26 / 30):
    """Both arms sweep the cloak round the body, which sinks into it; a hold in which it is gone; then it unfolds."""
    return act(s, [(.20, dict(hips=(0, .005, 0), chest=(-8, 0, 0), handL=(.72, -.30, .20), handR=(.72, -.30, .20), elbowL=(1, 0, -.6), elbowR=(1, 0, -.6))), (a, FOLD), (b, FOLD), (b + .28, dict(hips=(0, -.10, 0), lean=(4, 0, 0), chest=(6, 0, 0), head=(4, 0, 0), handL=(.66, -.40, .30), handR=(.66, -.40, .30), elbowL=(1, 0, -.6), elbowR=(1, 0, -.6), toeL=(0, 0), toeR=(0, 0))), (b + .66, {})], hold=[a, b])
