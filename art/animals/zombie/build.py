"""Zombie: a villager long dead, in torn linen with the earth of the grave on it. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py"""
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import cloak
import two
import upright
from shape import Model, color, ring
from cloak import Rig
from two import Gait, Style, act

SKIN, PALE, DEEP, BRUISE = color(147, 151, 116), color(171, 172, 139), color(105, 108, 80), color(116, 104, 80)
LINEN, FADED, STAIN, EARTH = color(152, 134, 104), color(174, 157, 124), color(116, 95, 68), color(84, 64, 45)
WOOL, WORN, ROPE = color(84, 70, 56), color(104, 87, 68), color(120, 98, 64)
NAIL, EYE, PIT, MOUTH, HAIR = color(66, 58, 44), color(176, 172, 148), color(40, 36, 28), color(46, 30, 26), color(74, 64, 50)

k = 1.667 / 1.75
J = cloak.hinge(two.fingers(two.toes(upright.joints(tall=1.667, arms=1.04), .098 * k, .022 * k), (.027, -.062)), k)
R = Rig(J, tip=.170 * k, heel=.060 * k, palm=1.); at = R.at; m = Model(31); b = cloak.Body(m, R, k); r = m.rng


def skin(dark=(), pale=(), sore=()):
    def paint(c, n, i):
        t = math.sin(c[0] * 27 + c[1] * 19 + .6) + math.sin(c[1] * 31 - c[2] * 25); return (BRUISE if i in sore else DEEP if i in dark or n[1] < -.6 else PALE if i in pale or n[1] > .45 or t > 1.2 else SKIN), 1
    return paint


def linen(c, n, i=0, dirt=0.):
    """Pale where it is clean, brown toward the hem and in patches."""
    y = c[1] / k; t = math.sin(c[0] * 21 + 1.9) + math.sin(c[1] * 17 + c[2] * 23 + .4); s = t + (1.12 - y) * 1.6 + dirt
    return (EARTH if s > 2.35 else STAIN if s > 1.25 else FADED if t < -.5 or n[1] > .5 else LINEN), 0


# --- trunk: a shirt, torn open at the breast and over the ribs of the right side
TRUNK = [((-.092, .840), (.080, .830), .128), ((-.104, .930), (.080, .915), .136), ((-.088, 1.045), (.070, 1.030), .118), ((-.100, 1.170), (.082, 1.145), .126), ((-.118, 1.300), (.100, 1.265), .148), ((-.116, 1.400), (.082, 1.370), .158), ((-.090, 1.462), (.054, 1.430), .124), ((-.058, 1.500), (.034, 1.470), .060)]
W = [{'Hips': 1}, {'Hips': 1}, {'Hips': .35, 'Spine': .65}, {'Spine': .6, 'Chest': .4}, {'Chest': 1}, {'Chest': 1}, {'Chest': 1}, {'Chest': .8, 'Neck': .2}]
flank = lambda c: c[0] < -.055 and c[2] > .012 and 1.14 < c[1] / k < 1.30


def shirt(c, n, i):
    if i == 6 or i in (4, 5) and c[2] > .02 and abs(c[0] - .012) < (.060 if i == 5 else .030): return (DEEP if i == 6 and n[2] < 0 else SKIN), 1
    if flank(c): return DEEP * .72, 1
    return linen(c, n, i, .9 if i > 4 and c[2] < 0 else .5 if c[0] < 0 and i > 3 else 0)


m.shell('Shirt', [ring((z0 * k, y0 * k), (z1 * k, y1 * k), w * k) for (z0, y0), (z1, y1), w in TRUNK], W, shirt, rough=.004, caps=(.004, 0))
for y, w in ((1.272, .0085), (1.232, .0085), (1.190, .0075)):
    path = [(-.062, y - .030, .094), (-.108, y - .010, .066), (-.136, y + .012, .030), (-.138, y + .026, .004)]
    m.shell('Ribs', upright.rod([b.p(*q) for q in path], [(w * .7, .007), (w, .009), (w, .009), (w * .6, .006)], 4, up=(0, 1, 0)), {'Chest': 1}, lambda c, n, i: (PALE if n[1] > .2 else SKIN, 1), rough=.001)
b.skirt('Tail of the shirt', [(.140, .955, .100, -.010, -.008), (.158, .850, .118, -.006, -.006)], np.array([.640, .690, .600, .705, .615, .700, .655, .580, .690, .620, .710, .600, .680, .570]), lambda c, n, i: linen(c, n, i, -.35 + .35 * i), follow=(0, .35, .75), last=(.172, .138, -.006), rough=.005)
m.shell('Rope', upright.rod([b.p(x, y, z) for x, y, z in [(.142 * math.sin(t), .962 - .008 * math.cos(t) + .004 * math.sin(3 * t), .103 * math.cos(t) - .010) for t in np.linspace(.12, 2 * math.pi - .02, 11)]], [(.010, .010)] * 11, 4), {'Hips': 1}, lambda c, n, i: (ROPE * (1 if n[1] > 0 else .72), 0), rough=.001)
m.shell('Rope end', upright.rod([b.p(.018, .958, .098), b.p(.034, .900, .122), b.p(.030, .835, .134), b.p(.040, .770, .140)], [.0085, .0075, .0075, .010], 4), [{'Hips': 1}, {'Hips': 1}, {'Hips': .7, 'Thigh.L': .3}, {'Hips': .5, 'Thigh.L': .5}], lambda c, n, i: (ROPE * (.72 if i == 2 else .9), 0), rough=.001)

# --- neck and head: hollow cheeks and temples, the jaw hangs
m.shell('Neck', upright.rod([b.p(0, 1.450, -.022), b.p(0, 1.520, -.006), b.h(0, 1.575, .008), b.h(0, 1.640, .012)], [(.058 * k, .056 * k), (.047 * k, .044 * k), (.048 * k, .045 * k), (.052 * k, .046 * k)], 6), [{'Chest': .7, 'Neck': .3}, {'Neck': 1}, {'Head': 1}, {'Head': 1}], skin(dark=(1,)), rough=.003)


def thin(x, y, z):
    s = abs(x)
    if y < 1.640 and z > .03 and s > .03: x *= .87; z -= .004
    if 1.64 < y < 1.66 and s > .05: x *= 1.02
    if 1.70 < y < 1.75 and s > .05: x *= .955
    return x, y, z


def face(c, n, i):
    y = (c[1] - at['Head'][1]) / k + 1.54; z = (c[2] - at['Head'][2]) / k + .016; x = abs(c[0]) / k
    if z > .06 and i == 3 and .012 < x < .052: return PIT * 1.5, 0
    if z > .06 and (i == 2 and .012 < x < .052 or i == 4 and x < .062): return DEEP * .72, 1
    if i in (0, 1) and .036 < x and 0 < z < .11: return DEEP, 1
    if c[0] < 0 and i in (5, 6) and z < .07: return BRUISE, 1
    return (PALE if n[1] > .4 or i == 5 and z > .08 else DEEP if z < -.02 and y < 1.66 else SKIN), 1


b.face(face, lambda c, n, i: (DEEP if n[1] < -.4 or c[2] < .05 else SKIN, 1), MOUTH, thin, nose=lambda x, y, z: (x * .92, y, z - .010 * (y < 1.655)), chin=lambda x, y, z: (x * .94, y, z), rough=.002)
b.eyes(EYE, PIT, size=.92, z=.1065)
for x0, z0, path, w in ((.004, .010, [(.002, 1.790, -.030), (.004, 1.745, -.092), (.004, 1.650, -.106), (.010, 1.560, -.096)], .021), (-.030, .000, [(-.040, 1.782, -.034), (-.050, 1.735, -.076), (-.056, 1.650, -.088), (-.066, 1.540, -.074)], .018), (.034, -.004, [(.042, 1.782, -.034), (.052, 1.735, -.074), (.058, 1.650, -.086), (.070, 1.580, -.070)], .018),
                        (.040, .034, [(.054, 1.766, .020), (.074, 1.720, .012), (.080, 1.640, .008), (.074, 1.540, .026)], .016), (-.042, .026, [(-.056, 1.764, .006), (-.075, 1.720, -.020), (-.081, 1.660, -.026), (-.084, 1.600, -.020)], .013), (.012, .060, [(.026, 1.784, .076), (.044, 1.745, .112), (.056, 1.690, .116), (.060, 1.628, .112)], .0085)):
    pts = [(x0, 1.789 - abs(x0) * .25, z0)] + path; side = abs(path[1][0]) > .07
    b.strand('Hair', pts, [w * .6, w, w * 1.05, w * .9, w * .3], .008, lambda c, n, i: (HAIR * (1.3 if n[1] > .4 else .85 if i == 3 else 1), 0), [{'Head': 1}] * 4 + [{'Head': .8, 'Neck': .2}], flat=(.25, 0, 1) if side or z0 > .05 else (1, .1 * x0, 8 * abs(x0) * np.sign(x0)), rough=.002)

# --- limbs
for s, sg in cloak.SIDES:
    low = s == '.L'
    b.limb('Arms', s, 1, [(-1, (-.050, .002, -.004), (.048, .044)), (.02, (.002, .010, 0), (.050, .046)), (.22, (.006, 0, 0), (.043, .038)), (.55, (.003, 0, .003), (.036, .030)), (.88, (0, 0, 0), (.028, .027)), (1.0, (0, 0, -.006), (.034, .031)), (1.18, (.003, 0, 0), (.038, .031)), (1.5, (0, 0, 0), (.029, .025)), (1.92, (0, 0, 0), (.021, .024)), (2, (0, -.014, 0), (.019, .026))], skin(pale=(1, 5), sore=(4,)), rough=.0026)
    if low: rows = [(-1, (-.046, .004, -.004), (.062, .058)), (.02, (.004, .012, 0), (.066, .060)), (.30, (.008, 0, 0), (.058, .052)), (.66, (.006, 0, .002), (.053, .048)), (.94, (.006, .010, 0), (.056, .054))]
    else: rows = [(-1, (-.046, .004, -.004), (.062, .058)), (.02, (.004, .012, 0), (.064, .058)), (.20, (.008, .006, 0), (.058, .052)), (.34, (.010, -.006, .004), (.056, .052))]
    b.limb('Sleeves', s, 1, rows, lambda c, n, i: linen(c, n, i, .6 if n[1] > .3 else .5 * i - .6), rough=.0035, caps=(0, -.012))
    b.hand(s, lambda c, n, i: (BRUISE if i == 5 else DEEP if n[1] < -.6 else PALE if i == 4 else SKIN, 1), NAIL, size=1.06, curl=1.5, long=1.08, claw=.010, thick=.94)
    if low: rows = [(-1, (-.018, .020, -.006), (.082, .076)), (.10, (-.006, 0, 0), (.086, .078)), (.50, (.004, 0, .004), (.070, .062)), (.86, (0, 0, .002), (.058, .053)), (1.06, (0, 0, .004), (.060, .055)), (1.34, (.002, 0, -.008), (.062, .054)), (1.56, (.002, .014, -.004), (.058, .054))]
    else: rows = [(-1, (-.018, .020, -.006), (.082, .076)), (.10, (-.006, 0, 0), (.086, .078)), (.50, (.004, 0, .004), (.070, .062)), (.74, (0, 0, .002), (.063, .058)), (.90, (.002, .016, .002), (.064, .058))]
    b.limb('Trousers', s, 0, rows, lambda c, n, i: (EARTH if i > 4 or n[2] > .3 and i == 3 else WORN if math.sin(c[1] * 40 + c[0] * 50) > .45 else WOOL, 0), rough=.005, caps=(0, -.014))
    b.limb('Legs', s, 0, [(.62, (0, 0, 0), (.046, .042)), (.90, (0, 0, .002), (.044, .042)), (1.03, (0, 0, .008), (.045, .043)), (1.12, (0, 0, .002), (.038, .038)), (1.34, (.003, 0, -.010), (.047, .040)), (1.64, (0, 0, -.004), (.033, .029)), (1.92, (0, 0, 0), (.027, .026)), (2, (0, -.030, .006), (.036, .030))], skin(pale=(3,), sore=(1,)), rough=.0026)
    b.barefoot(s, lambda c, n, i: (EARTH if c[1] < .018 or n[1] < -.3 else STAIN * .9 if i == 5 else DEEP if i == 0 else SKIN, 1), NAIL, thin=.96)

# --- how it moves: the right leg drags, the right shoulder hangs, the head lolls to the left
s = Style(R, low=.075, back=.02, lean=(6, 4, 4), stoop=(25, 6, 15), look=(8, -4, -17), hands=((.13, -.80, .42), (.06, -.97, .10)), elbows=((.55, -.1, -1), (.35, 0, -1)), feet=((.03, .10), (.05, -.13)), toe=(2, 24), knees=((.25, 0, 1), (.55, 0, 1)),
          more=dict(jaw=(9,), openL=(38,), openR=(22,)), slow=1.35, wind=.62, blow=.11, alert=.45, breath=.7, leap=.13,
          walk=Gait(stride=1.00, frames=26, duty=(18 / 26, 15 / 26), off=14 / 26, lift=(.09, .035), heel=(30, 52), back=(42, 60), land=(-8, 6), reach=(.05, -.12), toe=(2, 26), low=.075, bob=.016, sink=.035, sway=.06, twist=9, turn=6, tilt=3, lurch=(5, -7, 5), lean=4, chest=4, look=0, swing=(.10, .07), rise=.05, narrow=.8),
          run=Gait(stride=1.52, frames=18, duty=(9 / 18, 8 / 18), off=10 / 18, lift=(.15, .07), heel=(42, 56), back=(58, 66), land=(-6, 2), reach=(.04, -.10), toe=(2, 20), low=.10, bob=-.012, sink=.035, sway=.045, twist=11, turn=8, tilt=4, lurch=(6, -8, 5), lean=11, chest=15, look=-12, hands=((.10, -.20, .82), (.12, -.52, .62)), elbows=((.8, -.5, -.4), (.8, -.2, -.6)), swing=(.09, .10), rise=.08, narrow=.8),
          cast=dict(handL=(.10, .02, .82), handR=(.12, -.26, .72), openL=(30,), openR=(30,)))


def unearth(s):
    """Hand, hand, head, then the rest: out of the ground. All of it stands 1.6 m too deep at the start."""
    d = -1.6 / R.leg; f = lambda u: (0, d * u, 0); a, z = .46, .34; g = lambda x: (x, .035, z, 1); keys = [
        (0, dict(hips=f(1), footL=f(1), footR=f(1), handR=s.base['handR'], handL=s.base['handL'])),
        (.55, dict(hips=(0, d * .985, 0), handR=(.10, .30, .40), elbowR=(1, .2, -.2), chest=(-14, 0, 0), head=(-20, 0, 6))),
        (.85, dict(hips=(0, d * .90, 0), chest=(-18, -8, -8), handR=(.10, .98, .14), elbowR=(1, .2, .2), openR=(60,), head=(-26, 0, 8))),
        (1.10, dict(hips=(0, d * .89, 0), chest=(-16, 0, 0), handR=(.16, .96, .18), openR=(20,), handL=(.12, .30, .40), elbowL=(1, .2, -.2), spotR=(a, .30, z, 0))),
        (1.40, dict(hips=(0, d * .84, 0), chest=(-12, 8, 6), handL=(.12, .98, .14), elbowL=(1, .2, .2), openL=(60,), openR=(50,), spotR=g(a), spotL=(a, .34, z, 0))),
        (1.75, dict(hips=(0, d * .80, 0), chest=(-8, 0, 0), head=(-24, 0, 4), openL=(50,), spotR=g(a), spotL=g(a), elbowL=(1, .5, -.5), elbowR=(1, .5, -.5))),
        (2.15, dict(hips=(.03, d * .60, -.04), chest=(4, 8, -4), head=(-18, 14, 6), jaw=(24,), spotR=g(a), spotL=g(a))),
        (2.40, dict(hips=(.03, d * .60, -.03), chest=(6, 8, -4), jaw=(8,), spotR=g(a), spotL=g(a))),
        (2.90, dict(hips=(.02, d * .335, -.14), lean=(28, 0, 0), chest=(38, -6, 4), head=(8, -10, 0), jaw=(20,), spotR=g(a), spotL=g(a), footL=(.10, d * .335, -.05), footR=(.06, d * .335, -.05), toeL=(0, 0), toeR=(0, 0))),
        (3.15, dict(hips=(.00, d * .24, -.16), lean=(38, 0, 0), chest=(44, 0, 4), footL=(.16, .10, .10), footR=(.05, d * .24, -.10), toeL=(20, 0), kneeL=(1.1, .1, 1), spotR=g(a), spotL=g(a))),
        (3.40, dict(hips=(.03, d * .175, -.06), lean=(38, 0, 0), chest=(46, 6, 0), head=(4, 0, 0), jaw=(10,), footL=(.12, 0, .16), toeL=(0, 0), footR=(.05, d * .17, -.12), toeR=(20, 0), kneeL=(.9, 0, 1), kneeR=(.9, 0, 1), spotR=g(a), spotL=(a * .8, .25, z, .5))),
        (3.75, dict(hips=(.10, d * .115, .08), lean=(22, 0, 0), chest=(28, 8, 0), footL=(.12, 0, .16), footR=(.10, .06, -.22), toeR=(56, 0), spotR=(a, .25, z, .4), spotL=(a * .6, .5, z, 0), handL=(.20, -.70, .52), elbowL=(.8, .1, -.8), openR=(30,))),
        (4.05, dict(hips=(.09, d * .06, .06), chest=(12, 6, 0), lean=(8, 0, 0), footL=(.12, 0, .16), footR=(.05, 0, -.06), toeR=(8, 0), spotR=(a * .8, .6, z, 0), handR=(.16, -.88, .24))),
        (4.30, dict(hips=(-.04, d * .03, .02), chest=(5, -4, 3), footL=(.12, 0, .16), footR=(.05, 0, -.06), toeR=(0, 0), jaw=(12,))),
        (4.48, dict(footL=(.05, .05, .07), hips=(-.05, d * .02, 0))), (4.62, dict(footL=(0, 0, 0), footR=(.05, 0, -.06), hips=(0, d * .02, 0))), (4.78, dict(footR=(.02, .025, -.03), toeR=(16, 0))), (4.92, dict(footR=(0, 0, 0), toeR=(0, 0))), (5.2, {})]
    return cloak.deep(act(s, keys, shake=[('chest', (0, 3, 3), 2.6, 1.5, 3.2), ('hips', (.012, 0, 0), 2.6, 1.6, 3.0)], rise=-1.6))


grab = two.reach(s, wind=.62, blow=.14, hold=1.4, high=.02, far=.84, step=.34, out=-.02, jaw=26, openL=(34,), openR=(34,), head=(-6, 0, 6), chest=(12, -4, -8))
table = two.clips(s, two.claw(s, side='L', high=.02)) | {'Grab': grab, 'Unearth': unearth(s)}
palm = lambda t: ('Hand.' + t, at['Hand.' + t] + R.palm[t])
two.build(HERE, 'zombie', m, s, table, {'Cast.L': palm('L'), 'Cast.R': palm('R'), 'Mouth': ('Head', b.h(0, 1.600, .134)), 'Back': ('Chest', b.p(0, 1.36, -.120)), 'HeadTop': ('Head', b.h(0, 1.86, .02)), 'Hands': cloak.at_hit(s, grab)},
          dict(height=1.62, shoulder=1.32, radius=.30, mass=65))
