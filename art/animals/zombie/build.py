"""Zombie: a dead person out of the grave, bald and gaunt, in the rags of its wrappings, one side hanging. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
The left arm leads, bare to the bone; the right one and the broken right foot drag. Mail, Plate and Helm belong to the look of the soldier, Weed to the drowned one: the game leaves them out for the others."""
import math
import pathlib
import sys
from dataclasses import replace
from math import pi, sin

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import cloak
import two
import upright
from shape import Model, color, ring
from cloak import Rig
from motion import KK, ring_of, smooth, tread
from two import Gait, Style, act

SKIN, PALE, DEEP, BRUISE = color(146, 158, 122), color(172, 180, 146), color(118, 130, 102), color(112, 104, 88)
LINEN, FADED, STAIN, EARTH = color(132, 116, 94), color(156, 140, 115), color(100, 84, 67), color(74, 61, 49)
WOOL, WORN, ROPE = color(78, 72, 72), color(100, 93, 88), color(124, 107, 82)
NAIL, EYE, PIT, MOUTH, GUM, HAIR = color(44, 40, 34), color(202, 204, 176), color(17, 16, 16), color(40, 18, 18), color(92, 44, 42), color(170, 166, 146)
TOOTH, IRIS = color(206, 194, 150), color(118, 126, 116)
BONE, IRON, RUST, WEED = color(208, 200, 174), color(104, 108, 114), color(108, 68, 48), color(46, 66, 50)

k = 1.667 / 1.75
J = cloak.hinge(two.fingers(two.toes(upright.joints(tall=1.667, arms=1.04), .098 * k, .022 * k), (.027, -.062)), k)
R = Rig(J, tip=.170 * k, heel=.060 * k, palm=1.); at = R.at; m = Model(31); b = cloak.Body(m, R, k); r = m.rng


def skin(dark=(), pale=(), sore=()):
    """Grey green with dark blotches."""
    def paint(c, n, i):
        t = math.sin(c[0] * 27 + c[1] * 19 + .6) + math.sin(c[1] * 31 - c[2] * 25); return (BRUISE if i in sore or t < -1.82 else DEEP if i in dark or n[1] < -.6 or t < -1.62 else PALE if i in pale and n[1] > 0 or n[1] > .6 or t > 1.5 else SKIN), 1
    return paint


def linen(c, n, i=0, dirt=0.):
    """Pale where it is clean, brown toward the hem and in patches."""
    y = c[1] / k; t = math.sin(c[0] * 21 + 1.9) + math.sin(c[1] * 17 + c[2] * 23 + .4); s = t + (1.12 - y) * 1.6 + dirt
    return (EARTH if s > 2.35 else STAIN if s > 1.25 else FADED if t < -.5 or n[1] > .5 else LINEN), 0


# --- trunk: a shirt, torn open at the breast and over the ribs of the right side
TRUNK = [((-.090, .840), (.072, .830), .124), ((-.100, .930), (.066, .915), .126), ((-.086, 1.045), (.036, 1.030), .100), ((-.104, 1.170), (.074, 1.145), .122), ((-.126, 1.300), (.106, 1.265), .156), ((-.128, 1.400), (.084, 1.370), .170), ((-.098, 1.462), (.052, 1.430), .134), ((-.058, 1.500), (.034, 1.470), .060)]
W = [{'Hips': 1}, {'Hips': 1}, {'Hips': .35, 'Spine': .65}, {'Spine': .6, 'Chest': .4}, {'Chest': 1}, {'Chest': 1}, {'Chest': 1}, {'Chest': .8, 'Neck': .2}]
def shirt(c, n, i):
    """Skin over a hollow belly; dark blotches."""
    t = math.sin(c[0] * 23 + c[1] * 17 + 1.1) + math.sin(c[1] * 29 - c[2] * 21)
    if i < 2: return linen(c, n, i, .5)
    return (DEEP * .9 if abs(t) > 1.8 else DEEP * .72 if i in (3, 4) and c[0] < -.02 and n[2] > .1 else DEEP if i == 2 or n[1] < -.35 else PALE if n[1] > .55 or i == 5 and n[2] > .2 else SKIN), 1


m.shell('Shirt', [ring((z0 * k, y0 * k), (z1 * k, y1 * k), w * k) for (z0, y0), (z1, y1), w in TRUNK], W, shirt, rough=.004, caps=(.004, 0))
for y, w in ((1.330, .0090), (1.284, .0100), (1.236, .0100), (1.188, .0090)):   # ribs under the skin of the bare side, deep hollows between them
    path = [(-.020, y - .016, .110), (-.074, y - .026, .104), (-.124, y - .008, .070), (-.150, y + .018, .020), (-.142, y + .034, -.036)]
    m.shell('Ribs', upright.rod([b.p(*q) for q in path], [(w * .6, .008), (w, .011), (w, .011), (w, .010), (w * .5, .006)], 4, up=(0, 1, 0)), {'Chest': 1}, lambda c, n, i: (PALE if n[1] > .2 else DEEP * .8, 1), rough=.001)
for sg in (1, -1): m.shell('Ribs', upright.rod([b.p(sg * .008, 1.418, .026), b.p(sg * .034, 1.431, .045), b.p(sg * .074, 1.440, .042), b.p(sg * .108, 1.428, -.012)], [(.004, .003), (.008, .007), (.011, .009), (.006, .005)], 4), {'Chest': 1}, lambda c, n, i: (PALE if n[1] > 0 else DEEP, 1), rough=.001)
b.skirt('Tail of the shirt', [(.134, .955, .096, -.010, -.010), (.152, .860, .112, -.006, -.006)], np.array([.760, .640, .790, .600, .770, .690, .800, .560, .740, .600, .790, .520, .760, .660]), lambda c, n, i: linen(c, n, i, -.15 + .55 * i), follow=(0, .35, .75), last=(.176, .142, -.006), rough=.006, knee=.18)
# burial wrappings: narrow strips round waist and belly, one that has come loose over the left shoulder, ends that hang
def near(y):
    """Middle, half depth and half width of the trunk at a height, and its weights."""
    ys = [(p[1] + q[1]) / 2 for p, q, _ in TRUNK]; g = lambda f: float(np.interp(y, ys, [f(q) for q in TRUNK])); i = int(np.searchsorted(ys, y).clip(1, len(ys) - 1)); x = float(np.clip((y - ys[i - 1]) / (ys[i] - ys[i - 1]), 0, 1)); w = {}
    for d, z in ((W[i - 1], 1 - x), (W[i], x)):
        for k_, v in d.items(): w[k_] = w.get(k_, 0) + v * z
    return g(lambda q: (q[0][0] + q[1][0]) / 2), g(lambda q: (q[1][0] - q[0][0]) / 2), g(lambda q: q[2]), {k_: round(v, 3) for k_, v in w.items() if v > .001}


def on(a_, y, off): c, d, w, q = near(y); return b.p((w + off) * math.sin(a_), y, c + (d + off) * math.cos(a_)), q
cloth = lambda dirt: lambda c, n, i: (EARTH if math.sin(c[0] * 37 + c[1] * 23 + dirt) + math.sin(c[2] * 41 + dirt * 2) > 1.0 else STAIN if math.sin(c[0] * 19 - c[2] * 27 + dirt) > .35 else FADED if n[1] > .1 else LINEN, 0)
for y, high, tilt, ph, off in ((.905, .062, .016, .4, .018), (.975, .056, -.026, 1.3, .021), (1.040, .050, .034, 2.2, .018), (1.105, .044, -.030, .2, .021)):
    grid = [[on(t, y + e * high / 2 + tilt * math.sin(t + ph) + (.008 * math.sin(3 * t + y * 40) if e > 0 else 0), off + .003 * e) for t in np.arange(12) / 12 * 2 * pi] for e in (1, -1)]
    upright.sheet(m, 'Shroud', [[q[0] for q in r_] for r_ in grid], [[q[1] for q in r_] for r_ in grid], cloth(y * 60), .0045, loop=True, rough=.0025, alike=True)
strip = [(.30, 1.115), (.42, 1.200), (.52, 1.300), (.60, 1.395), (.95, 1.476), (2.10, 1.440), (2.40, 1.330), (2.62, 1.215), (2.86, 1.090)]   # over the shoulder
grid = [(lambda q: ([q[0] + np.array([e * (.030 if 0 < j < 8 else .016), .006 * e * (j % 2), 0]) * k for e in (-1, 1)], q[1]))(on(t, y, .020)) for j, (t, y) in enumerate(strip)]
upright.sheet(m, 'Shroud', [g for g, _ in grid], [[w] * 2 for _, w in grid], cloth(2.), .0045, rough=.003, alike=True)
for t, y, long, w, d in ((.55, 1.09, .30, .024, 1.), (1.35, .93, .36, .028, 2.4), (2.5, .95, .44, .030, .3), (3.5, 1.08, .30, .024, 4.), (4.6, .91, .30, .026, 5.), (5.6, .93, .24, .022, 3.)):
    top, q = on(t, y, .026); u = np.array([math.cos(t), 0, -math.sin(t)]); o = np.array([math.sin(t), 0, math.cos(t)]); leg = 'Thigh.L' if math.sin(t) > 0 else 'Thigh.R'
    rows = [[top + k * (e * u * w * f + o * out_ - np.array([0, long * x, 0]) + u * .02 * math.sin(d + 5 * x)) for e in (-1, 1)] for x, f, out_ in ((0, 1, 0), (.35, .95, .012), (.7, .8, .010), (1, .25, .004))]
    upright.sheet(m, 'Shroud', rows, [[q] * 2, [{'Hips': 1}] * 2, [{'Hips': .75, leg: .25}] * 2, [{'Hips': .5, leg: .5}] * 2], cloth(d), (.0045, .004, .0035, .003), rough=.004, alike=True)
m.shell('Rope', upright.rod([b.p(x, y, z) for x, y, z in [(.142 * math.sin(t), .962 - .008 * math.cos(t) + .004 * math.sin(3 * t), .103 * math.cos(t) - .010) for t in np.linspace(.12, 2 * math.pi - .02, 11)]], [(.010, .010)] * 11, 4), {'Hips': 1}, lambda c, n, i: (ROPE * (1 if n[1] > 0 else .72), 0), rough=.001)
m.shell('Rope end', upright.rod([b.p(.018, .958, .098), b.p(.034, .900, .132), b.p(.030, .835, .148), b.p(.040, .770, .154)], [.0085, .0075, .0075, .010], 4), [{'Hips': 1}, {'Hips': 1}, {'Hips': .7, 'Thigh.L': .3}, {'Hips': .5, 'Thigh.L': .5}], lambda c, n, i: (ROPE * (.72 if i == 2 else .9), 0), rough=.001)

# --- neck and head: hollow cheeks and temples, the jaw hangs
m.shell('Neck', upright.rod([b.p(0, 1.450, -.022), b.p(0, 1.520, -.006), b.h(0, 1.575, .008), b.h(0, 1.640, .012)], [(.058 * k, .056 * k), (.047 * k, .044 * k), (.048 * k, .045 * k), (.052 * k, .046 * k)], 6), [{'Chest': .7, 'Neck': .3}, {'Neck': 1}, {'Head': 1}, {'Head': 1}], skin(dark=(1,)), rough=.003)


def thin(x, y, z):
    """A skull with skin on it: high bare crown, deep temples, wide cheekbones, sockets, nothing between cheekbone and jaw."""
    s_ = abs(x)
    if y < 1.640 and s_ > .03 and z > .0: x *= .80; z -= .006
    if 1.64 < y < 1.66 and s_ > .03: x *= 1.08; z += .004 * (z > .05)
    if 1.66 < y < 1.69 and .012 < s_ < .050 and z > .09: z -= .017
    if 1.69 < y < 1.73 and s_ < .05 and z > .10: z += .004
    if 1.69 < y < 1.73 and s_ > .05 and z > .03: x *= .90
    if y > 1.73: x *= 1.12; z = z * 1.05 - .004; y += .010 * (y < 1.77) + .008 * (y > 1.77)
    return x, y, z


def face(c, n, i):
    y = (c[1] - at['Head'][1]) / k + 1.54; z = (c[2] - at['Head'][2]) / k + .016; x = c[0] / k; s_ = abs(x)
    if i == 9: return PIT, 0                                                              # no nose, a hole
    if z > .062 and i in (2, 3) and .010 < s_ < .054: return PIT, 0
    if i == 0 and z > .075: return GUM, 0                                                 # the lips have drawn back
    if i in (0, 1) and x > .028 and .012 < z < .112: return MOUTH, 0                      # the left cheek is torn open
    if i in (0, 1) and s_ > .030 and z > .0: return DEEP * .80, 1
    if i > 4 and x > .004 - .02 * (i > 5) and z > -.030 - .02 * (i > 5): return BONE * ((.92 if n[1] > .5 else .80) - (.16 if math.sin(c[0] * 90 + c[2] * 70) > .45 else 0)), 0   # bare skull where the scalp is gone
    if i > 4 and x > -.022 and z > -.056: return GUM * .72, 0                              # its torn rim
    if i == 4 and z > .06: return PALE, 1
    if i == 1 and z > .06: return PALE * .96, 1
    if i == 4 and s_ > .045: return DEEP, 1
    t = math.sin(c[0] * 47 + c[1] * 39) + math.sin(c[2] * 45 + 1.3)
    return (BRUISE if t < -1.2 else DEEP if t > 1.4 else SKIN), 1


SLANT = math.radians(9)                                                                    # the jaw hangs askew, to the right
def chin(x, y, z):
    x, d = x * .86, y - 1.590; return x * math.cos(SLANT) + d * math.sin(SLANT) - .010 * (z > .05), 1.586 + d * 1.1 + x * math.sin(SLANT), z - .004


b.face(face, lambda c, n, i: (GUM if i == 1 and c[2] > at['Head'][2] + .066 * k else DEEP if n[1] < -.4 or c[2] < at['Head'][2] + .03 else SKIN, 1 - (i == 1)), MOUTH, thin, nose=lambda x, y, z: (x * 1.25, 1.642 + (y - 1.634) * .80, .1295 + .002 * (y < 1.66)), chin=chin, ears=0, rough=.0016)
m.shell('Ears', [np.array([b.h(-(x + .010 * (z < 0)), 1.668 + y * q, -.006 + z * q) for y, z in ((.034, .003), (.017, .013), (-.025, .008), (-.020, -.006), (.018, -.020))][::-1]) for x, q in ((.060, .75), (.082, 1.))], {'Head': 1}, lambda c, n, i: (DEEP, 1), rough=.001, caps=(0, -.004))
m.shell('Ears', [np.array([b.h(x, 1.664 + .013 * q * math.sin(t), -.006 + .011 * q * math.cos(t)) for t in np.arange(5) / 5 * 2 * pi][::-1]) for x, q in ((.062, 1.1), (.076, .8))], {'Head': 1}, lambda c, n, i: (GUM * .7, 0), caps=(0, -.004))   # what is left of the other one
# one dull eye; the other socket is empty
row = lambda r_, z: np.array([b.h(.032 + r_ * math.cos(t), 1.6765 + r_ * .92 * math.sin(t), z) for t in np.arange(7) / 7 * 2 * pi])
m.shell('Eyes', [row(.0125, .098), row(.0120, .108), row(.0070, .1155)], {'Head': 1}, lambda c, n, i: (EYE, 0), caps=(0, .001))
m.shell('Irises', [np.array([b.h(.031 + .0052 * math.cos(t), 1.6745 + .0052 * math.sin(t), z) for t in np.arange(5) / 5 * 2 * pi]) for z in (.113, .1180)], {'Head': 1}, lambda c, n, i: (IRIS, 0), caps=(0, .0004))


def teeth(places, joint, y0, y1, turn_=lambda *p: p):
    for j, (x, z, a_, w) in enumerate(places):
        c_, s_ = math.cos(a_), math.sin(a_); ends = [(y0, .94), (y1 + .004 * ((j * 7) % 3 - 1), .72)]
        m.shell('Teeth', [np.array([b.h(*turn_(x + w * q * e * c_ + .0045 * f * s_, y, z - w * q * e * s_ + .0045 * f * c_)) for e, f in ((-1, -1), (1, -1), (1, 1), (-1, 1))][:: 1 if y1 > y0 else -1]) for y, q in ends], {joint: 1}, lambda c, n, i, j=j: (TOOTH * (.78 if j % 3 == 1 else 1), 0), caps=(0, 0))


teeth([(-.044, .086, -1.05, .0058), (-.034, .109, -.80, .0064), (-.021, .1215, -.42, .0064), (-.0072, .1275, -.10, .0068), (.0078, .1275, .10, .0070), (.034, .109, .80, .0064), (.0415, .092, 1.10, .0062), (.0445, .076, 1.35, .0066), (.0460, .060, 1.45, .0066), (.0468, .044, 1.5, .0062)], 'Head', 1.6135, 1.590)
teeth([(-.030, .100, -.85, .0060), (-.019, .114, -.45, .0062), (.0050, .1215, .05, .0062), (.018, .1155, .42, .0062), (.036, .086, 1.15, .0062), (.0395, .070, 1.35, .0062), (.041, .054, 1.45, .0060)], 'Jaw', 1.594, 1.614, lambda x, y, z: (lambda q: (q[0], q[1], z))(chin(x / .86, y, z + .004)))
# the strip of flesh that still holds the jaw on the right side
upright.sheet(m, 'Jaw', [[b.h(-.052, 1.640, .080), b.h(-.056, 1.640, .046)], [b.h(-.050, 1.612, .076), b.h(-.054, 1.612, .050)], [b.h(-.046, 1.578, .070), b.h(-.050, 1.580, .044)]], [[{'Head': 1}] * 2, [{'Head': .5, 'Jaw': .5}] * 2, [{'Jaw': 1}] * 2], lambda c, n, i: (DEEP if i else SKIN, 1), .003, alike=True)
for x0, path, w in ((.022, [(.028, 1.742, -.092), (.034, 1.672, -.106), (.026, 1.585, -.112)], .008), (-.012, [(-.016, 1.738, -.098), (-.014, 1.660, -.112), (-.028, 1.560, -.106)], .009), (-.044, [(-.054, 1.715, -.080), (-.062, 1.650, -.084), (-.060, 1.590, -.090)], .007)):
    b.strand('Hair', [(x0, 1.778, -.052)] + path, [w * .8, w, w * .8, w * .25], .004, lambda c, n, i: (HAIR * (1 if n[1] > 0 else .8), 0), [{'Head': 1}] * 4, flat=(1, 0, 0), rough=.002)

# --- limbs: the left arm is bone below the elbow, the right one still wears its windings
for s, sg in cloak.SIDES:
    low = s == '.L'; meat = skin(pale=(1, 2, 5), sore=(4,))
    if low: rows = [(-1, (-.050, .002, -.004), (.050, .046)), (.02, (.004, .014, 0), (.056, .050)), (.22, (.008, 0, 0), (.044, .038)), (.55, (.003, 0, .003), (.031, .026)), (.88, (0, 0, 0), (.027, .026)), (1.0, (0, 0, -.006), (.035, .033)), (1.16, (.003, 0, 0), (.041, .034)), (1.34, (0, 0, 0), (.026, .024))]
    else: rows = [(-1, (-.050, .002, -.004), (.050, .046)), (.02, (.004, .014, 0), (.056, .050)), (.22, (.008, 0, 0), (.044, .038)), (.55, (.003, 0, .003), (.033, .028)), (.88, (0, 0, 0), (.028, .027)), (1.0, (0, 0, -.006), (.035, .032)), (1.18, (.003, 0, 0), (.038, .031)), (1.92, (0, 0, 0), (.021, .024)), (2, (0, -.014, 0), (.019, .026))]
    b.limb('Arms', s, 1, rows, meat, rough=.0026, caps=(0, -.02 if low else 0))
    if low:
        for z, w in ((.013, .0085), (-.013, .0105)): b.limb('Bones', s, 1, [(1.24, (0, 0, z * .7), (w, w)), (1.60, (.003, 0, z * 1.3), (w * .75, w * .75)), (1.90, (0, 0, z), (w * 1.1, w * 1.1)), (2, (0, -.012, z * .7), (w, w))], lambda c, n, i: (BONE * (1 if n[1] > -.2 else .8), 0), n=4, rough=.0010)
        b.limb('Sleeves', s, 1, [(-1, (-.046, .004, -.004), (.064, .060)), (.02, (.006, .016, 0), (.070, .064)), (.30, (.010, 0, 0), (.060, .054)), (.62, (.006, -.012, .002), (.056, .050))], lambda c, n, i: linen(c, n, i, .3 if n[1] > .3 else .5 * i - .8), rough=.005, caps=(0, -.012))
    else:
        b.limb('Windings', s, 1, [(1.10, (.002, 0, 0), (.042, .036)), (1.30, (.002, 0, 0), (.042, .037)), (1.42, (0, 0, 0), (.034, .031)), (1.62, (0, 0, 0), (.036, .033)), (1.90, (0, 0, 0), (.028, .029))], lambda c, n, i: (LINEN if i % 2 == 0 else STAIN, 0), rough=.003)
        a, e = at['Forearm.R'], at['Hand.R']; q = a + (e - a) * .55; f = np.array([-.020, 0, -.030]) * k
        upright.sheet(m, 'Windings', [[q + f + np.array([-.004 * j, -y, x + dz]) for x in (-.022, .020)] for j, (y, dz) in enumerate(((0, 0), (.080, -.010), (.170, .004), (.250, -.016)))], [[{'Forearm.R': 1}] * 2, [{'Forearm.R': 1}] * 2, [{'Forearm.R': .6, 'Hand.R': .4}] * 2, [{'Forearm.R': .4, 'Hand.R': .6}] * 2], lambda c, n, i: (LINEN if i < 2 else STAIN, 0), .003, rough=.004, alike=True)
    b.hand(s, lambda c, n, i: (DEEP if n[1] < -.6 or i == 5 else PALE if i == 4 else SKIN, 1), NAIL, size=1.16, curl=1.75, long=1.16, claw=.020, thick=.88)
    if low: rows = [(-1, (-.018, .020, -.006), (.078, .072)), (.10, (-.006, 0, 0), (.080, .072)), (.50, (.004, 0, .004), (.060, .054)), (.86, (0, 0, .002), (.050, .047)), (1.06, (0, 0, .004), (.052, .050)), (1.34, (.002, 0, -.008), (.054, .048)), (1.62, (.002, .020, -.004), (.056, .052))]
    else: rows = [(-1, (-.018, .020, -.006), (.078, .072)), (.10, (-.006, 0, 0), (.080, .072)), (.46, (.004, 0, .004), (.062, .056)), (.86, (0, 0, .002), (.051, .048)), (1.06, (0, 0, .004), (.053, .051)), (1.36, (.002, .014, -.006), (.057, .052))]
    b.limb('Trousers', s, 0, rows, lambda c, n, i: (EARTH if i > 4 or n[2] > .3 and i == 3 else WORN if math.sin(c[1] * 40 + c[0] * 50) > .45 else WOOL, 0), rough=.006, caps=(0, -.014))
    b.limb('Legs', s, 0, [(.62, (0, 0, 0), (.040, .037)), (.90, (0, 0, .002), (.038, .037)), (1.03, (0, 0, .008), (.044, .042)), (1.12, (0, 0, .002), (.034, .034)), (1.34, (.003, 0, -.010), (.038, .033)), (1.64, (0, 0, -.004), (.026, .024)), (1.92, (0, 0, 0), (.026, .025)), (2, (0, -.030, .006), (.036, .030))], skin(dark=(0,), pale=(2, 4, 5), sore=(1,)), rough=.0026)
    b.barefoot(s, lambda c, n, i: (EARTH if c[1] < .018 or n[1] < -.3 else DEEP if i in (0, 5) else SKIN * .85, 1), NAIL, thin=.92)

# --- the soldier: what is left of a mail shirt, half of the shoulder armor, an iron cap
n = 12; a = np.arange(n) / n * 2 * math.pi; hem = np.array([.860, .760, .830, .720, .800, .700, .760, .880, 1.010, 1.090, 1.040, .930])
rows = [[b.p(x * math.sin(t), y + dy * abs(math.sin(t)), zz * math.cos(t) + mid) for t in a] for x, y, dy, zz, mid in ((.096, 1.488, .000, .068, -.018), (.188, 1.418, .010, .122, -.020), (.176, 1.290, 0, .134, -.010), (.140, 1.110, 0, .108, -.016))] + [[b.p(.150 * math.sin(t), y, .124 * math.cos(t) - .012) for t, y in zip(a, hem)]]
upright.sheet(m, 'Mail', rows, [[{'Chest': 1}] * n, [{'Chest': 1}] * n, [{'Chest': 1}] * n, [{'Spine': .65, 'Chest': .35}] * n, [{'Hips': .8, 'Spine': .2}] * n], lambda c, n_, i: (RUST if math.sin(c[0] * 33 + c[1] * 27) + .3 * i > 1.25 else IRON * (.62 if (i + int(c[1] * 40)) % 2 else .78), 0), .006, loop=True, rough=.004, alike=True)
q = at['UpperArm.L']; ov = lambda x, y, rx, rz: np.array([(q[0] + x + rx * math.cos(t), q[1] + y, q[2] + rz * math.sin(t)) for t in np.arange(7) / 7 * 2 * math.pi])
m.shell('Plate', [ov(-.004, .092, .024, .028), ov(.010, .076, .066, .074), ov(.028, .030, .088, .096), ov(.040, -.040, .086, .096)], {'Chest': .5, 'UpperArm.L': .5}, lambda c, n, i: (RUST if n[2] < -.4 else IRON * (1.25 if i == 0 else 1), 0), rough=.005, caps=(0, -.03))
cap = lambda y, rx, rz, z0: np.array([b.h(rx * math.sin(t), y - .012 * math.cos(t), rz * math.cos(t) + z0) for t in np.arange(9) / 9 * 2 * math.pi])
m.shell('Helm', [cap(1.700, .098, .140, .010), cap(1.714, .112, .154, .010), cap(1.726, .100, .146, .014), cap(1.782, .094, .138, .010), cap(1.826, .062, .090, .002)], {'Head': 1}, lambda c, n, i: (RUST if i > 2 and c[0] > .02 else IRON * (1.2 if i == 1 else .95), 0), rough=.003, caps=(0, .012))
# --- the drowned one: weed over shoulders and trunk; none on the head, there it reads as hair
for x, y0, z0, long, w in ((.150, 1.480, .070, .42, .030), (-.130, 1.462, .076, .30, .026), (.100, 1.480, -.120, .56, .034), (-.090, 1.470, -.122, .44, .030)):
    sz = 1 if z0 > 0 else -1; path = [b.p(x, y0 - (.02 if z0 < 0 else 0), z0 * (.5 if z0 > 0 else .8)), b.p(x * 1.04, y0 - .05, z0 * (1.35 if z0 > 0 else 1.12)), b.p(x * .96, y0 - long * .5, sz * .156), b.p(x * 1.02, y0 - long, sz * .150)]
    m.shell('Weed', upright.rod(path, [(w * .7, .007), (w, .007), (w * .8, .006), (w * .2, .003)], 4, up=(1, 0, 0)), [{'Chest': 1}, {'Chest': 1}, {'Chest': .7, 'Spine': .3}, {'Spine': 1}], lambda c, n, i: (WEED * (1.25 if i != 1 else .85), 0), rough=.004)

# --- how it moves: the right leg is dead and drags, the right shoulder hangs, the head lolls to the left, both arms hang from the shoulders like ropes
REACH = (-.2096, 1.1076, 1.0019)                       # of the claw at its hit, in metres; the rules measure it
STOOP, LOOK = (36, 8, 20), (24, -8, -30)
s = Style(R, low=.090, back=.02, lean=(8, 4, 6), stoop=STOOP, look=LOOK, hands=((.05, -.95, .17), (.01, -.985, .05)), elbows=((.45, 0, -1), (.35, 0, -1)), feet=((.03, .12), (.07, -.18)), toe=(6, 62), knees=((.25, 0, 1), (.75, 0, .7)),
          more=dict(jaw=(14,), openL=(34,), openR=(16,)), slow=1.35, wind=.62, blow=.11, alert=.34, breath=.7, leap=.13, walk=None, run=None, cast=dict(handL=(.10, .02, .82), handR=(.12, -.26, .72), openL=(30,), openR=(30,)))
turn = lambda p, y=0, r_=0: dict(chest=np.array([p, y, r_]) - s.base['chest']); gaze = lambda p, y=0, r_=0: dict(head=np.array([p, y, r_]) - s.base['head'])   # against the world, whatever the stance is


def dangle(entry, left=1., right=1., loose=.24, heavy=1., out=0., lag=4.4):
    """The arms as weights on ropes: each hand is a pendulum under its shoulder, driven by what the shoulder really does, so it starts late, swings through and comes to rest late.
    left, right: share of it, a number or fn(t); the rest is the hand of the keys. loose: how fast the swing dies. out: seconds at the end in which the hand comes to rest."""
    fn, n, loop, more = entry; T = (n - 1) / 30; N = (n - 1) * 4; dt = T / N; at_ = R.at; swing = {}; share = {'L': left, 'R': right}

    def shoulder(q, m, t):
        hips, chest = two.turn(*q['lean']), two.turn(*q['chest']); p = at_['Hips'] + np.array(q['hips']) * R.leg + hips @ (at_['Spine'] - at_['Hips']) + two.between(hips, chest, .47) @ (at_['Chest'] - at_['Spine']); return (p + chest @ (at_['UpperArm.' + t] - at_['Chest']))[[0, 2]]

    for t, m in (('L', 1), ('R', -1)):
        qs = [fn(s, i * dt, T).q for i in range(N + 1)]; way = np.array([shoulder(q, m, t) for q in qs]); rest = np.array([(two.ry(q['chest'][1]) @ (s.base['hand' + t] * [m, 1, 1]))[[0, 2]] for q in qs]) * R.arm
        if loop: way = np.concatenate([way[:-1]] * 7 + [way[:1]]); rest = np.concatenate([rest[:-1]] * 7 + [rest[:1]])
        else: way = np.concatenate([way[:1]] * 2 + [way]); rest = np.concatenate([rest[:1]] * 2 + [rest])
        pull = np.zeros_like(way); pull[1:-1] = (way[2:] - 2 * way[1:-1] + way[:-2]) / dt ** 2; pull = np.stack([np.convolve(np.pad(pull[:, j], 3, mode='edge'), np.ones(7) / 7, 'valid') for j in (0, 1)], 1)
        x, v, row = rest[0].copy(), np.zeros(2), []
        for a, r_ in zip(pull, rest): v = v + dt * (-lag ** 2 * (x - r_) - 2 * loose * lag * v - heavy * a); x = x + dt * v; row.append(x - r_)
        swing[t] = np.array(row[-(N + 1):])

    def hung(style, t, _):
        p = fn(style, t, T); q = p.q; j = min(max(t / dt, 0), N); i = min(int(j), N - 1); Y = two.ry(q['chest'][1])
        for side, m in (('L', 1), ('R', -1)):
            g = share[side]; g = g(t) if callable(g) else g; d = swing[side][i] + (swing[side][i + 1] - swing[side][i]) * (j - i)
            if not loop or out: d = d * smooth(t / (.25 if loop else .05))
            if out: d = d * (1 - smooth((t - (T - out)) / out))
            base = s.base['hand' + side]; w = (Y @ (base * [m, 1, 1])) * R.arm; w[0] += d[0]; w[2] += d[1]; far = np.hypot(w[0], w[2]); most = .80 * R.arm
            if far > .5 * most: w[[0, 2]] *= (.5 * most + .5 * most * np.tanh((far - .5 * most) / (.5 * most))) / far
            full_ = np.linalg.norm(base) * R.arm; w[1] = -np.sqrt(full_ ** 2 - w[0] ** 2 - w[2] ** 2); h = (Y.T @ w) * [m, 1, 1] / R.arm
            q['hand' + side] = q['hand' + side] * (1 - g) + h * g; q['elbow' + side] = q['elbow' + side] * (1 - g) + s.base['elbow' + side] * g
        return p
    return hung, n, loop, more


ease = lambda *k: lambda t: KK(t, *((x, (v,)) for x, v in k))[0]


def waiting(s):
    """Nobody is in there: it sags over the dead leg until that gives way, is jerked upright by the good one, hangs again. Then something makes the head snap up, twice, and it sinks back."""
    return dangle(act(s, [(0, dict(hips=(0, 0, 0), lean=(0, 0, 0), chest=(0, 0, 0), head=(0, 0, 0), jaw=(14,))), (1.05, dict(hips=(-.055, -.02, .02), lean=(1, -2, 4), chest=(4, -3, 5))), (1.30, dict(head=(8, -2, 10), jaw=(8,))),
        (1.62, dict(hips=(-.080, -.055, .03), lean=(3, -4, 7), chest=(10, -7, 10))), (1.75, dict(hips=(-.070, -.155, .05), lean=(8, -6, 9))), (1.84, dict(chest=(22, -10, 14))), (1.93, dict(head=(24, -8, 18), jaw=(30,))), (1.98, dict(hips=(.060, -.005, -.03), lean=(-4, 4, -6))), (2.10, dict(chest=(-12, 8, -12))), (2.24, dict(head=(-8, 10, -14))),
        (2.38, dict(hips=(.035, -.020, -.01), lean=(1, 2, -2))), (2.52, dict(chest=(2, 3, -4))), (2.72, dict(head=(10, 0, 0), jaw=(16,))), (3.28, dict(head=(11, -2, 0), chest=(3, 2, -4), jaw=(16,))), (3.42, dict(head=(-24, -38, 14))), (3.50, dict(chest=(-9, -12, -2), jaw=(32,))), (3.60, dict(head=(-20, -34, 12))), (4.34, dict(head=(-21, -35, 13), chest=(-8, -11, -2), hips=(.045, -.010, -.01), lean=(0, 0, -2))),
        (4.47, dict(head=(-18, 40, -4), openR=(16,))), (4.55, dict(openR=(48,), chest=(-6, 10, -4))), (4.66, dict(openR=(10,), head=(-15, 36, -4))), (4.80, dict(openR=(40,))), (4.98, dict(openR=(16,), jaw=(24,))), (5.30, dict(head=(-14, 34, -2), chest=(-5, 9, -3))), (6.20, dict(hips=(.01, -.012, 0), lean=(1, 1, 0), chest=(5, 2, 2))), (6.45, dict(head=(12, 4, 4), jaw=(10,))), (7.2, {})],
        [('L', 1.78, 1.95, .06, -.10, .05), ('R', 2.02, 2.26, .02, .05, .012), ('L', 5.50, 5.72, 0, 0, .04), ('R', 5.86, 6.20, 0, 0, .012)], loop=True), loose=.16, out=.5)


def lurch(S, frames, spans, lift, pitch, wide, rows, arms, doc=None):
    """Two rounds of steps in one clip, unlike each other. spans, lift: of each foot, for tread; pitch: (lands, leaves, most in the air) of each foot; wide: how far it swings out; rows: channels with keys of their own."""
    base = s.base; feet = dict(L=.75, R=1.)
    def fn(style, t, T):
        u = t / T; q = {c: np.array(ring_of(u, *row)) for c, row in rows.items()}
        for i, side in enumerate('LR'):
            z, y, w, j = tread(u, S, spans[side], lift[side]); a, b, _ = spans[side][j]; land, off, most = pitch[side]; x = 0.
            if w is None: f = ((u - a) % 1) / (b - a); f = 0. if f > 1.001 else f; p = land * (1 - smooth(f / .20)) if land < 0 else land * (1 - smooth(f / .4)); p += off * smooth((f - .55) / .45)
            else: p = two.K(w, (0, off), (.28, most), (.86, land), (1, land)); y = max(y, 1e-5); x = wide[side] * sin(pi * w)
            q['foot' + side] = np.array([base['foot' + side][0] * (feet[side] - 1) + x, y, z - base['foot' + side][2]]); q['toe' + side] = (p, 0)
        return two.full(s, q)
    return dangle((fn, frames + 1, True, dict(stride=round(S * R.leg, 4), speed=round(S * R.leg * 30 / frames, 3))), **arms)


def dragging(s):
    """Falls ahead, is caught by the good leg, sinks into it; then the whole trunk is thrown to the left and back to haul the dead leg after it over the ground. The second fall is deeper than the first."""
    return lurch(2.72, 68, dict(L=[(0, .32, .50), (.52, .84, .54)], R=[(.26, .53, .20), (.79, 1.02, .14)]), dict(L=(.13, .17), R=(.012, .016)), dict(L=(-12, 38, 56), R=(12, 40, 50)), dict(L=.02, R=.09), dict(
        hips=[(.00, (.01, -.055, .10)), (.055, (.03, -.105, .08)), (.17, (.085, .005, -.05)), (.27, (.03, .0, -.07)), (.37, (-.06, -.055, -.01)), (.46, (-.05, -.065, .08)), (.52, (.0, -.09, .14)), (.585, (.035, -.170, .11)), (.70, (.09, .0, -.04)), (.80, (.035, .01, -.08)), (.89, (-.055, -.045, -.01)), (.96, (-.045, -.05, .06))],
        lean=[(.00, (8, -13, 2)), (.14, (0, -2, -8)), (.27, (-4, 14, -6)), (.40, (4, 6, 8)), (.52, (14, -16, 3)), (.66, (1, -2, -9)), (.80, (-5, 16, -6)), (.92, (3, 6, 7))],
        chest=[(.03, (6, 8, 2)), (.10, (17, 11, -3)), (.22, (-9, 0, -17)), (.31, (-11, -14, -9)), (.42, (2, -7, 11)), (.51, (6, 4, 11)), (.63, (30, 14, -4)), (.76, (-10, -2, -19)), (.85, (-12, -16, -9)), (.95, (2, -2, 10))],
        head=[(.15, (16, 4, 6)), (.27, (-8, 0, -10)), (.36, (-12, -8, -4)), (.48, (0, 4, 7)), (.68, (30, 0, 8)), (.81, (-12, 4, -12)), (.91, (-8, -6, -2)), (1.0, (0, 0, 4))],
        jaw=[(.06, (10,)), (.13, (24,)), (.30, (12,)), (.60, (12,)), (.67, (34,)), (.84, (14,))]), dict(loose=.20, heavy=.85))


def hunting(s):
    """A fall that does not end: the trunk hangs far ahead of the legs, which are always too late. The good leg bounds, the dead one is a crutch that swings round in a bow. The left arm already reaches."""
    return lurch(3.12, 36, dict(L=[(0, .22, .38), (.50, .71, .34)], R=[(.265, .455, .20), (.775, .955, .16)]), dict(L=(.24, .18), R=(.06, .09)), dict(L=(-6, 46, 72), R=(8, 42, 52)), dict(L=.0, R=.22), dict(
        hips=[(.00, (.0, -.07, .06)), (.065, (.025, -.14, .04)), (.17, (.06, .0, -.03)), (.25, (.02, .05, -.02)), (.335, (-.05, -.075, -.01)), (.43, (-.04, -.01, .03)), (.50, (.0, -.08, .08)), (.575, (.03, -.20, .05)), (.69, (.07, -.01, -.04)), (.765, (.02, .06, -.03)), (.84, (-.06, -.09, -.01)), (.93, (-.03, -.01, .03))],
        lean=[(.00, (16, -16, 2)), (.14, (8, 0, -8)), (.27, (9, 16, -4)), (.40, (13, 6, 9)), (.50, (19, -18, 3)), (.65, (8, 0, -9)), (.78, (8, 17, -4)), (.90, (13, 5, 8))],
        chest=[(.02, (16, 12, 3)), (.10, (28, 14, -3)), (.22, (10, 0, -18)), (.31, (9, -16, -10)), (.41, (22, -8, 12)), (.52, (20, 8, 8)), (.62, (36, 16, -4)), (.74, (8, -2, -20)), (.82, (8, -18, -8)), (.93, (22, -4, 12))],
        head=[(.15, (-8, 2, 10)), (.28, (-30, 0, -6)), (.40, (-26, -8, -4)), (.50, (-14, 2, 8)), (.67, (-2, 0, 12)), (.80, (-32, 4, -8)), (.92, (-24, -6, 0))],
        jaw=[(.06, (16,)), (.17, (36,)), (.34, (18,)), (.58, (16,)), (.69, (40,)), (.86, (20,))],
        handL=[(.05, (.10, -.36, .72)), (.20, (.16, -.06, .84)), (.38, (.06, -.30, .80)), (.60, (.14, -.52, .62)), (.80, (.18, .02, .82))], elbowL=[(0, (.8, -.4, -.5)), (.5, (.8, -.2, -.6))], openL=[(.1, (20,)), (.25, (48,)), (.55, (14,)), (.8, (50,))]), dict(left=.30, right=1., loose=.24, heavy=.55, lag=6.))


def knocked(s):
    """The blow goes through a body that holds nothing: chest and head are flung back, the arms fly up ahead, it staggers back, then all of it flops forward."""
    return dangle(act(s, [(.07, dict(hips=(-.05, -.08, -.20), lean=(-12, -20, -4))), (.10, dict(chest=(-38, -36, -12), jaw=(38,))), (.14, dict(head=(-42, -30, -16), hips=(-.04, -.10, -.23))), (.18, dict(chest=(-32, -34, -10))), (.30, dict(hips=(.02, -.21, -.18), lean=(10, -6, 4))), (.36, dict(chest=(22, -8, 10))), (.44, dict(head=(26, -2, 12), jaw=(10,))), (.56, dict(hips=(.03, -.08, -.06), lean=(2, 0, -2))), (.64, dict(chest=(-3, 2, -3))), (.8, {})],
        [('L', .03, .18, .03, -.34, .07), ('R', .16, .32, .03, -.20, .012), ('L', .42, .60, 0, 0, .05), ('R', .56, .77, 0, 0, .012)]), loose=.30, heavy=.8, out=.25, lag=6.5)


def raking(s):
    """Sags back and round, the arm trails behind as if forgotten, only the face stays on its prey. Then all of it is thrown: the good leg shoots ahead and the arm is slung round in a wide bow.
    The weight carries on, it spins half round itself and hangs folded over; two heaves bring it up again."""
    h = 22 / 30; tilt = lambda p, y, r_=0: dict(lean=np.array([p, y, r_]) - s.base['lean']); hit = np.array(REACH) / R.leg
    return dangle(act(s, [(.30, dict(hips=(.05, -.08, -.10), handL=(.30, -.88, -.22), openL=(20,)) | tilt(5, 22, 2)), (.36, turn(30, 40, 12)), (.44, gaze(6, 6, -26) | dict(jaw=(8,))),
        (.58, dict(hips=(.08, -.17, -.20), handL=(.56, -.62, -.56), elbowL=(.8, -.1, -1), openL=(-30,)) | tilt(-4, 36, -4)), (.60, turn(14, 70, 2) | gaze(-4, 10, -22) | dict(spotL=(.4, hit[1], hit[2], 0))),
        (.667, dict(handL=(.94, .02, -.02), elbowL=(1, .1, -.3), openL=(50,), jaw=(40,), spotL=(.4, hit[1], hit[2], 0)) | turn(26, 26, 8)), (.70, dict(openL=(50,))),
        (h, dict(hips=(-.02, -.19, .28), handL=(.10, .02, .90), elbowL=(1, .1, -.2), openL=(26,), spotL=(*hit, 1)) | tilt(18, -18, 4) | turn(44, -30, 10) | gaze(8, -4, -10)),
        (.80, dict(hips=(-.06, -.24, .33), handL=(-.62, -.30, .42), elbowL=(1, .1, .2), spotL=(*hit, 0)) | tilt(26, -30, 4)), (.835, dict(openL=(4,)) | turn(64, -76, 4)), (.90, gaze(56, -52, 2) | dict(jaw=(18,))), (.96, dict(hips=(-.07, -.25, .32), handL=(-.50, -.80, .10)) | turn(66, -78, 6) | tilt(27, -31, 5)),
        (1.14, dict(hips=(-.01, -.10, .14)) | tilt(10, -6, -4) | turn(42, -28, 6)), (1.22, dict(hips=(-.04, -.15, .15), handL=(.0, -.94, .22)) | gaze(44, -26, -10)), (1.28, turn(50, -24, 20) | tilt(14, -4, 10)), (1.44, dict(hips=(.03, -.02, -.02)) | turn(30, 4, 12)), (1.50, gaze(14, -10, -34)), (49 / 30, {})],
        [('L', .60, .725, .02, .54, .10), ('R', .78, .98, .03, .30, .014), ('L', 1.04, 1.24, .0, .10, .05), ('R', 1.24, 1.42, 0, 0, .012), ('L', 1.42, 1.58, 0, 0, .03)], hits=[h], by='Cast.L'), left=ease((1.0, 0), (1.25, 1)), right=1., loose=.30, heavy=.7, out=.28, lag=6.)


def lain(s):
    """As it lies in the end: one arm stretched out ahead, the other beside it, legs as they fell."""
    return two.lying(s) | dict(handL=(.20, -.10, .93), elbowL=(1, .25, 0), handR=(.50, -.10, -.72), elbowR=(1, .3, 0), footL=(.14, 0, -.75), footR=(.03, 0, -.60), openL=(6,))


def collapsing(s):
    """It takes the blow and stands, as if it had not noticed. The good leg folds, then the dead one; it kneels, sways with hanging arms, tips over and slams down. An arm creeps ahead once more, clenches and lets go."""
    q = lain(s); d = s.down; up = lambda x: 90 - s.base['chest'][0] + x; knee = dict(kneeL=(.4, -.3, 1), kneeR=(.5, -.3, 1))
    return dangle(act(s, [(.07, dict(hips=(-.03, -.05, -.13), lean=(-8, -14, -2))), (.10, dict(chest=(-30, -24, -12), jaw=(36,))), (.15, dict(head=(-34, -18, -12))), (.34, dict(hips=(.03, -.03, .03), lean=(3, 2, 2), chest=(6, 4, 6))), (.44, dict(head=(16, 2, 8), jaw=(12,))), (.62, dict(hips=(.06, -.03, .02), chest=(-4, 6, -8), kneeL=s.base['kneeL'], kneeR=s.base['kneeR'], toeL=(0, 0), toeR=(0, 0), footL=(0, 0, 0), footR=(0, 0, 0))),
        (.76, dict(hips=(.08, d(.74), .12), lean=(4, 8, -10), toeL=(40, 0), toeR=(14, 0))), (.88, dict(hips=(.05, d(.53), .27), lean=(10, 4, -4), chest=(4, 4, -10), toeL=(58, 0), toeR=(62, 0), footL=(0, 0, 0), footR=(0, 0, 0)) | knee), (.93, dict(hips=(.04, d(.50), .29))), (.99, dict(chest=(26, 0, 8))), (1.07, dict(head=(30, 0, 14), jaw=(26,))),
        (1.30, dict(hips=(.02, d(.52), .24), lean=(0, -4, 4), chest=(-14, -6, 6), footL=(.02, 0, -.06), footR=(.02, 0, -.05))), (1.42, dict(head=(-14, -8, 8), jaw=(20,))), (1.50, dict(chest=(-12, -4, 4), handL=(.10, -.96, .12), handR=(.06, -.97, .04), hips=(.02, d(.52), .25), lean=(4, -2, 4))),
        (1.72, dict(handL=(.20, -.70, .52), handR=(.46, -.70, -.20), head=(6, 0, 0))), (1.80, q | dict(chest=(up(4), 8, 6), head=(6, 30, 30), handL=(.24, -.06, .80), toeL=(100, 8), toeR=(108, 12), openL=(40,))), (1.88, dict(chest=(up(-7), 10, 8), hips=(0, d(.19), .23))), (1.90, dict(head=(24 - s.base['head'][0], 82, 82))), (1.98, dict(chest=(up(0), 8, 6), hips=(0, d(.16), .22), handL=(.26, -.10, .78), openL=(10,))),
        (2.12, dict(handL=(.26, -.10, .78), openL=(10,), chest=(up(0), 8, 6), head=(24 - s.base['head'][0], 82, 82), jaw=(7,))), (2.28, dict(handL=(.10, .34, .86), elbowL=(1, .1, .3), openL=(56,), chest=(up(-16), -6, 2), head=(-4 - s.base['head'][0], 50, 50), jaw=(34,))), (2.40, dict(handL=q['handL'], elbowL=q['elbowL'], openL=(50,), chest=(up(0), 8, 6))), (2.45, dict(head=(24 - s.base['head'][0], 82, 82))), (2.50, dict(openL=(-14,), jaw=(24,))), (2.62, dict(openL=(-14,))), (2.8, q)],
        floor=lambda t: smooth((t - .60) / .24)), left=ease((1.42, 1), (1.66, 0)), right=ease((1.42, 1), (1.66, 0)), loose=.26, heavy=.8, lag=6.)


def folded(out=0.):
    """Hauled up by the hips: the legs already stand, the trunk still hangs down from them, crown to the ground."""
    return dict(lean=np.array([62, -6, 4]) - s.base['lean'], elbowL=s.base['elbowL'], elbowR=s.base['elbowR'], handL=(.04, -.97, .10), handR=(.02, -.98, .06), spotL=(.13, .05, .40, 1), spotR=(.12, .05, .24, 1), jaw=(20,)) | turn(118, -8, 6) | gaze(134, -6, -12)


def unrolling(t, k=1.):
    """From folded() up into the stance: hips, trunk, and last the head, which is left behind, falls back and drops onto the breast."""
    return [(t, dict(hips=(.03, -.10, -.16)) | folded()), (t + .20 * k, dict(hips=(.05, -.12, -.20), spotL=(.13, .05, .34, 1), spotR=(.12, .05, .20, 1)) | gaze(144, 8, -20)), (t + .46 * k, dict(hips=(.02, .015, -.02), lean=(12, 4, -4), spotL=(.13, .40, .30, 0), spotR=(.12, .40, .20, 0)) | turn(92, 8, -2)), (t + .56 * k, gaze(136, 10, 6)), (t + .66 * k, dict(hips=(-.03, .03, .07), lean=(-5, 2, -4)) | turn(44, 4, 6)),
            (t + .78 * k, turn(14, -6, 14) | dict(jaw=(34,))), (t + .88 * k, gaze(-14, -14, -16) | dict(hips=(-.03, -.05, .05), lean=(1, 0, 2))), (t + 1.02 * k, turn(42, 6, 22)), (t + 1.14 * k, gaze(36, 0, -34) | dict(hips=(.02, -.015, -.01), jaw=(10,)))]


def rising(s):
    """Dead again for a moment, then something takes it by the hips: they go up first, the feet scrape after them, the trunk hangs and is unrolled."""
    q = lain(s); d = s.down; up = lambda x: 90 - s.base['chest'][0] + x
    return dangle(act(s, [(0, q | dict(spotL=(.2, .05, 1.1, 0), spotR=(.4, .05, .4, 0))), (.12, q), (.28, dict(spotL=(.2, .05, 1.1, 0), spotR=(.4, .05, .4, 0))), (.20, dict(handL=(.12, .10, .88), openL=(50,), chest=(up(-6), 8, 6))), (.28, dict(handL=(.20, -.10, .80), openL=(4,), chest=(up(2), 4, 6), head=q['head'])),
        (.50, dict(hips=(.02, d(.34), .10), lean=(96, 4, 6), handL=(.22, -.30, .60), handR=(.40, -.30, .30), spotL=(.20, .05, .92, 1), spotR=(.30, .05, .62, 1), elbowL=(1, .3, -.4), elbowR=(1, .5, -.4), footL=(.05, 0, -.52), footR=(.06, 0, -.62), toeL=(88, 6), toeR=(118, 16)) | turn(98, 2, 8) | gaze(78, 30, 20)),
        (.62, dict(footL=(.05, .05, -.30), toeL=(60, 4))), (.72, dict(footL=(.04, 0, -.14), toeL=(30, 0))),
        (.80, dict(hips=(.05, d(.72), -.10), lean=(82, -4, 6), spotL=(.15, .05, .58, 1), spotR=(.18, .05, .40, 1), footR=(.08, .012, -.40), toeR=(64, 10), kneeL=(.6, 0, 1)) | turn(112, -6, 8) | gaze(116, 6, 0)),
        (.98, dict(footL=(.03, 0, -.03), toeL=(0, 0), footR=(.04, .012, -.10), toeR=(22, 4), kneeL=s.base['kneeL'], kneeR=s.base['kneeR'])), *unrolling(1.02, .86),
        (1.10, dict(footR=(0, 0, 0), toeR=(0, 0))), (1.30, dict(footL=(.0, 0, .0))), (64 / 30, {})], floor=lambda t: 1 - smooth((t - .34) / .3)), left=ease((1.2, 0), (1.5, 1)), right=ease((1.2, 0), (1.5, 1)), loose=.22, heavy=.8, out=.30, lag=5.5)


def feeding(s):
    """On its knees over what it has: the face goes down into it, both hands dig, then the whole trunk tears backwards until the piece gives way. It chews, stiffens, listens with its mouth open, and falls on it again."""
    d = s.down; k = dict(hips=(.02, d(.50), .10), lean=(10, 0, 4), footL=(.03, 0, -.06), footR=(.04, 0, -.02), toeL=(62, 4), toeR=(72, 10), kneeL=(.5, -.3, 1), kneeR=(.6, -.3, 1), elbowL=(1, .2, -.5), elbowR=(1, .3, -.4)); grip = lambda x, y, z, w=1.: dict(spotL=(.09 + x, y, z, w), spotR=(.10 - x, y, z - .03, w))
    low = k | turn(104, 6, 6) | gaze(118, 0, -4) | grip(0, .08, .62); return act(s, [(0, low | dict(jaw=(34,), openL=(10,), openR=(10,))), (.14, dict(jaw=(2,))), (.30, turn(108, -8, 0) | gaze(124, -18, 14)), (.44, turn(104, 10, 8) | gaze(118, 20, -18)), (.56, low | dict(jaw=(3,), openL=(4,), openR=(4,))),
        (.70, dict(hips=(.0, d(.54), -.06), lean=(4, -6, 0)) | grip(-.02, .12, .60)), (.80, turn(66, -14, -8) | gaze(70, -34, 16)), (.88, dict(hips=(-.02, d(.57), -.12), lean=(-8, -10, -2), jaw=(1,)) | turn(30, -24, -6) | grip(-.03, .52, .46)), (.94, gaze(-4, -44, 18)), (1.12, turn(34, -20, 0) | gaze(6, -30, 6) | dict(jaw=(14,)) | grip(0, .46, .42)),
        (1.24, gaze(16, -20, -10) | dict(jaw=(2,))), (1.42, gaze(2, -14, -22) | dict(jaw=(16,))), (1.54, gaze(16, -20, -8) | dict(jaw=(2,), hips=(.03, d(.52), -.02), lean=(4, -2, 4)) | turn(48, -10, 10)), (1.76, gaze(4, -10, -26) | dict(jaw=(15,))), (1.88, gaze(20, -10, -12) | dict(jaw=(3,))), (2.16, turn(52, -6, 12) | gaze(26, -4, -20) | dict(jaw=(8,)) | grip(.02, .34, .44)),
        (2.40, gaze(28, -4, -22)), (2.48, turn(30, 22, 0) | dict(hips=(-.02, d(.56), -.02))), (2.52, gaze(-16, 56, 6) | dict(jaw=(28,), openL=(40,), openR=(44,))), (3.10, gaze(-14, 54, 8) | turn(31, 21, 1)), (3.18, gaze(-12, 30, -8)), (3.56, turn(34, 14, 4) | gaze(-10, 28, -10) | dict(jaw=(30,), hips=(.0, d(.55), -.04), lean=(2, 0, 2)) | grip(.03, .40, .42)),
        (3.70, dict(hips=(.02, d(.52), .06))), (3.80, turn(92, 8, 8) | gaze(84, 6, -4) | grip(0, .05, .64)), (3.90, turn(110, 6, 6) | gaze(122, 0, -4)), (4.0, turn(104, 4, 6) | gaze(116, 2, -4) | dict(jaw=(10,)) | grip(.03, .07, .60)), (4.2, turn(107, 6, 2) | gaze(120, 8, 6) | dict(jaw=(26,)) | grip(-.02, .08, .63)), (4.4, turn(103, 6, 8) | gaze(116, -6, -8) | dict(jaw=(4,)) | grip(.03, .07, .60)), (139 / 30, low | dict(jaw=(34,), openL=(10,), openR=(10,)))], loop=True, floor=0.)


def flung(s):
    """No jump: it falls down on the good leg, is flung off it like a sack, arms and head too late for everything, comes down on one leg and one hand and hauls itself up."""
    return aloft_(dangle(act(s, [(.14, dict(hips=(.05, -.20, -.10), lean=(16, 14, 6)) | turn(58, 14, 16)), (.20, dict(hips=(.05, -.30, -.04)) | gaze(48, 6, -10)), (.30, dict(hips=(.03, .02, .10), lean=(10, -14, -4)) | turn(40, -14, 6)), (.36, gaze(60, -8, 6) | dict(jaw=(34,))), (.48, dict(hips=(0, .15, .08), lean=(26, -10, -10)) | turn(38, -26, 2)), (.54, gaze(10, -20, -30)),
        (.68, dict(hips=(-.03, -.08, .02), lean=(14, 6, 6)) | turn(50, -4, 18) | dict(spotL=(.24, .24, .62, 0))), (.80, dict(hips=(.04, -.42, .06), lean=(34, 8, 8)) | turn(90, 10, 14) | dict(spotL=(.22, .06, .58, 1), elbowL=(1, .2, -.4), jaw=(12,))), (.88, dict(hips=(.05, -.46, .06)) | gaze(104, 4, -6)), (.98, dict(spotL=(.22, .06, .58, 1))), (1.10, dict(hips=(.05, -.22, .0), lean=(18, 2, 0)) | turn(64, 0, 10) | dict(spotL=(.22, .30, .54, 0))), (1.20, gaze(58, 0, -8)), (1.32, dict(hips=(.0, .01, .0), lean=(0, 0, -3)) | turn(26, 2, 14)), (1.40, gaze(6, -4, -24)), (46 / 30, {})],
        [('L', .31, .67, .0, .10, .30), ('R', .29, .70, .10, -.22, .20), ('R', 1.02, 1.30, 0, 0, .012), ('L', 1.26, 1.44, 0, 0, .04)]), left=ease((.66, 1), (.74, 0), (1.05, 0), (1.25, 1)), right=1., loose=.24, heavy=1.1, out=.25, lag=5.5))


aloft_ = lambda e: two.aloft(e, s)


def cramped(s):
    """The left arm stands out stiff ahead of it, the hand cramped open, and drags the rest of the body along; a shudder runs from the hand to the head."""
    q = dict(hips=(.03, -.10, .06), lean=(6, -14, 2), handL=(.0, .02, .90), elbowL=(1, .1, -.3), handR=(.20, -.18, .62), elbowR=(1, -.2, -.7), openL=(44,), openR=(-10,), footL=(.02, 0, .20), footR=(.05, 0, -.14), toeR=(18, 6), jaw=(12,)) | turn(30, -30, 10) | gaze(16, -6, -34)
    return act(s, [(0, q), (.70, dict(hips=(.05, -.13, .04), chest=q['chest'] + [5, 3, 4])), (1.08, dict(handL=(.03, -.03, .88), head=q['head'] + [10, 4, -4])), (1.16, dict(handL=(-.03, .13, .93), openL=(62,))), (1.22, dict(chest=q['chest'] + [-13, -8, -8], hips=(.0, -.07, .09))), (1.30, dict(head=q['head'] + [-26, 10, 24], jaw=(36,), handR=(.26, -.02, .56))), (1.42, dict(handL=(.02, .0, .89), openL=(38,))), (1.62, dict(head=q['head'] + [6, -4, -6], jaw=(10,), chest=q['chest'] + [4, 2, 2])), (2.2, q)], loop=True, shake=[('handL', (.006, .02, .0), 7., .9, 1.7), ('head', (2, 2, 3), 6., 1.1, 1.9)])


def clutching(s):
    """Sags back with open arms, then drops with all its weight onto the shoulders ahead. While it holds, the hands stay, and the body behind them wrenches to one side, to the other, and bites."""
    h, e = 23 / 30, 65 / 30; held = dict(hips=(0, -.12, .18), lean=(10, 0, 0), toeR=(22, 0), jaw=(26,), handL=(-.02, .02, .84), handR=(-.02, .02, .84), elbowL=(1, -.5, -.2), elbowR=(1, -.5, -.2), openL=(34,), openR=(34,)) | gaze(2, -4, -11) | turn(37, 2, 7)
    fix = clutch_at(held); keep = lambda w: dict(spotL=(*fix[0], w), spotR=(*fix[1], w)); H = held | keep(1.)
    return act(s, [(.26, dict(hips=(.06, -.10, -.08), lean=(2, 14, 4), handL=(.30, -.80, -.20), handR=(.34, -.82, -.24)) | turn(48, 18, 16)), (.36, gaze(30, 0, -36)), (.52, dict(hips=(.03, -.13, -.24), lean=(-14, 2, -2), handL=(.86, -.12, -.06), handR=(.88, -.22, -.10), elbowL=(1, .1, -.5), elbowR=(1, .1, -.5), openL=(56,), openR=(56,)) | turn(6, -4, 4)), (.60, dict(hips=(.02, -.13, -.26), handL=(.90, .02, -.10), handR=(.92, -.06, -.14), jaw=(38,)) | turn(2, -4, 2) | gaze(-14, -4, -20)),
        (.70, dict(handL=(.30, .16, .80), handR=(.34, .10, .78), hips=(.0, -.06, .06), lean=(8, 0, 0)) | turn(24, 0, 6)), (h, held | keep(1.)), (.86, dict(hips=(0, -.20, .24), lean=(18, 0, 2), openL=(4,), openR=(4,)) | turn(56, 4, 10) | gaze(40, 0, 4) | keep(1.)), (.98, dict(hips=(.04, -.14, .10)) | turn(34, 20, 10) | keep(1.)),
        (1.10, dict(hips=(.08, -.13, .02), lean=(-2, 20, 8)) | turn(20, 34, 16) | gaze(-6, 24, 14)), (1.24, dict(lean=(4, 6, 0)) | turn(28, 10, 4)), (1.36, dict(hips=(-.07, -.17, .04), lean=(2, -20, -6)) | turn(22, -32, -14) | gaze(-10, -22, -30) | dict(jaw=(40,))), (1.50, gaze(-16, -18, -26) | turn(20, -24, -8) | dict(jaw=(44,))), (1.60, dict(hips=(.0, -.20, .26), lean=(20, 0, 0)) | turn(58, 2, 6)), (1.66, gaze(74, 8, 8) | dict(jaw=(2,))),
        (1.78, dict(hips=(.03, -.16, .14)) | turn(46, 14, 12) | gaze(60, 26, -14)), (1.90, turn(48, -12, -2) | gaze(62, -20, 20) | dict(hips=(-.03, -.16, .14))), (2.02, dict(jaw=(4,)) | gaze(40, 0, 0)), (e, H | dict(openL=(34,), openR=(34,))),
        (2.28, dict(hips=(.03, -.16, -.04), lean=(-4, 8, 4), handL=(.20, -.34, .72), handR=(.24, -.44, .64), spotL=(*fix[0], 0), spotR=(*fix[1], 0)) | turn(18, 12, 14)), (2.36, gaze(6, 6, -6)), (2.56, dict(hips=(.05, -.09, .02), handL=(.10, -.92, .30), handR=(.06, -.95, .20), lean=(5, 2, 2), toeR=(10, 0)) | turn(46, 6, 24)), (2.66, gaze(38, 0, -36)), (88 / 30, {})],
        [('L', .56, .75, .02, .34, .07), ('L', 2.22, 2.44, 0, .06, .05), ('R', 2.40, 2.62, .02, .04, .012), ('L', 2.62, 2.84, 0, 0, .04), ('R', 2.70, 2.90, 0, 0, .012)], hits=[h], by='Hands', hold=[h, e])


def clutch_at(q):
    """Where the hands of a pose are, as spots."""
    p = two.full(s, {c: np.atleast_1d(np.array(v, float)) for c, v in (q | dict(footL=(.02, 0, .34), footR=(0, 0, 0))).items()}); W_, P_ = R.world(*R.solve(p)); R.short.clear(); return [(m_ * P_['Hand.' + t][0] / R.leg, P_['Hand.' + t][1] / R.leg + .056, P_['Hand.' + t][2] / R.leg + .088) for t, m_ in (('L', 1), ('R', -1))]


def unearth(s):
    """A hand shoots out of the ground and stands there, falls over, takes hold. Three heaves, each of which sinks back a little, bring up head, breast and hips; it falls across the edge, pushes itself up as the good leg comes out, sags again over the dead one, and is unrolled. The trunk never lies flat: the heap of earth of the game reaches a hand above the hips and would swallow it. All of it stands 1.6 m too deep at the start."""
    d = -1.6 / R.leg; f = lambda u: (0, d * u, 0); a, z = .42, .36; g = lambda x=a, z_=z: (x, .035, z_, 1); feet = lambda u: dict(footL=f(u), footR=f(u)); keys = [
        (0, dict(hips=f(1), handR=s.base['handR'], handL=s.base['handL']) | feet(1)),
        (.40, dict(hips=(0, d * .97, 0), handR=(.10, .20, .40), elbowR=(1, .2, -.2), openR=(-20,)) | feet(.97) | turn(20, 14, 0) | gaze(10, 0, -10)),
        (.50, dict(hips=(0, d * .885, 0), handR=(.04, .99, .06), elbowR=(1, .2, .2), openR=(66,)) | turn(6, 26, -14) | gaze(-8, 10, -24)), (.66, dict(handR=(.0, .99, .10), openR=(60,))), (.78, dict(openR=(20,))), (.90, dict(openR=(60,), handR=(.05, .98, .10), hips=(0, d * .90, 0))), (1.0, dict(spotR=(a - .08, .30, z, 0))),
        (1.10, dict(spotR=g(), openR=(56,), handL=(.14, .20, .40), elbowL=(1, .2, -.2))), (1.22, dict(openR=(8,), hips=(.03, d * .90, 0))), (1.34, dict(hips=(.05, d * .80, 0), handL=(.08, .98, .10), openL=(66,), spotR=g(a, z - .06)) | turn(20, -20, 14) | gaze(-10, -20, -20)), (1.46, dict(spotL=(a, .34, z, 0))), (1.56, dict(spotL=g(), openL=(56,), hips=(.03, d * .84, 0))), (1.70, dict(openL=(10,), hips=(.0, d * .85, .02)) | turn(36, 0, 0) | gaze(40, 0, -10)),
        (1.86, dict(hips=(.0, d * .64, -.05), elbowL=(1, .6, -.5), elbowR=(1, .6, -.5)) | turn(10, 4, 8) | gaze(0, 0, 0)), (1.94, gaze(-34, 6, -16) | dict(jaw=(44,))), (2.10, dict(hips=(.03, d * .69, -.02)) | turn(28, 6, 10)), (2.20, gaze(26, 4, -26) | dict(jaw=(16,))), (2.42, gaze(28, 2, -28) | turn(30, 4, 12) | dict(hips=(.03, d * .69, -.02))), (2.50, gaze(-6, -52, 6)), (2.68, gaze(-4, -50, 8) | dict(jaw=(24,), spotL=g(), spotR=g(a, z - .06), hips=(.02, d * .70, -.02)) | feet(.72)),
        (2.90, dict(hips=(-.03, d * .42, -.08), lean=(24, 0, 0), footL=(.05, d * .50, -.05), footR=(.03, d * .50, -.05)) | turn(38, -10, 6) | gaze(6, -6, -10)), (3.04, dict(hips=(.0, d * .37, -.06), lean=(58, 0, 4), spotL=(.40, .035, .74, .0), spotR=g(a, z), handL=(.16, -.06, .92), jaw=(10,)) | turn(66, 0, 6)), (3.12, turn(68, 0, 8) | gaze(84, 22, 28)), (3.26, turn(62, 4, 6) | gaze(70, 20, 28) | dict(spotL=(.34, .05, .80, .9))),
        (3.36, dict(hips=(.0, d * .33, -.04), footL=(.26, .10, -.06), toeL=(30, 10), kneeL=(1.1, .3, .7))), (3.50, turn(46, 10, -6) | gaze(20, 10, -24) | dict(lean=(34, 0, 0), jaw=(34,)) | dict(footL=(.16, 0, .10), toeL=(0, 0), kneeL=(1., .1, 1), footR=(.05, d * .40, -.12))), (3.66, dict(hips=(.08, d * .16, .02), lean=(50, -4, 6), footR=(.09, d * .20, -.26), toeR=(40, 6), kneeR=(.9, 0, 1), spotL=(.32, .06, .72, 1), spotR=(a, .05, z, 1)) | turn(64, -4, 8) | gaze(80, 6, 0)),
        (3.84, dict(footR=(.09, .035, -.30), toeR=(66, 8), footL=(.12, 0, .10), spotL=(.26, .05, .55, 1), spotR=(.30, .05, .34, 1))), (4.02, dict(hips=(.03, d * .05, -.06), lean=(44, 0, 4), spotL=(.24, .30, .50, 0), spotR=(.26, .30, .34, 0)) | turn(66, 4, 10) | gaze(92, 6, -14)), (4.26, dict(hips=(.03, -.02, -.06), lean=(14, 4, -4)) | turn(58, 8, 2) | gaze(100, 10, 4)), (4.44, dict(hips=(-.03, .03, .07), lean=(-5, 2, -4)) | turn(30, 4, 6) | gaze(62, 4, -4)), (4.54, turn(12, -6, 14) | dict(jaw=(34,))), (4.62, gaze(-14, -14, -16) | dict(hips=(-.03, -.05, .05), lean=(1, 0, 2))), (4.76, turn(42, 6, 22)), (4.90, gaze(36, 0, -34) | dict(hips=(.02, -.015, -.01), jaw=(10,))), (4.08, dict(footR=(.04, 0, -.05), toeR=(6, 0), footL=(.10, 0, .08), kneeL=s.base['kneeL'], kneeR=s.base['kneeR'])), (4.62, dict(footL=(.09, 0, .07), footR=(.03, 0, -.04))), (4.72, dict(footL=(.04, .05, .03))), (4.82, dict(footL=(0, 0, 0), footR=(.03, 0, -.04))), (4.98, dict(footR=(0, 0, 0), toeR=(0, 0), openL=s.base['openL'], openR=s.base['openR'])), (5.2, {})]
    fn, n, loop, more = dangle(act(s, keys, shake=[('handR', (.03, .0, .03), 9., .50, .95), ('hips', (.012, 0, 0), 3., 1.7, 3.0)], rise=-1.6), left=ease((4.2, 0), (4.5, 1)), right=ease((4.2, 0), (4.5, 1)), loose=.22, heavy=.8, out=.3, lag=5.5); return cloak.deep((fn, n, loop, more))


def toppling(s):
    """Both arms go up, the stiff body tips over them like a felled tree, and the hands close on ankles as it hits the ground. There it lies, then gets up."""
    q = two.lying(s); out = dict(openL=(48,), openR=(48,)); shut = dict(openL=(6,), openR=(6,)); d = s.down
    fall = act(s, [(.28, dict(hips=(0, -.03, -.06), lean=(-6, 0, 0), handL=(.24, .10, .84), handR=(.26, -.10, .72), elbowL=(1, -.2, -.4), elbowR=(1, -.2, -.4)) | turn(10, 4, 8) | gaze(6, 0, -14) | out),
                   (.60, dict(hips=(0, .02, -.04), lean=(-10, 0, -4), handL=(.16, .78, .52), handR=(.18, .66, .56), elbowL=(1, -.1, 0), elbowR=(1, -.1, 0), jaw=(30,), toeL=(0, 0), toeR=(0, 0)) | turn(-4, 0, 2) | gaze(-8, 0, -8) | out | turn(-2, -26, 8)),
                   (.70, dict(hips=(0, -.01, .10), lean=(6, 0, -4), toeL=(18, 0), toeR=(18, 0)) | turn(18, -34, 10) | dict(handL=(.10, .42, .88), handR=(.44, .30, .34), elbowR=(1, .2, -.6), openL=(30,))),
                   (.84, dict(hips=(0, d(.60), .30), lean=(46, 0, 0), handL=(.08, .04, .98), handR=(.38, -.10, .62), elbowR=(1, .3, -.4), toeL=(70, 0), toeR=(70, 0), footL=(.03, 0, -.34), footR=(.03, 0, -.30)) | turn(56, -26, 6) | gaze(20, -4, -6) | out),
                   (.95, q | dict(handL=(.06, -.10, .97), handR=(.10, -.10, .97), elbowL=(1, .3, 0), elbowR=(1, .3, 0), jaw=(28,)) | gaze(44, 0, -8) | shut),
                   (1.06, dict(handL=(.10, -.10, .90), handR=(.14, -.10, .90)) | gaze(60, 6, 4) | shut), (1.20, dict(jaw=(12,)) | shut), (1.36, dict(handL=(.16, -.10, .84), handR=(.12, -.10, .88))), (1.70, q | dict(openL=s.base['openL'], openR=s.base['openR']))], floor=lambda t: two.smooth((t - .68) / .24))
    up = two.rising(replace(s, slow=(1.2 / 1.72) ** (1 / .7)))
    return (lambda style, t, T: fall[0](style, t, 1.7) if t < 1.7 else up[0](style, min(t - 1.7, 1.2), 1.2)), 88, False, dict(hits=[.95], by='Hands', air=[.65, .95])


def wading(s):
    """Sinks to the chest, ploughs through the earth with arms and shoulders while head and arms stay above it, and bursts out with both hands ahead."""
    e = -1 / R.leg; deep = .82; at_ = lambda x, y, z: dict(hips=(x, y * e, z)); feet = lambda y: dict(footL=(0, y * e, 0), footR=(0, y * e, 0)); keys = [
        (.24, at_(0, .20, -.02) | dict(lean=(10, 0, 0), handL=(.36, -.70, .56), handR=(.38, -.74, .50), elbowL=(1, .1, -.6), elbowR=(1, .1, -.6), jaw=(20,)) | feet(.0) | turn(46, 0, 10) | gaze(24, 0, -16)),
        (.58, at_(0, .58, 0) | dict(lean=(4, 0, 0), handL=(.62, -.12, .52), handR=(.62, -.24, .46), elbowL=(1, .1, -.6), elbowR=(1, .1, -.6)) | feet(.50) | turn(20, 6, 6) | gaze(4, 0, -14)),
        (.90, at_(0, deep, 0) | feet(deep) | dict(handL=(.20, .22, .86), handR=(.50, -.02, .40), openL=(46,), openR=(46,), jaw=(12,)) | turn(24, -10, 4) | gaze(0, 0, -12))]
    for i in range(5):
        t = 1.12 + .22 * i; a, b_, y = ('L', 'R', 16) if i % 2 else ('R', 'L', -16)
        keys.append((t, at_(.02 * (1 if i % 2 else -1), deep - .05, .02) | {'hand' + a: (.22, .34, .84), 'hand' + b_: (.62, .14, .22), 'elbow' + a: (1, .2, -.3), 'elbow' + b_: (1, .2, -.6)} | turn(28, y, -y * .4) | gaze(0, y * .2, -12)))
    keys += [(2.08, at_(0, .70, -.06) | feet(.78) | dict(handL=(.46, .50, .40), handR=(.46, .46, .40), openL=(60,), openR=(60,), jaw=(30,)) | turn(2) | gaze(-8, 0, -8)),
             (2.20, at_(0, .46, .10) | feet(.58) | dict(handL=(.02, .02, .92), handR=(.02, .00, .92), elbowL=(1, -.4, -.2), elbowR=(1, -.4, -.2), openL=(14,), openR=(14,), jaw=(34,)) | turn(30) | gaze(4, 0, -8)),
             (2.40, at_(0, .42, .10) | feet(.50) | dict(jaw=(20,)) | turn(38) | gaze(8, 0, -10)),
             (2.62, at_(.02, .36, .0) | dict(lean=(26, 0, 0), footL=(.12, .12, .14), footR=(.04, .42 * e, -.06), toeL=(18, 0), kneeL=(1., .1, 1), handL=(.34, -.70, .44), handR=(.40, -.74, .30), elbowL=(1, .2, -.6), elbowR=(1, .2, -.6)) | turn(50) | gaze(14, 0, -14)),
             (2.80, at_(.05, .27, .04) | dict(lean=(26, 0, 0), footL=(.10, 0, .14), footR=(.05, .24 * e, -.12), toeL=(0, 0), toeR=(20, 0)) | turn(52, 6, 6)),
             (2.98, at_(.07, .15, .08) | dict(lean=(14, 0, 0), footL=(.10, 0, .14), footR=(.08, .07, -.16), toeR=(44, 0)) | turn(44, 6, 12)),
             (3.12, at_(.02, .06, .04) | dict(footL=(.06, .03, .08), footR=(.02, 0, -.03), toeR=(4, 0))), (3.30, {})]
    return cloak.deep(act(s, keys, hits=[2.2], by='Hands', shake=[('chest', (0, 3, 3), 3.1, .1, .9)], air=[.9, 2.2]))


grab = clutching(s)
table = {'Striking': raking(s), 'Standing': waiting(s), 'Walking': dragging(s), 'Running': hunting(s), 'Hurt': knocked(s), 'Falling': collapsing(s), 'Rising': rising(s), 'Eating': feeding(s), 'Leaping': flung(s), 'Casting': cramped(s), 'Grab': grab, 'Unearth': unearth(s), 'Lunge': toppling(s), 'Dash': wading(s)}
palm = lambda t: ('Hand.' + t, at['Hand.' + t] + R.palm[t])
two.build(HERE, 'zombie', m, s, table, {'Cast.L': palm('L'), 'Cast.R': palm('R'), 'Mouth': ('Head', b.h(0, 1.600, .134)), 'Back': ('Chest', b.p(0, 1.36, -.120)), 'HeadTop': ('Head', b.h(0, 1.86, .02)), 'Hands': cloak.at_hit(s, grab)},
          dict(height=1.62, shoulder=1.32, radius=.30, mass=65))
