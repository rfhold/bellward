"""Skeleton: an old dead soldier, bent and uneven, in what is left of his iron. The parts of the swordsman and of the archer lie in one file. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py"""
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import heavy
import two
import upright
from shape import Model, color
from two import AXIS, Gait, Hang, Style, act
from upright import rod, sheet

PALE, BONE, OLD, STAIN = color(226, 210, 170), color(196, 174, 128), color(150, 124, 86), color(96, 74, 54)
PIT, GLOW, CORE = color(34, 30, 32), color(110, 226, 190), color(196, 250, 216)
RUST, IRON, EDGE, BURNT = color(134, 80, 54), color(100, 82, 72), color(188, 160, 132), color(84, 50, 40)
CLOTH, FADED, DEEP = color(54, 73, 74), color(84, 104, 99), color(36, 46, 51)
LEATHER, WORN, WOOD, CUT = color(88, 60, 42), color(124, 88, 58), color(118, 88, 60), color(160, 126, 84)

Q = 1.42                                                   # size of hands and feet
J = upright.joints(tall=1.90, legs=.96, arms=1.16, wide=1.22, head=1.26)
for n, f in (('Neck', .050), ('Head', .085), ('Jaw', .085)): J[n] = J[n][0], J[n][1] + [0, -.03, f]   # the head hangs ahead of the shoulders
J = two.fingers(two.toes(J, .088 * Q, .018 * Q), (.022 * Q, -.046 * Q))
sh = J['UpperArm.L'][1]
J['Cape'] = 'Chest', np.array([-.02, sh[1] + .02, -.17]); J['Cape2'] = 'Cape', np.array([-.02, sh[1] - .36, -.22])
J['RagF'] = 'Hips', np.array([0, J['Hips'][1][1] + .05, .14]); J['RagB'] = 'Hips', np.array([0, J['Hips'][1][1] + .05, -.14])
J['Plate'] = 'UpperArm.L', sh + [.0, .05, 0]
R = heavy.Rig(J, tip=.156 * Q, heel=.047 * Q, palm=1.22, flat=.03); at = R.at
Model.tones = (.93, .98, 1., 1.04)
m = Model(47); r = m.rng
P = np.array


def height(c): return .66 + .40 * min(1, max(0, (c[1] - .15) / 1.35))    # dull feet, bright chest and head


def old(ends=(), base=None):
    """Bone: pale above, stained below and at the joints."""
    def paint(c, n, i):
        rgb = base if base is not None else PALE if n[1] > .30 else BONE
        return (OLD if i in ends else STAIN * 1.3 if n[1] < -.6 else rgb) * height(c), 1
    return paint


def rusty(c, n, i=0):
    t = math.sin(c[0] * 13 + c[1] * 9 + .6) + math.sin(c[1] * 15 - c[2] * 12 + .4)
    return (BURNT if n[1] < -.25 else RUST * 1.22 if n[1] > .62 else IRON if t > 1.2 else RUST) * height(c), 0


def cloth(c, n, i): return (DEEP if n[1] < -.5 or i % 5 == 4 else FADED if n[1] > .35 else CLOTH) * height(c), 0


def bone(part, joint, path, sizes, ends=(), n=6, up=(0, 0, 1), base=None, caps=(.012, .012), rough=.0025):
    if part in ('Arms', 'Legs'): sizes = [tuple(x * 1.14 for x in (q if isinstance(q, tuple) else (q, q))) for q in sizes]
    m.shell(part, rod(path, sizes, n, up), {joint: 1}, old(ends, base), rough=rough, caps=caps)


# --- trunk: a cage with the dark behind its ribs, thick blocks of spine, a wide pelvis
cy, top = at['Chest'][1], sh[1]
def cage(y, out=0.):
    """Half width, front and back of the chest at the height y."""
    t = (y - (cy - .06)) / (top + .05 - (cy - .06)); w = np.interp(t, (0, .25, .55, .85, 1), (.135, .178, .190, .150, .085)); f = np.interp(t, (0, .3, .7, 1), (.125, .152, .128, .060)); b = np.interp(t, (0, .4, .8, 1), (.085, .135, .130, .085)); return w + out, f + out, b + out


def wall(y, a, out=0., dip=0.):
    w, f, b = cage(y, out); return P([w * math.sin(a), y - dip * (.5 + .5 * math.cos(a)), (f if math.cos(a) > 0 else b) * math.cos(a)])


heart = P([-.045, top - .13, .10])
def hollow(c, n, i):
    d = np.linalg.norm((c - heart) * [1, 1, .8]); return (GLOW * .75 if d < .085 else GLOW * .26 if d < .14 else PIT), 0


m.shell('Cage', [P([wall(y, a, -.030) for a in np.arange(12) / 12 * 2 * math.pi]) for y in np.linspace(cy - .05, top + .03, 6)], {'Chest': 1}, hollow, rough=.002)
for s, k in (('.L', 1), ('.R', -1)):
    for i, y in enumerate((top - .010, top - .085, top - .160, top - .235)):
        far = (.16, .16, .16, .42)[i] if k > 0 else (.16, .16, .80, .34)[i]     # one rib of the right side is broken off
        path = [wall(y, a, .006, .055) * [k, 1, 1] for a in np.linspace(math.pi - .10, far, 7)]
        m.shell('Ribs', rod(path, [(.018, .014), (.023, .015), (.025, .015), (.025, .015), (.025, .015), (.023, .015), (.017, .013)], 5, (0, 1, 0)), {'Chest': 1}, old((0,)), rough=.002, caps=(.004, .006))
    c = at['UpperArm' + s]; e = lambda x, y, z: P([k * x, y, z])
    bone('Collars', 'Chest', [e(.030, top + .015, .100), e(.110, top + .045, .085), e(abs(c[0]) - .02, top + .035, .010)], [.022, .019, .026], (0,), 5, (0, 1, 0))
    m.shell('Blades', [P([e(.065, top + .015, -.135), e(.195, top + .035, -.085), e(.150, top - .165, -.150)]) + [0, 0, z] for z in (-.024, .012)], {'Chest': 1}, old(base=BONE), rough=.002, caps=(.008, 0))
m.shell('Ribs', rod([(0, top - .015, .095), (0, top - .11, .152), (0, top - .235, .170)], [(.012, .036), (.013, .030), (.010, .020)], 6), {'Chest': 1}, old((2,)), rough=.002, caps=(.008, .010))
hy, sy = at['Hips'][1], at['Spine'][1]
for joint, y, z in (('Spine', hy + .115, -.045), ('Spine', hy + .180, -.050), ('Chest', cy - .045, -.055)):
    m.shell('Spine', [P([(w * math.sin(a), y + h, z + d * math.cos(a)) for a in np.arange(6) / 6 * 2 * math.pi]) for h, w, d in ((-.026, .050, .046), (0, .040, .038), (.026, .050, .046))], {joint: 1}, old((), BONE), rough=.002)
    m.shell('Thorns', [P([(-.014, y + .016, z - .03), (.014, y + .016, z - .03), (0, y - .016, z - .03)]), P([(0, y - .024, z - .100)])], {joint: 1}, old((0,)))
nk, hd = at['Neck'], at['Head']
for f, j in ((-.35, 'Chest'), (.15, 'Neck'), (.62, 'Neck')):
    c = nk + (hd - nk) * f + (P([0, -.03, -.03]) if f < 0 else 0); m.shell('Spine', [P([(w * math.sin(a), c[1] + h, c[2] + d * math.cos(a) - h * .5) for a in np.arange(6) / 6 * 2 * math.pi]) for h, w, d in ((-.022, .042, .040), (.022, .038, .036))], {j: 1}, old((), BONE), rough=.002)
for k in (1, -1):
    WING = [[(.150, .100, .050), (.170, .115, -.010), (.120, .125, -.085), (.075, .105, -.085), (.110, .105, -.010)], [(.140, .040, .055), (.158, .045, -.010), (.110, .040, -.100), (.055, .040, -.090), (.095, .042, -.010)], [(.100, -.045, .055), (.128, -.045, .000), (.105, -.050, -.065), (.060, -.050, -.060), (.055, -.045, .015)]]
    m.shell('Pelvis', [P([(k * x, hy + y, z) for x, y, z in q]) for q in WING], {'Hips': 1}, old((2,)), rough=.002, caps=(-.004, .01))
m.shell('Pelvis', rod([(0, hy + .105, -.075), (0, hy + .03, -.105), (0, hy - .05, -.090)], [(.035, .070), (.030, .055), (.016, .022)], 6), {'Hips': 1}, old((2,)), rough=.002)
m.shell('Pelvis', rod([(-.10, hy - .03, .045), (0, hy - .045, .085), (.10, hy - .03, .045)], [.022, .024, .022], 5, (0, 1, 0)), {'Hips': 1}, old(), rough=.002)

# --- skull: half rings from the teeth up; large sockets, a light in each
o = hd; BIG = P([1.42, 1.34, 1.36])
put = lambda x, y, z: P([x, y, z]) * BIG + o
both = lambda q: P(q + [(-x, y, z) for x, y, z in q[-2:0:-1]]) * BIG + o
HEAD = [[(0, .046, .116), (.024, .046, .110), (.038, .049, .086), (.041, .053, .052), (.050, .056, .004), (.036, .058, -.042), (0, .060, -.058)],
        [(0, .074, .126), (.028, .072, .119), (.046, .071, .096), (.053, .074, .060), (.064, .077, .004), (.053, .079, -.054), (0, .081, -.076)],
        [(0, .102, .112), (.026, .100, .122), (.064, .096, .106), (.076, .100, .062), (.071, .103, .006), (.060, .105, -.060), (0, .107, -.088)],
        [(0, .130, .132), (.018, .124, .114), (.056, .120, .098), (.072, .126, .062), (.076, .130, .004), (.066, .133, -.063), (0, .135, -.094)],
        [(0, .158, .132), (.018, .158, .112), (.054, .160, .100), (.070, .160, .064), (.081, .162, .002), (.069, .165, -.062), (0, .167, -.093)],
        [(0, .170, .138), (.026, .176, .146), (.064, .184, .124), (.080, .182, .066), (.083, .184, .000), (.069, .187, -.058), (0, .189, -.088)],
        [(0, .214, .118), (.026, .216, .114), (.054, .218, .090), (.068, .220, .046), (.069, .222, -.004), (.054, .223, -.048), (0, .224, -.070)],
        [(0, .242, .066), (.018, .243, .062), (.032, .244, .046), (.040, .245, .022), (.038, .245, -.006), (.028, .245, -.028), (0, .245, -.038)]]


def face(c, n, i):
    x, z = abs(c[0]) / BIG[0], (c[2] - o[2]) / BIG[2]
    if i in (2, 3, 4) and .014 < x < .066 and z > .078: return PIT, 0
    if i == 1 and x < .016 and z > .09: return PIT, 0
    if i <= 1 and (n[1] < .1 and x > .036 or z < .03): return OLD * height(c), 1
    return old()(c, n, i)


m.shell('Skull', [both(q) for q in HEAD], {'Head': 1}, face, rough=.002, hold=(2, 3, 4, 5), caps=(-.006, .006))
for k in (1, -1):
    mid = put(k * .040, .141, .108)
    m.shell('Eyes', [P([mid + [k * a * q, b * q, d - .3 * abs(a)] for a, b in ((-.026, -.004), (-.006, .013), (.024, .022), (.027, .000), (.006, -.019))]) for q, d in ((1, -.006), (.94, .014), (.48, .022))], {'Head': 1}, lambda c, n, i: (GLOW if i < 1 else CORE if i > 1 else GLOW * 1.15, 0), caps=(0, .002))
for x, w in ((-.027, .0115), (-.0005, .0125), (.026, .0115)):
    m.shell('Teeth', [P([put(x - w, y, z - abs(x) * .28), put(x + w, y, z - abs(x) * .28), put(x + w * .8, y, z - .022 - abs(x) * .28), put(x - w * .8, y, z - .022 - abs(x) * .28)]) for y, z in ((.026, .123), (.052, .126))], {'Head': 1}, old(base=PALE), rough=.001)
JAW = [[(0, -.022, .110), (.030, -.020, .098), (.050, -.006, .062), (.060, .026, .018), (0, .012, .020)], [(0, .000, .124), (.036, .002, .110), (.056, .014, .070), (.066, .046, .020), (0, .020, .016)], [(0, .014, .118), (.032, .016, .104), (.050, .026, .070), (.060, .056, .022), (0, .026, .024)]]
m.shell('Jaw', [both(q) for q in JAW], {'Jaw': 1}, lambda c, n, i: (PIT * 1.3, 0) if n[1] > .8 and c[2] < put(0, 0, .09)[2] else old((0,))(c, n, i), rough=.002)
for x, w in ((-.018, .012), (.014, .013)): m.shell('Teeth', [P([put(x - w, y, .116), put(x + w, y, .116), put(x + w * .8, y, .098), put(x - w * .8, y, .098)]) for y in (.010, .032)], {'Jaw': 1}, old(base=BONE), rough=.001)

# --- limbs: a shaft between two thick ends, each on one joint, because it falls apart
for s, k in (('.L', 1), ('.R', -1)):
    e = lambda p, x, y, z: p + P([k * x, y, z]); t = lambda p, q, f, x=0, z=0: p + (q - p) * f + P([k * x, 0, z])
    a, b, c = (at[q + s] for q in ('UpperArm', 'Forearm', 'Hand'))
    bone('Arms', 'UpperArm' + s, [e(a, -.012, .018, 0), e(a, .004, -.012, 0), t(a, b, .24, .004), t(a, b, .60, .002, .004), t(a, b, .88), t(a, b, 1.0)], [.040, .046, .029, .025, (.030, .038), (.026, .036)], (1, 4))
    bone('Arms', 'Forearm' + s, [e(b, 0, .020, -.012), t(b, c, .07), t(b, c, .30, .006), t(b, c, .68, .006), t(b, c, .95)], [.030, (.034, .040), (.026, .034), (.024, .032), (.028, .036)], (0, 3))
    heavy.hand(m, R, s, k, Q, old((0, 2)), OLD, thick=1.12)
    a, b, c = (at[q + s] for q in ('Thigh', 'Shin', 'Foot'))
    bone('Legs', 'Thigh' + s, [e(a, -.030, .012, 0), e(a, .014, -.010, 0), t(a, b, .20, .016), t(a, b, .55, .010, .010), t(a, b, .86, 0, .004), t(a, b, .99)], [.040, .050, .034, .030, (.040, .046), (.036, .046)], (1, 4))
    bone('Legs', 'Shin' + s, [e(b, 0, .022, .024), t(b, c, .05, 0, .012), t(b, c, .28, .004, .004), t(b, c, .66, .002), t(b, c, .94)], [(.030, .040), (.044, .050), (.034, .036), (.027, .028), (.032, .034)], (0, 3))
    if k > 0: heavy.foot(m, R, s, k, Q, lambda c, n, i: ((WORN if n[1] > .5 else LEATHER) * height(c), 0), LEATHER * .8, wide=1.1)
    else: heavy.foot(m, R, s, k, Q, old(), OLD, wide=1.05)

# --- what is left of his iron: two plates over the left shoulder, a torn breastplate, one greave, one bracer
a, b = at['UpperArm.L'], at['Forearm.L']
def dome(c, w, h, d, tilt, n=9, low=0.):
    """Rings of a bowl over the shoulder that opens downward and hangs to the outside."""
    out = []; q = math.radians(tilt); X, Y = P([math.cos(q), -math.sin(q), 0]), P([math.sin(q), math.cos(q), 0])
    for f, y in ((1.04, -.16), (1.0, .10), (.80, .60), (.42, .92)): out.append(P([c + X * w * f * math.sin(u) + Y * h * (y + (low * math.sin(u) if y < 0 else 0)) + P([0, 0, 1]) * d * f * math.cos(u) for u in np.arange(n) / n * 2 * math.pi]))
    return out


edged = lambda c, n, i: ((EDGE * height(c), 0) if i == 0 and n[1] > -.45 else rusty(c, n, i))
m.shell('Pauldron', dome(a + [.075, -.075, 0], .120, .110, .130, 42), {'Plate': 1}, edged, rough=.004, caps=(-.03, .012))
m.shell('Pauldron', dome(a + [.010, .010, 0], .150, .125, .150, 20), {'Plate': 1}, edged, rough=.004, caps=(-.03, .014))
for u, h in ((-.5, .055), (.5, .075)): c = a + [.03, .125, u * .12]; m.shell('Pauldron', rod([c, c + [.02, h, 0]], [.026, .008], 5), {'Plate': 1}, lambda c, n, i: (EDGE, 0))
rows = []
for i, (y, x0, x1) in enumerate(((top - .005, .02, 1.25), (top - .085, -.20, 1.35), (top - .165, -.05, 1.30), (top - .225, .30, 1.05))): rows.append([wall(y, u, .034, .030) for u in np.linspace(x0, x1, 5)])
sheet(m, 'Breastplate', rows, {'Chest': 1}, rusty, .009, rough=.004)
a, b = at['Shin.R'], at['Foot.R']; g = [[a + (b - a) * f + P([w * math.sin(u), 0, .012 + d * math.cos(u)]) for u in np.linspace(-1.75, 1.75, 5)] for f, w, d in ((-.03, .070, .085), (.12, .064, .070), (.55, .052, .056), (.86, .054, .058))]
sheet(m, 'Greave', g, {'Shin.R': 1}, rusty, .009, rough=.003)
a, b = at['Forearm.R'], at['Hand.R']; g = [[a + (b - a) * f + P([w * math.sin(u), 0, w * math.cos(u)]) for u in np.arange(7) / 7 * 2 * math.pi] for f, w in ((.34, .060), (.60, .050), (.86, .060))]
sheet(m, 'Bracer', g, {'Forearm.R': 1}, lambda c, n, i: ((WORN if i else LEATHER) * height(c), 0), .009, loop=True, rough=.003)

# --- belt and cloth: a tabard torn in front and behind, a cape that hangs from the left shoulder
u = np.arange(10) / 10 * 2 * math.pi
sheet(m, 'Belt', [[(.172 * math.sin(x) * f, hy + y - .02 * math.sin(x), .135 * math.cos(x) * f) for x in u] for y, f in ((.085, 1.), (.020, 1.06))], {'Hips': 1}, lambda c, n, i: ((WORN if n[1] > .2 else LEATHER) * height(c), 0), .013, loop=True, rough=.003)
m.shell('Buckle', [P([(x * w + .02, hy + .052 + y * w, z) for x, y in ((0, -.052), (-.046, 0), (0, .052), (.046, 0))]) for w, z in ((1, .140), (.9, .168))], {'Hips': 1}, lambda c, n, i: (EDGE, 0), caps=(0, .004))
def rag(part, joint, z, zs, wide, ends, tone=1.):
    n = len(ends); x = np.linspace(-1, 1, n); rows = []
    for f, w in ((0, .86), (.42, .98), (.80, 1.08)): rows.append([(wide * w * q, hy + .045 - f * (hy + .045 - y), z + zs * f - .05 * zs / abs(zs) * q * q + .012 * (-1) ** j * f) for j, (q, y) in enumerate(zip(x, ends))])
    rows.append([(wide * 1.10 * q * (.94 if j % 2 else 1), y, z + zs - .05 * zs / abs(zs) * q * q) for j, (q, y) in enumerate(zip(x, ends))])
    sheet(m, part, rows, {joint: 1}, lambda c, n, i: tuple(q * tone if not k else q for k, q in enumerate(cloth(c, n, 4 if i == 2 else 0))), (.012, .010, .009, .006), rough=.004)


rag('Tabard', 'RagF', .150, .035, .115, (.50, .34, .60, .38, .55, .31, .47)); rag('Tabard', 'RagB', -.140, -.060, .135, (.38, .56, .29, .50, .33, .58, .36))
a = at['Cape']; xs = np.linspace(-1, 1, 8); hem = (.92, .66, .84, .50, .74, .38, .62, .33); rows = []
for y, w, z, mid in ((.075, .105, .070, .13), (.015, .185, -.030, .085), (-.20, .200, -.075, .060), (-.40, .220, -.115, .045), (-.58, .240, -.150, .040)): rows.append([(mid + w * q, a[1] + y - (.02 * q * q if y > 0 else 0), a[2] + z + .06 * q * q + .016 * (-1) ** j * (y < 0)) for j, q in enumerate(xs)])
rows.append([(.04 + .250 * q, y, a[2] - .185 + .06 * q * q) for q, y in zip(xs, hem)])
sheet(m, 'Cape', rows, [[{'Chest': 1}] * len(xs), [{'Chest': .8, 'Cape': .2}] * len(xs), [{'Cape': 1}] * len(xs), [{'Cape': .5, 'Cape2': .5}] * len(xs), [{'Cape2': 1}] * len(xs), [{'Cape2': 1}] * len(xs)], cloth, (.016, .014, .012, .010, .009, .006), rough=.006)

# --- swordsman: a dented helmet that has lost a piece, a long notched sword, a split shield
def shellring(y, w, f, b, n=12, dy=0.): return P([put(w * math.sin(q), y + dy * math.cos(q), (f if math.cos(q) > 0 else b) * math.cos(q)) + [0, 0, .008] for q in np.arange(n) / n * 2 * math.pi])
def helmet(c, n, i):
    x, y, z = (c - o) / BIG
    if x < -.030 and y > .196 and -.05 < z < .075: return (PIT if n[1] < .1 else BONE * .9) if y < .238 else PALE, 0    # the hole, with the skull in it
    return edged(c, n, i)


m.shell('Helmet', [shellring(.176, .100, .160, .112, dy=.014), shellring(.200, .098, .156, .110, dy=.012), shellring(.236, .084, .128, .092), shellring(.268, .054, .080, .058), shellring(.284, .020, .032, .020)], {'Head': 1}, helmet, rough=.004, caps=(-.02, .006))
m.shell('Helmet', [P([put(x * w, y, z) for x, z in ((-1, z0), (1, z0), (.7, z0 + .016), (-.7, z0 + .016))]) for y, w, z0 in ((.208, .017, .158), (.150, .015, .152), (.104, .010, .146))], {'Head': 1}, lambda c, n, i: (EDGE, 0), rough=.001)
sheet(m, 'Helmet', [[put(.094, .185, .105), put(.100, .185, .050), put(.098, .185, -.010)], [put(.090, .115, .106), put(.094, .110, .050), put(.092, .120, -.004)], [put(.074, .052, .098), put(.082, .046, .056), put(.084, .080, .012)]], {'Head': 1}, rusty, .008, rough=.002)
ridge = [(-.112, .205, .020), (-.088, .250, .046), (-.020, .284, .062), (.050, .286, .058), (.112, .252, .036)]
m.shell('Crest', [P([put(-.011, y - .012, z), put(.011, y - .012, z), put(.013, y + h * .7, z - .008), put(0, y + h * (1.05 if i % 2 else .8), z - .012), put(-.013, y + h * .7, z - .008)]) for i, (z, y, h) in enumerate(ridge)], {'Head': 1}, lambda c, n, i: ((FADED if n[1] > .3 else CLOTH) * 1.05, 0), rough=.003)
p = at['Hand.R'] + R.palm['R']; X = P([1., 0, 0]); up = np.cross(AXIS, X)
sw = lambda z, h0, h1, w: P([p + AXIS * z + up * h0, p + AXIS * z + X * w + up * (h0 + h1) / 2, p + AXIS * z + up * h1, p + AXIS * z - X * w + up * (h0 + h1) / 2])
m.shell('Sword', rod([p - AXIS * .13, p - AXIS * .09, p + AXIS * .10], [(.022, .022), (.018, .018), (.018, .018)], 5), {'Hand.R': 1}, lambda c, n, i: (LEATHER, 0))
m.shell('Sword', [P([p - AXIS * z + (up * math.cos(q) + X * math.sin(q)) * .034 for q in np.arange(6) / 6 * 2 * math.pi]) for z in (.17, .125)], {'Hand.R': 1}, lambda c, n, i: (RUST, 0), caps=(.012, 0))
m.shell('Sword', [P([p + AXIS * (z + .4 * abs(h) * (h < 0)) + up * h + X * w for z, w in ((.090, -.020), (.090, .020), (.128, .016), (.128, -.016))]) for h in (-.125, -.04, .04, .115)], {'Hand.R': 1}, lambda c, n, i: (RUST * (1.1 if i else .8), 0), rough=.002)
blade = [(.12, -.046, .046, .014), (.30, -.050, .048, .014), (.345, -.020, .048, .012), (.40, -.050, .048, .013), (.60, -.052, .050, .013), (.64, -.052, .026, .012), (.70, -.050, .052, .012), (.86, -.050, .048, .011), (.97, -.040, .018, .009)]
m.shell('Sword', [sw(*q) for q in blade] + [P([p + AXIS * 1.07 - up * .030])], {'Hand.R': 1}, lambda c, n, i: ((EDGE * 1.05 if abs(n @ up) > .16 else IRON * 1.5) if i not in (2, 5) else RUST, 0), rough=.0015)
a, b = at['Forearm.L'], at['Hand.L']; c = a * .30 + b * .70 + [.140, 0, .02]; WIDE = .31
for i, (z, y0, y1) in enumerate(((-.236, -.19, .20), (-.118, -.29, .285), (0, -.315, .31), (.118, -.27, .12), (.236, -.20, .17))):   # five planks, one of them split
    w = .054; tip = .05 if i in (3, 4) else 0; lay = (.004, -.003, .005, -.002, .003)[i]
    m.shell('Shield', [P([c + [x + lay - .055 * (y / WIDE) ** 2 - .055 * (z / WIDE) ** 2, y, z + q] for x, q in ((-.012, -w), (.014, -w), (.014, w), (-.012, w))]) for y in (y0, y0 * .4, y1 * .4 + .02, y1)], {'Forearm.L': 1}, lambda q, n, k, i=i: ((WOOD * .8 if n[0] < .3 else (FADED, CLOTH * 1.15, FADED * 1.1, CLOTH, FADED * .9)[i] if i != 3 else CUT * .95) * (.9 + .2 * height(q)), 0), rough=.005, caps=(0, tip))
turns = np.linspace(-.72 * math.pi, 1.02 * math.pi, 15)    # the iron rim is torn open where the piece is missing
m.shell('Shield', [P([c + [-.052 + h, WIDE * f * math.cos(t + 1.35), WIDE * f * math.sin(t + 1.35)] for h, f in ((-.020, .97), (.024, .97), (.030, 1.07), (-.022, 1.08))]) for t in turns], {'Forearm.L': 1}, lambda q, n, k: ((RUST * 1.25 if n[0] > .5 else RUST) * height(q) * 1.1, 0), rough=.003)
m.shell('Shield', [P([c + [x, w * math.cos(t), w * math.sin(t)] for t in np.arange(7) / 7 * 2 * math.pi]) for x, w in ((.010, .100), (.052, .084), (.088, .042))], {'Forearm.L': 1}, edged, rough=.002, caps=(0, .008))
BOSS = ('Forearm.L', c + [.088, 0, 0])

# --- archer: a torn hood that has slipped back behind the eyes, a bow of two horns, a quiver on the back
hood = [[(0, .258, .066), (.056, .240, .054), (.097, .186, .026), (.112, .118, -.006), (.110, .050, -.034), (.090, -.012, -.082), (0, -.030, -.106)], [(0, .296, .052), (.066, .276, .038), (.116, .204, .006), (.130, .124, -.030), (.124, .050, -.060), (.096, .030, -.108), (0, .036, -.134)],
        [(0, .304, -.020), (.056, .286, -.028), (.100, .224, -.048), (.112, .160, -.070), (.104, .112, -.094), (.074, .100, -.128), (0, .104, -.148)], [(0, .292, -.076), (.040, .278, -.082), (.070, .240, -.094), (.078, .206, -.108), (.070, .176, -.124), (.046, .160, -.144), (0, .158, -.156)], [(0, .236, -.146), (.016, .230, -.150), (.026, .216, -.158), (.028, .204, -.168), (.022, .194, -.176), (.012, .188, -.184), (0, .186, -.190)]]
sheet(m, 'Hood', [[put(*p) for p in q[:-1] + [(0, *q[-1][1:])] + [(-x, y, z) for x, y, z in q[-2:0:-1]]] for q in hood], {'Head': 1}, cloth, .010, loop=True, rough=.004)
p = at['Hand.L'] + R.palm['L']; bow = [(-.66, .150), (-.56, .060), (-.34, -.020), (-.10, -.004), (0, .0), (.10, -.004), (.34, -.020), (.56, .060), (.66, .150)]
m.shell('Bow', rod([p + AXIS * z + up * h for z, h in bow], [(.010, .012), (.016, .018), (.022, .024), (.019, .019), (.020, .020), (.019, .019), (.022, .024), (.016, .018), (.010, .012)], 5, X), {'Hand.L': 1}, lambda c, n, i: (LEATHER if i in (3, 4) else CUT if i in (0, 7) else WOOD * 1.15, 0), rough=.001)
m.shell('Bow', rod([p + AXIS * -.63 + up * .13, p + AXIS * .63 + up * .13], [.006, .006], 3, X), {'Hand.L': 1}, lambda c, n, i: (PALE, 0))
q0, q1 = P([.10, top - .30, -.23]), P([-.14, top + .08, -.24]); d = two.unit(q1 - q0)
m.shell('Quiver', rod([q0, q0 + d * .06, q1], [.050, .062, .070], 7), {'Chest': 1}, lambda c, n, i: ((WORN if i == 0 or n[1] > .3 else LEATHER) * height(c), 0), rough=.003, caps=(.01, -.02))
for x, z, h in ((.03, .01, .15), (-.02, .025, .12), (-.005, -.025, .17)):
    b0 = q1 + [x, 0, z] - d * .05; m.shell('Quiver', rod([b0, b0 + d * h], [.007, .007], 3), {'Chest': 1}, lambda c, n, i: (WOOD, 0)); m.shell('Quiver', [P([b0 + d * f + [w, 0, 0], b0 + d * f + [0, 0, w], b0 + d * f - [w, 0, 0], b0 + d * f - [0, 0, w]]) for f, w in ((h - .02, .012), (h + .01, .026), (h + .07, .022))], {'Chest': 1}, lambda c, n, i: (FADED * 1.1, 0))

# --- how it moves: it hangs and rattles, and then it is suddenly there
s = Style(R, low=.10, back=.02, lean=(8, -6, 5), stoop=(23, -10, 7), look=(-9, 8, -12), hands=((.10, -.62, .42), (.30, -.80, .20)), elbows=((1, -.2, -.5), (.9, .1, -1)), feet=((.06, .14), (.08, -.12)), toe=(4, 14), knees=((.35, 0, 1), (.55, 0, 1)),
          more=dict(aimR=(.30, -.30, 1, 1)), wind=.42, blow=.08, alert=.8, breath=.2, leap=.30,
          walk=Gait(stride=1.30, frames=28, duty=(.60, .64), off=.48, lift=(.12, .050), heel=(38, 34), back=(54, 40), land=(-12, 4), low=.06, bob=.018, sway=.07, twist=9, turn=11, tilt=5, sink=.045, lurch=(5, 0, 6), lean=2, chest=2, nod=5, hands=((.10, -.60, .42), (.30, -.82, .16)), swing=(.10, .22), rise=.05),
          run=Gait(stride=3.05, frames=12, duty=(.36, .36), lift=(.30, .24), heel=(50, 50), back=(78, 78), land=(-4, -4), drop=.09, low=.10, bob=-.045, sway=.03, twist=18, turn=22, tilt=7, sink=.015, lurch=(3, 0, 4), lean=12, chest=8, look=-12, nod=6, hands=((.12, -.36, .56), (.62, -.40, -.34)), swing=(.14, .26), rise=.14, elbows=((1, -.1, -.4), (1, .3, -.8)), over=dict(aimR=(.75, .10, -.85, 1))),
          cast=dict(handR=(.30, .62, .30), aimR=(.1, 1, .1, 1)))


def standing(s, T=4.8):
    """It hangs on its own bones; then something wakes in it and the head jerks up."""
    keys = [(0, dict(hips=(0, 0, 0), lean=(0, 0, 0), chest=(0, 0, 0), head=(0, 0, 0), handR=s.hands[1], handL=s.hands[0])), (1.1, dict(hips=(.05, -.02, .01), lean=(0, 2, 3), chest=(5, 4, 4), head=(14, 4, 6))), (2.15, dict(hips=(.055, -.03, .01), chest=(9, 6, 5), head=(27, 8, 13), jaw=(12,), handL=(.12, -.74, .34))),
            (2.24, dict(hips=(.02, .005, -.01), chest=(-5, -8, -3), head=(-9, -34, -7), jaw=(1,), handL=(.08, -.50, .48))), (2.36, dict(head=(-5, -28, -4))), (3.05, dict(hips=(-.03, -.01, 0), lean=(0, -2, -2), chest=(0, -6, -2), head=(-4, -26, -3))), (3.13, dict(head=(-2, 32, 10), chest=(-1, 5, 1))), (3.25, dict(head=(-1, 26, 7))), (3.9, dict(head=(0, 20, 4), handR=(.32, -.78, .24))), (T, dict(hips=(0, 0, 0), lean=(0, 0, 0), chest=(0, 0, 0), head=(0, 0, 0), handR=s.hands[1], handL=s.hands[0]))]
    return act(s, keys, loop=True, shake=[('head', (0, 0, 5), 11, 2.24, 2.62), ('jaw', (6,), 13, 2.24, 2.80), ('head', (0, 0, 4), 12, 3.13, 3.45)], waves=[('hips', (.012, 0, 0), 2, 0)])


def calling(s):
    """The sword stands over it like a mast, and what runs down the blade shakes the bones: it hangs from its own arm, is jerked upright, and the skull rolls back."""
    b = {k: tuple(v) for k, v in s.cast.items()}; hl, hr = (.14, -.14, .76), b['handR']; by = lambda h, *d: tuple(np.array(h) + d)
    q = dict(hips=(0, -.10, -.02), lean=(5, 0, 0), chest=(8, 0, 0), head=(4, 0, 0), handL=hl, elbowL=(1, -.8, -.4), elbowR=(1, -.8, -.4), jaw=(6,)) | b
    return act(s, [(0, q), (.60, dict(hips=(.05, -.17, .02), lean=(8, 5, 5), chest=(15, 8, 8), head=(18, 6, 12), handL=(.10, -.34, .60), handR=by(hr, .03, -.05, .03), aimR=(.22, 1, .16, 1), jaw=(3,))), (.95, dict(hips=(.055, -.19, .02), lean=(9, 6, 5), chest=(17, 9, 9), head=(24, 8, 15), handL=(.10, -.40, .56), handR=by(hr, .04, -.07, .04), aimR=(.24, 1, .18, 1), jaw=(2,))),
                   (1.06, dict(hips=(-.02, .0, -.05), lean=(-5, -5, -3), chest=(-9, -9, -6), head=(-20, -10, -8), handL=(.30, -.06, .66), handR=by(hr, -.04, .08, -.02), aimR=(-.04, 1, -.06, 1), jaw=(30,))), (1.75, dict(hips=(-.03, -.03, -.05), lean=(-4, -5, -3), chest=(-6, -8, -5), head=(-22, 6, 9), handL=(.32, -.10, .64), handR=by(hr, -.03, .06, -.02), aimR=(-.02, 1, -.04, 1), jaw=(22,))), (2.4, q)],
               [('L', 0, .001, .03, .16, 0), ('R', 0, .001, .03, -.14, 0), ('L', 1.0, 1.12, .05, .06, .06), ('L', 1.95, 2.15, .03, .16, .05)],
               loop=True, shake=[('head', (0, 0, 6), 10, 1.02, 1.7), ('jaw', (7,), 12, 1.02, 1.9), ('chest', (0, 0, 2.5), 11, 1.02, 1.6), ('handL', (.012, .016, 0), 11, 1.02, 1.8)])


def combo(s):
    """Across from above, it hangs for a moment, and back with the other edge as it steps after."""
    a, b = .47, .87
    keys = [(.16, dict(hips=(-.02, -.07, -.06), lean=(3, -8, 0), chest=(4, -26, -6), handR=(.55, -.30, -.30), elbowR=(1, .1, -.6), aimR=(.5, .5, -1, 1), head=(0, 18, 4))),
            (a - .11, dict(hips=(-.03, -.04, -.13), lean=(-10, -18, 0), chest=(-26, -52, -12), head=(8, 40, 8), handL=(.16, -.22, .72), elbowL=(1, -.2, 0), handR=(.36, .58, -.34), elbowR=(1, .4, -.2), aimR=(.35, .80, -.75, 1), jaw=(16,))),
            (a - .08, dict(chest=(-28, -55, -12), handR=(.34, .60, -.38))),
            (a - .035, dict(hips=(.0, -.08, .08), lean=(4, 2, 0), chest=(4, 0, 0), handR=(.22, .36, .72), aimR=(.15, 1, .55, 1))),
            (a, dict(hips=(.02, -.18, .22), lean=(15, 14, 0), chest=(26, 34, 10), head=(0, -22, -4), handL=(.42, -.42, -.10), elbowL=(1, 0, -.7), handR=(-.10, -.20, .90), elbowR=(1, .1, 0), aimR=(-.30, -.30, 1, 1), jaw=(22,))),
            (a + .08, dict(hips=(.03, -.22, .25), lean=(17, 20, 0), chest=(33, 54, 13), head=(-4, -36, -6), handR=(-.52, -.46, .56), elbowR=(1, .2, .5), aimR=(-1, -.45, .25, 1))),
            (b - .17, dict(hips=(.04, -.20, .26), lean=(14, 24, 0), chest=(24, 62, 10), head=(-2, -44, -6), handL=(.50, -.36, -.16), handR=(-.60, -.16, .42), elbowR=(1, .3, .6), aimR=(-1, .10, -.35, 1), jaw=(6,))),
            (b - .10, dict(chest=(20, 66, 10), hips=(.04, -.21, .27))),
            (b, dict(hips=(-.02, -.17, .46), lean=(12, -10, 0), chest=(16, -22, -6), head=(0, 12, 2), handL=(.30, -.50, -.20), handR=(.34, -.06, .90), elbowR=(1, .1, -.2), aimR=(.35, .02, 1, 1), jaw=(20,))),
            (b + .08, dict(hips=(-.04, -.20, .48), lean=(12, -20, 0), chest=(16, -56, -11), head=(2, 38, 4), handL=(.20, -.44, .20), handR=(.92, -.06, .22), elbowR=(1, .2, -.5), aimR=(1, .15, -.40, 1))),
            (b + .22, dict(hips=(-.04, -.19, .45), lean=(12, -18, 0), chest=(18, -54, -12), head=(6, 34, 8), handR=(.92, -.20, .10), aimR=(1, -.05, -.45, 1), jaw=(8,))), (b + .44, dict(hips=(0, -.12, .20), chest=(14, -20, -4), handR=(.50, -.78, .08), aimR=(.6, -.35, .6, 1))), (b + .74, {})]
    return act(s, keys, [('L', a - .13, a - .01, .02, .36, .10), ('R', b - .15, b - .02, .00, .62, .09), ('L', b + .26, b + .46, 0, 0, .06), ('R', b + .44, b + .68, 0, 0, .05)], hits=[a, b], by='Edge', shake=[('jaw', (5,), 14, b + .10, b + .5), ('head', (0, 0, 4), 12, b + .12, b + .45)])


def cleave(s):
    """The sword goes far up over the skull and hangs there with the whole back bent; then the body folds over the front knee and the blade goes down to the ground, where it sticks for a moment."""
    e = .95
    up = dict(hips=(0, -.03, -.17), lean=(-14, -10, 0), chest=(-30, -24, -6), head=(12, 24, 4), handL=(.44, .10, .52), elbowL=(1, .1, -.2), handR=(.10, .74, -.22), elbowR=(1, .5, .1), aimR=(.05, .30, -1, 1), jaw=(18,))
    keys = [(.20, dict(hips=(0, -.12, .02), lean=(8, -4, 0), chest=(10, -14, -2), handR=(.40, -.40, .30), elbowR=(1, .1, -.6), aimR=(.4, .7, .6, 1), handL=(.30, -.40, .40), head=(-4, 12, 2))), (.56, up), (.78, up | dict(hips=(0, -.02, -.20), chest=(-34, -27, -7), handR=(.08, .76, -.26), jaw=(24,))),
            (e - .06, dict(hips=(.01, -.10, .16), lean=(8, 0, 0), chest=(6, -2, 0), head=(-6, 4, 0), handR=(.04, .56, .62), elbowR=(1, .3, 0), aimR=(0, .8, .8, 1), handL=(.50, -.20, -.10))),
            (e, dict(hips=(.02, -.26, .36), lean=(24, 6, 0), chest=(34, 10, 4), head=(-20, -6, 0), handL=(.58, -.24, -.36), elbowL=(1, .1, -.8), handR=(-.08, -.34, .82), elbowR=(1, .1, 0), aimR=(-.05, -.42, 1, 1), jaw=(28,))),
            (e + .07, dict(hips=(.02, -.31, .39), lean=(28, 8, 0), chest=(42, 14, 5), head=(-24, -8, 2), handR=(-.12, -.50, .68), aimR=(-.08, -.50, 1, 1))), (e + .34, dict(hips=(.02, -.30, .38), lean=(27, 8, 0), chest=(39, 12, 4), head=(-14, -4, 6), handR=(-.12, -.48, .68), aimR=(-.08, -.48, 1, 1), handL=(.52, -.40, -.16), jaw=(8,))),
            (e + .62, dict(hips=(0, -.16, .18), lean=(8, 0, 0), chest=(12, -8, 0), handR=(.40, -.60, .30), aimR=(.4, -.2, .8, 1))), (e + .95, {})]
    return act(s, keys, [('L', .30, .50, .03, -.10, .06), ('R', .62, .76, .03, -.12, .03), ('L', e - .15, e - .01, .02, .58, .14), ('R', e + .40, e + .60, 0, 0, .06), ('L', e + .62, e + .86, 0, 0, .06)], hits=[e], by='Edge', shake=[('head', (0, 0, 5), 13, e + .02, e + .40), ('chest', (0, 0, 3), 13, e, e + .30), ('jaw', (6,), 15, e, e + .4)])


def bash(s):
    """It tucks in behind the shield, and the shield goes out with the shoulder and the whole weight behind it."""
    e = .46
    tuck = dict(hips=(-.02, -.17, -.12), lean=(6, 26, 0), chest=(12, 44, 4), head=(-4, -48, -4), handL=(-.10, -.10, .42), elbowL=(1, -.1, .3), handR=(.46, -.50, -.30), elbowR=(1, .1, -.6), aimR=(.5, .3, .8, 1), jaw=(6,))
    keys = [(.20, tuck), (e - .13, tuck | dict(hips=(-.02, -.19, -.17), chest=(14, 50, 5))), (e, dict(hips=(.02, -.17, .28), lean=(16, -16, 0), chest=(14, -30, 0), head=(-8, 34, 0), handL=(-.02, -.02, .98), elbowL=(1, .2, .3), handR=(.62, -.40, -.44), elbowR=(1, .2, -.6), aimR=(.8, .3, .2, 1), jaw=(24,))),
            (e + .08, dict(hips=(.02, -.19, .31), lean=(18, -20, 0), chest=(16, -36, 0), head=(-8, 40, 2), handL=(.04, .06, .96))), (e + .22, dict(hips=(.02, -.18, .28), chest=(12, -30, 0), handL=(.08, -.04, .86), jaw=(8,))), (e + .60, {})]
    return act(s, keys, [('R', .04, .20, .03, -.16, .05), ('L', e - .13, e - .01, .02, .46, .10), ('R', e - .02, e + .14, .02, .06, .05), ('L', e + .30, e + .50, 0, 0, .06), ('R', e + .42, e + .58, 0, 0, .04)], hits=[e], by='Boss', shake=[('head', (0, 0, 5), 14, e, e + .32), ('chest', (3, 0, 0), 14, e, e + .26)])


def hurt(s):
    keys = [(.06, dict(hips=(-.03, -.06, -.16), lean=(-12, -12, -4), chest=(-24, -34, -12), head=(-26, -30, -16), handL=(.52, -.18, .42), elbowL=(1, -.1, -.4), handR=(.86, -.28, .10), elbowR=(1, .2, -.4), aimR=(1, .4, .2, 1), jaw=(26,))), (.20, dict(hips=(-.02, -.18, -.18), lean=(8, -8, 0), chest=(22, -16, -4), head=(26, -8, 14), handL=(.24, -.55, .40), handR=(.56, -.70, .10), aimR=(.7, -.3, .8, 1), jaw=(6,))), (.56, {})]
    return act(s, keys, [('R', .01, .13, .04, -.22, .06), ('R', .30, .50, 0, 0, .05)], shake=[('head', (0, 0, 9), 13, .08, .50), ('chest', (0, 0, 4), 12, .08, .46), ('jaw', (8,), 15, .06, .48)])


def shoot(s):
    """It turns its side to the foe, draws to the cheek with the whole back, holds and lets go."""
    hit = 1.0; bow = dict(handL=(.90, .06, .42), elbowL=(1, -.4, 0), aimL=(.10, 1, 0, 1), openL=(0,))
    keys = [(.22, dict(hips=(0, -.03, -.03), lean=(-2, -20, 0), chest=(-4, -34, -4), head=(0, 26, 4), handL=(.55, -.30, .55), aimL=(.2, 1, .2, 1), handR=(.05, -.30, .62), elbowR=(1, .1, -.3), openR=(20,), aimR=(0, 0, 1, 0))),
            (.42, dict(bow, hips=(0, -.05, -.04), lean=(-3, -34, 0), chest=(-14, -52, -6), head=(4, 46, 6), handR=(-.42, .10, .62), elbowR=(1, .2, 0), openR=(0,))), (.80, dict(bow, hips=(0, -.07, -.10), chest=(-20, -58, -8), head=(6, 54, 8), handR=(.06, .16, .34), elbowR=(1, .35, -.7), jaw=(10,))),
            (hit - .03, dict(bow, hips=(0, -.075, -.11), chest=(-21, -59, -8), handR=(.08, .16, .32), jaw=(12,))), (hit + .05, dict(bow, hips=(0, -.06, -.06), chest=(-14, -64, -10), head=(2, 50, 4), handR=(.62, .20, -.10), elbowR=(1, .2, -.6), openR=(36,), jaw=(20,))), (hit + .26, dict(bow, handL=(.88, -.06, .40), handR=(.66, .04, -.16), chest=(-10, -60, -8), jaw=(4,))), (hit + .70, {})]
    return act(s, keys, [('L', .06, .30, .04, .16, .07), ('R', .10, .36, .06, -.10, .05), ('L', hit + .34, hit + .56, 0, 0, .05), ('R', hit + .42, hit + .66, 0, 0, .05)], hits=[hit], by='Cast.L', shake=[('jaw', (5,), 14, hit, hit + .4)])


def guard(s):
    """Down behind the shield; only the eyes look over it."""
    low = dict(hips=(0, -.16, .02), lean=(10, 16, 0), chest=(12, 30, -2), head=(-4, -30, -4), handL=(-.22, -.14, .74), elbowL=(1, -.1, .5), handR=(.36, -.62, -.24), elbowR=(1, .1, -.6), aimR=(.35, .25, 1, 1))
    return act(s, [(.12, low), (.62, low), (.90, {})], [('L', .0, .10, .03, .10, .04), ('L', .66, .84, 0, 0, .04)], hold=[.14, .62], waves=[('chest', (1.2, 0, 1.5), 1, 0)])


strike = combo(s); table = two.clips(s, strike) | {'Standing': standing(s), 'Casting': calling(s), 'Hurt': hurt(s), 'Throw': shoot(s), 'Guard': guard(s), 'Stomp': cleave(s), 'Dash': bash(s)}
ball = two.ball(R, 'Spine', (0, hy + .12, 0), .17)
hangs = [Hang('Cape', (-.02, sh[1] - .36, -.22), stiff=80, weight=1.5, drag=8, wind=.7, most=50, push=ball), Hang('Cape2', (-.02, sh[1] - .80, -.33), stiff=60, weight=1.4, drag=7, wind=.8, most=52, push=two.ball(R, 'Hips', (0, hy - .16, 0), .24)),
         Hang('RagF', (0, .42, .185), stiff=50, drag=5, wind=.6, most=58, push=two.ball(R, 'Hips', (0, hy - .20, 0), .17)), Hang('RagB', (0, .40, -.20), stiff=50, drag=5, wind=.7, most=62), Hang('Plate', tuple(sh + [.17, -.02, 0]), stiff=260, drag=8, wind=0, most=16)]
L, Rr = (at['Hand' + q] + R.palm[q[1]] for q in ('.L', '.R'))
two.build(HERE, 'skeleton', m, s, table, {'Cast.L': ('Hand.L', L), 'Cast.R': ('Hand.R', Rr), 'Edge': ('Hand.R', Rr + AXIS * .75), 'Boss': BOSS, 'Mouth': ('Head', tuple(put(0, .05, .13))), 'Back': ('Chest', (0, top - .05, -.20)), 'HeadTop': ('Head', tuple(put(0, .29, 0)))},
          dict(height=1.78, shoulder=1.405, radius=.30, mass=14), bare=('Sword', 'Shield', 'Bow', 'Quiver', 'Hood', 'Helmet', 'Crest'), held=('Sword', 'Shield', 'Bow'), hangs=hangs)
