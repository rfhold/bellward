"""Red deer stag. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py"""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import finish
import four
import masses
import herd
import prowl
from motion import K, bump, smooth
from rig import Rig
from shape import Model, color, mix, oval, ring, tube

RUST, WARM, DARK, LEG, PALE, BELLY = color(146, 88, 54), color(160, 101, 64), color(98, 63, 45), color(86, 58, 45), color(205, 174, 134), color(122, 84, 60)
FACE, NOSE, HOOF, EYE, HORN, TIP, INNER = color(126, 83, 58), color(46, 38, 36), color(48, 41, 39), color(20, 15, 14), color(138, 108, 78), color(214, 196, 162), color(170, 130, 106)

J = {'Hips': (None, (0, 1.04, -.46)), 'Spine': ('Hips', (0, 1.06, -.22)), 'Chest': ('Spine', (0, 1.06, .08)), 'Neck': ('Chest', (0, 1.10, .43)), 'Neck2': ('Neck', (0, 1.42, .60)),
     'Head': ('Neck2', (0, 1.75, .71)), 'Jaw': ('Head', (0, 1.665, .80)), 'Tail': ('Hips', (0, 1.13, -.72))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Ear' + s: ('Head', (m * .062, 1.84, .675)),
          'Shoulder' + s: ('Chest', (m * .11, 1.17, .28)), 'Upper' + s: ('Shoulder' + s, (m * .15, .90, .46)), 'Fore' + s: ('Upper' + s, (m * .145, .745, .305)),
          'Cannon' + s: ('Fore' + s, (m * .13, .43, .335)), 'ForeFoot' + s: ('Cannon' + s, (m * .13, .125, .322)),
          'Thigh' + s: ('Hips', (m * .10, 1.02, -.50)), 'Shin' + s: ('Thigh' + s, (m * .155, .77, -.36)), 'Hock' + s: ('Shin' + s, (m * .125, .50, -.655)), 'Foot' + s: ('Hock' + s, (m * .125, .135, -.605))}
LEGS = four.legs(front=(.13, .405), hind=(.125, -.52))


def coat(c, n, i):
    x, y, z = c
    if z < -.55 and y > .86: return PALE, 1
    if y < .80 and n[1] < -.5: return BELLY, 1
    if z > .50 and y > .95 or z > .36 and y > 1.26: return DARK, 1
    if n[1] > .8: return WARM * .86, 1  # darker line along the back
    return (WARM if y > 1.0 else RUST), 1


def leg(c, n, i):
    y = c[1]
    return (RUST if y > .70 else RUST * .78 if y > .58 else LEG), 1


def flat(rgb, tint=0):
    return lambda c, n, i: (rgb, tint)


def face(c, n, i):
    z = c[2]
    if i >= 5: return NOSE, 0
    if i == 4: return FACE * (.72 if n[1] > 0 else 1.25), 1
    return (DARK if n[1] > .55 else FACE), 1


m = Model(11)
HAUNCH = ((0, 0), (.06, .5), (.26, .9), (.52, 1), (.78, .8), (.95, .36), (1, 0))
trunk = [((-.745, 1.09), (-.735, .90), .070), ((-.665, 1.180), (-.67, .80), .155), ((-.50, 1.228), (-.50, .765), .200), ((-.28, 1.208), (-.29, .775), .196), ((-.05, 1.192), (-.06, .705), .228),
         ((.15, 1.208), (.14, .645), .236), ((.31, 1.256), (.34, .628), .208), ((.40, 1.285), (.53, .700), .176), ((.445, 1.37), (.650, .90), .140), ((.50, 1.51), (.705, 1.17), .112),
         ((.555, 1.65), (.750, 1.39), .092), ((.61, 1.77), (.785, 1.57), .078), ((.66, 1.82), (.80, 1.67), .062)]
WIDE, HIGH, LOW = (1.05, 1.08, 1.1, 1.02, 0.98, 1.14, 1.28, 1.34, 1.36, 1.34, 1.24, 1.12, 1.05), (0, 0.01, 0.012, 0, 0, 0.015, 0.035, 0.045, 0.05, 0.05, 0.04, 0.02, 0.01), (0, 0, 0, -0.07, -0.03, 0.03, 0.05, 0.06, 0.07, 0.07, 0.06, 0.03, 0)   # where the mass sits: share of the width, and how far back and belly stand out
trunk = [((a[0], a[1] + u), (b[0], b[1] - d), w * k) for (a, b, w), k, u, d in zip(trunk, WIDE, HIGH, LOW)]
m.shell('Body', [ring(a, b, w, HAUNCH) for a, b, w in trunk],
        [mix('Hips', 'Spine', t) for t in (0, 0, .1, .5)] + [mix('Spine', 'Chest', .35), mix('Spine', 'Chest', .85), {'Chest': 1}, mix('Chest', 'Neck', .3), mix('Chest', 'Neck', .75), {'Neck': .85, 'Neck2': .15}, mix('Neck', 'Neck2', .75), mix('Neck2', 'Head', .3), mix('Neck2', 'Head', .8)],
        coat, rough=.007, caps=(.012, 0))


# the deep neck: three heavy masses of hair, each over the one below it
hair = lambda k: lambda c, n, i: (DARK * k * ((1.25 if n[1] > .45 else 1.08), .92, .78)[i], 1)
masses.pelt(m, 'Mane', ((.30, 1.18), (.42, 1.20), (.60, 1.12)), ((.30, .87), (.48, .765), (.68, .85)), 3, .050, .07, hair(.92), seed=5)
masses.pelt(m, 'Mane', ((.38, 1.36), (.52, 1.40), (.70, 1.30)), ((.36, 1.10), (.56, .96), (.75, 1.06)), 3, .056, .10, hair(1.06), seed=8)
masses.pelt(m, 'Mane', ((.50, 1.58), (.62, 1.64), (.76, 1.56)), ((.48, 1.34), (.64, 1.22), (.79, 1.30)), 3, .046, .08, hair(1.22), seed=11)
masses.muscle(m, 'Muscles', 'Body', 1.030, -.500, .215, .185, .046, [{'Hips': .5, 'Thigh.L': .5}] * 3, lambda c, n, i: (WARM if n[1] > .35 else RUST if n[1] > -.2 else RUST * .8, 1), tilt=-14)
masses.muscle(m, 'Muscles', 'Body', 1.040, .270, .220, .130, .040, [{'Chest': .5, 'Shoulder.L': .5}] * 3, lambda c, n, i: (WARM if n[1] > .35 else RUST if n[1] > -.2 else RUST * .8, 1), tilt=-18)

skull = [((.625, 1.835), (.715, 1.665), .050), ((.675, 1.888), (.765, 1.655), .080), ((.755, 1.880), (.825, 1.640), .086), ((.845, 1.812), (.875, 1.640), .060), ((.945, 1.742), (.955, 1.632), .042), ((1.02, 1.700), (1.025, 1.605), .044), ((1.062, 1.668), (1.055, 1.608), .032)]
SKULL = ((0, 0), (.02, .52), (.26, 1), (.62, .86), (.96, .5), (1, 0))
m.shell('Head', [ring(a, b, w, SKULL) for a, b, w in skull], {'Head': 1}, face, rough=.002, caps=(0, .006))
JAW = ((0, 0), (.0, .9), (.55, 1), (1, .5), (1, 0))
m.shell('Jaw', [ring(a, b, w, JAW) for a, b, w in (((.775, 1.690), (.79, 1.615), .052), ((.88, 1.650), (.885, 1.592), .042), ((.98, 1.622), (.98, 1.575), .030), ((1.035, 1.612), (1.03, 1.580), .022))],
        {'Jaw': 1}, lambda c, n, i: ((PALE if n[1] < -.4 else FACE) * .62, 1), rough=.001)
m.shell('Eyes', [oval(x, y, z, rx, rz, 4) for x, y, z, rx, rz in ((.074, 1.822, .772, .004, .010), (.080, 1.802, .780, .010, .024), (.076, 1.782, .788, .005, .012))], {'Head': 1}, flat(EYE), mirror=True)
ear = [(.055, 1.838, .672), (.105, 1.865, .650), (.165, 1.888, .628), (.225, 1.893, .612)]
m.shell('Ears', tube(ear, (.018, .036, .034), 4, flat=.38, up=(0, -.5, 1)), [{'Head': .4, 'Ear.L': .6}, {'Ear.L': 1}, {'Ear.L': 1}, {'Ear.L': 1}], lambda c, n, i: ((INNER * .8 if n[2] > .4 else DARK), 1), mirror=True)
m.shell('Tail', [oval(0, y, z, a, b, 5) for y, z, a, b in ((1.145, -.715, .026, .020), (1.09, -.765, .036, .024), (1.00, -.785, .032, .020))] + [np.array([[0, .925, -.782]])], [mix('Hips', 'Tail', .5)] + [{'Tail': 1}] * 3, lambda c, n, i: (DARK if n[2] < 0 else PALE, 1), rough=.003)

fore = [oval(*q) for q in ((.080, 1.175, .29, .03, .05), (.150, 1.04, .325, .070, .130), (.164, .885, .375, .070, .142), (.150, .765, .335, .056, .095), (.138, .63, .322, .042, .056), (.131, .50, .333, .030, .036), (.130, .435, .340, .034, .040),
                          (.130, .37, .332, .024, .027), (.130, .20, .324, .021, .025), (.130, .128, .322, .028, .033), (.130, .070, .350, .022, .027))]
m.shell('Legs', fore, [{'Shoulder.L': 1}, {'Shoulder.L': 1}, mix('Shoulder.L', 'Upper.L', .5), {'Upper.L': .55, 'Fore.L': .45}, {'Fore.L': 1}, {'Fore.L': 1}, mix('Fore.L', 'Cannon.L', .5), {'Cannon.L': 1}, {'Cannon.L': 1}, mix('Cannon.L', 'ForeFoot.L', .5), {'ForeFoot.L': 1}],
        leg, rough=.0025, mirror=True)
hind = [oval(*q) for q in ((.060, 1.165, -.49, .03, .06), (.140, 1.03, -.490, .078, .165), (.162, .885, -.465, .078, .182), (.150, .765, -.455, .058, .140), (.138, .655, -.535, .042, .086, 6, 14), (.128, .565, -.612, .030, .052, 6, 22), (.125, .495, -.655, .032, .044, 6, 10),
                          (.125, .42, -.640, .024, .030), (.125, .21, -.612, .021, .025), (.125, .138, -.605, .028, .033), (.125, .075, -.577, .022, .027))]
m.shell('Legs', hind, [mix('Hips', 'Thigh.L', .5), {'Thigh.L': 1}, {'Thigh.L': 1}, mix('Thigh.L', 'Shin.L', .5), {'Shin.L': 1}, {'Shin.L': 1}, mix('Shin.L', 'Hock.L', .5), {'Hock.L': 1}, {'Hock.L': 1}, mix('Hock.L', 'Foot.L', .5), {'Foot.L': 1}],
        leg, rough=.0025, mirror=True)
four.hooves(m, (.13, .405), (.125, -.52), .028, .090, .078, flat(HOOF))

# the antlers sweep out and back beside the head and rise in a wide bowl; three strong tines each, none across the face
beam = [(.040, 1.86, .700), (.105, 1.955, .640), (.240, 2.060, .560), (.410, 2.200, .510), (.540, 2.380, .510), (.565, 2.560, .560), (.500, 2.720, .630)]
bone = lambda c, n, i: (TIP * .96 if i >= 4 else HORN * (1.0 + .11 * i), 0)
tip = lambda c, n, i: ((HORN * 1.15, HORN * 1.5, TIP)[i], 0)
m.shell('Antlers', tube(beam, (.050, .046, .044, .042, .040, .030), 5), {'Head': 1}, bone, rough=.002, mirror=True)
for path, r in (([(.080, 1.915, .665), (.165, 1.945, .760), (.235, 2.020, .860), (.255, 2.150, .930)], .034), ([(.330, 2.130, .530), (.420, 2.150, .650), (.480, 2.230, .760), (.470, 2.370, .830)], .034), ([(.555, 2.440, .520), (.650, 2.500, .440), (.700, 2.620, .400), (.670, 2.780, .420)], .032)):
    m.shell('Tines', tube(path, (r, r * .90, r * .66), 4), {'Head': 1}, tip, rough=.001, mirror=True)


# ---- movement

from math import sin
HOME = dict(neck=(-7,), neck2=(-2,), head=(7,), ears=(2, 2))
SOFT = dict(Tail=(8, 0))
merge = lambda *keys: sorted((k for q in keys for k in q), key=lambda k: k[0])
CHEW = lambda t, n, d=.16: [(t + d * i, dict(jaw=((1, 6)[i % 2], 0, (-4, 4)[i % 2]))) for i in range(n)]
UP = dict(neck=(-16,), neck2=(-8,), head=(14,), ears=(-8, -8))           # what he does first, whatever comes after


def listening():
    """A king who is afraid. The head goes up at once and stays; only the ears work. One forefoot has forgotten to come down, and then it stamps."""
    keys = [(.55, HOME | dict(at=(0, 0, 0), LF=(0,) * 6)), (.66, UP | dict(neck=(-16, 14), neck2=(-8, 14), head=(14, 12), at=(0, .010, -.008))), (1.05, dict(ears=(-8, -8))), (1.15, dict(ears=(40, -8))), (1.30, dict(ears=(-8, -8))), (1.55, dict(LF=(0,) * 6, at=(0, .010, -.008))), (1.78, dict(LF=(0, .15, .05, 34, 62), at=(-.018, .008, -.012))), (1.90, dict(neck=(-16, 14), neck2=(-8, 14), head=(14, 12))), (2.0, dict(neck=(-16, -12), neck2=(-8, -14), head=(14, -12), ears=(-8, 30))), (2.45, dict(LF=(0, .17, .05, 36, 66), at=(-.018, .008, -.012), ears=(-8, -8))), (2.54, dict(LF=(0,) * 6, at=(0, -.012, 0))), (2.64, dict(at=(0, .004, 0))), (3.05, dict(neck=(-16, -12), neck2=(-8, -14), head=(14, -12))), (3.45, HOME | dict(at=(0, 0, 0)))]
    return prowl.play(merge(keys, [(2.56, dict(tail=(0, 0))), (2.66, dict(tail=(40, 14))), (2.80, dict(tail=(30, -14))), (2.98, dict(tail=(0, 0)))]), 4., home=HOME, loop=True)


def browsing():
    """Two bites, and the head is up again with the grass hanging out of the mouth: was there something? He does not chew until he knows."""
    low = dict(at=(0, -.030, .02), hips=(2, 0, 0), spine=(2, 0), chest=(12, 0, 0), neck=(98, 0), neck2=(46, 0), head=(-82, 0, 0), jaw=(2,), ears=(16, 16), LF=(0, 0, .14, 0, 0, -5), RF=(0, 0, -.08, 4, 0, 4)); up = UP | dict(at=(0, 0, 0), hips=(0, 0, 0), spine=(0, 0), chest=(0, 0, 0), jaw=(1,), LF=low['LF'], RF=low['RF'])
    keys = [(0, low)] + [k for t, m in ((.10, 1), (.52, -.6)) for k in ((t + .10, dict(neck=(98, 6 * m), jaw=(11,))), (t + .19, dict(jaw=(1,), head=(-82, 0, 0))), (t + .30, dict(neck=(92, 5 * m), head=(-68, 0, 4 * m))))]
    keys += [(1.10, low), (1.36, up | dict(neck=(-18, 8), neck2=(-8, 10), head=(14, 8))), (2.15, up | dict(neck=(-18, 8), neck2=(-8, 10), head=(14, 8))), (2.26, up | dict(neck=(-14, -8), neck2=(-6, -10), head=(12, -8))), (3.20, up | dict(neck=(-14, -8), neck2=(-6, -10), head=(12, -8), ears=(2, 2))), (3.80, low), (4., low)]
    return prowl.play(merge(keys, CHEW(2.30, 6), [(1.6, dict(ears=(30, -8))), (1.8, dict(ears=(-8, 26))), (1.95, dict(ears=(-8, -8)))]), 4., loop=True)


WALK, RUN = (1.12, 34), (2.56, 16)


def striding():
    """He carries the crown and knows it: the neck goes ahead with every step, the knees come high, each hoof hangs a moment before it is put down."""
    sp = herd.spans(34, 21 / 34, 0, .5, 8 / 34, 25 / 34); n = lambda a, x, y: [(a, x), (a + .25, y), (a + .5, x), (a + .75, y)]
    return prowl.gait(style, *WALK, sp, (.150, .105), dict(at=[(.05, (.004, -.045, .006)), (.31, (.018, -.026, -.004)), (.55, (-.004, -.045, .006)), (.81, (-.018, -.026, -.004))], hips=[(.05, (.4, -4, 0)), (.31, (-.4, 0, 3)), (.55, (.4, 4, 0)), (.81, (-.4, 0, -3))], spine=[(.05, (0, 3, 0)), (.55, (0, -3, 0))], chest=[(.28, (0, 2, -1)), (.78, (0, -2, 1))],
        neck=n(.24, (4, 0), (-12, 0)), neck2=n(.28, (2, 0), (-3, 0)), head=n(.30, (2, 0), (12, 0)), ears=[(.1, (4, -4)), (.6, (-4, 4))], tail=[(.2, (4, 7)), (.7, (4, -7))]), reach=dict(LF=.02, RF=.02, LH=.0, RH=.0), back=((26, 72), (22, 48)), blade=9., fold=74)


def fleeing_():
    """Not a gallop, a row of leaps: the head is far back, the antlers lie along the neck, the hind legs throw him over things that are not there."""
    sp = herd.spans(16, 4 / 16, 0, 2 / 16, 7 / 16, 9 / 16)
    return prowl.gait(style, *RUN, sp, (.22, .22), dict(at=[(.10, (0, -.085, 0)), (.28, (0, .035, .01)), (.44, (0, -.055, .006)), (.62, (0, -.080, 0)), (.86, (0, .060, -.01))], hips=[(.05, (-9,)), (.36, (0,)), (.60, (12,)), (.88, (0,))], spine=[(.12, (7, 0)), (.40, (-6, 0)), (.66, (-3, 0)), (.92, (8, 0))], chest=[(.12, (4,)), (.40, (-5,)), (.66, (-2,)), (.92, (5,))],
        neck=[(.12, (2,)), (.38, (-16,)), (.64, (10,)), (.90, (-6,))], neck2=[(.18, (-4,)), (.70, (4,))], head=[(.12, (12,)), (.40, (24,)), (.66, (6,)), (.92, (18,))], ears=[(0, (40, 40)), (.5, (48, 48))], tail=[(.1, (58, 0)), (.6, (76, 0))]), reach=dict(LF=.03, RF=.03, LH=.05, RH=.05), back=((34, 84), (30, 70)), blade=13., brief=(3, 3), fold=80, peak=(.45, .45), out=dict(LH=.02, RH=.02))


def vaulting():
    """The head goes up, then he is gone upwards: all four legs drawn in under him, over it with a hand's breadth to spare, and he lands already looking back."""
    leg = lambda y, z, p, f, x=0: (x, y, z, p, f)
    keys = [(.10, dict(at=(0, -.01, 0), neck=(-20, 0), neck2=(-8, 0), head=(14, 0), **herd.NONE)), (.26, dict(at=(0, -.150, -.07), hips=(-3, 0, 0), spine=(8, 0), chest=(5, 0, 0), neck=(-2, 0), head=(8, 0), ears=(20, 20))), (.30, dict(LF=(0,) * 6, RF=(0,) * 6)), (.3667, dict(at=(0, .06, .04), hips=(-22, 0, 0), spine=(-3, 0), chest=(-4, 0, 0), neck=(-8, 0), head=(16, 0), LF=leg(.34, .10, 74, 96), RF=leg(.31, .07, 70, 92), LH=leg(0, 0, 30, 0), RH=leg(0, 0, 30, 0), tail=(70, 0))),
            (.52, dict(at=(0, .30, .06), hips=(-4, 0, 0), spine=(5, 0), chest=(3, 0, 0), neck=(6, 0), neck2=(2, 0), head=(6, 0), LF=leg(.50, .14, 76, 98), RF=leg(.48, .10, 74, 96), LH=leg(.40, .06, 70, -10), RH=leg(.38, .02, 72, -10))), (.68, dict(at=(0, .10, .04), hips=(16, 0, 0), spine=(-2, 0), chest=(2, 0, 0), neck=(-14, 0), neck2=(-6, 0), head=(18, 0), LF=leg(.03, .08, 0, 0), RF=leg(.06, .04, 0, 4), LH=leg(.44, -.14, 66, -10), RH=leg(.42, -.18, 68, -10))), (.74, dict(LF=leg(0, .08, 0, 0), RF=leg(0, .04, 0, 0))), (.83, dict(at=(0, -.110, .03), hips=(5, 0, 0), spine=(5, 0), chest=(6, 0, 0), neck=(8, 0), LH=leg(0, 0, 0, 0), RH=leg(0, 0, 0, 0), tail=(40, 0))), (.90, dict(LF=leg(.03, .03, 14, 18), at=(0, -.03, 0), neck=(-14, 10), neck2=(-4, 12), head=(12, 8))), (.97, dict(LF=(0,) * 6, RF=(0,) * 6))]
    return prowl.play(keys, 1., home=HOME)


def fencing():
    """The crown comes down like a gate, goes in low, and is thrown up and to the side with all that hangs on it."""
    keys = [(.12, UP | dict(at=(0, .0, -.03), **herd.NONE)), (.30, dict(at=(0, -.075, -.115), hips=(-4, 0, 0), spine=(6, 0), chest=(6, 0, 0), neck=(66, 6), neck2=(26, 4), head=(24, 0, 6), ears=(48, 48))), (.36, dict(LF=(0, .10, .04, 34, 48))), (.476, dict(at=(0, -.080, .150), hips=(5, 0, 0), spine=(-1, 0), chest=(9, 0, 0), neck=(76, 0), neck2=(18, 0), head=(20, 0, 0), LF=(0, 0, .20, 0, 0, -9), RF=(0, 0, 0, 16), LH=(0, 0, 0, 26), RH=(0, 0, 0, 22), tail=(-10, 0))), (.70, dict(RF=(0,) * 6, at=(0, -.050, .070), hips=(-3, 0, 3), spine=(-1, 4), chest=(-2, 7, -3), neck=(-6, 18), neck2=(-14, 10), head=(-16, 8, -26), jaw=(6,))), (.84, dict(at=(0, -.02, .04), LF=(0, 0, .20, 0, 0, -9), LH=(0,) * 6, RH=(0,) * 6, neck=(-18, 6), neck2=(-8, 4), head=(10, 4, -8), jaw=(0,))), (.94, dict(LF=(0, .08, .09, 28, 40), at=(0, -.01, .01))), (1.04, dict(LF=(0,) * 6, ears=(-6, -6), hips=(0, 0, 0), chest=(0, 0, 0)))]
    return prowl.play(keys, 34 / 30, home=HOME)


def roaring():
    """Autumn: neck out, antlers on his back, and the whole trunk is pressed empty in one long roar and three short ones."""
    base = dict(at=(0, -.03, .01), hips=(-1, 0, 0), chest=(4, 0, 0), neck=(26, 0), neck2=(-10, 0), head=(-34, 0), jaw=(6,), ears=(34, 34), LF=(0, 0, .10, 0, 0, -6), RF=(0, 0, .02), tail=(10, 0)); out = lambda j, m: dict(at=(0, -.05, .045), hips=(1, 0, 0), chest=(6, 0, 0), neck=(22, 5 * m), neck2=(-14, 4 * m), head=(-44, 3 * m), jaw=(j,))
    keys = [(0, base), (.22, out(26, 1)), (.80, out(24, -1)), (1.02, base | dict(jaw=(8,)))] + [k for t, m in ((1.12, -1), (1.38, 0), (1.64, 1)) for k in ((t + .07, out(26, m)), (t + .17, base | dict(jaw=(7,))))] + [(2., base)]
    return prowl.play(keys, 2., loop=True, shake=[('chest', (.8,), 13, .2, .95), ('head', (1.0,), 13, .2, .95)])


def recoiling():
    keys = [(.06, dict(neck=(-20, 0), neck2=(-10, 0), head=(16, 0), ears=(50, 50), **herd.NONE)), (.14, dict(at=(-.035, -.05, -.10), hips=(4, 5, 6), spine=(6, -5), chest=(-3, -6, 3), neck=(-22, -16), neck2=(-10, -10), head=(4, -12, 14), jaw=(14,), LF=(0, .13, .03, 38, 56), tail=(50, 0))), (.27, dict(at=(-.02, -.075, -.05), hips=(-1, 2, -2), chest=(3, 0, 0), neck=(4, 6), neck2=(2, 4), head=(10, 4, -5), LF=(0,) * 6, RH=(0, .05, -.02, 20, 0), jaw=(2,))), (.40, dict(at=(0, .006, 0), hips=(0, 0, 0), chest=(0, 0, 0), spine=(0, 0), RH=(0,) * 6, neck=(-14, 0), neck2=(-6, 0), head=(12, 0), ears=(0, 0), tail=(10, 0)))]
    return prowl.play(keys, 16 / 30, home=HOME)


LIES = dict(Hips=(-5.5, 0, 0), Chest=(0, 1.5, 0), Neck=(0, 5, 0), Head=(0, 0, 0))
SINK = dict(LH=(0, 0, 0, 0), RH=((0, 0, 8), 0, 0, 0), RF=((0, 0, 8), 0, 0, 0), LF=((0, 0, 3), 0, 0, 0))
def lies(p, w):
    """Dead, the hip lies on its side as low as the chest, which rests on the thick mane; the legs above sink onto the ones below."""
    p.add(**{b: tuple(w * x for x in a) for b, a in LIES.items()})
    for leg, d in SINK.items():
        if leg in p.limp:
            z = lambda q: q if isinstance(q, tuple) else (q, 0, 0); share, a = p.limp[leg]
            p.limp[leg] = (share, [tuple(i + w * j for i, j in zip(z(x), z(y))) for x, y in zip(a, d + (0,) * (len(a) - len(d)))])


def stag_down():
    """The head goes up as if he would run. The hind legs do run, one leap on the spot, but the forelegs are not there any more."""
    keys = [(.12, UP | dict(at=(0, .02, -.02), hips=(-3, 0, 0), neck=(-24, 0), head=(20, 0), jaw=(10,), ears=(40, 40), **herd.NONE)), (.34, dict(at=(0, -.16, .03), hips=(9, 0, 4), spine=(2, 0), chest=(3, 0, 0), neck=(-8, -8), neck2=(-6, -8), head=(14, -4, -8), LF=herd.kneel(.75), RF=herd.kneel(.6), LH=(0, 0, 0, 24), RH=(0, 0, 0, 20))), (.50, dict(at=(0, -.29, .06), hips=(15, 0, -3), chest=(2, 0, -2), neck=(18, 6), neck2=(6, 8), head=(2, 0, 8), LF=herd.kneel(1.), RF=herd.kneel(1.), tail=(30, 0))), (.70, dict(at=(.01, -.36, .03), hips=(3, 0, -8), chest=(3, 0, 0), neck=(6, 8), neck2=(0, 6), head=(6, 0, 10), jaw=(6,), LH=(.03, 0, .06, 14), RH=(.03, 0, .08, 14)))]
    return herd.dying(keys, (.66, 1.12), home=HOME, limp=1.8, bounce=.03, after=lambda p, t: (lies(p, K(t, (.80, 0), (1.16, 1), (9, 1))), p.add(Neck=(-7 * bump(t, .92, 1.26), 0), Tail=(20 * bump(t, .9, 1.2), 0))))


def stag_up():
    def more(p, t, T):
        lies(p, K(t, (0, 1), (.34, 0), (9, 0)))
        p.add(Neck=(-10 * bump(t, .25, .9), 8 * bump(t, .5, 1.2)), Neck2=(0, 8 * bump(t, .5, 1.2)), Head=(0, 0, 16 * sin(26 * t) * bump(t, 1.35, 1.85)), Tail=(34 * bump(t, .9, 1.6), 0))
    return herd.getting(herd.homing(herd.behind_first(style, sit=-.30, heave=14), HOME, 0, .3), ((0, 0), (.30, .26), (.62, .50), (1.05, .60), (1.30, .78), (1.52, .91), (57 / 30, 1)), more)


def clips(s):
    return herd.soften(dict(Standing=(listening(), 121, True, {}), Eating=(browsing(), 121, True, {}), Walking=striding(), Running=fleeing_(), Leaping=(vaulting(), 31, False, dict(air=[12 / 30, 19 / 30])), Striking=(fencing(), 35, False, dict(hits=[16 / 30])), Casting=(roaring(), 61, True, {}), Hurt=(recoiling(), 17, False, {}), Falling=(stag_down(), 40, False, {}), Rising=(stag_up(), 58, False, {})), SOFT)


rig = Rig(J, LEGS)
style = four.Style(size=1.25, rig=rig, dead=((0, 20, 0), (0, 4, 0), (10, -30, 45)))
anchors = {'Cast.L': ('Head', (.36, 2.69, .67)), 'Cast.R': ('Head', (-.36, 2.69, .67)), 'Mouth': ('Head', (0, 1.605, 1.045)), 'Back': ('Spine', (0, 1.20, -.08)), 'HeadTop': ('Head', (0, 2.80, .62))}
finish.build(HERE, 'stag', m, rig, clips, style, anchors, dict(height=1.9, shoulder=1.25, radius=.42, mass=180))
