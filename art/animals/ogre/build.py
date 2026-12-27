"""Ogre: belly, shoulders and a long club. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py"""
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import heavy
import two
import upright
from shape import Model, color, mix, ring
from heavy import Rig
from two import AXIS, Gait, Hang, Style
from upright import rod, sheet

SKIN, PALE, DEEP, SCAR = color(164, 138, 109), color(187, 161, 130), color(119, 98, 77), color(182, 128, 106)
HIDE, WORN, DARK = color(112, 80, 51), color(134, 99, 64), color(78, 56, 38)
FUR, TIP, ROOT = color(121, 97, 70), color(143, 118, 88), color(86, 68, 50)
ROPE, WOOD, BARK, CUT = color(140, 118, 80), color(120, 93, 64), color(88, 69, 50), color(154, 126, 88)
NAIL, HORN, EYE, PIT = color(96, 80, 60), color(170, 152, 114), color(136, 104, 48), color(34, 27, 22)

Q = 2.3; HALF = .30                                        # size of hands and feet; from a palm to the middle of the rock
J = upright.joints(tall=2.50, legs=.80, arms=1.14, wide=1.66, head=.92)
for n, x in (('Neck', (0, 2.060, .030)), ('Head', (0, 2.135, .120)), ('Jaw', (0, 2.160, .150))): J[n] = J[n][0], np.array(x)   # a head that sits low and ahead of the shoulders
J = heavy.between_palms(two.fingers(two.toes(J, .088 * Q, .018 * Q), (.022 * Q, -.046 * Q)))
J['Belly'] = 'Spine', np.array([0, 1.30, .05]); J['Pelt'] = 'Chest', np.array([.05, 1.90, -.36])
R = Rig(J, tip=.156 * Q, heel=.047 * Q, palm=1.25, flat=.05); at = R.at; palms = heavy.follow(R, HALF, (1.17, .12)); R.lips = np.array([0, .01, .25])
m = Model(41); r = m.rng


def skin(c, n, i):
    t = math.sin(c[0] * 13 + c[1] * 11 + .7) + math.sin(c[1] * 17 - c[2] * 15)
    return (DEEP if n[1] < -.62 else PALE if n[1] > .5 or t > 1.35 else DEEP * 1.12 if t < -1.75 else SKIN), 1


# --- trunk: hips, a belly that hangs over the belt, a broad breast
OUT = ((0, 0), (.04, .36), (.16, .74), (.36, .97), (.58, 1), (.80, .80), (.94, .42), (1, 0))
TRUNK = [((-.20, .93), (.20, .90), .27), ((-.27, 1.07), (.30, 1.01), .345), ((-.27, 1.19), (.515, 1.06), .405), ((-.27, 1.34), (.565, 1.23), .435), ((-.29, 1.52), (.475, 1.45), .42), ((-.33, 1.70), (.315, 1.62), .43), ((-.375, 1.88), (.300, 1.77), .455), ((-.365, 2.02), (.235, 1.93), .42), ((-.27, 2.13), (.15, 2.04), .27)]
BASE = [{'Hips': 1}, {'Hips': .9, 'Spine': .1}, {'Hips': .45, 'Spine': .55}, {'Spine': .85, 'Chest': .15}, {'Spine': .5, 'Chest': .5}, {'Chest': 1}, {'Chest': 1}, {'Chest': 1}, {'Chest': .85, 'Neck': .15}]
soft = (0, .25, .70, .80, .45, .08, 0, 0, 0); rings = [ring(*q, OUT) for q in TRUNK]; W = []
for q, base, f in zip(rings, BASE, soft):
    W.append([{**{b: x * (1 - g) for b, x in base.items()}, 'Belly': g} if (g := f * min(1, max(0, (c[2] - .02) / .28))) > .01 else base for c in q])


def trunk(c, n, i):
    if i == 4 and c[2] > .2 and n[1] < .1: return DEEP, 1       # crease under the breast
    if abs(c[0]) < .05 and c[2] > .25 and 1.18 < c[1] < 1.27: return DEEP, 1
    return skin(c, n, i)


m.shell('Trunk', rings, W, trunk, rough=.007, caps=(.01, 0))
m.shell('Neck', rod([(0, 1.93, -.10), (0, 2.06, -.02), (0, 2.16, .07), (0, 2.23, .12)], [(.23, .27), (.19, .215), (.145, .155), (.10, .11)], 8), [{'Chest': 1}, {'Chest': .5, 'Neck': .5}, {'Neck': .5, 'Head': .5}, {'Head': 1}], skin, rough=.005)
for path, wide in (([(.12, 1.42, .482), (.19, 1.33, .485), (.23, 1.23, .478)], .013), ([(-.30, 1.80, .245), (-.20, 1.74, .305), (-.12, 1.66, .318)], .012), ([(-.26, 1.86, .235), (-.17, 1.80, .285)], .010)):   # old cuts
    p = np.array(path); d = p[-1] - p[0]; d /= np.linalg.norm(d); out = p.mean(0) - [0, p.mean(0)[1], 0]; out /= np.linalg.norm(out); a = np.cross(d, out); a /= np.linalg.norm(a)
    m.shell('Scars', [np.array([c + a * wide * f, c + out * .004, c - a * wide * f, c - out * .05]) for c, f in zip(p, (.5, 1, .45))], {'Belly': .75, 'Spine': .25} if p[0, 1] < 1.5 else {'Chest': 1}, lambda c, n, i: (SCAR, 1))

# --- head: half rings from the face to the back of it
o = at['Head']
HEAD = [[(0, .020, .205), (.035, .018, .200), (.072, .014, .178), (.105, .008, .130), (.122, .004, .070), (.118, .004, -.005), (.085, .000, -.085), (0, .000, -.115)],
        [(0, .062, .200), (.032, .062, .196), (.074, .060, .178), (.116, .058, .128), (.130, .056, .066), (.126, .056, -.010), (.092, .052, -.100), (0, .050, -.132)],
        [(0, .098, .188), (.026, .096, .180), (.064, .092, .168), (.108, .098, .126), (.126, .100, .064), (.122, .102, -.012), (.090, .104, -.100), (0, .106, -.134)],
        [(0, .116, .182), (.024, .112, .162), (.056, .110, .146), (.098, .116, .118), (.120, .120, .062), (.118, .122, -.014), (.086, .126, -.098), (0, .128, -.130)],
        [(0, .128, .186), (.024, .130, .164), (.056, .130, .146), (.098, .136, .118), (.117, .140, .060), (.114, .142, -.014), (.084, .146, -.094), (0, .150, -.126)],
        [(0, .140, .206), (.026, .143, .212), (.062, .149, .206), (.106, .156, .154), (.118, .160, .066), (.112, .164, -.014), (.082, .168, -.090), (0, .172, -.118)],
        [(0, .192, .152), (.026, .193, .150), (.056, .194, .134), (.080, .196, .096), (.092, .199, .044), (.088, .201, -.018), (.064, .203, -.070), (0, .204, -.090)],
        [(0, .226, .070), (.018, .227, .068), (.034, .228, .056), (.046, .229, .036), (.050, .230, .008), (.046, .230, -.018), (.032, .230, -.040), (0, .230, -.050)]]


def face(c, n, i):
    x, z = abs(c[0]), c[2] - o[2]
    if z > .10 and i == 3 and .02 < x < .10: return DEEP * .45, 0
    if z > .10 and (i == 2 and .02 < x < .09 or i == 4 and x < .10): return DEEP * .8, 1
    return (PALE if n[1] > .45 or i == 1 and z > .08 and x > .05 else DEEP if n[1] < -.4 else SKIN), 1


both = lambda q: np.array(q + [(-x, y, z) for x, y, z in q[-2:0:-1]]) + o
m.shell('Face', [both(q) for q in HEAD], {'Head': 1}, face, rough=.003, hold=(0, 3, 4), caps=(-.006, .006))
m.shell('Nose', [np.array([(x0, y1, z1), (x0 + w, y0, z0), (x0 + w * .8, y2, z2), (x0 - w * .8, y2, z2), (x0 - w, y0, z0)]) + o for x0, y1, z1, w, y0, z0, y2, z2 in ((0, .140, .200, .020, .130, .182, .118, .165), (.006, .108, .226, .026, .098, .196, .086, .168), (.004, .076, .246, .043, .062, .212, .048, .180), (.002, .050, .240, .030, .042, .214, .038, .186))], {'Head': 1},
        lambda c, n, i: (DEEP * .75 if n[1] < -.4 else PALE if n[1] > .5 else SKIN * [1.10, .95, .90], 1), rough=.002, caps=(0, .004))
for k in (1, -1):
    mid = o + np.array([k * .074, .120, .1345]); u = np.array([k * .80, .06, -.52]); u /= np.linalg.norm(u); v = np.array([0, 1, 0.]); w = np.cross(u, v) * k
    m.shell('Eyes', [np.array([mid + u * a * q + v * b * q + w * d for a, b in ((-.018, -.001), (-.005, .0080), (.011, .0082), (.019, .002), (.008, -.0076), (-.008, -.0074))]) for q, d in ((1, -.006), (.92, .005), (.46, .0085))], {'Head': 1}, lambda c, n, i: (PIT if i > 1 or n[2] > .7 else EYE, 0), caps=(0, .0005))
JAW = [[(0, -.090, .172), (.042, -.086, .164), (.084, -.074, .126), (.104, -.058, .074), (.106, -.042, .018), (0, -.045, -.010)], [(0, -.046, .222), (.056, -.044, .206), (.102, -.038, .154), (.126, -.030, .090), (.127, -.022, .014), (0, -.020, -.020)], [(0, .012, .214), (.046, .012, .203), (.090, .006, .162), (.113, .002, .095), (.114, .000, .018), (0, .000, -.020)]]
m.shell('Jaw', [both(q) for q in JAW], {'Jaw': 1}, lambda c, n, i: (PIT * 1.4 if n[1] > .8 else DEEP if n[1] < -.4 else SKIN if i else SKIN * .92, 1), rough=.003)
for x, h in ((.060, .052), (-.066, .040)):
    m.shell('Teeth', [np.array([(x - .013, -.004, .196), (x + .013, -.004, .194), (x, -.004, .176)]) + o, np.array([(x - .009, h * .6, .203), (x + .009, h * .6, .201), (x, h * .6, .188)]) + o, np.array([(x, h, .198)]) + o], {'Jaw': 1}, lambda c, n, i: (HORN * (.85 if i == 0 else 1), 0))
for k in (1, -1):   # small torn ears
    e = lambda x, y, z: o + np.array([k * x, y, z]); far = .052 if k > 0 else .034
    m.shell('Ears', [np.array([e(.108, .128, .010), e(.112, .100, .020), e(.108, .066, .004), e(.104, .096, -.020)]), np.array([e(.108 + far * .6, .146, -.008), e(.112 + far * .6, .108, .008), e(.108 + far * .5, .072, -.008), e(.104 + far * .55, .106, -.028)]), np.array([e(.108 + far, .146, -.030), e(.108 + far, .120, -.022), e(.106 + far * .8, .098, -.026), e(.102 + far * .9, .120, -.040)])], {'Head': 1}, lambda c, n, i: (DEEP if n[2] > .5 else SKIN, 1), rough=.002)
for x0, x1, y1, w in ((0, .006, .03, .016), (-.064, -.090, .02, .017), (.058, .074, .02, .016)):   # greasy hair, only at the back
    path = o + np.array([(x0 * .8, .222, -.040), (x0 * 1.1, .190, -.105), (x0 * 1.3, .100, -.150), (x1 * 1.2, y1, -.165)])
    m.shell('Hair', [np.array([c + [w * f, 0, 0], c + [0, up * d, -d], c - [w * f, 0, 0]]) for c, f, d, up in zip(path, (.6, 1, 1.05, .3), (.012, .018, .018, .006), (1.2, .7, .1, 0))], [{'Head': 1}] * 3 + [{'Head': .7, 'Neck': .3}], lambda c, n, i: (color(66, 54, 43) * (1.25 if n[1] > .4 else 1), 0), rough=.0015)

# --- limbs; they start deep in the trunk, so that no gap opens at the armpit
for s, k in (('.L', 1), ('.R', -1)):
    a, b, c = (at[q + s] for q in ('UpperArm', 'Forearm', 'Hand')); e = lambda p, x, y, z: p + np.array([k * x, y, z]); t = lambda p, q, f, x=0, z=0: p + (q - p) * f + np.array([k * x, 0, z])
    U, F, H = 'UpperArm' + s, 'Forearm' + s, 'Hand' + s; wrap = (6, 7) if k > 0 else ()
    m.shell('Arms', rod([e(a, -.24, .03, -.02), e(a, -.09, .035, -.01), e(a, .030, -.035, 0), t(a, b, .36, .012), t(a, b, .70, .004, .004), t(a, b, 1.0, 0, -.008), t(b, c, .26, .006), t(b, c, .60, .003), t(b, c, .92), e(c, 0, -.030, 0)],
        [(.170, .130), (.200, .165), (.192, .165), (.164, .142), (.132, .116), (.112, .104), (.134, .118), (.112, .098), (.078, .070), (.056, .070)], 7),
        [{'Chest': 1}, {'Chest': .75, U: .25}, {'Chest': .25, U: .75}, {U: 1}, mix(U, F, .15), mix(U, F, .5), mix(U, F, .95), {F: 1}, mix(F, H, .25), {H: 1}], lambda c, n, i: ((WORN if (i + int(n[2] > 0)) % 2 else HIDE), 0) if i in wrap else skin(c, n, i), rough=.006)
    heavy.hand(m, R, s, k, Q, skin, NAIL, thick=.92)
    a, b, c = (at[q + s] for q in ('Thigh', 'Shin', 'Foot')); T, S, Fo = 'Thigh' + s, 'Shin' + s, 'Foot' + s
    m.shell('Legs', rod([e(a, -.04, .06, -.01), e(a, -.01, -.10, 0), t(a, b, .52, .01, .008), t(a, b, .90, 0, .012), t(a, b, 1.06, 0, .014), t(b, c, .34, .004, -.016), t(b, c, .70, 0, -.010), t(b, c, .96), e(c, 0, -.040, .006)],
        [(.165, .150), (.205, .180), (.176, .158), (.138, .128), (.134, .124), (.142, .126), (.112, .098), (.094, .088), (.098, .084)], 7),
        [{'Hips': 1}, {'Hips': .4, T: .6}, {T: 1}, mix(T, S, .25), mix(T, S, .6), {S: 1}, {S: 1}, mix(S, Fo, .4), {Fo: 1}], skin, rough=.006)
    heavy.foot(m, R, s, k, Q, skin, NAIL)

# --- crude hides
n = 14; a = np.arange(n) / n * 2 * math.pi; low = np.array([.65, .72, .66, .74, .65, .76, .76, .80, .77, .77, .66, .72, .67, .73])
rows = [[(x * math.sin(t), y - dy * math.cos(t), (z if math.cos(t) > 0 else zb) * math.cos(t)) for t in a] for x, y, z, zb, dy in ((.362, 1.075, .335, .292, .035), (.420, .880, .350, .345, .02))]
rows.append([(.470 * math.sin(t), y, (.375 if math.cos(t) > 0 else .365) * math.cos(t)) for t, y in zip(a, low)])
part = lambda t, q: {'Hips': 1 - q * abs(math.sin(t)) ** .5, 'Thigh.' + 'RL'[math.sin(t) > 0]: q * abs(math.sin(t)) ** .5} if abs(math.sin(t)) > .01 else {'Hips': 1.}
sheet(m, 'Kilt', rows, [[{'Hips': 1.}] * n, [part(t, .40) for t in a], [part(t, .74) for t in a]], lambda c, n, i: (DARK if n[1] < -.6 else WORN if math.sin(c[0] * 21 + c[2] * 17) > .35 else HIDE, 0), (.012, .010, .006), loop=True, rough=.008)
belt = [[(x * math.sin(t), y - .035 * math.cos(t), (z if math.cos(t) > 0 else zb) * math.cos(t)) for t in np.arange(12) / 12 * 2 * math.pi] for x, y, z, zb in ((.385, 1.100, .352, .310), (.392, 1.040, .360, .318))]
sheet(m, 'Belt', belt, {'Hips': 1}, lambda c, n, i: (ROPE if (int(math.atan2(c[0], c[2]) * 2.2 + 9)) % 2 else ROPE * .78, 0), .014, loop=True)
# a pelt over the left shoulder and the back; the right shoulder stays bare
deg = np.radians([30, 58, 90, 122, 150, 176, 200, 222]); n = len(deg); out = lambda t: max(0, math.sin(t)) ** 2
rows = [[(.225 * math.sin(t), 2.125 - .060 * math.cos(t), .19 * math.cos(t) - .070) for t in deg],
        [((.43 + .19 * out(t)) * math.sin(t), 2.090 + .055 * out(t) - .02 * math.cos(t), (.28 if math.cos(t) > 0 else .355) * math.cos(t) - .055) for t in deg],
        [((.46 + .23 * out(t)) * math.sin(t), y, (.35 if math.cos(t) > 0 else .385) * math.cos(t) - .040) for t, y in zip(deg, (1.82, 1.80, 1.88, 1.78, 1.72, 1.70, 1.76, 1.88))],
        [((.45 + .26 * out(t)) * math.sin(t), y, (.36 if math.cos(t) > 0 else .345) * math.cos(t) - .040) for t, y in zip(deg, (1.70, 1.70, 1.72, 1.52, 1.40, 1.30, 1.46, 1.72))]]
arm = lambda t, q: {'Chest': 1 - q * f, 'UpperArm.L': q * f} if t < 2.4 and (f := out(t)) > .02 else {'Chest': 1.}
tail = lambda t, q: {'Chest': 1 - q, 'Pelt': q} if t > 2.3 else arm(t, .60)
PW = [[{'Chest': 1.}] * n, [arm(t, .30) for t in deg], [tail(t, .4) for t in deg], [tail(t, 1.) for t in deg]]
fur = lambda c: TIP if (q := math.sin(c[0] * 19 + c[1] * 23 + c[2] * 7)) > .45 else ROOT * 1.15 if q < -.55 else FUR
sheet(m, 'Pelt', rows, PW, lambda c, n, i: (ROOT if n[1] < -.3 else fur(c), 0), (.018, .024, .020, .010), rough=.012)
grid = np.array(rows)
for i, name in ((3, 'Locks'), (2, 'Fur')):   # rows of locks that lie over each other
    for j in range(n):
        c = grid[i, j]; d = c - grid[i - 1, j] if i > 1 else grid[2, j] - c; d /= np.linalg.norm(d); w = grid[i, min(j + 1, n - 1)] - grid[i, max(j - 1, 0)]; w /= np.linalg.norm(w); u = np.cross(w, d); u *= np.sign(u @ (c - [0, c[1], 0]) + .5 * u[1]); long = .13 if j % 2 else .09; wide = .098; lift = u * (0 if i == 3 else .022)
        m.shell(name, [np.array([c - d * .05 + w * wide + lift * .4, c - d * .04 + u * .018 + lift, c - d * .05 - w * wide + lift * .4, c - d * .05 - u * .030]), np.array([c + d * long + w * (wide * x + dx) + u * y + lift * .6 for dx in [r.uniform(-.03, .03)] for x, y in ((.42, .004), (0, .020), (-.42, .004), (0, -.012))])], PW[i][j], lambda q, n, k, t=(TIP, FUR, ROOT * 1.2)[(j * 2 + i) % 3]: (t if n @ u > .2 else ROOT, 0), rough=.005)
strap = np.array([(.26, 2.03, .235), (.12, 1.88, .305), (-.06, 1.68, .345), (-.24, 1.44, .400), (-.375, 1.26, .260), (-.425, 1.20, .030), (-.385, 1.26, -.190), (-.20, 1.46, -.322), (.03, 1.66, -.370)]); rows = [[], []]
for i, p in enumerate(strap):
    d = strap[min(i + 1, 8)] - strap[max(i - 1, 0)]; d /= np.linalg.norm(d); q = p * [1, 0, 1]; q = q - d * (q @ d); q /= np.linalg.norm(q); w = np.cross(d, q) * .030
    for row, x in zip(rows, (1, -1)): row.append(p + w * x + q * .012)
near = [W[min(range(len(TRUNK)), key=lambda i: abs(rings[i][:, 1].mean() - p[1]))] for p in strap]
wide = [{'Chest': 1.} if p[1] > 1.6 else {'Spine': .25, 'Belly': .55, 'Chest': .2} if p[2] > .3 else {'Spine': .7, 'Chest': .3} for p in strap]
sheet(m, 'Strap', rows, [wide, wide], lambda c, n, i: (HIDE if i % 2 else WORN * .9, 0), .010)

# --- club: a young tree with the root end up, bound where the hands lie
p = at['Hand.R'] + R.palm['R']; X = np.array([1., 0, 0]); up = np.cross(AXIS, X); GAP = -.235; n = 7; a = np.arange(n) / n * 2 * math.pi
seg = [(-.34, .044, 0, 0), (-.30, .050, 0, 0), (-.27, .037, 0, 0), (.13, .037, 0, 0), (.17, .046, 0, 0), (.40, .052, .012, .006), (.62, .070, .004, .020), (.74, .092, -.006, .016), (.84, .108, -.012, .012), (.93, .122, .0, .0), (1.02, .120, .010, -.006), (1.12, .100, .006, 0), (1.17, .052, 0, .006)]
KNOT = {(6, 5): 1.45, (7, 2): 1.5, (8, 6): 1.55, (9, 1): 1.42, (9, 4): 1.5, (10, 6): 1.35, (10, 3): 1.3, (5, 1): 1.4}   # stumps of roots
m.shell('Club', [np.array([p + AXIS * z + X * (math.sin(t) * (q := rad * (KNOT.get((i, j)) or (r.uniform(.88, 1.08) if i > 4 else 1))) + x) + up * (math.cos(t) * q + y) for j, t in enumerate(a)]) for i, (z, rad, x, y) in enumerate(seg)], {'Hand.R': 1},
        lambda c, n, i: ((HIDE if n[0] * n[1] > 0 else DARK * 1.2) if i == 2 else CUT if i > 10 else BARK if math.sin(c[0] * 60 + c[1] * 40 + c[2] * 30) > .2 else WOOD, 0), rough=.001)

# --- how it moves
UP = (.80, 1, -.30)
s = Style(R, low=.075, back=.02, lean=(2, 0, 0), stoop=(13, 0, 0), look=(4, 0, 0), hands=((.27, -.84, .20), (.20, -.52, .34)), elbows=((.9, .05, -.8), (1, -.1, -.6)), feet=((.10, .08), (.10, -.08)), toe=(6, 8), knees=((.42, 0, 1), (.42, 0, 1)),
          more=dict(aimR=(*UP, 1), openL=(16,)), slow=1.55, wind=.74, blow=.11, alert=.62, breath=1.35, leap=.17,
          walk=Gait(stride=1.22, frames=36, duty=(.64, .64), lift=(.10, .10), heel=(34, 34), back=(44, 44), land=(-13, -13), low=.055, bob=.022, sway=.085, twist=9, turn=8, tilt=5, lean=3, chest=3, nod=2.2, narrow=.75, hands=((.27, -.84, .16), (.20, -.52, .34)), swing=(.24, .05), rise=.07),
          run=Gait(stride=2.00, frames=22, duty=(.455, .455), lift=(.20, .20), heel=(42, 42), back=(62, 62), land=(-6, -6), drop=.06, low=.10, bob=-.032, sway=.06, twist=13, turn=12, tilt=6, lean=9, chest=11, nod=3, look=-4, narrow=.7, hands=((.34, -.62, .22), (.22, -.44, .38)), swing=(.42, .08), rise=.18),
          cast=dict(aimR=(.25, 1, .35, 1), openL=(40,), handR=(.16, -.10, .70), handL=(.12, -.05, .76)))
ASIDE = (.95, .12, .30)
strike = heavy.maul(s, gap=GAP, ahead=.92, up=.62, aim=(0, -.40, 1))
def also(p, name, t, T):
    if name == 'Slam': u = .16 * two.bump(t, .10, .54); p.q['handR'] = p.q['handR'] + [0, 0, u]; p.q['spotR'] = p.q['spotR'] + [0, 0, u, 0]   # the fist goes up ahead of the shoulder, not through it
    palms(p, name, t, T)


table = two.clips(s, strike); table['Eating'] = heavy.higher(table['Eating'], .07); table |= {'Boulder': heavy.boulder(s, HALF, .32, ahead=.88, aim=ASIDE), 'Slam': heavy.fists(s, HALF, aim=ASIDE)}
gaps = heavy.grip_gap(s, strike, GAP); print('GRIP', [q for q in gaps if q[1] > 4], gaps[0][0], 'to', gaps[-1][0], 's, most', max(q for _, q in gaps), 'mm')
print('GRIP twirls', heavy.twirls(s, table))
hangs = [Hang('Belly', (0, 1.24, .46), stiff=420, weight=.5, drag=9, wind=0, most=9), Hang('Pelt', (.02, 1.24, -.50), stiff=120, drag=8, wind=.5, most=34, push=two.ball(R, 'Spine', (0, 1.40, .10), .52))]
L, Rr = (at['Hand' + q] + R.palm[q[1]] for q in ('.L', '.R')); MID = tuple(at['Palms'] + [HALF, 0, 0])
two.build(HERE, 'ogre', m, s, table, {'Cast.L': ('Hand.L', L), 'Cast.R': ('Hand.R', Rr), 'Mouth': ('Head', tuple(o + [0, .01, .23])), 'Back': ('Chest', (0, 1.85, -.40)), 'HeadTop': ('Head', tuple(o + [0, .33, .02])), 'Hands': ('Palms', MID), 'Crash': ('Palms', MID)},
          dict(height=2.4, shoulder=1.9, radius=.55, mass=300), bare=('Club',), held=('Club',), hangs=hangs, also=also)
