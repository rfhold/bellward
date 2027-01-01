"""Imp: a thin devil burnt to pale ash, with embers under it. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Narrow skull with horns swept back, a mouth like a crack that is dark until it opens to cast, long hooked fingers, legs that stand on their toes, a whip of a tail. Pale from above, so that it is found on basalt and on lava; black only at the claws, in the hollows and under it. Few cracks glow, and they are brighter than white paint."""
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import motion
import two
import upright
from motion import K, bump, ring_of, smooth, tread
from shape import ROUND, Model, color, mix, ring
from two import Gait, Hang, Rig, Style, act
from upright import rod

SKIN, PALE, DEEP, BURNT = color(212, 178, 130), color(255, 228, 178) * 1.1, color(78, 56, 42), color(120, 92, 66)
SOOT, ASH, HORN, TIP = color(40, 32, 30), color(246, 214, 160), color(168, 138, 100), color(250, 224, 172)
BONE = color(254, 230, 182)
EYE, PIT, CLAW = color(255, 206, 96) * 5, color(20, 16, 17), color(24, 21, 22)
EMBER, HEAT, FIRE = color(255, 120, 30) * 1.6, color(255, 164, 48) * 3.2, color(255, 206, 96) * 5

J = two.fingers(two.toes(upright.joints(tall=1.06, legs=.95, arms=1.2, wide=1.2, head=1.15), .100, .014), (.020, -.050))
J['Jaw'] = 'Head', np.array([0, .957, .022])
TAIL = [(0, .520, -.040), (0, .500, -.150), (0, .478, -.265), (0, .460, -.380), (0, .448, -.500)]
for i in range(4): J['Tail' + '234'[i - 1] * (i > 0)] = ('Tail' + '23'[i - 2] * (i > 1) if i else 'Hips'), np.array(TAIL[i])
at = {k: np.array(x, float) for k, (_, x) in J.items()}
R = Rig(J, tip=.146, heel=.034, palm=1.12); R.lips = np.array([0, .044, .095])
m = Model(31)


def skin(deep=()):
    def paint(c, n, i):
        t = math.sin(c[0] * 41 + c[1] * 29 + 1.7) + math.sin(c[1] * 47 - c[2] * 37)
        return (DEEP if i in deep or n[1] < -.55 else PALE if n[1] > .32 else SKIN * 1.25 if t > 1.35 else SKIN), 1
    return paint


def sooty(c, i, a, b):
    """From skin at ring a to black at ring b, in broken patches."""
    q = (i - a) / (b - a) + .30 * math.sin(c[0] * 170 + c[1] * 130 + c[2] * 150); return (PALE * .8 if q < 0 else SKIN * .95) if q < .12 else BURNT if q < .50 else ASH if q < .95 else SOOT


# --- trunk: narrow pelvis, drawn-in belly, deep ribs
TRUNK = [((-.034, .466), (.028, .462), .036), ((-.054, .505), (.044, .498), .064), ((-.050, .560), (.042, .550), .060), ((-.042, .618), (.036, .606), .049), ((-.054, .668), (.064, .648), .070), ((-.066, .706), (.077, .684), .080), ((-.074, .752), (.080, .732), .090), ((-.078, .806), (.068, .784), .096), ((-.066, .850), (.044, .828), .082), ((-.042, .880), (.022, .862), .044)]
W = [{'Hips': 1}, {'Hips': 1}, {'Hips': .55, 'Spine': .45}, {'Spine': 1}, {'Spine': .5, 'Chest': .5}, {'Spine': .15, 'Chest': .85}, {'Chest': 1}, {'Chest': 1}, {'Chest': 1}, {'Chest': .75, 'Neck': .25}]


def hide(c, n, i):
    if n[2] < -.45 or n[1] > .32: return (PALE if i % 2 else PALE * .88), 1
    if i in (3, 4) and n[2] > .2: return DEEP, 1
    if 4 <= i <= 6 and abs(n[0]) > .35: return (DEEP * 1.15 if i % 2 else SKIN), 1
    return (DEEP if n[1] < -.4 else SKIN), 1


m.shell('Body', [ring(*q) for q in TRUNK], W, hide, rough=.0022, caps=(.004, 0))
back = lambda y: float(np.interp(y, [q[0][1] for q in TRUNK], [q[0][0] for q in TRUNK]))
for y, r, w in ((.575, .010, {'Hips': .4, 'Spine': .6}), (.628, .011, {'Spine': 1}), (.680, .012, {'Spine': .5, 'Chest': .5}), (.730, .014, {'Chest': 1}), (.782, .015, {'Chest': 1}), (.832, .016, {'Chest': 1}), (.872, .013, {'Chest': .5, 'Neck': .5})):
    z = back(y); o = lambda q, h, out: np.array([[0, y + h * 1.5, z - out], [q, y, z - out], [0, y - h * 1.3, z - out], [-q, y, z - out]])
    m.shell('Knots', [o(r * 1.3, r * 1.15, -.008), o(r * .5, r * .55, r * .55)], w, lambda c, n, i: (PALE * 1.10 if n[1] > .1 else SKIN * 1.05, 1), rough=.0014)
for k, U in ((1, 'UpperArm.L'), (-1, 'UpperArm.R')):
    q = lambda f, d: np.array([(k * x, y - .004, z - d) for x, y, z in [(.030 + (.056 - .030) * (1 - f), .826, -.070), (.074 - .020 * (1 - f), .814, -.056), (.064 - .010 * (1 - f), .764, -.058), (.044 + .010 * (1 - f), .728, -.066)]])
    m.shell('Blades', [q(1, -.014), q(1, .003), q(.5, .010)], {'Chest': .9, U: .1}, lambda c, n, i: (PALE if n[1] > -.1 else SKIN, 1), rough=.001)

def outline(i, t, k, out=.0010):
    """A place on the skin of the trunk: ring (also between two), share from back to belly, side."""
    j = min(int(i), len(TRUNK) - 2); f = i - j; (b0, f0, w0), (b1, f1, w1) = TRUNK[j], TRUNK[j + 1]; mid = lambda p, q: p + (q - p) * f; zb, yb, zf, yf, w = mid(b0[0], b1[0]), mid(b0[1], b1[1]), mid(f0[0], f1[0]), mid(f0[1], f1[1]), mid(w0, w1)
    e = float(np.interp(t, [q[0] for q in ROUND], [q[1] for q in ROUND])); c = np.array([0, (yb + yf) / 2, (zb + zf) / 2]); p = np.array([k * w * e, yb + (yf - yb) * t, zb + (zf - zb) * t]); n = two.unit(p - c); return p + n * out, n


def crack(pts, w, bone):
    """A glowing gap with a charred rim: wide in the middle, closed at both ends, hot in its core. pts: (place, normal)."""
    rows, rim = [], []
    for i, (p, n) in enumerate(pts):
        d = two.unit(pts[min(i + 1, len(pts) - 1)][0] - pts[max(i - 1, 0)][0]); q = two.unit(np.cross(d, n)); x = 2.1 * w * (.25, 1, .8, 1, .7, .25)[min(i, 5)] if 0 < i < len(pts) - 1 else w * .15; y = x * 1.45 + .0045; rim.append(np.array([p - q * y - n * .004, p + n * .0002, p + q * y - n * .004, p - n * .007])); p = p + n * .0012; rows.append(np.array([p - q * x - n * .003, p + n * .0012, p + q * x - n * .003, p - n * .006]))
    m.shell('Rims', rim, bone, lambda c, n, i: (SOOT, 0))
    m.shell('Embers', rows, bone, lambda c, n, i: (HEAT if 0 < i < len(pts) - 2 else EMBER, 0))


for k in (1, -1):                                            # between the ribs, and one that splits the breast
    for i, t0, t1, w in ((6.25, .42, .86, .0070),): crack([outline(i - .5 * u, t0 + (t1 - t0) * u, k) for u in (0, .3, .55, .8, 1)], w, {'Chest': 1} if i > 6 else {'Spine': .3, 'Chest': .7})
for k in (1, -1):
    for i0, i1, t0, t1, w in ((8.3, 6.7, .05, .17, .0085), (6.3, 4.6, .07, .15, .0070)): crack([outline(i0 + (i1 - i0) * u, t0 + (t1 - t0) * (u + .25 * (-1) ** j), k) for j, u in enumerate((0, .25, .5, .75, 1))], w, {'Chest': 1} if i1 > 5 else {'Spine': .6, 'Chest': .4})
crack([outline(i, t, k) for i, t, k in ((8.4, .97, 1), (7.8, .93, -1), (7.2, .95, 1), (6.5, .92, 1), (5.8, .96, -1), (5.0, .95, 1))], .0085, {'Chest': 1})

m.shell('Neck', rod([(0, .846, -.020), (0, .892, -.010), (0, .938, .000), (0, .975, .006)], [(.040, .040), (.029, .028), (.030, .028), (.034, .032)], 6), [{'Chest': .7, 'Neck': .3}, {'Neck': 1}, {'Head': 1}, {'Head': 1}], skin(deep=(1,)), rough=.0015)

# --- head: half rings from the face to the back, from the mouth to the crown
H0 = np.array([0, .911, 0])
lean_ = lambda q: [(x * (.80 if z > .03 else .86), y - max(0, y - .10) * .42, z * (.80 if z < 0 else 1.0) + max(0, z - .05) * .52) for x, y, z in q]
HEAD = [[(0, .054, .104), (.016, .053, .100), (.029, .048, .085), (.036, .042, .060), (.038, .042, .032), (.038, .047, .000), (.028, .053, -.036), (0, .054, -.050)],
        [(0, .064, .106), (.017, .064, .101), (.033, .066, .085), (.050, .069, .060), (.052, .071, .032), (.049, .073, -.004), (.041, .076, -.050), (0, .076, -.070)],
        [(0, .082, .096), (.011, .081, .092), (.029, .080, .080), (.056, .086, .056), (.056, .088, .030), (.053, .090, -.006), (.046, .094, -.060), (0, .094, -.084)],
        [(0, .096, .090), (.010, .094, .079), (.023, .093, .066), (.047, .098, .055), (.053, .102, .028), (.053, .105, -.010), (.047, .110, -.066), (0, .110, -.094)],
        [(0, .105, .090), (.010, .104, .078), (.024, .107, .066), (.048, .113, .055), (.053, .116, .026), (.052, .119, -.012), (.045, .124, -.068), (0, .124, -.096)],
        [(0, .111, .098), (.011, .112, .099), (.028, .121, .093), (.051, .130, .068), (.054, .131, .028), (.050, .134, -.014), (.042, .138, -.066), (0, .139, -.092)],
        [(0, .136, .076), (.012, .137, .074), (.026, .141, .066), (.040, .145, .046), (.043, .148, .016), (.041, .151, -.020), (.033, .153, -.062), (0, .154, -.082)],
        [(0, .156, .030), (.009, .156, .028), (.018, .158, .020), (.025, .160, .006), (.027, .162, -.014), (.025, .163, -.032), (.018, .163, -.052), (0, .163, -.062)]]


def face(c, n, i):
    x, y, z = abs(c[0]), c[1] - H0[1], c[2]
    if i == 0 and z > .03: return PIT, 0                                                # the shut mouth is a dark crack
    if z > .045 and i in (2, 3) and .008 < x < .048: return PIT, 0
    if z > .03 and i == 1 and x > .030: return DEEP, 1                                  # hollow cheeks
    if i >= 5: return (BONE if z > .012 else SKIN) if n[1] > .1 else ASH, 1      # ash on brow and crown
    return (BONE * .86 if i == 4 and z > .045 else DEEP if i == 1 and z > .045 else DEEP if i == 0 and z < -.02 else SKIN), 1


m.shell('Face', [H0 + np.array(q + [(-x, y, z) for x, y, z in q[-2:0:-1]]) for q in map(lean_, HEAD)], {'Head': 1}, face, rough=.0010, hold=(0, 3, 4), caps=(-.004, .003))
m.shell('Nose', [H0 + np.array([(0, y1, z1), (w, y0, z0), (w * .7, y2, z2), (-w * .7, y2, z2), (-w, y0, z0)]) for y1, z1, w, y0, z0, y2, z2 in ((.112, .116, .007, .106, .100, .102, .092), (.092, .128, .008, .088, .110, .084, .100), (.074, .131, .007, .070, .114, .067, .104))], {'Head': 1}, lambda c, n, i: (PIT if n[1] < -.5 else ASH if n[1] > .4 else SKIN, 1), rough=.0006, caps=(0, .001))   # a ridge of bone, two holes under it
for k in (1, -1):                                            # slits that glow under a heavy ledge
    mid = H0 + [k * .0275, .0985, .0800]; u = two.unit((k * .74, .34, -.58)); v = np.array([0, 1, 0.]); w = np.cross(u, v) * k; at_ = lambda a, b_, d: mid + u * a + v * b_ + w * d
    m.shell('Eyes', [np.array([at_(a * q, b_ * q, d) for a, b_ in ((-.0150, -.0050), (-.003, .0026), (.0165, .0056), (.007, -.0056))]) for q, d in ((1, -.005), (.95, .0030), (.5, .0046))], {'Head': 1}, lambda c, n, i: (EYE, 0), caps=(0, .0003))
    m.shell('Brows', [np.array([at_(a, b_, -.012), at_(a, b_, out), at_(a - .002, b_ + h, out * .8), at_(a - .003, b_ + h * 1.5, -.010)]) for a, b_, h, out in ((-.021, -.002, .010, .010), (-.006, .003, .012, .015), (.010, .007, .012, .014), (.028, .013, .007, .006))], {'Head': 1}, lambda c, n, i: (BONE if n[1] > .2 else DEEP, 1), rough=.0006)
JAW = [[(0, .000, .088), (.009, .001, .085), (.016, .006, .067), (.019, .012, .044), (.022, .020, .024), (0, .018, .012)], [(0, .018, .104), (.014, .019, .098), (.026, .022, .076), (.031, .026, .048), (.034, .030, .022), (0, .030, .002)], [(0, .057, .099), (.015, .056, .094), (.026, .051, .080), (.033, .044, .056), (.035, .043, .026), (0, .048, -.004)]]
m.shell('Jaw', [H0 + np.array(q + [(-x, y, z) for x, y, z in q[-2:0:-1]]) for q in map(lean_, JAW)], {'Jaw': 1}, lambda c, n, i: (EMBER * .22, 0) if n[1] > .8 else (DEEP if n[1] < -.4 or c[2] < .04 else SKIN, 1), rough=.0006)
m.shell('Throat', [H0 + np.array([(-w, y, z), (w, y, z), (w * .7, y + .006, z - .004), (-w * .7, y + .006, z - .004)]) for w, y, z in ((.012, .0500, .076), (.020, .0500, .052), (.018, .0480, .026))], {'Head': 1}, lambda c, n, i: (FIRE if i == 0 else HEAT, 0))
for x, z in ((.007, .112), (.015, .104), (.021, .090)):       # black splinters, only to be seen against the glow
    for k in (1, -1): m.shell('Teeth', [H0 + np.array([(k * (x - .0030), .054, z), (k * (x + .0030), .054, z - .001), (k * x, .054, z - .005)]), H0 + np.array([(k * x, .040, z - .003)])], {'Head': 1}, lambda c, n, i: (PIT, 0))
for k in (1, -1):
    e = lambda x, y, z: H0 + np.array([k * x, y, z])
    m.shell('Horns', rod([e(.026, .122, .046), e(.034, .152, .030), e(.046, .178, -.014), e(.056, .186, -.066), e(.060, .176, -.118), e(.058, .156, -.170 if k > 0 else -.146)], [(.0190, .0155), (.0180, .0150), (.0150, .0125), (.0115, .0095), (.0080, .0070), (.0012, .0012)], 5), {'Head': 1}, lambda c, n, i: (DEEP if i == 0 else TIP if i == 4 else HORN * (1.5 if n[1] > .3 else 1), 0), rough=.0007)

# --- limbs
for s, k in (('.L', 1), ('.R', -1)):
    a, b, c = (at[q + s] for q in ('UpperArm', 'Forearm', 'Hand')); e = lambda p, x, y, z: p + np.array([k * x, y, z]); t = lambda p, q, f, x=0, z=0: p + (q - p) * f + np.array([k * x, 0, z]); U, F, H = 'UpperArm' + s, 'Forearm' + s, 'Hand' + s
    m.shell('Arms', rod([e(a, -.050, -.004, -.004), e(a, -.006, .008, 0), t(a, b, .22, .004), t(a, b, .55, .001, .002), t(a, b, .88), t(a, b, 1.0, .001, -.004), t(b, c, .22, .003), t(b, c, .60, .001), t(b, c, .94), e(c, 0, -.012, 0)],
        [(.030, .028), (.034, .031), (.029, .025), (.023, .019), (.016, .015), (.0195, .018), (.023, .019), (.0165, .015), (.013, .0125), (.012, .016)], 6),
        [{'Chest': 1}, {'Chest': .35, U: .65}, {U: 1}, {U: 1}, mix(U, F, .2), mix(U, F, .5), {F: 1}, {F: 1}, mix(F, H, .3), {H: 1}], lambda c, n, i: (sooty(c, i, 7, 9) if i > 6 else PALE if i < 2 or i > 4 and n[1] > .1 or n[1] > .4 or (i == 2 and n[2] < .2) else DEEP if n[1] < -.5 else SKIN, 1), rough=.0014)
    for f0, f1, side_ in ((.14, .80, 1),):
        n_ = lambda f: two.unit((k * .5 * side_, .25, .8 if side_ > 0 else -.8)); rad = lambda f: float(np.interp(f, (0, .22, .60, .94), (.018, .021, .0155, .0125)))
        crack([(t(b, c, f) + n_(f) * rad(f) + np.array([0, 0, .004 * (-1) ** j]), n_(f)) for j, f in enumerate(np.linspace(f0, f1, 5))], .0058, {F: 1})
    p = c + R.palm['LR'[k < 0]]; o = lambda out, up, z: p + np.array([k * out, up, z]); black = lambda c, n, i: (SOOT * (1.35 if n[1] > .3 or i == 0 else 1), 1)
    m.shell('Hands', rod([o(-.012, .056, 0), o(-.006, .034, .001), o(.006, .010, .001), o(.008, .002, .001)], [(.016, .012), (.025, .013), (.028, .010), (.025, .008)], 6), {H: 1}, black, rough=.001)
    for z, long in ((.021, .92), (.000, 1.), (-.021, .88)):
        path = [o(.008, .012, z), o(.024, .010 - .046 * long, z * 1.45), o(.016, .008 - .092 * long, z * 1.75), o(-.018, .008 - .124 * long, z * 1.80)]
        m.shell('Fingers', rod(path, [(.0080, .0080), .0086, .0062, .0008], 4), {'Fingers' + s: 1}, lambda c, n, i: (CLAW if i == 2 else SOOT * (1.3 if i == 0 else 1), i != 2), rough=.0005)
    m.shell('Thumbs', rod([o(-.012, .036, .014), o(-.014, .018, .034), o(-.018, -.004, .042), o(-.026, -.024, .040)], [.0090, .0088, .0066, .0010], 4), {H: 1}, lambda c, n, i: (CLAW if i == 2 else SOOT * 1.15, i != 2), rough=.0005)

    a, b, c = (at[q + s] for q in ('Thigh', 'Shin', 'Foot')); T, S, Fo, To = 'Thigh' + s, 'Shin' + s, 'Foot' + s, 'Toes' + s
    m.shell('Legs', rod([e(a, -.022, .016, -.004), e(a, -.004, -.026, 0), t(a, b, .36, .006, .002), t(a, b, .66, .003, .003), t(a, b, .90, 0, .002), t(a, b, 1.02, 0, .006), t(b, c, .26, .002, -.008), t(b, c, .58, 0, -.005), t(b, c, .92), e(c, 0, -.018, .004)],
        [(.042, .035), (.044, .040), (.036, .033), (.027, .024), (.023, .021), (.025, .023), (.026, .021), (.018, .016), (.0135, .013), (.019, .015)], 6),
        [{'Hips': 1}, {'Hips': .4, T: .6}, {T: 1}, {T: 1}, mix(T, S, .25), mix(T, S, .6), {S: 1}, {S: 1}, mix(S, Fo, .3), {Fo: 1}], lambda c, n, i: (sooty(c, i, 6.6, 8.4) if i > 6 else PALE if i > 4 and n[2] > 0 or n[1] > .2 or i in (1, 4) and n[2] > .3 else DEEP if n[2] < -.6 else SKIN, 1), rough=.0014)
    turn = math.radians(21) * k; ahead, out = np.array([math.sin(turn), 0, math.cos(turn)]), np.array([math.cos(turn), 0, -math.sin(turn)]) * k; g = lambda x, y, z: c * [1, 0, 1] + out * x + ahead * z + [0, y, 0]
    sect = lambda z, w, h, x=0.: np.array([g(x - w, 0, z), g(x - w * 1.05, h * .45, z), g(x - w * .5, h, z), g(x + w * .45, h * .92, z), g(x + w * 1.05, h * .38, z), g(x + w, 0, z)])
    m.shell('Feet', [sect(-.030, .010, .030), sect(-.014, .015, .052), sect(.016, .016, .054), sect(.060, .016, .034), sect(.094, .028, .025), sect(.108, .030, .021)], [{Fo: 1}, {Fo: 1}, {Fo: 1}, {Fo: 1}, mix(Fo, To, .5), {To: 1}], lambda c, n, i: (SOOT * (1.35 if n[1] > .4 else 1), 1), rough=.0006, caps=(.004, 0))
    m.shell('Toes', [np.array([g(-.008, .020, -.022), g(0, .034, -.024), g(.008, .020, -.022)]), np.array([g(0, .030, -.066)])], {Fo: 1}, lambda c, n, i: (CLAW, 0))
    for x, z0, z1, w, far in ((-.022, .100, .152, .0092, -.42), (.001, .102, .158, .0095, 0), (.024, .098, .142, .0086, .46)):
        line = lambda q: x + far * (q - z0)
        m.shell('Toes', [np.array([g(line(z) - w * q, y0, z), g(line(z) - w * .75 * q, h, z), g(line(z) + w * .75 * q, h, z), g(line(z) + w * q, y0, z)]) for z, h, q, y0 in ((z0 - .008, .017, .9, .002), (z0 + (z1 - z0) * .60, .019, 1, 0), (z1 + .020, .003, .12, .001))], {To: 1}, lambda c, n, i: (CLAW if i == 1 else SOOT * 1.15, i != 1), rough=.0004)

path = [np.array(TAIL[0]) + [0, .004, .024]] + [np.array(TAIL[i]) * (1 - f) + np.array(TAIL[i + 1]) * f for i, f in ((0, .15), (0, .6), (1, .1), (1, .6), (2, .1), (2, .6), (3, .1), (3, .6), (3, 1.05))]
own = lambda i: 'Tail' + ('', '2', '3', '4')[i]
m.shell('Tail', rod(path, [.026, .021, .0165, .0145, .0125, .0110, .0098, .0088, .0078, .0016], 5), [{'Hips': 1}, {'Hips': .4, own(0): .6}, {own(0): 1}, mix(own(0), own(1), .6), {own(1): 1}, mix(own(1), own(2), .6), {own(2): 1}, mix(own(2), own(3), .6), {own(3): 1}, {own(3): 1}], lambda c, n, i: (sooty(c, i, 4, 7) if i > 3 else PALE if n[1] > .4 else DEEP if n[1] < -.4 else SKIN, 1), rough=.0010, hold=(9,))

# --- how it moves
TOE = 38
s = Style(R, low=.30, back=.08, lean=(24, 0, 0), stoop=(47, 0, 0), look=(8, 0, 0), hands=((.40, -.66, .44), (.44, -.60, .34)), elbows=((1, .35, -.8), (1, .35, -.8)), feet=((.17, .15), (.17, -.11)), toe=(12, 16), knees=((.85, 0, 1), (.85, 0, 1)),
          more=dict(openL=(14,), openR=(18,), toeL=(TOE, 12), toeR=(TOE, 16)), slow=.86, wind=.34, blow=.08, alert=1.3, breath=1.3, leap=.62,
          walk=Gait(stride=1.10, frames=14, duty=(4 / 7, 4 / 7), lift=(.20, .20), land=(-6, -6), heel=(12, 12), back=(20, 20), low=.19, bob=.035, sway=.06, twist=13, turn=12, tilt=5, lean=2, chest=3, nod=4, narrow=.8, swing=(.20, .20), rise=.10, look=-2),
          run=Gait(stride=3.30, frames=12, duty=(1 / 3, 1 / 3), off=5 / 12, lift=(.34, .34), land=(-4, -4), drop=.10, heel=(18, 18), back=(34, 34), low=.155, bob=-.06, sway=.02, twist=14, turn=14, tilt=4, lean=12, chest=10, look=-10, nod=5, narrow=.6, hands=(.46, -.40, .30), swing=(.40, .40), rise=.20, elbows=(1, .4, -.8)),
          cast=dict(openL=(40,), openR=(40,), handL=(.48, .22, .66), handR=(.48, .22, .66), elbowL=(1, -.1, -.4), elbowR=(1, -.1, -.4), jaw=(24,)))


def at_(h=None, z=0., x=0., lean=None, chest=None, head=None, **q):
    """One key in plain numbers. h: hips above the ground in legs, z and x: their way ahead and to the left. lean, chest, head: turns against the world."""
    if h is not None: q['hips'] = (x, s.down(h), z)
    for c, v in (('lean', lean), ('chest', chest), ('head', head)):
        if v is not None: q[c] = tuple(np.array((*v, 0, 0)[:3], float) - s.base[c])
    return q


GROUND = .055   # height of a palm that stands on the ground, in legs


def scuttle(S, frames, spans, lift, pitch, rows, plants, wide=1.):
    """Uneven bounds in one round. spans, lift: of each foot, for tread; pitch: (lands, leaves, most in the air). rows: channels with keys of their own. plants: [(lands, leaves, out, ahead)] of each hand, which then goes back with the ground."""
    base = s.base
    def fn(style, t, T):
        u = t / T; q = {c: np.array(ring_of(u, *row)) for c, row in rows.items()}
        for side in 'LR':
            z, y, w, j = tread(u, S, spans[side], lift[side]); a, b, _ = spans[side][j]; land, off, most = pitch
            if w is None: f = ((u - a) % 1) / (b - a); f = 0. if f > 1.001 else f; p = land * (1 - smooth(f / .3)) + off * smooth((f - .45) / .55)
            else: p = K(w, (0, off), (.30, most), (.84, land), (1, land)); y = max(y, 1e-5)
            q['foot' + side] = np.array([base['foot' + side][0] * (wide - 1), y, z - base['foot' + side][2]]); q['toe' + side] = (p, 0)
            for a, b, x, z in plants.get(side, ()):
                for v in (u - 1, u, u + 1):
                    if a - .09 < v < b + .07: far = max(0, a - v, v - b); q['spot' + side] = (x, GROUND + 2.4 * far, z - S * (min(max(v, a), b) - a), smooth(1 - (far / (.09 if v < a else .07))))
        return two.full(s, q)
    return fn, frames + 1, True, dict(stride=round(S * R.leg, 4), speed=round(S * R.leg * 30 / frames, 3))


def waiting(s):
    """Lies in wait: long still, then a jerk that takes three pictures, and still again. Nothing swings."""
    low = dict(hips=(0, 0, 0), chest=(0, 0, 0), head=(0, 0, 0)); snap = .08
    side = at_(.78, -.05, .03, chest=(50, 10, 2), head=(2, 48, 6)); sniff = at_(.60, .06, -.07, lean=(34, -10), chest=(78, -24, -4), head=(30, -34, -10), handR=(.38, -.52, .62), openR=(-16,)); tilt = at_(.70, -.10, .02, lean=(28, 4), chest=(60, 8, 0), head=(-6, 6, 38), handL=(.22, -.56, .40), handR=(.20, -.58, .40), openL=(-22,), openR=(-22,), jaw=(9,))
    keys = [(0, low), (1.05, low), (1.05 + snap, side), (1.85, side | at_(head=(2, 50, 7))), (1.95, sniff), (2.12, sniff | at_(head=(36, -40, -12))), (2.22, sniff | at_(head=(28, -30, -8))), (2.75, sniff | at_(head=(28, -28, -8))),
            (2.86, tilt), (3.95, tilt | at_(head=(-7, 8, 40))), (4.03, at_(.76, -.08, chest=(54, -6, 0), head=(4, -26, -14), jaw=(0,))), (4.60, at_(.76, -.08, chest=(54, -6, 0), head=(4, -25, -14))), (4.72, low), (5.4, low)]
    return act(s, keys, [('R', 1.90, 2.02, .04, .14, .06), ('R', 2.80, 2.92, 0, 0, .06)], loop=True, waves=[('chest', (1.6, 0, 0), 4, 0), ('hips', (0, .006, 0), 4, .1)])


def creeping(s):
    """A thief's gait: two quick short steps close to the ground, a catch, then down on one hand and a long low hop. The two halves are never alike."""
    d = lambda h, z=0., x=0.: (x, s.down(h), z); c = lambda *v: tuple(np.array(v, float) - s.base['chest']); l = lambda *v: tuple(np.array(v, float) - s.base['lean']); e = lambda *v: tuple(np.array(v, float) - s.base['head'])
    return scuttle(4.243, 54, dict(L=[(0, .20, .44), (.40, .60, .40)], R=[(.08, .28, .42), (.60, .80, .46)]), dict(L=(.17, .36), R=(.20, .30)), (-4, 34, 52), dict(
        hips=[(.00, d(.72, .06)), (.06, d(.60, .02, .02)), (.16, d(.68, -.08, -.02)), (.27, d(.76, .02)), (.34, d(.82, .08)), (.42, d(.70, .02, .02)), (.52, d(.70, -.10, .03)), (.60, d(.62, .02)), (.70, d(.48, .02, -.03)), (.80, d(.70, .06, -.01)), (.90, d(.94, .10))],
        lean=[(.05, l(40, 8, 0)), (.20, l(30, -10, 0)), (.34, l(30, 0, 0)), (.50, l(26, 14, 0)), (.70, l(52, -14, 0)), (.82, l(44, 0, 0)), (.92, l(58, 0, 0))],
        chest=[(.05, c(74, 16, 0)), (.18, c(60, -16, 0)), (.34, c(56, -4, 0)), (.50, c(54, 24, 2)), (.69, c(92, -24, -4)), (.82, c(70, 0, 0)), (.92, c(78, 6, 0))],
        head=[(.05, e(22, 4, 0)), (.20, e(8, -4, 0)), (.40, e(6, -2, 0)), (.44, e(4, -44, -6)), (.55, e(6, -42, -6)), (.60, e(12, 4, 6)), (.72, e(26, 6, 4)), (.84, e(4, 0, 0)), (.93, e(-4, 0, 0))],
        handL=[(.05, (.34, -.70, .42)), (.30, (.34, -.62, .24)), (.55, (.30, -.66, .50)), (.72, (.42, -.54, -.10)), (.84, (.44, -.34, -.62)), (.93, (.36, -.50, .30))], elbowL=[(0, (1, .3, -.7)), (.5, (1, .3, -.7))],
        handR=[(.05, (.36, -.60, .10)), (.30, (.34, -.64, .44)), (.55, (.36, -.68, .56)), (.84, (.46, -.44, -.50)), (.93, (.36, -.56, .20))], elbowR=[(0, (1, .3, -.7)), (.5, (1, .3, -.7))],
        openL=[(0, (6,)), (.5, (-10,)), (.92, (26,))], openR=[(0, (6,)), (.5, (20,)), (.92, (26,))]), dict(R=[(.635, .785, .26, .86)]))


def bounding(s):
    """On all fours like a rat, the back bends and stretches; the second bound is longer and goes to the other hand."""
    d = lambda h, z=0., x=0.: (x, s.down(h), z); c = lambda *v: tuple(np.array(v, float) - s.base['chest']); l = lambda *v: tuple(np.array(v, float) - s.base['lean']); e = lambda *v: tuple(np.array(v, float) - s.base['head'])
    return scuttle(7.70, 28, dict(L=[(0, .10, .46), (.465, .565, .44)], R=[(.035, .135, .52), (.44, .54, .40)]), dict(L=(.32, .42), R=(.30, .46)), (-6, 46, 78), dict(
        hips=[(.00, d(.66, -.06)), (.06, d(.58, -.04)), (.14, d(.74, .10)), (.22, d(.86, .06)), (.31, d(.88, -.06)), (.42, d(.72, -.10)), (.50, d(.56, -.04)), (.58, d(.78, .12)), (.68, d(.98, .08)), (.80, d(.92, -.08)), (.91, d(.80, -.12))],
        lean=[(.04, l(28, 6, 0)), (.16, l(66, 0, 0)), (.31, l(98, -8, 0)), (.42, l(56, 0, 0)), (.50, l(26, -8, 0)), (.62, l(64, 0, 0)), (.79, l(104, 10, 0)), (.91, l(58, 4, 0))],
        chest=[(.04, c(84, 10, 0)), (.17, c(66, -6, 0)), (.31, c(92, -12, 0)), (.42, c(108, 0, 0)), (.50, c(82, -12, 0)), (.63, c(60, 4, 0)), (.79, c(96, 14, 0)), (.91, c(112, 0, 0))],
        head=[(.05, e(10, 0, 0)), (.20, e(-10, 0, 0)), (.34, e(6, 0, 0)), (.50, e(12, 0, 0)), (.65, e(-14, 0, 0)), (.82, e(8, 0, 0))],
        handL=[(.05, (.30, -.50, .66)), (.18, (.24, -.12, .90)), (.44, (.34, -.62, -.30)), (.62, (.24, -.06, .92)), (.93, (.34, -.62, -.20))], elbowL=[(0, (1, .3, -.6)), (.5, (1, .3, -.6))],
        handR=[(.05, (.30, -.50, .66)), (.18, (.24, -.16, .88)), (.44, (.34, -.62, -.30)), (.62, (.24, -.02, .94)), (.93, (.34, -.62, -.20))], elbowR=[(0, (1, .3, -.6)), (.5, (1, .3, -.6))],
        jaw=[(.05, (4,)), (.65, (14,))]), dict(L=[(.245, .33, .24, 1.02), (.755, .84, .20, 1.10)], R=[(.275, .36, .20, 1.06), (.72, .805, .26, 1.04)]))


def pinned(key, joint, point, place):
    """The key with the hips moved so that a point of a joint is exactly at a place."""
    q = two.full(s, key); W, P = R.world(*R.solve(q)); R.short.clear(); way = (np.array(place) - P[joint] - W[joint] @ (np.array(point) - R.at[joint])) / R.leg; return key | dict(hips=tuple(np.array(key['hips']) + way))


THROW, BACK = (.1237, .6817, .7100), (0, .8487, -.1173)   # hand and back at the hit, where the rules have them


def hurling(s):
    """Shrinks away over its right heel and claws the fire up behind it, trembles, then the whole body is flung after the hand and drops on the other one."""
    spot = lambda q: dict(spotR=(-THROW[0] / R.leg, THROW[1] / R.leg, THROW[2] / R.leg, q)); h = .5
    coil = at_(.50, -.34, -.12, lean=(44, -46), chest=(84, -98, -6), head=(20, -14, -12), handR=(.62, -.56, -.44), elbowR=(1, .4, -.5), openR=(-26,), handL=(.16, -.52, .60), elbowL=(1, .2, -.5), jaw=(6,))
    keys = [(.14, at_(.60, -.22, -.06, lean=(34, -26), chest=(66, -50, -4), head=(12, -8, -6), handR=(.56, -.40, -.10), elbowR=(1, .3, -.6), handL=(.30, -.50, .56))), (.26, coil), (.40, coil | at_(.47, -.37, -.12, chest=(88, -104, -6), jaw=(20,)) | spot(0)),
            (.45, at_(.66, -.02, -.02, lean=(40, -6), chest=(66, -34, 0), head=(12, 0, 0), handR=(.86, -.10, .24), elbowR=(1, .1, -.2), openR=(-10,), handL=(.50, -.30, .30)) | spot(0)),
            (h, at_(.74, .34, .04, lean=(52, 34), chest=(66, 56, 10), head=(4, 4, 6), handR=(.0, .1, .95), elbowR=(1, .1, 0), openR=(52,), handL=(.62, -.30, -.44), elbowL=(1, .3, -.6), jaw=(30,)) | spot(1)),
            (.5667, at_(.60, .44, .06, lean=(64, 40), chest=(88, 74, 12), head=(8, 6, 8), handR=(-.40, -.36, .66), openR=(40,)) | spot(0)),
            (.68, at_(.46, .36, .06, lean=(62, 34), chest=(94, 62, 8), head=(10, 0, 4), handR=(-.24, -.62, .56), openR=(10,), handL=(.30, -.72, .30), spotL=(.40, GROUND, .86, 1), jaw=(8,))),
            (.78, at_(.46, .30, .05, lean=(58, 26), chest=(90, 48, 6), head=(6, -4, 0), spotL=(.40, GROUND, .86, 1))), (.92, at_(.72, .02, 0, lean=(26, 0), chest=(50, 6), head=(4, -10, -4), handR=(.36, -.56, .40), handL=(.38, -.58, .42), spotL=(.40, .30, .80, 0), jaw=(0,))), (1.02, at_(.79, -.06, lean=(24, 0), chest=(46, 0), head=(6, -8, -3))), (34 / 30, {})]
    return act(s, keys, [('R', .04, .20, .10, -.30, .10), ('L', .40, .54, .02, .52, .12), ('R', .44, .62, .04, .10, .10), ('L', .78, .94, 0, 0, .14), ('R', .82, 1.0, 0, 0, .12)], hits=[h], by='Cast.R', shake=[('chest', (2.4, 0, 2.4), 12, .24, .42), ('head', (3, 0, 3), 12, .24, .42)])


def burst(s):
    """Claws dug into the ground, it swells and shakes as if it held something down; then it is shot up, folded like a spring with its back to the sky, and comes down on all fours."""
    h = 17 / 30; dig = lambda q=1, o=.36: {'spot' + t: (o, GROUND, .52, q) for t in 'LR'}
    both = lambda **q: {k + t: v for k, v in q.items() for t in 'LR'}
    shot = pinned(at_(1.4, 0, 0, lean=(76, 0), chest=(104, 0), head=(64, 0), jaw=(34,)) | both(hand=(.16, -.70, .10), elbow=(1, .2, .3), open=(40,), foot=(-.04, .62, .06), toe=(64, 0)), 'Chest', (0, .76, -.09), BACK)
    keys = [(.10, at_(.62, .04, lean=(40, 0), chest=(70, 0), head=(-4, 0, 0)) | both(hand=(.2, -.7, .4), elbow=(1, .5, -.2)) | dig()), (.22, at_(.50, -.02, lean=(54, 0), chest=(86, 0), head=(-18, 0, 0), jaw=(4,)) | dig()), (.34, at_(.60, -.06, lean=(62, 0), chest=(70, 0), head=(-10, 0, 14), jaw=(20,)) | dig()), (.45, at_(.40, -.02, lean=(58, 0), chest=(100, 0), head=(60, 0, 0), jaw=(0,)) | dig()), (.4667, at_(.42, -.02, lean=(56, 0), chest=(100, 0), head=(58, 0, 0)) | dig() | both(foot=(0, 0, 0), toe=(0, 0))),
            (h, shot | both(spot=(.36, GROUND + .8, .5, 0))), (.6333, shot | dict(hips=tuple(np.array(shot['hips']) + [0, .10, .02])) | at_(lean=(80, 0), chest=(112, 0), head=(78, 0))),
            (.76, at_(.92, .06, lean=(52, 0), chest=(74, 0), head=(16, 0), jaw=(14,)) | both(hand=(.34, -.52, .62), open=(34,), foot=(.02, .24, 0), toe=(10, 0))), (26 / 30, at_(.52, .04, lean=(50, 0), chest=(86, 0), head=(14, 0)) | dig(1, .42) | both(foot=(.05, 0, 0), toe=(0, 0), open=(30,))),
            (.95, at_(.42, .02, lean=(54, 0), chest=(94, 0), head=(-6, 0, 10), jaw=(4,)) | dig(1, .42) | both(foot=(.05, 0, 0))), (1.06, at_(.72, -.08, lean=(28, 0), chest=(56, 0), head=(0, 0, 8)) | dig(0, .42) | both(foot=(.03, .03, 0), hand=(.40, -.62, .42))), (1.2, {})]
    fn, n, loop, more = act(s, keys, hits=[h], by='Back', shake=[('chest', (3, 0, 3.4), 11, .12, .47), ('hips', (.012, .010, 0), 13, .20, .47)]); return fn, n, loop, dict(more, air=[.5, .833])


GONE = .40


def blink(s):
    """It ducks away: the trunk drops between the bent legs, both palms on the ground, the head goes under, and it coils up from there without a step; at GONE it is smallest. It stands there again on all fours, only the eyes above the hands, and the head comes up last."""
    g = GONE; both = lambda **q: {k + t: v for k, v in q.items() for t in 'LR'}; ball = at_(.46, -.08, lean=(46, 14), chest=(112, 26, 6), head=(158, 30, 8), jaw=(0,)) | both(hand=(.02, -.46, .26), elbow=(.25, -1, -.2), open=(-20,), spot=(.4, .3, .6, 0))
    down = lambda z: both(spot=(.28, GROUND, z, 1), hand=(.2, -.7, .4), elbow=(1, .4, -.4), open=(24,))
    out = at_(.46, .06, lean=(56, 0), chest=(92, 0), head=(38, 0, 0)) | both(spot=(.42, GROUND, .82, 1), hand=(.3, -.7, .5), elbow=(1, .4, -.4), open=(34,))
    return act(s, [(.10, at_(.52, .02, lean=(44, 4), chest=(84, 6), head=(74, 6), jaw=(0,)) | down(.62)), (.24, at_(.44, -.03, lean=(50, 8), chest=(104, 14, 3), head=(126, 16, 4)) | down(.46)), (g, ball), (g + .06, ball), (g + .15, out), (g + .33, out | at_(head=(36, 0, 0))), (g + .37, out | at_(.50, .05, head=(-16, 0, 16), jaw=(18,))), (g + .52, out | at_(.50, .05, head=(-16, 0, 18), jaw=(18,))), (g + .62, at_(.76, -.06, lean=(26, 0), chest=(52, 0), head=(4, 0, 4), jaw=(0,), **both(spot=(.42, .3, .7, 0)))), (34 / 30, {})],
               [('L', .22, g - .04, -.10, .02, .025, 12), ('R', .26, g, -.10, -.02, .025, -12), ('L', g + .04, g + .16, .04, 0, .10, 0), ('R', g + .05, g + .18, .04, 0, .10, 0), ('L', g + .52, g + .62, 0, 0, .05), ('R', g + .56, g + .68, 0, 0, .05)])


def feeding(s):
    """Both hands hold the prey down. The teeth go in, three tugs with the whole back and a rip to the side; then it stares about with full cheeks, afraid that somebody takes it away."""
    pin = {'spot' + t: (o, GROUND + .03, z, 1) for t, o, z in (('L', .14, .70), ('R', .20, .62))}; low = pin | {'elbowL': (1, .5, -.2), 'elbowR': (1, .5, -.2), 'handL': (.2, -.7, .4), 'handR': (.2, -.7, .4)}
    bite = at_(.52, .08, lean=(54, 0), chest=(100, 4), head=(66, 0, 0), jaw=(0,)); tug = lambda y, r_: at_(.62, -.12, .04 * y / 20, lean=(48, y * .3), chest=(84, y, r_ * .4), head=(40, y * 1.2, r_), jaw=(2,)); look = lambda y, r_=0: at_(.58, -.06, lean=(46, 0), chest=(78, y * .25), head=(4, y, r_))
    return act(s, [(0, low | bite), (.16, tug(8, 6)), (.26, bite), (.44, tug(-12, -10)), (.52, bite | at_(chest=(98, -6))), (.80, tug(-14, -8) | at_(head=(44, -16, -12))), (.88, at_(.74, -.24, .10, lean=(30, 20), chest=(54, 44, 8), head=(-6, 62, 22), jaw=(6,)) | dict(spotL=pin['spotL'], spotR=(.24, .20, .50, 1))), (1.10, at_(.72, -.22, .08, lean=(32, 16), chest=(56, 36, 6), head=(-14, 50, 10), jaw=(16,)) | pin),
                       (1.22, look(18) | pin), (1.70, look(16)), (1.77, look(-46, -6)), (2.40, look(-48, -8)), (2.48, look(40, 10)), (2.86, look(42, 10)), (2.96, at_(.56, .0, lean=(50, 0), chest=(86, 0), head=(26, 0, 0), jaw=(10,))), (3.10, at_(.54, .04, chest=(92, 2), head=(46, 0, 0), jaw=(26,))), (3.7, low | bite)],
               loop=True, shake=[('jaw', (7,), 5, 1.25, 2.45), ('head', (2.5, 0, 0), 5, 1.25, 2.45)])


def brooding(s):
    """Crouches over the fire between its claws, hunched and shaking with greed; the hands never leave the breast."""
    q = at_(.62, -.06, lean=(34, 0), chest=(72, 0), head=(10, 0, 6), jaw=(16,), handL=(.0, -.52, .34), handR=(.02, -.62, .24), elbowL=(1, .2, -.6), elbowR=(1, .2, -.6), openL=(26,), openR=(30,), wristL=(0, 0, 40), wristR=(0, 0, 40), footL=(.06, 0, .06), footR=(.06, 0, -.10))
    return act(s, [(0, q), (.62, q), (.70, q | at_(.56, -.02, chest=(80, 6), head=(18, 8, -10), jaw=(24,))), (1.24, q | at_(.56, -.02, chest=(80, 6), head=(18, 8, -10), jaw=(22,))), (1.32, q), (2.0, q)], loop=True, waves=[('chest', (1.3, 0, 1.1), 22, 0), ('handL', (.012, .008, 0), 24, 0), ('handR', (.010, .012, 0), 25, .3), ('head', (1.2, 0, 1), 21, .2)])


def leaping(s):
    """Down on its hands first, then shot off flat like a frog, arms laid back; it lands on all fours."""
    both = lambda **q: {k + t: v for k, v in q.items() for t in 'LR'}; plant = lambda o, z, q=1: both(spot=(o, GROUND, z, q))
    keys = [(.12, at_(.52, -.02, lean=(48, 0), chest=(80, 0), head=(0, 0, 0)) | plant(.34, .66) | both(hand=(.3, -.7, .4), elbow=(1, .5, -.3), toe=(0, 0), foot=(0, 0, 0))), (.2333, at_(.42, -.10, lean=(56, 0), chest=(88, 0), head=(-8, 0, 0), jaw=(0,)) | plant(.34, .66) | both(foot=(0, 0, 0), toe=(16, 0))), (.30, at_(.92, .22, lean=(52, 0), chest=(58, 0), head=(-6, 0), jaw=(16,)) | both(spot=(.34, .4, .4, 0), hand=(.40, -.50, -.50), elbow=(1, .4, -.6), foot=(0, .10, -.20), toe=(56, 0))),
            (.42, at_(1.14, .16, lean=(80, 0), chest=(76, 0), head=(-2, 0), jaw=(22,)) | both(hand=(.42, -.24, -.80), foot=(.06, .44, -.40), toe=(80, 0))), (.52, at_(.90, .06, lean=(56, 0), chest=(86, 0), head=(6, 0)) | both(hand=(.24, -.56, .74), foot=(.02, .22, .10), toe=(6, 0), spot=(.36, .3, .9, 0))), (17 / 30, at_(.70, .02, lean=(52, 0), chest=(92, 0), head=(10, 0)) | plant(.38, .84) | both(foot=(.02, 0, .06), toe=(0, 0))),
            (.66, at_(.44, .06, lean=(56, 0), chest=(98, 0), head=(-4, 0), jaw=(2,)) | plant(.38, .84) | both(foot=(.02, 0, .06))), (.78, at_(.60, -.02, lean=(40, 0), chest=(74, 0), head=(-4, 0)) | plant(.38, .84, 0) | both(hand=(.40, -.64, .46), foot=(.02, 0, .06))), (.90, at_(.80, -.08, chest=(46, 0), head=(4, -12, 0)) | both(foot=(0, .03, .02))), (31 / 30, both(foot=(0, 0, 0)))]
    fn, n, loop, more = act(s, keys); return fn, n, loop, dict(more, air=[.3, .533])


def stung(s):
    """Thrown off its feet onto the heels and one hand, all limbs drawn in; a hiss, and it is back in a crouch."""
    return act(s, [(.0667, at_(.66, -.34, -.10, lean=(-14, -30, -6), chest=(-8, -56, -16), head=(-26, -30, -20), jaw=(36,), handL=(.0, -.44, .40), elbowL=(1, .1, -.5), handR=(.50, -.62, -.30), elbowR=(1, .2, -.6), openL=(-20,), openR=(20,))), (.1667, at_(.44, -.46, -.12, lean=(-4, -36, -6), chest=(26, -62, -16), head=(-4, -30, -20), jaw=(30,), handL=(-.04, -.50, .34), handR=(.5, -.7, -.3), spotR=(.52, GROUND, -.86, 1))),
                   (.26, at_(.40, -.40, -.10, lean=(16, -30, -4), chest=(54, -52, -10), head=(6, -18, -12), jaw=(10,), spotR=(.52, GROUND, -.86, 1), handL=(.04, -.56, .38))), (.40, at_(.58, -.16, -.02, lean=(38, -6), chest=(76, -10), head=(-4, 6, 8), jaw=(28,), handL=(.34, -.62, .52), handR=(.40, -.60, .44), spotR=(.52, .3, -.4, 0))), (.50, at_(.70, -.10, lean=(30, 0), chest=(60, 0), head=(0, 4, 4), jaw=(6,))), (.6, {})],
               [('L', 0, .13, .04, -.26, .20), ('R', .02, .16, .06, -.38, .16), ('L', .30, .42, 0, 0, .10), ('R', .34, .48, 0, 0, .10)])


both_ = lambda **q: {k + t: v for k, v in q.items() for t in 'LR'}
DEAD = at_(.14, -.62, 0, lean=(-82, 10, 6), chest=(-70, 16, 10), head=(-50, 44, 18), jaw=(22,), handL=(.84, -.22, .40), elbowL=(.2, 1, -.4), handR=(.70, -.22, -.58), elbowR=(.2, 1, .4), openL=(-10,), openR=(-6,), footL=(.10, .10, .10), footR=(.22, .06, -.06), toeL=(-14, 20), toeR=(-10, 40), kneeL=(.5, 1, .3), kneeR=(1, .7, .2))


def dying(s):
    """Knocked over backwards with a spin, it hits the ground with its shoulders, the legs beat the air and draw in like those of a beetle; one last twitch, then they fall apart."""
    kick = lambda a, b: dict(footL=(.04, .62 + a, .16 + b), footR=(.06, .58 - a, .12 - b), toeL=(-50, 0), toeR=(-50, 0), kneeL=(.4, 1, .4), kneeR=(.4, 1, .4)); lie = lambda h=.14, **q: at_(h, -.62, 0, **q)
    keys = [(.0667, at_(.80, -.16, -.04, lean=(-10, -30), chest=(-10, -60, -14), head=(-34, -40, -20), jaw=(40,), handL=(.30, -.46, .50), handR=(.56, -.50, -.20), elbowL=(1, .1, -.5), elbowR=(1, .1, -.5), openL=(20,), openR=(20,), footL=(0, 0, 0), footR=(0, 0, 0), toeL=(0, 0), toeR=(0, 0), kneeL=(.85, 0, 1), kneeR=(.85, 0, 1))),
            (.20, at_(.86, -.42, -.02, lean=(-52, -20), chest=(-46, -40, -10), head=(-20, -20, -10), handL=(.62, -.10, .30), handR=(.70, -.10, .0), footL=(.02, .40, .26), footR=(.06, .24, .20), toeL=(-30, 0), toeR=(-24, 0))), (.3333, lie(.16, lean=(-88, -6), chest=(-84, -14, -4), head=(-62, -10, 0), jaw=(20,), handL=(.80, .10, .10), handR=(.84, .05, .0)) | kick(.10, .04)), (.40, lie(.22, lean=(-84, -4), chest=(-76, -10, 0), head=(-46, 0, 0))), (.4667, lie(.14, lean=(-88, 0), chest=(-82, -6, 0), head=(-64, 0, 0))),
            (.56, kick(-.16, .10) | dict(handL=(.30, .40, .40), handR=(.60, .30, .20))), (.66, kick(.18, -.12)), (.76, kick(-.14, .08) | dict(handL=(.40, .30, .30), handR=(.24, .40, .44))), (.88, kick(.08, 0)), (1.05, lie(.16, lean=(-78, 2), chest=(-56, 4, 0), head=(-24, 8, 4), jaw=(8,), handL=(.02, .22, .44), handR=(.04, .24, .40), openL=(-34,), openR=(-34,), footL=(-.04, .40, -.02), footR=(-.02, .38, -.08), toeL=(-50, 0), toeR=(-50, 0), kneeL=(.4, 1, .4), kneeR=(.4, 1, .4))),
            (1.30, lie(.15, lean=(-79, 4), chest=(-58, 6, 2), head=(-28, 12, 6), footL=(-.04, .38, -.02), footR=(-.02, .36, -.08), handL=(.04, .20, .42), handR=(.08, .20, .38), kneeR=(.4, 1, .4))), (1.36, dict(footL=(.0, .50, .10), footR=(-.02, .36, -.08), toeL=(-56, 0), handR=(.20, .30, .36))), (1.46, dict(footL=(-.02, .38, 0))), (1.62, dict(DEAD, footL=(-.02, .36, 0), toeL=(-40, 0), kneeL=(.4, 1, .4), handL=(.10, .20, .38))), (1.86, DEAD), (2.0, DEAD)]
    return act(s, keys, floor=lambda t: smooth((t - .20) / .13), end=2.)


def springing(s):
    """Lies, then all of a sudden the legs draw in, it rocks back and flips onto its feet; it stays down there and glares before it straightens."""
    ball = at_(.20, -.62, lean=(-96, 4), chest=(-60, 4), head=(-10, 0, 0), jaw=(6,), handL=(.20, -.30, .50), handR=(.20, -.30, .50), openL=(0,), openR=(0,), footL=(.0, .74, -.36), footR=(.02, .70, -.40), toeL=(-70, 0), toeR=(-70, 0), kneeL=(.4, .5, -1), kneeR=(.4, .5, -1))
    keys = [(0, DEAD), (.30, DEAD), (.34, DEAD | at_(head=(-30, 0, 0))), (.44, ball), (.54, ball), (.64, at_(.34, -.44, lean=(-40, 0), chest=(0, 0), head=(6, 0), handL=(.40, -.40, .60), handR=(.40, -.40, .60), footL=(.02, .16, .0), footR=(.02, .14, -.04), toeL=(-20, 0), toeR=(-20, 0), kneeL=(.6, 1, .5), kneeR=(.6, 1, .5))),
            (.7333, at_(.52, -.04, lean=(30, 0), chest=(70, 0), head=(14, 0), jaw=(20,), footL=(.02, 0, 0), footR=(.02, 0, 0), toeL=(0, 0), toeR=(0, 0), kneeL=(.85, 0, 1), kneeR=(.85, 0, 1)) | both_(spot=(.42, .3, .8, 0))), (.82, at_(.42, .02, lean=(54, 0), chest=(94, 0), head=(-2, 0, 0)) | both_(spot=(.42, GROUND, .84, 1), hand=(.4, -.6, .4), elbow=(1, .4, -.4), open=(34,))), (.90, at_(.44, .02, lean=(52, 0), chest=(90, 0), head=(-10, 0, 14), jaw=(16,)) | both_(spot=(.42, GROUND, .84, 1))), (1.22, at_(.45, .02, lean=(52, 0), chest=(90, 0), head=(-10, 0, 16), jaw=(12,)) | both_(spot=(.42, GROUND, .84, 1))),
            (1.34, at_(.76, -.10, lean=(26, 0), chest=(52, 0), head=(4, -14, 0), jaw=(0,)) | both_(spot=(.42, .3, .7, 0), foot=(.02, 0, 0))), (46 / 30, both_(foot=(0, 0, 0)))]
    return act(s, keys, floor=lambda t: 1 - smooth((t - .60) / .13))


CLAWS = max(np.linalg.norm(np.array(v) - at['Hand' + b[-2:]]) for q in m.parts['Fingers'] for v, w in zip(q['v'], q['w']) for b in w if b.startswith('Fingers'))
R.least = lambda t, H: R.flat + CLAWS * .94 * max(0., H[1, 1])   # a hand that hangs down keeps its claws out of the ground


table = dict(Standing=waiting(s), Eating=feeding(s), Walking=creeping(s), Running=bounding(s), Leaping=leaping(s), Striking=hurling(s), Casting=brooding(s), Hurt=stung(s), Falling=dying(s), Rising=springing(s), Burst=burst(s), Blink=blink(s))

# root of the tail (lift, to the side) and how far it curls up, by the time of each clip; the rest of it hangs and follows late
REST = (-14, 0, 1.)
TAILS = dict(Standing=[(0, REST), (1.05, REST), (1.13, (-14, -14, .8)), (1.9, (-14, -14, .8)), (1.97, (-44, 10, 1.4)), (2.7, (-40, 10, 1.3)), (2.88, (-6, 0, .3)), (3.3, (-6, 0, .3)), (3.36, (-6, 26, .4)), (3.46, (-6, -4, .3)), (3.95, (-6, 0, .3)), (4.1, REST)],
             Eating=[(0, (-40, 0, .7)), (.8, (-40, 6, .7)), (.9, (-10, -34, 1.2)), (1.2, (-24, 0, .8)), (1.75, (-24, 0, .8)), (1.82, (-20, 22, 1.1)), (2.4, (-20, 18, 1.)), (2.5, (-24, -18, .8)), (3.0, (-40, 0, .7))],
             Walking=[(.0, (-34, 0, .5)), (.14, (-20, 12, .8)), (.44, (-16, -12, 1.)), (.70, (-60, 8, .3)), (.88, (-64, 0, -.1))], Running=[(.04, (-20, 0, .9)), (.20, (-60, 6, -.1)), (.36, (-84, 0, .3)), (.50, (-20, 0, .9)), (.66, (-60, -6, -.2)), (.86, (-84, 0, .3))],
             Casting=[(0, (-46, 0, 1.4)), (.66, (-46, 0, 1.4)), (.74, (-56, 0, 1.6)), (1.28, (-56, 0, 1.6))], Leaping=[(0, REST), (.2, (-50, 0, 1.4)), (.36, (-60, 0, -.1)), (.55, (-70, 0, .2)), (.68, (-46, 0, 1.2)), (1.03, REST)],
             Striking=[(0, REST), (.26, (-40, 40, 1.4)), (.42, (-44, 46, 1.6)), (.52, (-40, -46, -.1)), (.70, (-50, -20, .6)), (.95, REST), (1.13, REST)], Hurt=[(0, REST), (.08, (24, 20, -.3)), (.26, (30, 10, .4)), (.44, (-40, 0, 1.2)), (.6, REST)],
             Burst=[(0, REST), (.22, (-50, 0, 1.5)), (.46, (-60, 0, 1.7)), (.57, (-84, 0, -.1)), (.72, (-70, 0, .1)), (.90, (-50, 0, 1.2)), (1.2, REST)], Blink=[(0, REST), (.12, (-6, 10, .5)), (.38, (4, 40, 1.6)), (.47, (4, 40, 1.6)), (.58, (-60, 0, .2)), (.76, (-50, 0, 1.4)), (1.13, REST)],
             Falling=[(0, REST), (.1, (-20, 20, .2)), (.26, (-104, 0, -.1)), (.36, (-112, 0, -.2)), (.6, (-108, 20, -.2)), (.8, (-108, -16, -.1)), (1.1, (-118, -4, -.1)), (1.36, (-118, 6, -.1)), (1.42, (-118, 26, -.1)), (1.8, (-104, 14, 0)), (2., (-100, 14, 0))], Rising=[(0, (-100, 14, 0)), (.34, (-100, 14, 0)), (.44, (-112, 0, -.2)), (.54, (-124, 0, -.2)), (.62, (-124, 0, -.2)), (.72, (-40, 0, .8)), (.84, (-50, 0, 1.4)), (1.2, (-50, 0, 1.4)), (1.36, REST), (1.53, REST)])


def tail(p, name, t, T):
    for side in 'LR':  # a hand that carries lies flat, the claws point ahead
        _, up, _, share = p.q['spot' + side]; p.q['wrist' + side] = p.q['wrist' + side] + np.array([-78, 0, 0]) * share * (1 - smooth((up - .10) / .3))
    lift, way, curl = ring_of(t / T, *[(a / (1 if name in ('Walking', 'Running') else T), v) for a, v in TAILS[name]]) if table[name][2] else motion.KK(t, *TAILS[name])
    p.turns['Tail'] = (lift, way * .6, 0)
    for k, a, b in (('2', 20, .5), ('3', 34, .6), ('4', 30, .6)): p.turns['Tail' + k] = (a * curl, way * b, 0)


hangs = [Hang('Tail2', TAIL[2], stiff=130, weight=.1, drag=9, wind=.15, most=40), Hang('Tail3', TAIL[3], stiff=100, weight=.1, drag=8, wind=.15, most=45), Hang('Tail4', TAIL[4], stiff=80, weight=.1, drag=7, wind=.15, most=50)]
L, Rr = (at['Hand' + q] + R.palm[q[1]] for q in ('.L', '.R'))
two.build(HERE, 'imp', m, s, table, {'Cast.L': ('Hand.L', L), 'Cast.R': ('Hand.R', Rr), 'Mouth': ('Head', (0, .963, .104)), 'Back': ('Chest', (0, .76, -.09)), 'HeadTop': ('Head', (0, 1.16, 0))},
          dict(height=.85, shoulder=.66, radius=.22, mass=12), hangs=hangs, held=('Tail',), also=tail)
