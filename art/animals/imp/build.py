"""Imp: a lean burnt trickster from the lava vents. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Squats on its toes with the knees out, back-swept horns on a long flat skull, knotted spine, long clawed arms, whip of a tail; hands, feet and tail black with soot."""
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import two
import upright
from motion import K, bump, smooth
from shape import Model, color, mix, ring
from two import Gait, Hang, Rig, Style, act
from upright import rod

SKIN, PALE, DEEP, BURNT = color(126, 73, 53), color(164, 108, 80), color(78, 45, 37), color(98, 63, 50)
SOOT, ASH, HORN, TIP = color(60, 49, 45), color(80, 59, 51), color(74, 62, 54), color(132, 114, 94)
EYE, PIT, TOOTH, CLAW = color(172, 122, 44), color(28, 20, 18), color(158, 138, 102), color(40, 34, 32)

J = two.fingers(two.toes(upright.joints(tall=1.06, legs=.95, arms=1.2, wide=1.2, head=1.15), .066, .014), (.020, -.050))
J['Jaw'] = 'Head', np.array([0, .957, .022])
TAIL = [(0, .520, -.040), (0, .500, -.150), (0, .478, -.265), (0, .460, -.380), (0, .448, -.500)]
for i in range(4): J['Tail' + '234'[i - 1] * (i > 0)] = ('Tail' + '23'[i - 2] * (i > 1) if i else 'Hips'), np.array(TAIL[i])
at = {k: np.array(x, float) for k, (_, x) in J.items()}
R = Rig(J, tip=.112, heel=.034, palm=1.12); R.lips = np.array([0, .044, .095])
m = Model(31)


def skin(deep=()):
    def paint(c, n, i):
        t = math.sin(c[0] * 41 + c[1] * 29 + 1.7) + math.sin(c[1] * 47 - c[2] * 37)
        return (DEEP if i in deep or n[1] < -.55 else PALE if n[1] > .45 or t > 1.35 else SKIN), 1
    return paint


def sooty(c, i, a, b):
    """From skin at ring a to black at ring b, in broken patches."""
    q = (i - a) / (b - a) + .30 * math.sin(c[0] * 170 + c[1] * 130 + c[2] * 150); return SKIN * .95 if q < .12 else BURNT if q < .50 else ASH if q < .95 else SOOT


# --- trunk: narrow pelvis, drawn-in belly, deep ribs
TRUNK = [((-.034, .466), (.028, .462), .036), ((-.054, .505), (.044, .498), .064), ((-.050, .560), (.042, .550), .060), ((-.042, .618), (.036, .606), .049), ((-.054, .668), (.064, .648), .070), ((-.066, .706), (.077, .684), .080), ((-.074, .752), (.080, .732), .090), ((-.078, .806), (.068, .784), .096), ((-.066, .850), (.044, .828), .082), ((-.042, .880), (.022, .862), .044)]
W = [{'Hips': 1}, {'Hips': 1}, {'Hips': .55, 'Spine': .45}, {'Spine': 1}, {'Spine': .5, 'Chest': .5}, {'Spine': .15, 'Chest': .85}, {'Chest': 1}, {'Chest': 1}, {'Chest': 1}, {'Chest': .75, 'Neck': .25}]


def hide(c, n, i):
    if n[2] < -.45 or n[1] > .5: return (PALE if i % 2 else PALE * .88), 1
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

m.shell('Neck', rod([(0, .846, -.020), (0, .892, -.010), (0, .938, .000), (0, .975, .006)], [(.040, .040), (.029, .028), (.030, .028), (.034, .032)], 6), [{'Chest': .7, 'Neck': .3}, {'Neck': 1}, {'Head': 1}, {'Head': 1}], skin(deep=(1,)), rough=.0015)

# --- head: half rings from the face to the back, from the mouth to the crown
H0 = np.array([0, .911, 0])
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
    if z > .045 and i == 3 and .010 < x < .050: return PIT * 1.4, 0
    if z > .045 and (i == 2 and .010 < x < .040 or i == 4 and x < .054): return DEEP * .7, 1
    return (PALE * 1.04 if n[1] > .4 else PALE if i == 1 and z > .04 and x > .025 else DEEP if z < -.02 and y < .09 else SKIN * 1.06), 1


m.shell('Face', [H0 + np.array(q + [(-x, y, z) for x, y, z in q[-2:0:-1]]) for q in HEAD], {'Head': 1}, face, rough=.0010, hold=(0, 3, 4), caps=(-.004, .003))
m.shell('Nose', [H0 + np.array([(0, y1, z1), (w, y0, z0), (w * .7, y2, z2), (-w * .7, y2, z2), (-w, y0, z0)]) for y1, z1, w, y0, z0, y2, z2 in ((.112, .099, .007, .108, .088, .104, .080), (.098, .110, .009, .092, .094, .088, .082), (.082, .117, .014, .076, .098, .070, .086), (.070, .110, .010, .067, .099, .065, .090))], {'Head': 1}, lambda c, n, i: (PIT * 1.6 if n[1] < -.5 else PALE if n[1] > .4 else SKIN, 1), rough=.0006, caps=(0, .001))
for k in (1, -1):
    mid = H0 + [k * .0345, .1005, .0640]; u = np.array([k * .82, .16, -.48]); u /= np.linalg.norm(u); v = np.array([0, 1, 0.]); w = np.cross(u, v) * k
    m.shell('Eyes', [np.array([mid + u * a * q + v * b * q + w * d for a, b in ((-.011, -.0016), (-.003, .0040), (.008, .0050), (.011, .001), (.003, -.0046))]) for q, d in ((1, -.004), (.9, .0030), (.42, .0052))], {'Head': 1}, lambda c, n, i: (PIT if i > 1 or n[2] > .74 else EYE, 0), caps=(0, .0003))
JAW = [[(0, .000, .088), (.009, .001, .085), (.016, .006, .067), (.019, .012, .044), (.022, .020, .024), (0, .018, .012)], [(0, .018, .104), (.014, .019, .098), (.026, .022, .076), (.031, .026, .048), (.034, .030, .022), (0, .030, .002)], [(0, .057, .099), (.015, .056, .094), (.026, .051, .080), (.033, .044, .056), (.035, .043, .026), (0, .048, -.004)]]
m.shell('Jaw', [H0 + np.array(q + [(-x, y, z) for x, y, z in q[-2:0:-1]]) for q in JAW], {'Jaw': 1}, lambda c, n, i: (PIT * 1.5 if n[1] > .8 else DEEP if n[1] < -.4 or c[2] < .04 else SKIN, 1), rough=.0006)
for k, y0, y1, x in ((1, .044, .068, .0205), (-1, .044, .064, .0190)): m.shell('Teeth', [H0 + np.array([(k * (x - .0035), y0, .0905), (k * (x + .0035), y0, .0880), (k * x, y0, .0830)]), H0 + np.array([(k * (x + .001), y1, .0945)])], {'Jaw': 1}, lambda c, n, i: (TOOTH, 0))
for k in (1, -1):
    e = lambda x, y, z: H0 + np.array([k * x, y, z])
    m.shell('Horns', rod([e(.030, .134, .036), e(.041, .160, .022), e(.052, .180, -.014), e(.059, .187, -.060), e(.060, .182, -.104 if k > 0 else -.092)], [(.015, .012), (.0145, .0125), (.012, .010), (.0085, .0075), (.0015, .0015)], 5), {'Head': 1}, lambda c, n, i: (TIP if i == 3 else HORN * (1.25 if n[1] > .4 else 1) if i % 2 else ASH * .9, 0), rough=.0007)
    rows = []
    for o, y, z, h, cup in ((0, 0, .012, .013, .005), (.020, .004, -.010, .020, .008), (.036, .012, -.034, .013, .005)): c = e(.047 + o, .094 + y, -.006 + z); rows.append([c + [0, h, -.003], c + [k * .003, 0, -.001], c + [0, -h, .003], c + [-k * .003, 0, -cup - .004]])
    m.shell('Ears', rows + [[e(.099, .118, -.066)]], {'Head': 1}, lambda c, n, i: (DEEP if n[2] > .1 else SKIN, 1), rough=.0008)

# --- limbs
for s, k in (('.L', 1), ('.R', -1)):
    a, b, c = (at[q + s] for q in ('UpperArm', 'Forearm', 'Hand')); e = lambda p, x, y, z: p + np.array([k * x, y, z]); t = lambda p, q, f, x=0, z=0: p + (q - p) * f + np.array([k * x, 0, z]); U, F, H = 'UpperArm' + s, 'Forearm' + s, 'Hand' + s
    m.shell('Arms', rod([e(a, -.050, -.004, -.004), e(a, -.006, .008, 0), t(a, b, .22, .004), t(a, b, .55, .001, .002), t(a, b, .88), t(a, b, 1.0, .001, -.004), t(b, c, .22, .003), t(b, c, .60, .001), t(b, c, .94), e(c, 0, -.012, 0)],
        [(.030, .028), (.034, .031), (.029, .025), (.023, .019), (.016, .015), (.0195, .018), (.023, .019), (.0165, .015), (.013, .0125), (.012, .016)], 6),
        [{'Chest': 1}, {'Chest': .35, U: .65}, {U: 1}, {U: 1}, mix(U, F, .2), mix(U, F, .5), {F: 1}, {F: 1}, mix(F, H, .3), {H: 1}], lambda c, n, i: (sooty(c, i, 5, 7) if i > 4 else PALE if i < 2 or n[1] > .4 or (i == 2 and n[2] < .2) else DEEP if n[1] < -.5 else SKIN, 1), rough=.0014)
    p = c + R.palm['LR'[k < 0]]; o = lambda out, up, z: p + np.array([k * out, up, z]); black = lambda c, n, i: (SOOT * (1.35 if n[1] > .3 or i == 0 else 1), 1)
    m.shell('Hands', rod([o(-.012, .056, 0), o(-.006, .034, .001), o(.006, .010, .001), o(.008, .002, .001)], [(.016, .012), (.025, .013), (.028, .010), (.025, .008)], 6), {H: 1}, black, rough=.001)
    for z, long in ((.021, .92), (.000, 1.), (-.021, .88)):
        path = [o(.008, .012, z), o(.017, .012 - .034 * long, z * 1.35), o(.011, .012 - .066 * long, z * 1.6), o(-.008, .012 - .094 * long, z * 1.65)]
        m.shell('Fingers', rod(path, [(.0085, .0085), .0085, .0070, .0010], 4), {'Fingers' + s: 1}, lambda c, n, i: (CLAW if i == 2 else SOOT * (1.3 if i == 0 else 1), i != 2), rough=.0005)
    m.shell('Thumbs', rod([o(-.012, .036, .014), o(-.014, .018, .034), o(-.018, -.004, .042), o(-.026, -.024, .040)], [.0090, .0088, .0066, .0010], 4), {H: 1}, lambda c, n, i: (CLAW if i == 2 else SOOT * 1.15, i != 2), rough=.0005)

    a, b, c = (at[q + s] for q in ('Thigh', 'Shin', 'Foot')); T, S, Fo, To = 'Thigh' + s, 'Shin' + s, 'Foot' + s, 'Toes' + s
    m.shell('Legs', rod([e(a, -.022, .016, -.004), e(a, -.004, -.026, 0), t(a, b, .36, .006, .002), t(a, b, .66, .003, .003), t(a, b, .90, 0, .002), t(a, b, 1.02, 0, .006), t(b, c, .26, .002, -.008), t(b, c, .58, 0, -.005), t(b, c, .92), e(c, 0, -.018, .004)],
        [(.044, .036), (.047, .041), (.040, .034), (.031, .026), (.023, .021), (.025, .023), (.026, .021), (.018, .016), (.0135, .013), (.019, .015)], 6),
        [{'Hips': 1}, {'Hips': .4, T: .6}, {T: 1}, {T: 1}, mix(T, S, .25), mix(T, S, .6), {S: 1}, {S: 1}, mix(S, Fo, .3), {Fo: 1}], lambda c, n, i: (sooty(c, i, 5, 7) if i > 4 else PALE if n[1] > .2 or i in (1, 4) and n[2] > .3 else DEEP if n[2] < -.6 else SKIN, 1), rough=.0014)
    turn = math.radians(21) * k; ahead, out = np.array([math.sin(turn), 0, math.cos(turn)]), np.array([math.cos(turn), 0, -math.sin(turn)]) * k; g = lambda x, y, z: c * [1, 0, 1] + out * x + ahead * z + [0, y, 0]
    sect = lambda z, w, h, x=0.: np.array([g(x - w, 0, z), g(x - w * 1.05, h * .45, z), g(x - w * .5, h, z), g(x + w * .45, h * .92, z), g(x + w * 1.05, h * .38, z), g(x + w, 0, z)])
    m.shell('Feet', [sect(-.034, .012, .030), sect(-.018, .018, .052), sect(.014, .020, .056), sect(.062, .031, .026), sect(.074, .031, .021)], [{Fo: 1}, {Fo: 1}, {Fo: 1}, mix(Fo, To, .5), {To: 1}], lambda c, n, i: (SOOT * (1.35 if n[1] > .4 else 1), 1), rough=.0006, caps=(.004, 0))
    for x, z0, z1, w, far in ((-.022, .066, .112, .0095, -.30), (.001, .068, .116, .0095, 0), (.024, .064, .104, .0088, .34)):
        line = lambda q: x + far * (q - z0)
        m.shell('Toes', [np.array([g(line(z) - w * q, y0, z), g(line(z) - w * .75 * q, h, z), g(line(z) + w * .75 * q, h, z), g(line(z) + w * q, y0, z)]) for z, h, q, y0 in ((z0 - .008, .017, .9, .002), (z0 + (z1 - z0) * .60, .019, 1, 0), (z1 + .020, .003, .12, .001))], {To: 1}, lambda c, n, i: (CLAW if i == 1 else SOOT * 1.15, i != 1), rough=.0004)

path = [np.array(TAIL[0]) + [0, .004, .024]] + [np.array(TAIL[i]) * (1 - f) + np.array(TAIL[i + 1]) * f for i, f in ((0, .15), (0, .6), (1, .1), (1, .6), (2, .1), (2, .6), (3, .1), (3, .6), (3, 1.05))]
own = lambda i: 'Tail' + ('', '2', '3', '4')[i]
m.shell('Tail', rod(path, [.026, .021, .0165, .0145, .0125, .0110, .0098, .0088, .0078, .0016], 5), [{'Hips': 1}, {'Hips': .4, own(0): .6}, {own(0): 1}, mix(own(0), own(1), .6), {own(1): 1}, mix(own(1), own(2), .6), {own(2): 1}, mix(own(2), own(3), .6), {own(3): 1}, {own(3): 1}], lambda c, n, i: (sooty(c, i, 4, 7) if i > 3 else PALE if n[1] > .4 else DEEP if n[1] < -.4 else SKIN, 1), rough=.0010, hold=(9,))

# --- how it moves
TOE = 20
s = Style(R, low=.27, back=.08, lean=(24, 0, 0), stoop=(47, 0, 0), look=(8, 0, 0), hands=((.40, -.66, .44), (.44, -.60, .34)), elbows=((1, .35, -.8), (1, .35, -.8)), feet=((.17, .15), (.17, -.11)), toe=(12, 16), knees=((.85, 0, 1), (.85, 0, 1)),
          more=dict(openL=(14,), openR=(18,), toeL=(TOE, 12), toeR=(TOE, 16)), slow=.86, wind=.34, blow=.08, alert=1.3, breath=1.3, leap=.62,
          walk=Gait(stride=1.10, frames=14, duty=(4 / 7, 4 / 7), lift=(.20, .20), land=(-6, -6), heel=(24, 24), back=(38, 38), low=.17, bob=.035, sway=.06, twist=13, turn=12, tilt=5, lean=2, chest=3, nod=4, narrow=.8, swing=(.20, .20), rise=.10, look=-2),
          run=Gait(stride=3.30, frames=12, duty=(1 / 3, 1 / 3), off=5 / 12, lift=(.34, .34), land=(-4, -4), drop=.10, heel=(34, 34), back=(52, 52), low=.135, bob=-.06, sway=.02, twist=14, turn=14, tilt=4, lean=12, chest=10, look=-10, nod=5, narrow=.6, hands=(.46, -.40, .30), swing=(.40, .40), rise=.20, elbows=(1, .4, -.8)),
          cast=dict(openL=(34,), openR=(34,), handL=(.30, .02, .74), handR=(.30, .02, .74), elbowL=(1, -.3, -.4), elbowR=(1, -.3, -.4)))


def burst(s, w=.50, blow=.08):
    """Curls up into a ball and trembles, then springs up with arms and legs thrown out."""
    h = round((w + blow) * 30) / 30; w = h - blow; ball = dict(hips=(0, -.36, -.10), lean=(26, 0, 0), chest=(58, 0, 0), head=(74, 0, 0)); keys = [(w * .60, dict(ball)), (w, dict(ball, hips=(0, -.40, -.10))),
        (h, dict(hips=(0, .46, 0), lean=(-20, 0, 0), chest=(-46, 0, 0), head=(-26, 0, 0), jaw=(26,))), (h + .10, dict(hips=(0, .44, .02), lean=(-18, 0, 0), chest=(-42, 0, 0), jaw=(22,))), (h + .30, dict(hips=(0, -.20, 0), lean=(8, 0, 0), chest=(6, 0, 0), head=(0, 0, 0), jaw=(6,))), (h + .62, {})]
    for t, d in (('L', .04), ('R', -.04)):
        for i, q in ((0, {'hand': (.02, -.34, -.16), 'elbow': (1, -.1, .5), 'open': (-12,), 'foot': (-.10, 0, 0)}), (1, {'hand': (-.02, -.32, -.18), 'elbow': (1, -.1, .5), 'open': (-14,), 'foot': (-.10, 0, 0), 'toe': (0, 0)}),
                     (2, {'hand': (.90, .30 + d, .10), 'elbow': (.4, 0, -1), 'open': (50,), 'foot': (.46, .46 + d, .02), 'toe': (26, 0)}), (3, {'hand': (.92, .26 + d, .06), 'open': (46,), 'foot': (.44, .42 + d, 0), 'toe': (22, 0)}), (4, {'hand': (.62, -.30, .36), 'open': (20,), 'foot': (.05, 0, 0), 'toe': (0, 0)}), (5, {'foot': (0, 0, 0)})): keys[i][1].update({c + t: v for c, v in q.items()})
    return two.aloft(act(s, keys, hits=[h], by='Back', shake=[('chest', (2.2, 0, 2.2), 13, w * .35, w + .04)]), s)


GONE = .40


def blink(s):
    """Drops low, winds round to the right and draws together; at GONE it is smallest and turned away. Then it unwinds and looks about."""
    g = GONE; ball = dict(hips=(0, -.38, -.03), lean=(18, -78, 0), chest=(50, -128, -10), head=(64, -120, -8)); keys = [
        (.16, dict(hips=(.03, -.16, -.02), lean=(4, 14, 0), chest=(6, 30, 0), head=(2, 12, 0), handL=(.56, -.30, -.10), handR=(.20, -.44, .62))), (g, dict(ball)), (g + .07, dict(ball, hips=(0, -.39, -.03))),
        (g + .27, dict(hips=(0, -.06, 0), lean=(-4, 10, 0), chest=(-12, 18, 0), head=(-10, 24, 0))), (g + .42, dict(hips=(0, -.03, 0), lean=(0, 3, 0), chest=(0, 4, 0), head=(-2, 30, 3))), (g + .72, {})]
    for t in 'LR':
        for i, q in ((1, {'hand': (-.02, -.32, -.14), 'elbow': (1, -.1, .5), 'open': (-12,)}), (2, {'hand': (-.02, -.32, -.14), 'elbow': (1, -.1, .5), 'open': (-12,)}), (3, {'hand': (.60, -.34, .28), 'open': (34,)})): keys[i][1].update({c + t: v for c, v in q.items()})
    return act(s, keys, [('L', .10, g - .02, -.16, .02, .12, -40), ('R', .20, g, -.16, -.02, .10, 40), ('L', g + .08, g + .28, 0, 0, .12, 0), ('R', g + .10, g + .32, 0, 0, .10, 0)])


table = two.clips(s, two.throw(s, blow=.09)) | {'Burst': burst(s), 'Blink': blink(s)}


def tail(p, name, t, T):
    """Carried in a rising curve, the end flicks; it lashes in a blow, wraps round the ball and lies down with the body."""
    u = t / T; loop = table[name][2]; w = math.tau * (1 if name in ('Walking', 'Running') else 2) * u; lash = 0. if loop else bump(t, 0, T); down = 0.; wrap = 0.
    if name in ('Falling', 'Rising'): down = smooth((t / T - .25) / .4) if name == 'Falling' else 1 - smooth((t / T - .30) / .45); lash = 0.
    if name == 'Burst': wrap = K(t, (0, 0), (.42, 1), (.52, 1), (.60, 0), (T, 0)); lash = 0.
    if name == 'Blink': wrap = K(t, (0, 0), (.36, 1), (.48, 1), (.66, 0), (T, 0)); lash = 0.
    if name == 'Eating': p.q['spotL'] = p.q['spotL'] + [0, .15, 0, 0]; p.q['handR'] = p.q['handR'] + [.08, .24, 0]
    if name == 'Rising' and .28 < t < .35: p.floor = 0.; p.move[1] = K(t, (8 / 30, .30), (.30, .25), (10 / 30, .195), (11 / 30, .16)) - at['Hips'][1]   # the claws let go of the ground: the body comes down over three frames
    if name in ('Rising', 'Leaping'):
        for side in 'LR': p.q['open' + side] = p.q['open' + side] + (84 * bump(t, .02, 1.05) if name == 'Rising' else 52 * bump(t, .40, .85))
    size = {'Standing': 1, 'Eating': .7, 'Walking': 1.1, 'Running': .8}.get(name, .4) * (1 - down) * (1 - wrap); up = (1 - down) * (1 - wrap)
    for i, (a, b, c) in enumerate(((-14, 5, 0), (20, 9, .9), (34, 13, 1.8), (30, 17, 2.7))):
        q = np.array([a * up, 0]) + [0, b * size * (math.sin(w - c) + (math.sin(c) if loop and name not in ('Walking', 'Running') else 0) * 0)] + down * np.array([(-84, 6, -4, -2)[i], (6, 14, 20, 22)[i]]) + wrap * np.array([(-40, 0, 6, 6)[i], (40, 62, 64, 62)[i]])
        p.turns['Tail' + ('', '2', '3', '4')[i]] = (q[0] + lash * (-10 if i < 1 else 6), q[1] + lash * 26 * math.sin(math.tau * 1.5 * u - i * .8) * (i > 0), 0)
    if not loop:  # begins and ends in the first pose of Standing
        f = min(1, t / .1, (T - t) / .1)
        if name == 'Falling': f = min(1, t / .1)
        if name == 'Rising': f = min(1, (T - t) / .1)
        for i, (a, b, c) in enumerate(((-14, 5, 0), (20, 9, .9), (34, 13, 1.8), (30, 17, 2.7))): k = 'Tail' + ('', '2', '3', '4')[i]; p.turns[k] = tuple(np.array(p.turns[k]) * f + np.array([a, -b * math.sin(c), 0]) * (1 - f))


hangs = [Hang('Tail2', TAIL[2], stiff=130, weight=.1, drag=9, wind=.15, most=40), Hang('Tail3', TAIL[3], stiff=100, weight=.1, drag=8, wind=.15, most=45), Hang('Tail4', TAIL[4], stiff=80, weight=.1, drag=7, wind=.15, most=50)]
L, Rr = (at['Hand' + q] + R.palm[q[1]] for q in ('.L', '.R'))
two.build(HERE, 'imp', m, s, table, {'Cast.L': ('Hand.L', L), 'Cast.R': ('Hand.R', Rr), 'Mouth': ('Head', (0, .963, .104)), 'Back': ('Chest', (0, .76, -.09)), 'HeadTop': ('Head', (0, 1.16, 0))},
          dict(height=.85, shoulder=.66, radius=.22, mass=12), hangs=hangs, held=('Tail',), also=tail)
