"""Ogre: a hump with a mantle of fur, a jaw with tusks, a skull on the shoulder that rams, a long club. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py"""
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
from motion import smooth
from two import AXIS, Gait, Hang, Style, act
from upright import rod, sheet

SKIN, PALE, DEEP, PAINT = color(168, 108, 72), color(204, 146, 98), color(112, 66, 52), color(226, 206, 170)
HIDE, WORN, DARK = color(92, 66, 52), color(122, 88, 62), color(62, 46, 42)
FUR, TIP, ROOT = color(74, 50, 36), color(118, 84, 56), color(44, 30, 28)
ROPE, WOOD, BARK, CUT = color(168, 140, 92), color(116, 84, 58), color(82, 60, 46), color(166, 132, 90)
NAIL, BONE, AGED, EYE, PIT = color(84, 66, 52), color(222, 206, 170), color(176, 154, 116), color(240, 178, 60), color(36, 24, 22)

Q = 2.55; HALF = .30                                       # size of hands and feet; from a palm to the middle of the rock
J = upright.joints(tall=2.50, legs=.76, arms=1.20, wide=1.84, head=1.2)
for n, x in (('Neck', (0, 1.900, .120)), ('Head', (0, 1.950, .270)), ('Jaw', (0, 1.975, .300))): J[n] = J[n][0], np.array(x)   # the head hangs ahead of the shoulders, below the hump
J = heavy.between_palms(two.fingers(two.toes(J, .088 * Q, .018 * Q), (.022 * Q, -.046 * Q)))
J['Belly'] = 'Spine', np.array([0, 1.24, .05]); J['Pelt'] = 'Chest', np.array([0, 1.84, -.40])
R = Rig(J, tip=.156 * Q, heel=.047 * Q, palm=1.25, flat=.05); at = R.at; palms = heavy.follow(R, HALF); R.lips = np.array([0, .01, .33])
Model.tones = (.95, .98, 1., 1.03)                         # broad calm planes
m = Model(41); r = m.rng


def height(c): return .70 + .40 * min(1, max(0, (c[1] - .25) / 1.55))   # dull feet, bright chest and head


def skin(c, n, i): return (DEEP if n[1] < -.55 else PALE if n[1] > .62 else SKIN) * height(c), 1


# --- trunk: a wedge that hangs forward from a hump, short in the waist
OUT = ((0, 0), (.04, .40), (.16, .78), (.36, .98), (.58, 1), (.80, .80), (.94, .42), (1, 0))
TRUNK = [((-.22, .88), (.22, .85), .29), ((-.28, 1.00), (.33, .95), .365), ((-.29, 1.13), (.50, 1.00), .415), ((-.31, 1.29), (.535, 1.17), .445), ((-.36, 1.48), (.500, 1.37), .475), ((-.44, 1.68), (.450, 1.53), .535), ((-.49, 1.90), (.400, 1.69), .565), ((-.46, 2.09), (.330, 1.84), .500), ((-.32, 2.20), (.230, 1.96), .310)]
BASE = [{'Hips': 1}, {'Hips': .9, 'Spine': .1}, {'Hips': .45, 'Spine': .55}, {'Spine': .85, 'Chest': .15}, {'Spine': .5, 'Chest': .5}, {'Chest': 1}, {'Chest': 1}, {'Chest': 1}, {'Chest': .85, 'Neck': .15}]
soft = (0, .25, .70, .80, .40, .05, 0, 0, 0); rings = [ring(*q, OUT) for q in TRUNK]; W = []
for q, base, f in zip(rings, BASE, soft):
    W.append([{**{b: x * (1 - g) for b, x in base.items()}, 'Belly': g} if (g := f * min(1, max(0, (c[2] - .02) / .28))) > .01 else base for c in q])


def trunk(c, n, i):
    if i == 4 and c[2] > .2: return DEEP * height(c), 1         # the shadow under the breast
    if i in (2, 3) and c[2] > .25 and abs(c[0]) < .30: return PALE * height(c) * 1.05, 1
    return skin(c, n, i)


m.shell('Trunk', rings, W, trunk, rough=.004, caps=(.01, 0))
m.shell('Neck', rod([(0, 1.86, -.16), (0, 1.96, .02), (0, 2.02, .17), (0, 2.05, .27)], [(.30, .36), (.25, .29), (.19, .20), (.13, .14)], 8), [{'Chest': 1}, {'Chest': .5, 'Neck': .5}, {'Neck': .5, 'Head': .5}, {'Head': 1}], skin, rough=.003)

# --- head: half rings from the face to the back of it. A low brow, small eyes, and a jaw wider than the skull
o = at['Head']; BIG = np.array([1.34, 1.30, 1.34])
HEAD = [[(0, .020, .200), (.040, .018, .196), (.078, .014, .176), (.110, .008, .130), (.126, .004, .070), (.120, .004, -.005), (.085, .000, -.085), (0, .000, -.115)],
        [(0, .062, .200), (.034, .062, .196), (.080, .060, .180), (.122, .058, .130), (.132, .056, .066), (.126, .056, -.010), (.092, .052, -.100), (0, .050, -.132)],
        [(0, .096, .186), (.026, .094, .176), (.066, .090, .164), (.112, .096, .124), (.128, .100, .064), (.122, .102, -.012), (.090, .104, -.100), (0, .106, -.134)],
        [(0, .118, .180), (.024, .112, .156), (.058, .110, .138), (.100, .116, .112), (.121, .120, .062), (.118, .122, -.014), (.086, .126, -.098), (0, .128, -.130)],
        [(0, .134, .190), (.024, .132, .166), (.058, .132, .146), (.100, .138, .116), (.118, .142, .060), (.114, .144, -.014), (.084, .146, -.094), (0, .150, -.126)],
        [(0, .146, .200), (.028, .152, .206), (.070, .162, .196), (.114, .170, .146), (.120, .166, .066), (.112, .166, -.014), (.082, .168, -.090), (0, .172, -.118)],
        [(0, .186, .164), (.028, .190, .162), (.060, .192, .142), (.084, .194, .098), (.092, .197, .044), (.088, .199, -.018), (.064, .201, -.070), (0, .202, -.090)],
        [(0, .214, .070), (.018, .215, .068), (.034, .216, .056), (.046, .217, .036), (.050, .218, .008), (.046, .218, -.018), (.032, .218, -.040), (0, .218, -.050)]]


def face(c, n, i):
    x, z = abs(c[0]) / BIG[0], (c[2] - o[2]) / BIG[2]
    if z > .09 and i in (2, 3, 4) and .016 < x < .108: return DEEP * .42, 0      # deep sockets below the brow
    if i == 1 and z > .06: return PALE * 1.12, 1
    return (PALE * 1.12 if n[1] > .40 else DEEP if n[1] < -.4 else SKIN * 1.08), 1


both = lambda q: np.array(q + [(-x, y, z) for x, y, z in q[-2:0:-1]]) * BIG + o
put = lambda x, y, z: np.array([x, y, z]) * BIG + o
m.shell('Face', [both(q) for q in HEAD], {'Head': 1}, face, rough=.002, hold=(0, 3, 4), caps=(-.006, .006))
m.shell('Nose', [np.array([put(x, y1, z1), put(x + w, y0, z0), put(x + w * .8, y2, z2), put(x - w * .8, y2, z2), put(x - w, y0, z0)]) for x, y1, z1, w, y0, z0, y2, z2 in ((0, .140, .200, .024, .130, .182, .118, .165), (0, .106, .232, .034, .096, .198, .086, .168), (0, .074, .252, .052, .058, .214, .046, .180), (0, .048, .244, .036, .040, .214, .036, .186))], {'Head': 1},
        lambda c, n, i: (DEEP if n[1] < -.4 else PALE * 1.12 if n[1] > .4 else SKIN * [1.12, .92, .86], 1), rough=.002, caps=(0, .004))
for k in (1, -1):
    mid = put(k * .068, .124, .1560); u = np.array([k * .86, .16, -.42]); u /= np.linalg.norm(u); v = np.array([0, 1, 0.]); w = np.cross(u, v) * k
    m.shell('Eyes', [np.array([mid + u * a * q + v * b * q + w * d for a, b in ((-.036, -.010), (-.010, .0150), (.022, .0210), (.040, .012), (.016, -.0170), (-.018, -.0190))]) for q, d in ((1, -.010), (.92, .012), (.42, .017))], {'Head': 1}, lambda c, n, i: (PIT if i > 1 else EYE, 0), caps=(0, .0005))
JAW = [[(0, -.104, .186), (.052, -.100, .178), (.104, -.086, .134), (.126, -.064, .076), (.118, -.042, .018), (0, -.045, -.010)], [(0, -.050, .256), (.074, -.048, .240), (.134, -.040, .172), (.154, -.030, .092), (.140, -.022, .014), (0, -.020, -.020)], [(0, .020, .250), (.064, .020, .236), (.120, .012, .176), (.136, .006, .096), (.122, .002, .018), (0, .000, -.020)]]
m.shell('Jaw', [both(q) for q in JAW], {'Jaw': 1}, lambda c, n, i: (PIT * 1.4 if n[1] > .8 else DEEP if n[1] < -.4 else PALE if i else SKIN, 1), rough=.003)
for k, h in ((1, .150), (-1, .125)):                       # two tusks out of the lower jaw
    path = [put(k * .082, -.010, .205), put(k * .092, h * .35, .232), put(k * .100, h * .75, .232), put(k * .098, h * 1.12, .212)]
    m.shell('Teeth', rod(path[:3], [(.030, .028), (.026, .024), (.015, .014)], 5) + [np.array([path[3]])], {'Jaw': 1}, lambda c, n, i: (AGED if i == 0 else BONE, 0))
for k in (1, -1):                                          # broad ears that stand out, one of them torn
    e = lambda x, y, z: put(k * x, y, z); far = .085 if k > 0 else .060
    m.shell('Ears', [np.array([e(.108, .136, .014), e(.114, .100, .026), e(.108, .060, .004), e(.102, .096, -.028)]), np.array([e(.108 + far * .6, .150, -.008), e(.112 + far * .6, .108, .012), e(.108 + far * .5, .066, -.008), e(.104 + far * .55, .106, -.032)]), np.array([e(.108 + far, .150, -.040), e(.108 + far, .126, -.030), e(.106 + far * .9, .106, -.034), e(.102 + far * .95, .126, -.048)])], {'Head': 1}, lambda c, n, i: (DEEP if n[2] > .5 else SKIN, 1), rough=.002)
# --- limbs; they start deep in the trunk, so that no gap opens at the armpit
for s, k in (('.L', 1), ('.R', -1)):
    a, b, c = (at[q + s] for q in ('UpperArm', 'Forearm', 'Hand')); e = lambda p, x, y, z: p + np.array([k * x, y, z]); t = lambda p, q, f, x=0, z=0: p + (q - p) * f + np.array([k * x, 0, z])
    U, F, H = 'UpperArm' + s, 'Forearm' + s, 'Hand' + s; wrap = (6, 7)

    def arm(c, n, i, s=s):
        if i in wrap: return ((WORN if i == 6 else HIDE) if s == '.R' else (PAINT if i == 7 else SKIN)) * height(c) * 1.1, 0
        return skin(c, n, i)

    m.shell('Arms', rod([e(a, -.26, .03, -.02), e(a, -.10, .035, -.01), e(a, .040, -.030, 0), t(a, b, .36, .020), t(a, b, .70, .006, .004), t(a, b, 1.0, 0, -.008), t(b, c, .26, .010), t(b, c, .60, .008), t(b, c, .92), e(c, 0, -.030, 0)],
        [(.190, .150), (.235, .195), (.232, .200), (.192, .165), (.146, .128), (.124, .114), (.168, .148), (.160, .140), (.106, .096), (.066, .082)], 7),
        [{'Chest': 1}, {'Chest': .75, U: .25}, {'Chest': .25, U: .75}, {U: 1}, mix(U, F, .15), mix(U, F, .5), mix(U, F, .95), {F: 1}, mix(F, H, .25), {H: 1}], arm, rough=.003)
    heavy.hand(m, R, s, k, Q, skin, NAIL, thick=1.0)
    a, b, c = (at[q + s] for q in ('Thigh', 'Shin', 'Foot')); T, S, Fo = 'Thigh' + s, 'Shin' + s, 'Foot' + s
    m.shell('Legs', rod([e(a, -.05, .06, -.01), e(a, -.01, -.10, 0), t(a, b, .52, .01, .008), t(a, b, .90, 0, .012), t(a, b, 1.06, 0, .014), t(b, c, .34, .004, -.016), t(b, c, .70, 0, -.010), t(b, c, .96), e(c, 0, -.040, .006)],
        [(.180, .165), (.220, .195), (.195, .176), (.156, .146), (.152, .142), (.168, .150), (.136, .122), (.112, .106), (.112, .098)], 7),
        [{'Hips': 1}, {'Hips': .4, T: .6}, {T: 1}, mix(T, S, .25), mix(T, S, .6), {S: 1}, {S: 1}, mix(S, Fo, .4), {Fo: 1}], skin, rough=.003)
    heavy.foot(m, R, s, k, Q, skin, NAIL)

# --- a kilt of one hide with a ragged hem, and a wide belt
n = 12; a = np.arange(n) / n * 2 * math.pi; low = np.array([.52, .66, .60, .70, .60, .72, .62, .72, .62, .70, .60, .66])
rows = [[(x * math.sin(t), y - dy * math.cos(t), (z if math.cos(t) > 0 else zb) * math.cos(t)) for t in a] for x, y, z, zb, dy in ((.392, 1.010, .365, .305, .035), (.455, .820, .385, .365, .02))]
rows.append([(.505 * math.sin(t), y, (.420 if math.cos(t) > 0 else .390) * math.cos(t)) for t, y in zip(a, low)])
part = lambda t, q: {'Hips': 1 - q * abs(math.sin(t)) ** .5, 'Thigh.' + 'RL'[math.sin(t) > 0]: q * abs(math.sin(t)) ** .5} if abs(math.sin(t)) > .01 else {'Hips': 1.}
sheet(m, 'Kilt', rows, [[{'Hips': 1.}] * n, [part(t, .40) for t in a], [part(t, .74) for t in a]], lambda c, n, i: (DARK if n[1] < -.6 or i else HIDE, 0), (.014, .012, .012), loop=True, rough=.004, alike=True)
belt = [[(x * math.sin(t), y - .035 * math.cos(t), (z if math.cos(t) > 0 else zb) * math.cos(t)) for t in np.arange(12) / 12 * 2 * math.pi] for x, y, z, zb in ((.345, 1.105, .325, .262), (.414, 1.068, .391, .322), (.432, .960, .405, .338))]   # its upper edge goes with the belly, and a lip closes it against the skin
sheet(m, 'Belt', belt, [[{'Hips': 1 - x, 'Spine': x} if x else {'Hips': 1.}] * 12 for x in (.50, .34, 0)], lambda c, n, i: (WORN, 0), .020, loop=True)
m.shell('Belt', [np.array([(x * w, .975 + y * w, z) for x, y in ((0, -.085), (-.075, -.02), (-.06, .065), (.06, .065), (.075, -.02))]) for w, z in ((1, .385), (1, .425), (.62, .450))], {'Hips': 1}, lambda c, n, i: (AGED if i else BONE, 0), caps=(0, .004))

# --- a mantle of dark fur over hump and shoulders: one shell, and few large locks that lie on it
fur = lambda c, n, u, t: (t if n @ u > .1 else ROOT, 0)


def lock(name, p, way, out, wide, long, thick, weight, tone):
    d = two.unit(way); u = two.unit(np.array(out, float) - d * (np.array(out, float) @ d)); w = np.cross(u, d); p = np.array(p, float); side = r.uniform(-.25, .25) * wide
    cut = lambda f, x, y, dx=0: np.array([p + d * long * f + w * (wide * x + dx), p + d * long * f + u * thick * y + w * dx, p + d * long * f - w * (wide * x - dx), p + d * long * f - u * thick * .7])
    m.shell(name, [cut(-.25, .70, .2), cut(.25, 1, 1), cut(.66, .66, .8, side * .5), np.array([p + d * long + w * side - u * thick * .3])], weight, lambda c, n, i: fur(c, n, u, tone if i < 2 else TIP), rough=.004)


def over(ring_, out, up, wide, high):
    """A ring of the trunk, pushed out, and farther over the shoulders."""
    q = []
    for c in ring_:
        mid = np.array([0, c[1], -.05]); d = two.unit((c - mid) * [1, 0, 1]); g = min(1, abs(c[0]) / .50) ** 3; q.append(c + d * out + [np.sign(c[0]) * wide * g, up + high * g, 0])
    return np.array(q)


hem = over(rings[6] * .45 + rings[5] * .55, .085, 0, .17, .10)
grid = [over(rings[8] * [.86, 1, .86], 0, .050, 0, .02), over(rings[8], .055, .030, .05, .05), over(rings[7], .065, .025, .14, .115), over(rings[6], .080, .010, .19, .13), hem]


def bare(c):
    """How far the mantle is drawn back: the breast and the arm with the club are free."""
    t = math.atan2(c[0], c[2] + .05); near = lambda mid, wide: max(0, 1 - (abs((t - mid + math.pi) % (2 * math.pi) - math.pi) / wide) ** 3)
    return max(.80 * near(-.35, 1.15), .62 * near(-1.45, .75))


free = [bare(c) for c in grid[3]]
def up(q, k, j):
    x = k * (1 - free[j]); i = min(3, int(x)); return q[i][j] + (q[i + 1][j] - q[i][j]) * (x - i)


grid = [np.array([up(grid, k, j) for j in range(len(free))]) for k in range(5)]
hold = lambda c: {'Chest': 1 - (f := .50 * min(1, max(0, (abs(c[0]) - .42) / .25))), 'UpperArm.' + 'RL'[int(c[0] > 0)]: f} if abs(c[0]) > .43 else {'Chest': 1.}
sheet(m, 'Pelt', grid, [[hold(c) for c in q] for q in grid], lambda c, n, i: (ROOT if n[1] < -.3 else FUR * (1.18 if n[1] > .75 else 1), 0), (.010, .016, .020, .020, .014), loop=True, rough=.006)
for i, name in ((4, 'Fur'), (3, 'Locks'), (2, 'Locks')):
    for j, c in enumerate(grid[i]):
        if i == 2 and j % 2 or i < 4 and free[j] > .3: continue
        d = two.unit(c - grid[i - 1][j]) - [0, .35 if i == 4 else .1, 0]; q = c * [1, 0, 1]; u = two.unit(q) + [0, .15 if i == 4 else .8, 0]; rear = c[2] < -.25; front = c[2] > .2
        lock(name, c - two.unit(d) * .05 + two.unit(u) * .008, d, u, .150 if i > 2 else .165, (.46 if rear else .20 if front or free[j] > .3 else .30) * (1 if j % 2 else .84) if i == 4 else .27, .040, {'Chest': .35, 'Pelt': .65} if rear and i == 4 else hold(c), FUR * (1.14, .98, 1.26)[(j + i) % 3])
m.shell('Knot', rod([put(0, .190, -.030), put(0, .245, -.045), put(0, .262, -.060)], [(.058, .058), (.040, .040), (.048, .048)], 6), {'Head': 1}, lambda c, n, i: (BONE if i else ROOT, 0), rough=.002)
for turn, long, tone in ((-.45, .26, .95), (.45, .27, 1.1), (0, .36, 1.25)):   # a knot of hair
    lock('Hair', put(turn * .03, .262, -.062), (turn, .25, -1), (0, 1, .3), .058, long, .050, {'Head': 1}, FUR * tone)

# --- the skull of a bull on the left shoulder, with which it rams
c = np.array([.560, 2.090, .060]); f = two.unit((.42, -.34, .84)); u = two.unit(np.array([.35, 1., 0]) - f * (f @ np.array([.35, 1., 0]))); w = np.cross(u, f)
sect = lambda z, x, y0, y1: np.array([c + f * z + w * a * x + u * (y0 + (y1 - y0) * b) for a, b in ((0, 1), (.72, .90), (1, .45), (.62, 0), (-.62, 0), (-1, .45), (-.72, .90))])
CR = {'Chest': .85, 'UpperArm.L': .15}
m.shell('Skull', [sect(-.13, .085, -.02, .09), sect(-.05, .135, -.05, .125), sect(.06, .140, -.06, .115), sect(.17, .092, -.05, .070), sect(.29, .078, -.05, .040), sect(.34, .055, -.05, .010)], CR, lambda q, n, i: (PIT if i == 2 and abs((q - c) @ w) > .07 and (q - c) @ u > -.01 else AGED if n @ u < .1 or i > 3 else BONE, 0), rough=.004, caps=(.01, .01))
for k in (1, -1):
    path = [c + f * -.03 + w * k * .10 + u * .06, c + f * -.02 + w * k * .22 + u * .08, c + f * .05 + w * k * .33 + u * .16, c + f * .17 + w * k * .36 + u * .27, c + f * .28 + w * k * .33 + u * .36]
    m.shell('Horns', rod(path[:4], [(.056, .056), (.052, .052), (.040, .040), (.022, .022)], 6) + [np.array([path[4]])], CR, lambda q, n, i: ((HIDE, DARK * 1.5, AGED, BONE)[i], 0))
strap = np.array([(.40, 1.93, .330), (.22, 1.76, .430), (.02, 1.56, .490), (-.18, 1.34, .520), (-.36, 1.14, .380), (-.445, 1.06, .060)]); rows = [[], []]
for i, p in enumerate(strap):
    d = strap[min(i + 1, 5)] - strap[max(i - 1, 0)]; d /= np.linalg.norm(d); q = p * [1, 0, 1]; q = q - d * (q @ d); q /= np.linalg.norm(q); wd = np.cross(d, q) * .045
    for row, x in zip(rows, (1, -1)): row.append(p + wd * x + q * .022)
wide = [{'Chest': 1.} if p[1] > 1.6 else {'Spine': .25, 'Belly': .55, 'Chest': .2} if p[2] > .3 else {'Spine': .7, 'Chest': .3} for p in strap]
sheet(m, 'Strap', rows, [wide, wide], lambda c, n, i: (HIDE, 0), .014)

# --- club: a young tree with the root end up, bound where the hands lie, with teeth of bone in its head
p = at['Hand.R'] + R.palm['R']; X = np.array([1., 0, 0]); up = np.cross(AXIS, X); GAP = -.235; n = 7; a = np.arange(n) / n * 2 * math.pi
seg = [(-.36, .050, 0, 0), (-.31, .062, 0, 0), (-.27, .040, 0, 0), (.13, .040, 0, 0), (.17, .052, 0, 0), (.38, .062, .014, .006), (.58, .088, .004, .022), (.72, .128, -.008, .018), (.86, .168, -.014, .012), (1.00, .180, .0, .0), (1.12, .160, .010, -.006), (1.20, .100, .006, 0)]
KNOT = {(7, 2): 1.18, (8, 6): 1.16, (9, 1): 1.12, (9, 4): 1.16, (10, 3): 1.14, (5, 1): 1.3}
spin = lambda t, q, x=0, y=0: X * (math.sin(t) * q + x) + up * (math.cos(t) * q + y)
m.shell('Club', [np.array([p + AXIS * z + spin(t, rad * (KNOT.get((i, j)) or (r.uniform(.95, 1.04) if i > 4 else 1)), x, y) for j, t in enumerate(a)]) for i, (z, rad, x, y) in enumerate(seg)], {'Hand.R': 1},
        lambda c, n, i: (HIDE if i == 2 else DARK if i == 6 else CUT if i > 9 else BARK if i < 6 else WOOD, 0), rough=.001, caps=(0, .02))
for z, t in ((.84, .4), (.90, 2.5), (.86, 4.6), (1.04, 1.4), (1.06, 3.5), (1.02, 5.6)):
    q = p + AXIS * z; d = spin(t, 1); m.shell('Spikes', rod([q + d * .12, q + d * .19], [(.040, .040), (.030, .030)], 5) + [np.array([q + d * .275 + AXIS * .03])], {'Hand.R': 1}, lambda c, n, i: (AGED if i == 0 else BONE, 0))

# --- how it moves
DRAG, REST, CANE = (.42, -.62, -.72), (.30, -.62, -.10), (.22, -.58, .78)   # ways of the club: dragged behind, beside the foot, as a stick
s = Style(R, low=.115, back=.03, lean=(5, -4, 1), stoop=(20, -8, 2), look=(-10, 4, 0), hands=((.26, -.88, .18), (.24, -.90, .06)), elbows=((.9, .05, -.8), (1, .05, -.7)), feet=((.14, .10), (.12, -.10)), toe=(10, 14), knees=((.50, 0, 1), (.50, 0, 1)),
          more=dict(aimR=(*DRAG, 1), openL=(14,)), slow=1.55, wind=.74, blow=.11, walk=None, run=None)
ASIDE = (.95, .12, .30); X = HALF / R.leg
def at_(*a, **q): return two.key(s, *a, **q)
def both(**q): return {k + t: v for k, v in q.items() for t in 'LR'}


def waiting(s):
    """The belly breathes. It scratches itself, forgets why, hears something, hauls the club to the other place and sinks into its hip again."""
    rest = dict(hips=(0, 0, 0), lean=(0, 0, 0), chest=(0, 0, 0), head=(0, 0, 0)); left = dict(lean=(5, -4, 1), chest=(20, -8, 2)); k = lambda t, *a, **q: (t, at_(*a, **q))
    rub = lambda up, z: dict(handL=(-.36, up, z), elbowL=(1, .1, -.1), openL=(20,))
    return act(s, [(0, rest), k(.9, 1.034, -.03, .02, head=(-7, 8, 3), **left), k(1.5, 1.03, -.03, .03, head=(12, 10, 4), lean=(2, -4, 1), chest=(16, -4, 2), **rub(-.60, .50)), k(1.8, **rub(-.74, .46)), k(2.02, **rub(-.58, .52)), k(2.26, **rub(-.76, .46)), k(2.48, **rub(-.60, .52)), k(2.85, head=(14, 10, 4), **rub(-.72, .46)),
                   k(3.30, 1.02, -.03, .05, head=(10, 6, 3), chest=(20, -4, 2), handL=(.20, -.86, .24)), k(3.48, 1.05, -.05, .02, lean=(0, 6, 0), chest=(8, 16, -3), head=(-20, 44, -4), jaw=(0,)), k(4.35, 1.05, -.05, .02, lean=(0, 6, 0), chest=(9, 17, -3), head=(-18, 48, -4)), k(4.62, 1.0, -.04, -.03, chest=(18, 6, 0), head=(-2, 20, 0), jaw=(14,)),
                   k(4.95, 1.00, -.03, -.09, lean=(8, 6, -3), chest=(26, -20, -6), head=(4, -14, -4), handR=(.40, -.74, -.24), aimR=(.40, -.62, -.8, 1), jaw=(3,)), k(5.30, 1.035, -.03, -.10, lean=(3, 5, -3), chest=(16, 0, -4), head=(-6, -10, -4), handR=(.30, -.80, .22), aimR=(.62, -.60, -.40, 1)), k(6.1, 1.02, -.03, -.10, lean=(5, 5, -3), chest=(20, 0, -4), head=(-2, -16, -5), handR=(.28, -.88, .16), aimR=(.62, -.62, -.40, 1)),
                   k(6.9, 1.02, -.03, .02, chest=(20, -6, 0), head=(-4, 0, 0), handR=(.24, -.88, .08), aimR=(.50, -.62, -.66, 1), jaw=(0,)), (7.6, rest)],
               loop=True, waves=[('chest', (2.4, 0, 0), 4, 0), ('hips', (0, .010, 0), 4, .1)])


def tramping(s):
    """Four steps to a round. It falls from one leg on the other with all its weight, the belly comes down after it and the shoulders last. On the third step the club catches and is torn loose."""
    return two.tramp(s, 2.62, 77, ([(0, .315, .38), (.50, .80, .42)], [(.25, .555, .40), (.765, 1.06, .36)]), ((.17, .20), (.19, .16)), ((-10, 28, 40), (-9, 26, 40)), dict(
        hips=[(.00, (1.00, .02, .03)), (.055, (.915, .02, .11)), (.17, (1.045, -.02, .13)), (.25, (1.00, .03, .0)), (.305, (.905, .03, -.11)), (.42, (1.04, -.01, -.13)), (.50, (.99, .05, .02)), (.56, (.875, .02, .13)), (.67, (1.02, -.08, .12)), (.765, (1.00, .06, -.02)), (.82, (.90, .05, -.12)), (.93, (1.04, .0, -.12))],
        lean=[(.03, (8, -9, 5)), (.17, (2, 0, 8)), (.28, (8, 9, -5)), (.42, (2, 0, -8)), (.53, (12, -10, 6)), (.68, (0, -4, 7)), (.79, (10, 10, -5)), (.93, (3, 0, -8))],
        chest=[(.09, (30, 12, -7)), (.21, (16, 4, -3)), (.34, (28, -13, 8)), (.46, (17, -6, 3)), (.60, (36, -22, -8)), (.68, (10, -34, -6)), (.75, (12, 6, -2)), (.86, (31, -8, 8)), (.96, (17, 2, 2))],
        head=[(.12, (4, 2, -3)), (.25, (-12, 0, 0)), (.37, (2, -2, 3)), (.49, (-12, 0, 0)), (.60, (8, -6, -2)), (.69, (-8, -40, -6)), (.78, (-16, -6, 0)), (.89, (4, 0, 3))],
        handL=[(.02, (.30, -.84, -.24)), (.16, (.34, -.86, .12)), (.30, (.24, -.74, .46)), (.44, (.32, -.86, .10)), (.54, (.36, -.80, -.26)), (.68, (.46, -.66, .34)), (.80, (.26, -.74, .44)), (.92, (.32, -.86, .06))], elbowL=[(0, (.9, .05, -.8)), (.5, (.9, .05, -.8))],
        handR=[(.05, (.26, -.90, .06)), (.30, (.26, -.88, -.12)), (.48, (.26, -.88, -.10)), (.585, (.30, -.84, -.34)), (.68, (.30, -.62, .10)), (.76, (.26, -.80, .26)), (.88, (.26, -.88, .02))], elbowR=[(0, (1, .05, -.7)), (.5, (1, .05, -.7))],
        aimR=[(0, (.40, -.62, -.74, 1)), (.50, (.44, -.62, -.72, 1)), (.60, (.40, -.58, -.86, 1)), (.68, (.56, -.24, -.86, 1)), (.77, (.60, -.50, -.60, 1)), (.88, (.44, -.62, -.70, 1))],
        jaw=[(.0, (3,)), (.60, (4,)), (.67, (20,)), (.80, (4,))]), wide=(.80, .80), out=(.10, .10))


def storming(s):
    """A landslide: the trunk falls ahead, the legs only just catch it. Every fourth step the club comes round over the shoulder."""
    return two.tramp(s, 4.40, 48, ([(0, .195, .50), (.49, .70, .54)], [(.255, .455, .52), (.75, .94, .48)]), ((.30, .34), (.36, .30)), ((-5, 38, 64), (-5, 38, 64)), dict(
        hips=[(.00, (1.00, .02, .02)), (.06, (.86, .02, .07)), (.19, (1.01, .04, .04)), (.255, (1.00, .03, -.02)), (.315, (.85, .02, -.08)), (.45, (1.02, .05, -.04)), (.49, (1.01, .04, .02)), (.555, (.82, .03, .08)), (.69, (1.02, .06, .04)), (.75, (1.00, .03, -.02)), (.81, (.86, .02, -.07)), (.94, (1.02, .04, -.04))],
        lean=[(.03, (17, -13, 5)), (.15, (12, 0, 6)), (.28, (18, 13, -5)), (.41, (12, 0, -6)), (.52, (22, -14, 6)), (.66, (12, 0, 6)), (.78, (18, 13, -5)), (.91, (12, 0, -6))],
        chest=[(.08, (46, 16, -7)), (.19, (28, 4, 0)), (.335, (45, -18, 8)), (.45, (28, -8, 0)), (.57, (54, 14, -10)), (.69, (30, 12, 2)), (.83, (44, -24, 9)), (.94, (28, -6, 2))],
        head=[(.10, (2, 0, -4)), (.22, (-16, 0, 0)), (.36, (2, 0, 4)), (.47, (-16, 0, 0)), (.60, (8, 0, -5)), (.72, (-18, 0, 0)), (.86, (2, 0, 4)), (.97, (-16, 0, 0))],
        handL=[(.03, (.40, -.66, -.50)), (.16, (.42, -.70, .10)), (.29, (.16, -.38, .72)), (.41, (.40, -.66, .16)), (.52, (.44, -.62, -.50)), (.66, (.42, -.66, .12)), (.78, (.16, -.34, .74)), (.92, (.40, -.68, .06))], elbowL=[(0, (1, .1, -.7)), (.5, (1, .1, -.7))],
        handR=[(.05, (.34, -.56, .36)), (.20, (.52, -.60, -.10)), (.31, (.52, -.56, -.34)), (.45, (.50, -.40, .10)), (.55, (.34, -.40, .46)), (.70, (.54, -.60, -.10)), (.81, (.56, -.58, -.36)), (.94, (.46, -.48, .14))], elbowR=[(0, (1, .2, -.6)), (.5, (1, .2, -.6))],
        aimR=[(.05, (.70, .55, -.50, 1)), (.20, (.70, .10, -.80, 1)), (.33, (.55, -.30, -1, 1)), (.46, (.90, .30, -.60, 1)), (.56, (.60, .80, -.30, 1)), (.70, (.75, .10, -.80, 1)), (.82, (.55, -.34, -1, 1)), (.95, (.85, .35, -.60, 1))],
        jaw=[(.0, (6,)), (.58, (24,)), (.75, (8,))]), wide=(.75, .75), out=(.06, .06))


BLOW, ROCK, FISTS = (-.0913, .5658, .8396), (0, 1.9825, 1.3665), (0, .1017, 1.0201)   # right palm, middle of the rock, middle of the fists at the hit, where the rules have them


def felling(s):
    """Like somebody who fells a tree with one arm: it drops the shoulder to the club behind it, heaves it up over the back until the belly stands ahead and one foot leaves the ground, and falls with it. The club stays stuck and has to be pulled twice."""
    h = 26 / 30; spot = lambda q, dy=0., dz=0.: dict(spotR=(-BLOW[0] / R.leg, BLOW[1] / R.leg + dy, BLOW[2] / R.leg + dz, q)); stuck = (-.22, -.52, 1, 1)
    top = at_(1.06, -.20, -.10, lean=(-10, -26, -6), chest=(-20, -46, -14), head=(-6, -2, -4), jaw=(22,), handR=(.40, .62, -.30), elbowR=(1, .2, .3), aimR=(.50, .30, -1, 1), handL=(.10, -.16, .86), elbowL=(1, -.2, -.2), openL=(40,))
    keys = [(.20, at_(.90, -.10, -.10, lean=(12, -26, -4), chest=(38, -58, -14), head=(12, -28, -6), handR=(.44, -.74, -.46), elbowR=(1, .1, -.6), aimR=(.30, -.50, -1, 1), handL=(.10, -.60, .56), elbowL=(1, .1, -.4), jaw=(4,))), (.34, at_(.88, -.12, -.12, chest=(40, -62, -16), handR=(.44, -.74, -.54), aimR=(.24, -.50, -1, 1))),
            (.50, at_(1.02, -.16, -.10, lean=(-4, -28, -4), chest=(4, -56, -14), head=(0, -10, -4), handR=(.72, .06, -.42), aimR=(.70, .35, -.8, 1), handL=(.10, -.30, .80))), (.68, top), (.76, top | at_(1.07, -.22, -.09, chest=(-24, -48, -14)) | spot(0, 1.5, -.4)),
            (.82, at_(1.00, .04, .02, lean=(10, 0, 0), chest=(12, -10, 0), head=(4, 0, 0), handR=(.20, .60, .46), aimR=(.20, .90, .40, 1), handL=(.40, -.40, .30))), (h, at_(.76, .24, .06, lean=(28, 14, 4), chest=(56, 26, 8), head=(24, 6, 2), jaw=(28,), handR=(-.24, -.35, .80), elbowR=(1, 0, -.2), aimR=stuck, handL=(.62, -.24, -.56), elbowL=(1, .2, -.4), toeR=(30, 0)) | spot(1)),
            (.94, at_(.69, .27, .07, lean=(31, 16, 4), chest=(64, 30, 9), head=(16, 6, 2), handL=(.66, -.30, -.46), aimR=stuck, toeR=(34, 0)) | spot(1, -.03)), (1.20, at_(.73, .24, .06, lean=(28, 12, 3), chest=(58, 24, 6), head=(6, 0, 4), jaw=(10,), handL=(.40, -.60, .10), aimR=stuck) | spot(1, -.01)),
            (1.34, at_(.80, .06, .0, lean=(16, 0, 0), chest=(34, -4, -4), head=(10, 4, 4), jaw=(4,), aimR=stuck) | spot(1, .02)), (1.44, at_(.76, .16, .04, lean=(24, 6, 2), chest=(48, 12, 2), aimR=stuck) | spot(1, -.01)), (1.62, at_(.84, -.12, -.06, lean=(2, -10, -3), chest=(10, -24, -10), head=(-8, -10, -4), jaw=(18,), aimR=(-.05, -.20, 1, 1), toeR=(0, 0)) | spot(1, .16, -.24)),
            (1.84, at_(.98, -.16, -.08, lean=(-2, -18, -4), chest=(6, -40, -8), head=(-6, -10, -2), jaw=(4,), handR=(.62, -.50, .10), elbowR=(1, .1, -.5), aimR=(.90, -.10, .30, 1), handL=(.20, -.80, .34)) | spot(0, .4, -.5)), (2.10, at_(.98, -.06, .02, lean=(6, -6, 0), chest=(24, -16, 0), head=(-2, 0, 0), handR=(.30, -.88, .0), aimR=(.56, -.62, -.50, 1))), (76 / 30, {})]
    return act(s, keys, [('R', .06, .24, .08, -.16, .06), ('L', .52, h - .02, .04, .40, .26), ('L', 1.70, 2.00, 0, 0, .08), ('R', 2.02, 2.28, 0, 0, .05)], hits=[h], by='Cast.R')


def heaving(s):
    """The rock does not come at the first pull. At the second it rolls up on the belly and rests there; then the knees go under it and it goes over the head."""
    h = 2.1; hold = lambda y, z, q=1: {**both(spot=(X, y, z, q)), 'aimR': (*ASIDE, 1)}; low = .32 / R.leg
    keys = [(.24, at_(.96, -.06, lean=(12, 0, 0), chest=(30, 0, 0), head=(22, 0, 0)) | both(hand=(.20, -.70, .44), elbow=(1, 0, -.5), open=(34,)) | hold(low * 1.8, .90, 0)), (.52, at_(.66, -.16, lean=(34, 0, 0), chest=(58, 4, 0), head=(26, 0, 0)) | hold(low, .90)), (.70, at_(.62, -.14, lean=(36, 0, 0), chest=(62, 0, 0), head=(6, 0, 0), jaw=(4,)) | hold(low, .90)),
            (.86, at_(.78, -.24, lean=(26, 0, 0), chest=(38, 0, 0), head=(-4, 0, 6), jaw=(16,)) | hold(low * 1.12, .89)), (.98, at_(.62, -.14, .02, lean=(36, 0, 0), chest=(62, 0, 0), head=(20, 0, 4), jaw=(2,)) | hold(low, .90)), (1.12, at_(.60, -.15, lean=(36, 0, 0), chest=(60, 0, 0), head=(0, 0, 0)) | hold(low, .90)),
            (1.34, at_(.86, -.22, lean=(2, 0, 0), chest=(0, 0, 0), head=(4, 0, 0), jaw=(20,)) | hold(1.10, .82) | both(elbow=(1, -.3, -.3))), (1.50, at_(.80, -.18, .02, lean=(0, 0, 0), chest=(2, 0, 2), head=(16, 0, 0), jaw=(8,)) | hold(1.04, .84)), (1.60, at_(.78, -.18, .02, lean=(2, 0, 0), chest=(6, 0, 2), head=(18, 0, 0)) | hold(1.03, .84)),
            (1.82, at_(1.09, -.10, lean=(-10, 0, 0), chest=(-20, 0, 0), head=(-8, 0, 0), jaw=(26,), toeL=(14, 0), toeR=(14, 0)) | hold(3.00, .10) | both(elbow=(1, 0, .6))), (1.96, at_(1.00, -.20, -.04, lean=(-14, -4, 0), chest=(-32, -6, 0), head=(-4, 0, 0), toeL=(0, 0), toeR=(0, 0)) | hold(2.86, -.44)),
            (h, at_(.90, .24, .02, lean=(20, 0, 0), chest=(34, 0, 0), head=(6, 0, 0), jaw=(28,), toeR=(32, 0)) | hold(ROCK[1] / R.leg, ROCK[2] / R.leg) | both(elbow=(1, -.2, .2), open=(46,), hand=(0, .30, .9))), (2.20, at_(.76, .34, .04, lean=(34, 6, 0), chest=(62, 10, 4), head=(10, 0, 0), toeR=(40, 0)) | hold(1.2, 1.7, 0) | both(hand=(.10, -.44, .82), elbow=(1, 0, -.2))),
            (2.42, at_(.68, .34, .10, lean=(36, 8, 4), chest=(66, 14, 8), head=(-2, 0, 0), jaw=(8,), toeR=(36, 0), aimR=(*ASIDE, 1)) | dict(handL=(.40, -.70, .40), handR=(.50, -.56, .10))), (2.72, at_(.88, .06, .02, lean=(12, 0, 0), chest=(28, 0, 0), head=(-10, 0, 0), toeR=(4, 0), aimR=(.8, -.30, -.1, 1), handL=(.28, -.84, .24), handR=(.36, -.82, .10))), (3.10, at_(1.02, -.06, -.02, lean=(3, -2, 0), chest=(14, -4, 0), head=(-14, 4, 0), jaw=(0,), toeR=(0, 0), aimR=(.52, -.62, -.56, 1))), (3.6, {})]
    return act(s, keys, [('R', .10, .34, .12, .02, .07), ('L', .16, .42, .10, .06, .07), ('L', 1.94, h - .02, .04, .38, .16), ('L', 2.50, 2.84, 0, 0, .08), ('R', 2.74, 3.04, 0, 0, .08)], hits=[h], by='Hands')


def stamping(s):
    """A wrestler before the bout: it leans over its right leg and lifts the other one high to the side, fists up; then foot, belly and fists come down together, and everything on it shakes."""
    h = 26 / 30; ground_ = lambda q=1, dy=0.: both(spot=(X, FISTS[1] / R.leg + dy, FISTS[2] / R.leg, q)) | dict(aimR=(*ASIDE, 1)); arms = lambda l, r: dict(handL=l, handR=r, elbowL=(1, .1, .2), elbowR=(1, .1, .2), aimR=(.9, .7, -.2, 1), openL=(0,))
    up = at_(.98, -.05, -.34, lean=(-4, 0, -20), chest=(4, 0, -28), head=(0, 0, -6), jaw=(18,)) | arms((.46, .66, .20), (.50, .42, .20))
    keys = [(.16, at_(.86, -.04, .08, lean=(14, 0, 4), chest=(32, 0, 6), head=(6, 0, 0)) | dict(handL=(.30, -.66, .50), handR=(.36, -.66, .40), aimR=(.9, -.1, .3, 1), elbowL=(1, .1, -.4), elbowR=(1, .1, -.4))), (.44, up), (.62, up | at_(1.0, -.06, -.36, lean=(-6, 0, -22), chest=(0, 0, -32)) | arms((.44, .78, .10), (.50, .52, .10))), (.70, up | at_(1.0, -.05, -.35, chest=(-2, 0, -30)) | both(spot=(X, 2.2, .7, 0))),
            (.79, at_(.92, .06, -.06, lean=(16, 0, 0), chest=(22, 0, 0), head=(6, 0, 0)) | dict(handL=(.20, .40, .74), handR=(.20, .40, .74))), (h, at_(.64, .10, .02, lean=(44, 0, 0), chest=(62, 0, 0), head=(28, 0, 0), jaw=(30,)) | dict(handL=(0, -.6, .7), handR=(0, -.6, .7)) | ground_()), (.94, at_(.58, .11, .02, lean=(47, 0, 0), chest=(68, 0, 0), head=(16, 0, 0)) | ground_()), (1.02, at_(.63, .10, .02, lean=(44, 0, 0), chest=(62, 0, 0), head=(22, 0, 0)) | ground_()), (1.12, at_(.59, .10, .02, lean=(46, 0, 0), chest=(66, 0, 0), head=(10, 0, 0), jaw=(10,)) | ground_()),
            (1.36, at_(.62, .08, .0, lean=(42, 0, 0), chest=(60, 6, 4), head=(-10, 10, 4)) | ground_()), (1.66, at_(.78, .02, -.04, lean=(26, -4, -3), chest=(42, -10, -6), head=(-6, 0, 0), jaw=(4,), aimR=(.9, -.2, -.1, 1)) | dict(spotL=(X, FISTS[1] / R.leg, FISTS[2] / R.leg, 1), spotR=(X * 1.5, .5, .8, 0), handR=(.36, -.84, .14))), (1.98, at_(.96, -.04, -.03, lean=(8, -2, 0), chest=(22, -8, 0), head=(-10, 0, 0), aimR=(.55, -.62, -.52, 1), spotL=(X * 1.4, .6, .8, 0), handL=(.24, -.86, .28))), (76 / 30, {})]
    return act(s, keys, [('L', .20, .82, .34, .02, .62, 14), ('L', 1.70, 2.06, 0, 0, .08, 0)], hits=[h], by='Crash')


def swaying(s):
    """The blow sinks into the belly first, then the head flies back; a long step behind to hold all that weight, the club drags, and it comes back with a growl."""
    return act(s, [(.0667, at_(.98, -.16, -.03, lean=(18, 0, 0), chest=(38, 10, 2), head=(26, 8, 0), jaw=(20,), handL=(.0, -.56, .56))), (.1667, at_(.94, -.28, -.10, lean=(-10, -18, -6), chest=(-12, -34, -14), head=(-24, -20, -14), jaw=(34,), handL=(.44, -.10, .50), elbowL=(1, 0, -.4), openL=(44,), handR=(.54, -.70, -.20), aimR=(.60, -.40, -.8, 1))),
                   (.30, at_(.82, -.36, -.12, lean=(0, -20, -6), chest=(16, -40, -14), head=(8, -24, -12), jaw=(16,), handL=(.34, -.40, .60))), (.52, at_(.86, -.26, -.08, lean=(12, -10, -2), chest=(36, -16, -4), head=(-4, 4, 4), jaw=(26,), handL=(-.10, -.62, .54), openL=(0,))), (.76, at_(.98, -.10, .0, lean=(8, -6, 0), chest=(26, -10, 2), head=(-10, 6, 2), jaw=(8,))), (1.0, {})],
               [('R', .06, .26, .10, -.34, .10), ('R', .56, .86, 0, 0, .07)])


FELL = two.lying(s) | at_(chest=(88, 10, 8), head=(40, 70, 60)) | dict(handL=(.70, -.12, .56), handR=(.62, -.12, .46), elbowR=(1, .3, 0), aimR=(.30, -.02, 1, 1), jaw=(14,))


def toppling(s):
    """It does not believe it: it stands and sways, plants the club like a stick, goes down on one knee and hangs there. Then the club slips away and it falls on its belly, which throws it up once more."""
    knee = dict(footL=(.06, 0, .20), footR=(.02, 0, -.30), toeR=(62, 0), kneeL=(.6, 0, 1), kneeR=(.5, -.4, 1)); stick = dict(spotR=(.62, .98, .62, 1), aimR=(*CANE, 1), elbowR=(1, .2, -.2))
    keys = [(.10, at_(.98, -.20, -.04, lean=(-8, -10, -4), chest=(-10, -22, -10), head=(-26, -14, -10), jaw=(34,), handL=(.40, -.40, .40), openL=(40,), footL=(0, 0, 0), footR=(0, 0, 0), toeL=(0, 0), toeR=(0, 0))), (.42, at_(1.0, .08, .10, lean=(8, 4, 6), chest=(26, 10, 10), head=(20, 10, 10), jaw=(8,), handL=(-.24, -.70, .40), spotR=(.62, 1.10, .62, 0), handR=(.30, -.70, .44))),
            (.66, at_(.98, .02, -.06, lean=(6, -4, -6), chest=(22, -8, -8), head=(10, -10, -8), footR=(0, 0, 0), toeR=(0, 0)) | stick), (.98, at_(.60, .02, -.04, lean=(10, -4, -4), chest=(30, -10, -8), head=(28, -4, -4), jaw=(16,)) | stick | knee), (1.08, at_(.64, .02, -.04, lean=(8, -4, -4), chest=(26, -10, -8), head=(16, -4, -4)) | stick | knee), (1.46, at_(.58, .08, -.06, lean=(14, -6, -8), chest=(38, -12, -14), head=(36, -10, -12), jaw=(6,), handL=(.10, -.84, .20)) | stick | knee),
            (1.62, at_(.58, .16, -.02, lean=(24, 0, -4), chest=(50, 0, -6), head=(20, 0, -4), jaw=(20,), footL=(.08, 0, .0), toeL=(20, 0), aimR=(.30, -.40, 1, 1), spotR=(.62, .70, .90, .6), handL=(.60, -.30, .50))), (1.86, FELL | at_(chest=(94, 8, 6), head=(60, 40, 40)) | dict(spotR=(.62, .2, 1.2, 0), toeL=(96, 8), toeR=(104, 12), handL=(.70, .0, .60))), (1.96, FELL | at_(lean=(80, 4, 0), chest=(80, 8, 6), head=(50, 60, 50)) | dict(footL=(.12, .14, -.70), footR=(.08, .12, -.60))), (2.08, FELL | at_(chest=(91, 10, 8))), (2.16, FELL | at_(chest=(86, 10, 8))), (2.26, FELL),
            (2.50, FELL), (2.62, FELL | at_(head=(28, 66, 54)) | dict(jaw=(22,))), (2.86, FELL | dict(jaw=(12,))), (2.9333, FELL)]
    return act(s, keys, floor=lambda t: smooth((t - .74) / .22), end=2.9333)


def climbing(s):
    """Hands under the shoulders, the hump comes first; on its knees it rests, then the club becomes a stick again and the belly is hauled up over one knee."""
    P_ = (.52, .10, .90); push = both(spot=(*P_, 1), elbow=(1, .5, -.4)); aside = dict(aimR=(.50, -.02, .9, 1)); stick = dict(spotR=(.62, 1.0, .74, 1), aimR=(*CANE, 1), elbowR=(1, .3, -.2)); kneel = dict(footL=(.10, 0, -.46), footR=(.10, 0, -.42), toeL=(72, 0), toeR=(76, 0), kneeL=(.6, -.7, .7), kneeR=(.6, -.7, .7))
    keys = [(0, FELL), (.22, FELL), (.50, at_(.34, .16, lean=(80, 0, 0), chest=(72, 0, 0), head=(30, 20, 10), jaw=(10,), footL=(.10, 0, -.68), footR=(.08, 0, -.60)) | push | aside), (.64, at_(.32, .14, lean=(80, 0, 0), chest=(76, 0, 0), head=(44, 10, 6)) | push | aside), (.98, at_(.60, -.06, lean=(56, 0, 0), chest=(56, 0, 0), head=(14, 0, 0), jaw=(16,)) | push | aside | kneel), (1.20, at_(.58, -.06, lean=(56, 0, 0), chest=(60, 0, 0), head=(32, 0, 0), jaw=(4,)) | push | aside | kneel),
            (1.40, at_(.60, -.08, -.03, lean=(34, 0, 0), chest=(44, -6, -4), head=(8, 0, 0), footL=(.08, .14, -.10), toeL=(20, 0), kneeL=(.6, 0, 1), spotL=(.40, .5, .5, 0), handL=(.0, -.74, .56)) | stick), (1.56, at_(.62, -.06, -.02, lean=(28, 0, 0), chest=(46, -6, -4), head=(4, 0, 0), footL=(.06, 0, .14), toeL=(0, 0), spotL=(.40, .78, .42, .8)) | stick),
            (1.84, at_(.84, .02, .04, lean=(24, 4, 2), chest=(50, 6, 4), head=(10, 0, 0), jaw=(22,), footR=(.06, .10, -.24), toeR=(40, 0), kneeR=(.50, 0, 1), spotL=(.40, .9, .42, .6)) | stick), (2.04, at_(.96, .0, .02, lean=(12, 0, 0), chest=(32, 0, 0), head=(2, 0, 0), jaw=(6,), footR=(0, 0, 0), toeR=(0, 0), spotL=(.40, .9, .3, 0), handL=(.24, -.86, .20)) | stick), (2.24, at_(1.03, -.05, lean=(2, -3, 0), chest=(12, -6, 0), head=(-14, 6, 0), spotR=(.60, .95, .4, .2), aimR=(.5, -.8, -.1, 1), footL=(.02, 0, .04))), (2.6, dict(footL=(0, 0, 0), kneeL=(.50, 0, 1)))]
    return act(s, keys, floor=lambda t: 1. if t < 1.0 else 1 - smooth((t - 1.0) / .36))


def feasting(s):
    """It sits down for it, legs apart. The bone goes sideways into the mouth, the head tears one way and the arm the other; it chews with the whole face, and looks for more."""
    seat = dict(footL=(.30, 0, .74), footR=(.30, 0, .84), toeL=(-24, 14), toeR=(-20, 18), kneeL=(.9, .6, .3), kneeR=(.9, .6, .3)); club = dict(handR=(.44, -.70, .10), elbowR=(1, .2, -.6), spotR=(.90, .12, .10, 1), aimR=(.40, .02, 1, 1)); hip = lambda **q: at_(.36, -.34, **q)
    bite = dict(mouthL=(1,), handL=(-.10, -.1, .5), elbowL=(1, .3, 0)); away = lambda q: dict(mouthL=(q,), handL=(.24, -.34, .72), elbowL=(1, .1, -.1)); T = 4.6333
    return act(s, [(0, hip(lean=(-6, 0, 0), chest=(20, 4, 2), head=(16, -6, -4), jaw=(16,)) | seat | club | bite), (.16, hip(chest=(22, 2, 0), head=(18, -4, 0), jaw=(3,)) | bite), (.40, hip(chest=(8, -14, -8), head=(-10, -30, -18), jaw=(2,)) | away(.72)), (.50, hip(chest=(14, -8, -4), head=(2, -18, -10)) | away(.84)), (.72, hip(lean=(-12, -4, -3), chest=(0, -24, -12), head=(-16, -46, -24), jaw=(4,)) | away(.30)), (.90, hip(chest=(4, -20, -8), head=(-14, -36, -14)) | away(0)),
                   (1.30, hip(lean=(-8, 0, 0), chest=(16, 0, 0), head=(-4, -8, 2)) | dict(mouthL=(0,), handL=(.16, -.62, .52))), (2.45, hip(chest=(18, 6, 3), head=(-6, 26, 8)) | dict(handL=(.18, -.66, .50))), (2.90, hip(chest=(18, 2, 0), head=(-2, 20, 4), jaw=(2,))), (3.05, hip(chest=(10, 0, 0), head=(-18, 10, 0), jaw=(0,))), (3.30, hip(chest=(20, 0, 0), head=(8, 4, 0))), (3.62, hip(chest=(26, 4, 0), head=(30, 10, 4)) | dict(mouthL=(0,), handL=(.06, -.56, .62))), (4.10, hip(chest=(24, 4, 0), head=(28, 10, 4), jaw=(4,)) | dict(mouthL=(.1,), handL=(.04, -.50, .60))), (T, {})],
               loop=True, shake=[('jaw', (9,), 2.2, .95, 3.0), ('head', (3, 0, 2.5), 2.2, .95, 3.0)], waves=[('hips', (0, .008, 0), 3, 0)])


def growling(s):
    """Braced, the club dug in before it, it swells and roars over it."""
    q = at_(.92, -.02, lean=(10, 0, 0), chest=(32, 0, 0), head=(-14, 0, 0), jaw=(20,), handL=(.52, -.60, .30), elbowL=(1, .2, -.5), openL=(36,), footL=(.08, 0, .10), footR=(.08, 0, -.12), spotR=(.30, 1.0, .86, 1), aimR=(*CANE, 1), elbowR=(1, .1, -.3))
    return act(s, [(0, q), (.8, q | at_(.98, -.08, lean=(2, 0, 0), chest=(14, 0, 0), head=(-26, 0, 0), jaw=(8,), handL=(.60, -.50, .20))), (1.05, q | at_(.88, .06, lean=(16, 0, 0), chest=(42, 0, 0), head=(-12, 0, 0), jaw=(36,), handL=(.50, -.56, .40))), (1.7, q | at_(.89, .05, lean=(15, 0, 0), chest=(40, 0, 0), head=(-12, 0, 0), jaw=(32,))), (2.4, q)], loop=True, shake=[('head', (0, 5, 4), 4, 1.0, 1.9), ('jaw', (4,), 5, 1.0, 1.9)])


def bouncing(s):
    """A hop that costs all its strength and hardly leaves the ground; the belly and the shoulders arrive one after the other."""
    return two.aloft(act(s, [(.24, at_(.76, -.12, lean=(20, 0, 0), chest=(46, 0, 0), head=(4, 0, 0), handL=(.40, -.70, -.40), handR=(.40, -.76, -.36), aimR=(.4, -.3, -1, 1), jaw=(4,))), (.36, at_(1.08, .10, lean=(10, 0, 0), chest=(10, 0, 0), head=(-10, 0, 0), handL=(.40, -.40, .50), handR=(.50, -.50, .30), aimR=(.8, .0, -.6, 1), jaw=(20,), toeL=(34, 0), toeR=(34, 0))), (.50, at_(1.24, .10, lean=(14, 0, 0), chest=(20, 0, 0), head=(-6, 0, 0), handL=(.60, -.14, .40), handR=(.60, -.24, .30), aimR=(.9, .3, -.4, 1), toeL=(20, 0), toeR=(20, 0))),
                             (.72, at_(1.0, .04, lean=(12, 0, 0), chest=(20, 0, 0), head=(0, 0, 0), handL=(.62, .0, .30), handR=(.62, -.10, .20), toeL=(0, 0), toeR=(0, 0))), (.84, at_(.66, .02, lean=(26, 0, 0), chest=(56, 0, 0), head=(22, 0, 0), handL=(.40, -.70, .40), handR=(.44, -.66, .20), aimR=(.8, -.25, -.5, 1), jaw=(18,))), (.94, at_(.72, .02, lean=(22, 0, 0), chest=(46, 0, 0), head=(4, 0, 0))), (1.04, at_(.68, .02, lean=(24, 0, 0), chest=(52, 0, 0), head=(12, 0, 0), jaw=(4,))), (1.34, at_(.98, -.05, lean=(6, 0, 0), chest=(20, -6, 0), head=(-10, 4, 0), handR=(.28, -.88, .06), aimR=(.5, -.62, -.62, 1))), (1.6, {})],
                         [('L', 10 / 30, 22 / 30, 0, 0, .30), ('R', 10 / 30, 22 / 30, 0, 0, .26)]), s)


def also(p, name, t, T):
    for _ in range(14):  # the club never sinks into the ground
        keep = list(R.short); W, P = R.world(*R.solve(p)); R.short[:] = keep; low = (P['Hand.R'] + W['Hand.R'] @ (R.palm['R'] + AXIS * 1.17))[1] + (p.floor and 0.) - .19
        if low >= -.004: break
        a = p.q['aimR'][:3]; p.q['aimR'] = np.array([*(a + np.array([0, max(.02, -low / 1.17 * np.linalg.norm(a)), 0])), p.q['aimR'][3]])
    palms(p, name, t, T)


RUSH = (.90, 1.55)   # it drops its shoulder, then it runs
cycle, _n, _l, _m = two.going(s, Gait(stride=2.3, frames=18, duty=(.40, .40), lift=(.22, .22), heel=(46, 46), back=(70, 70), land=(-6, -6), low=.17, bob=-.03, sway=.03, twist=6, narrow=.7))


RAM, SHOULDER = (.4622, 1.4135, 1.1718), c + f * .30


def rush(s):
    low = dict(hips=(0, -.20, -.10), lean=(16, -14, 0), chest=(26, -34, -6), head=(-20, 22, 0), handL=(-.16, -.50, .58), elbowL=(1, .1, .9), openL=(0,), handR=(.42, -.62, -.30), elbowR=(.8, .1, -1), aimR=(-.55, .10, -1, 1))
    up, hit = RUSH
    keys = [(.34, dict(hips=(0, -.06, -.12), lean=(-4, -10, 0), chest=(-6, -30, 0), head=(-4, 14, 0), handL=(.10, -.30, .62), elbowL=(1, -.1, .2), handR=(.40, -.60, -.06), aimR=(-.35, .55, -.8, 1), jaw=(18,))), (.62, dict(low, hips=(0, -.24, -.20), jaw=(6,))), (up, dict(low, hips=(0, -.27, -.23), chest=(30, -40, -6))),
            (up + .12, dict(low, hips=(0, -.18, .10))), (hit - .10, dict(low, hips=(0, -.17, .08), chest=(30, -44, -6), jaw=(20,))), (hit, dict(low, hips=(.02, -.18, .24), lean=(24, -4, 0), chest=(30, -10, 8), head=(-16, 6, 0), handL=(.30, -.10, .66), jaw=(26,))),
            (hit + .10, dict(low, hips=(.02, -.24, .27), lean=(27, 4, 0), chest=(38, 6, 8), head=(-12, 0, 0), handL=(.52, .02, .60))), (hit + .42, dict(hips=(0, -.20, .14), lean=(14, 2, 0), chest=(24, 6, 0), handL=(.44, -.40, .44), handR=(.40, -.74, .02), aimR=(.2, .3, .9, 1), jaw=(10,))), (hit + 1.05, {})]
    j = next(i for i, (x, _) in enumerate(keys) if x == hit); W, P = R.world(*R.solve(two.full(s, {k: v for _, q in keys[:j + 1] for k, v in q.items()}))); R.short.clear()
    way = (np.array(RAM) - P['Chest'] - W['Chest'] @ (SHOULDER - at['Chest'])) / R.leg; keys[j][1]['hips'] = tuple(np.array(keys[j][1]['hips']) + way)   # the shoulder is where the rules have it
    fn, n, loop, more = act(s, keys, [('L', .30, .58, .02, .20, .10), ('L', hit - .06, hit, .02, .34, .02), ('L', hit + .52, hit + .86, 0, 0, .07)], hits=[hit], by='Ram')

    def f(style, t, T):
        p = fn(s, t, T); w = two.smooth(min(1, (t - up) / .10)) * two.smooth(min(1, (hit - t) / .10)) if up < t < hit else 0.
        if not w: return p
        g = cycle(s, ((t - up) / (hit - up) * 2.0 + .20) % 1, 1.); q = dict(p.q)
        for c in ('footL', 'footR', 'toeL', 'toeR'): q[c] = p.q[c] * (1 - w) + g.q[c] * w
        return two.Pose(q, s.rig)
    return f, n, loop, dict(more, air=[up, hit])


table = dict(Standing=waiting(s), Eating=feasting(s), Walking=tramping(s), Running=storming(s), Leaping=bouncing(s), Striking=felling(s), Casting=growling(s), Hurt=swaying(s), Falling=toppling(s), Rising=climbing(s), Dash=rush(s), Boulder=heaving(s), Slam=stamping(s))
print('GRIP twirls', heavy.twirls(s, table))
hangs = [Hang('Belly', (0, 1.18, .46), stiff=420, weight=.5, drag=9, wind=0, most=9), Hang('Pelt', (0, 1.46, -.56), stiff=120, drag=8, wind=.5, most=34, push=two.ball(R, 'Spine', (0, 1.40, .10), .52))]
L, Rr = (at['Hand' + q] + R.palm[q[1]] for q in ('.L', '.R')); MID = tuple(at['Palms'] + [HALF, 0, 0])
two.build(HERE, 'ogre', m, s, table, {'Cast.L': ('Hand.L', L), 'Cast.R': ('Hand.R', Rr), 'Mouth': ('Head', tuple(o + [0, .01, .23])), 'Back': ('Chest', (0, 1.85, -.40)), 'HeadTop': ('Head', tuple(o + [0, .33, .02])), 'Hands': ('Palms', MID), 'Crash': ('Palms', MID), 'Ram': ('Chest', tuple(c + f * .30))},
          dict(height=2.4, shoulder=1.9, radius=.55, mass=300), bare=('Club', 'Spikes'), held=('Club', 'Spikes'), hangs=hangs, also=also)
