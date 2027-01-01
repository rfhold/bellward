"""Bull. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
All weight in front: hump over the shoulders, short thick neck with a dewlap, low broad head with curls on the forehead, thick horns to the side and forward; the hindquarters are light. Dark brown to black, brown along the back, pale ring round the muzzle."""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import four
import horned
import masses
import herd
import prowl
from motion import K, bump, smooth
from rig import Rig
from shape import Model, color, mix, oval, ring

COAT, BACK, SHADE, BLACK, CURL, PALE = color(72, 52, 42), color(96, 68, 51), color(57, 43, 37), color(45, 36, 33), color(54, 40, 34), color(158, 140, 116)
NOSE, HOOF, EYE, HORN, TIP, INNER = color(46, 39, 38), color(42, 37, 35), color(20, 15, 14), color(166, 150, 122), color(62, 53, 47), color(98, 74, 62)

there = horned.Skull(.985, 1.370, 57, 1.12); on = horned.Skull(0, 0, 57, 1.12 * 1.14); on.o = np.array(there(.412, -.120)) - np.array(on(.412, -.120))   # the head is larger than life; it grows about the mouth
J = {'Hips': (None, (0, 1.08, -.45)), 'Spine': ('Hips', (0, 1.08, -.18)), 'Belly': ('Spine', (0, .86, -.05)), 'Chest': ('Spine', (0, 1.10, .14)), 'Neck': ('Chest', (0, 1.13, .55)), 'Neck2': ('Neck', (0, 1.18, .80)),
     'Head': ('Neck2', on(.020, -.100, 0.)), 'Jaw': ('Head', on(.110, -.140, 0.)), 'Tail': ('Hips', (0, 1.190, -.775)), 'Tail2': ('Tail', (0, .880, -.850))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Ear' + s: ('Head', on(.050, -.060, m * .100)),
          'Shoulder' + s: ('Chest', (m * .17, 1.20, .34)), 'Upper' + s: ('Shoulder' + s, (m * .235, .88, .575)), 'Fore' + s: ('Upper' + s, (m * .225, .72, .39)),
          'Cannon' + s: ('Fore' + s, (m * .198, .40, .425)), 'ForeFoot' + s: ('Cannon' + s, (m * .192, .135, .415)),
          'Thigh' + s: ('Hips', (m * .13, 1.03, -.50)), 'Shin' + s: ('Thigh' + s, (m * .185, .77, -.34)), 'Hock' + s: ('Shin' + s, (m * .150, .52, -.665)), 'Foot' + s: ('Hock' + s, (m * .145, .14, -.615))}
FRONT, HIND = (.192, .515), (.145, -.515)

m = Model(44)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)

CROUP = ((0, 0), (.004, .18), (.10, .66), (.30, .98), (.54, .94), (.80, .66), (.96, .32), (1, 0))
BARREL = ((0, 0), (.004, .16), (.09, .58), (.32, .92), (.58, 1), (.82, .80), (.96, .40), (1, 0))
HUMP = ((0, 0), (.008, .18), (.09, .52), (.30, .92), (.54, 1), (.78, .76), (.95, .36), (1, 0))
NECK = ((0, 0), (.012, .30), (.10, .66), (.30, .98), (.50, 1), (.72, .66), (.88, .24), (1, 0))  # ends below in the dewlap
trunk = [((-.800, 1.140), (-.765, .900), .068, CROUP), ((-.745, 1.232), (-.735, .790), .162, CROUP), ((-.600, 1.275), (-.600, .735), .216, CROUP), ((-.420, 1.285), (-.420, .700), .230, CROUP), ((-.200, 1.290), (-.200, .635), .258, BARREL), ((.020, 1.325), (.020, .570), .305, BARREL),
         ((.200, 1.405), (.210, .525), .332, HUMP), ((.360, 1.480), (.380, .505), .326, HUMP), ((.500, 1.505), (.560, .510), .296, HUMP), ((.630, 1.492), (.735, .560), .262, NECK), ((.760, 1.455), (.875, .690), .226, NECK), ((.880, 1.415), (.970, .860), .186, NECK), ((.960, 1.375), (.995, .990), .142, NECK)]
WIDE, HIGH, LOW = (0.92, 0.86, 0.84, 0.86, 0.96, 1.1, 1.24, 1.36, 1.46, 1.46, 1.4, 1.32, 1.3), (0, -0.02, -0.02, -0.01, 0, 0.03, 0.07, 0.1, 0.1, 0.07, 0.04, 0.02, 0.01), (0, -0.02, -0.03, -0.03, 0, 0.02, 0.03, 0.04, 0.05, 0.06, 0.07, 0.06, 0.03)   # where the mass sits: share of the width, and how far back and belly stand out
trunk = [((a[0], a[1] + u), (b[0], b[1] - d), w * k, out) for (a, b, w, out), k, u, d in zip(trunk, WIDE, HIGH, LOW)]
rows = []
for i, (a, b, w, out) in enumerate(trunk):
    r = ring(a, b, w, out); n = len(r)
    for k in range(n):
        j = min(k, n - k)
        if i == 4 and j in (3, 4): r[k, 0] *= .92  # flank drawn in
        if 0 < j < n // 2: r[k] += m.rng.uniform(-.011, .011, 3)
    rows.append(r)


def coat(c, n, i):
    x, y, z = abs(c[0]), c[1], c[2]
    if i >= 9: return (SHADE if n[1] > .35 else BLACK), 1
    if n[1] > .62 and i < 9:  # brown along the back, lost in the black of the neck
        w = (1, 1, 1, .95, .85, .65, .42, .22, .08)[i]; return BACK * w + SHADE * (1 - w), 1
    if y < .78 or n[1] < -.4: return BLACK * 1.06, 1
    return (COAT if i < 6 else SHADE * 1.08), 1


m.shell('Body', rows, [{'Hips': 1}, {'Hips': 1}, {'Hips': 1}, {'Hips': 1}, mix('Hips', 'Spine', .5), mix('Spine', 'Chest', .25), mix('Spine', 'Chest', .8), {'Chest': 1}, mix('Chest', 'Neck', .3), {'Neck': .85, 'Neck2': .15}, mix('Neck', 'Neck2', .6), mix('Neck2', 'Head', .25), mix('Neck2', 'Head', .75)], coat, caps=(.014, .006))

hang = lambda k: lambda c, n, i: (CURL * k * ((1.14 if n[1] > .45 else 1.), .92, .78)[i], 1)
masses.pelt(m, 'Curls', ((.30, 1.08), (.55, 1.10), (.84, 1.04)), ((.27, .80), (.52, .74), (.80, .78)), 4, .055, .095, hang(.92), seed=3)
masses.pelt(m, 'Curls', ((.25, 1.32), (.52, 1.36), (.86, 1.26)), ((.19, 1.03), (.48, .97), (.84, 1.00)), 5, .064, .100, hang(1.0), seed=4)
masses.pelt(m, 'Curls', ((.36, 1.50), (.55, 1.575), (.74, 1.47)), ((.20, 1.27), (.50, 1.22), (.82, 1.24)), 5, .066, .100, hang(1.12), seed=5)
masses.muscle(m, 'Muscles', 'Body', 1.020, -.520, .230, .180, .040, [{'Hips': .5, 'Thigh.L': .5}] * 3, lambda c, n, i: (BACK if n[1] > .35 else COAT if n[1] > -.2 else SHADE, 1), tilt=-12)

SKULL = ((0, 0), (0, .66), (.20, 1), (.52, .94), (.84, .66), (1, .32), (1, 0))
skull = [((-.026, -.030), (.030, -.170), .110), ((.030, .026), (.080, -.206), .156), ((.110, .030), (.140, -.200), .162), ((.185, .016), (.200, -.174), .122), ((.275, -.004), (.278, -.140), .084), ((.345, -.008), (.345, -.126), .084), ((.392, -.012), (.388, -.120), .086), ((.428, -.040), (.418, -.106), .060)]


def face(c, n, i):
    if i >= 6 or i == 5 and n[2] > .6: return NOSE, 0
    if i == 5: return PALE, 1
    if i == 4: return COAT * .8 + PALE * .2, 1
    return (COAT if on.up(n) > .5 else BLACK * 1.1), 1


m.shell('Head', on.rings(skull, SKULL), {'Head': 1}, face, rough=.002, caps=(0, .006))
JAW = ((0, 0), (0, .9), (.55, 1), (1, .5), (1, 0))
m.shell('Jaw', on.rings([((.140, -.130), (.156, -.224), .078), ((.240, -.120), (.248, -.190), .066), ((.325, -.112), (.326, -.166), .060), ((.385, -.108), (.381, -.152), .054), ((.410, -.108), (.404, -.138), .036)], JAW), {'Jaw': 1}, lambda c, n, i: (BLACK * 1.1 if i < 2 else PALE * .8, 1), rough=.0015)
four.patch(m, 'Head', on, [(.172, -.050), (.152, -.066), (.124, -.062), (.108, -.040), (.126, -.022), (.156, -.028)], (.003, .007), EYE, 0, 'Eyes')
four.patch(m, 'Head', on, [(.414, -.040), (.398, -.052), (.380, -.038), (.396, -.026)], (.002, .003), NOSE * .5, 0, 'Nostrils')
horned.ear(m, on(.050, -.066, .096), (.92, -.14, -.26), .058, .215, .028, SHADE, INNER)
m.shell('Curls', [ring(on(-.070, .008), on(-.040, -.080), .070, SKULL), ring(on(-.014, .066), on(.006, -.070), .108, SKULL), ring(on(.060, .074), on(.070, -.040), .096, SKULL), ring(on(.130, .056), on(.126, .000), .062, SKULL)] + [np.array([on(.176, .030, 0.)])], {'Head': 1}, flat(CURL, 1), rough=.010)

line = [(.080, 1.385, .985), (.270, 1.395, .955), (.440, 1.400, .990), (.545, 1.450, 1.105), (.560, 1.540, 1.250)]
horned.horn(m, line, (.082, .080, .070, .052, .024), 10, lambda c, n, i: (TIP if i >= 7 else HORN * (.86 if i < 2 else 1), 0), front=(0, 1, 0), flat=.95)

m.shell('Tail', [oval(0, 1.215, -.755, .036, .030, 5), oval(0, 1.110, -.822, .028, .022, 5), oval(0, .880, -.850, .018, .017, 5), oval(0, .680, -.850, .016, .015, 5), oval(0, .585, -.850, .042, .034, 5), oval(0, .480, -.850, .032, .028, 5), np.array([[0, .385, -.848]])],
        [mix('Hips', 'Tail', .5), {'Tail': 1}, mix('Tail', 'Tail2', .5)] + [{'Tail2': 1}] * 4, lambda c, n, i: (BLACK if i >= 3 else COAT, 1), rough=.002)


def leg(c, n, i):
    y = c[1]
    if y > .80: return (COAT if y > .92 and c[2] < 0 else SHADE), 1
    return (SHADE * .5 + BLACK * .5 if y > .42 else BLACK), 1


fore = [(.140, 1.230, .330, .040, .080), (.205, 1.060, .385, .082, .160, 6, 8), (.246, .890, .465, .092, .160, 6, 4), (.232, .750, .425, .082, .122), (.214, .600, .405, .062, .078), (.202, .460, .422, .050, .055), (.198, .400, .430, .054, .058),
        (.196, .340, .422, .041, .043), (.193, .210, .416, .038, .041), (.192, .135, .417, .048, .052), (.192, .050, .457, .035, .038)]
hind = [(.070, 1.160, -.500, .040, .080), (.146, 1.020, -.520, .076, .170, 6, 10), (.184, .885, -.490, .088, .190, 6, 8), (.178, .760, -.475, .074, .150, 6, 6), (.164, .645, -.548, .054, .095, 6, 14), (.153, .575, -.625, .043, .062, 6, 22), (.150, .515, -.660, .047, .058, 6, 10),
        (.148, .430, -.648, .037, .042), (.146, .230, -.622, .034, .039), (.145, .140, -.615, .043, .049), (.145, .050, -.575, .032, .035)]
horned.limbs(m, fore, hind, leg, rough=.004)
four.hooves(m, FRONT, HIND, .058, .134, .094, flat(HOOF))


# ---- movement

from math import sin

HOME = dict(neck=(22,), neck2=(4,), head=(-10,), tail=(-4,))     # the head hangs in front of the shoulders, lower than the hump, and he looks up from under his brow
BROW, BUTT = there(.090, .070, 0.), (0., .5585, 1.1608)          # the forehead, and where it is at the butt, from the rules
SOFT = dict(Belly=(5, 7), Tail2=(12, -14))


def brooding():
    """A wall that breathes. The whole mass goes slowly from one forefoot to the other, the head swings after it and stops with one horn towards you; he blows, and the tail strikes like a whip."""
    left = dict(at=(.024, -.012, 0), hips=(0, 0, 1), chest=(1, 0, 2.6)); right = dict(at=(-.024, -.012, 0), hips=(0, 0, -1), chest=(1, 0, -2.6))
    keys = [(0, dict(ears=(0, 0), belly=(0, 0))), (.8, left | dict(neck=(25, -6), neck2=(4, -5), head=(-10, -4, -4), ears=(8, 24), belly=(3, 0))), (1.6, left | dict(neck=(30, -9), neck2=(6, -7), head=(-8, -5, -8), belly=(-3, 0))), (1.72, dict(head=(-16, -5, -8), jaw=(5,))), (1.9, dict(head=(-7, -5, -8), jaw=(0,), belly=(4, 0))), (2.6, right | dict(neck=(24, 7), neck2=(4, 6), head=(-10, 5, 5), ears=(26, 6))), (3.3, right | dict(neck=(20, 9), neck2=(3, 8), head=(-12, 6, 7), ears=(-4, -4), belly=(-3, 0))), (4.2, dict(at=(-.008, -.006, 0), chest=(0, 0, -.6), belly=(3, 0), neck=(20, 2))), (5., {})]
    tail = [(1.0, dict(tail=(-2, 0), tail2=(0, 0))), (1.25, dict(tail=(14, 22), tail2=(8, 36))), (1.52, dict(tail=(16, -20), tail2=(12, -38))), (1.85, dict(tail=(-3, 0), tail2=(0, 6))), (3.4, dict(tail=(-3, 0), tail2=(0, 0))), (3.62, dict(tail=(12, -20), tail2=(8, -34))), (3.95, dict(tail=(-3, 3), tail2=(0, 5)))]
    return prowl.play(sorted(keys + tail, key=lambda k: k[0]), 5., home=HOME, loop=True)


def cropping():
    """He eats like a machine: the muzzle sweeps from one side to the other, and with each sweep a mouthful is torn off; nobody makes him look up."""
    low = dict(at=(0, -.030, .01), hips=(2, 0, 0), spine=(2, 0), chest=(9, 0, 0), neck=(66, 0), neck2=(24, 0), head=(-44, 0, 0), LF=(0, 0, .10, 0, 0, -5), RF=(0, 0, -.07, 4, 0, 3), LH=(0, 0, -.03), RH=(0, 0, .04), jaw=(3,), ears=(10, 10), tail=(-4, 0))
    keys = [(0, low)]
    for i, m in enumerate((1, -1, 1)): t = .12 + 1.05 * i; keys += [(t + .25, dict(neck=(65, 9 * m), neck2=(24, 8 * m), head=(-43, 5 * m, 5 * m), jaw=(9,), chest=(9, 2 * m, 1.5 * m))), (t + .38, dict(jaw=(2,))), (t + .55, dict(neck=(60, 5 * m), head=(-34, 2 * m, 9 * m), jaw=(2,))), (t + .72, dict(jaw=(8, 0, 4 * m), neck=(63, 3 * m), head=(-40, 0, 2 * m))), (t + .88, dict(jaw=(2, 0, 0)))]
    keys += [(3.42, dict(neck=(40, -6), neck2=(12, -5), head=(-22, -6, -6), jaw=(2, 0, 0), chest=(5, 0, 0), ears=(-4, 20)))] + [(3.55 + .16 * i, dict(jaw=((2, 8)[i % 2], 0, (6, -6)[i % 2]))) for i in range(6)] + [(4.35, dict(neck=(40, -8), neck2=(12, -6), head=(-22, -7, -6))), (5., low)]
    tail = [(1.4, dict(tail=(-3, 0), tail2=(0, 0))), (1.65, dict(tail=(14, -20), tail2=(8, -34))), (1.95, dict(tail=(14, 20), tail2=(8, 34))), (2.25, dict(tail=(-3, 0), tail2=(0, -4)))]
    return prowl.play(sorted(keys + tail, key=lambda k: k[0]), 5., loop=True)


WALK, RUN, CHARGE = (.94, 40), (1.70, 20), (3.31, 16)


def rolling():
    """He walks from the shoulders: each forefoot is set down and all the weight rolls on it, the shoulder blade comes up, and the low head swings to that side like a hammer; the narrow behind only follows."""
    sp = herd.spans(40, 26 / 40, 0, .5, 10 / 40, 30 / 40)
    return prowl.gait(style, *WALK, sp, (.095, .070), dict(at=[(.02, (-.010, -.050, .008)), (.30, (.034, -.064, -.002)), (.52, (.010, -.050, .008)), (.80, (-.034, -.064, -.002))], hips=[(.05, (.5, -2, .5)), (.30, (-.5, 0, .8)), (.55, (.5, 2, -.5)), (.80, (-.5, 0, -.8))], chest=[(.32, (1.5, -4, 4.4)), (.57, (-.5, 0, 0)), (.82, (1.5, 4, -4.4)), (.07, (-.5, 0, 0))],
        neck=[(.36, (31, 8, -2)), (.61, (24, 0, 0)), (.86, (31, -8, 2)), (.11, (24, 0, 0))], neck2=[(.40, (6, 6)), (.90, (6, -6))], head=[(.42, (-14, 4, -3)), (.67, (-9, 0)), (.92, (-14, -4, 3)), (.17, (-9, 0))], ears=[(.1, (6, 12)), (.6, (12, 6))], tail=[(.1, (-3, -6)), (.6, (-3, 6))], tail2=[(.25, (0, -10)), (.75, (0, 10))], belly=[(.35, (3, 0, 3)), (.85, (3, 0, -3))]),
        reach=dict(LF=.02, RF=.02, LH=.02, RH=.02), wide=dict(LF=.01, RF=.01, LH=-.02, RH=-.02), out=dict(LF=.035, RF=.035), back=((26, 54), (22, 40)), blade=9., fold=52)


def trotting():
    """A heavy trot that shakes the ground: two feet, two feet, all of the front falling into each step, head low and level."""
    sp = herd.spans(20, 8 / 20, 0, .5, .5, 0); two = lambda a, x, y: [(a, x), (a + .25, y), (a + .5, x), (a + .75, y)]
    return prowl.gait(style, *RUN, sp, (.15, .13), dict(at=two(.18, (0, -.085, .006), (0, -.026, -.006)), hips=[(.18, (.5, -2, 1)), (.43, (-1, 0, 0)), (.68, (.5, 2, -1)), (.93, (-1, 0, 0))], chest=[(.20, (2, 3, -2.6)), (.45, (-1, 0, 0)), (.70, (2, -3, 2.6)), (.95, (-1, 0, 0))], neck=[(.24, (36, -3)), (.49, (26, 0)), (.74, (36, 3)), (.99, (26, 0))], neck2=two(.28, (9, 0), (4, 0)), head=two(.30, (-14, 0), (-8, 0)), jaw=[(0, (3,))],
        ears=[(0, (22, 22))], tail=two(.2, (24, 0), (16, 0)), tail2=[(.35, (6, 14)), (.85, (6, -14))], belly=two(.24, (-6, 0), (5, 0))), reach=dict(LF=.01, RF=.01, LH=.03, RH=.03), wide=dict(LH=-.02, RH=-.02), back=((30, 66), (26, 50)), blade=10., fold=58)


def charging():
    """The horns are at the height of your belly and do not move. Behind them the hind legs reach far under him, throw him, and the mass of the shoulders flies over the forelegs."""
    n, n2, hd = style.low; sp = herd.spans(16, 3 / 16, 0, 2 / 16, 7 / 16, 9 / 16); hold = lambda x: (n + x, 0)
    return prowl.gait(style, *CHARGE, sp, (.17, .19), dict(at=[(.06, (0, -.105, .0)), (.30, (0, -.075, .0)), (.58, (0, -.120, .0)), (.86, (0, -.055, .0))], hips=[(.06, (-7, 0, 1)), (.32, (0, 0, 0)), (.60, (8, 0, -1)), (.86, (0, 0, 0))], spine=[(.10, (3, 0)), (.42, (-3, 0)), (.90, (7, 0))], chest=[(.12, (3, 0)), (.42, (1, 0)), (.62, (6, 0)), (.92, (4, 0))], neck=[(.05, hold(-3)), (.55, hold(1))], neck2=[(0, (n2, 0))], head=[(.05, (hd + 2, 0)), (.55, (hd - 2, 0))], jaw=[(0, (5,))],
        ears=[(0, (44, 44))], tail=[(.15, (46, 6)), (.65, (60, -6))], tail2=[(.3, (-10, 12)), (.8, (14, -12))], belly=[(.1, (-6, 0)), (.6, (6, 0))]), reach=dict(LF=.0, RF=.02, LH=.06, RH=.07), wide=dict(LH=-.03, RH=-.03), back=((34, 80), (32, 72)), blade=12., brief=(3, 3), fold=70, peak=(.42, .42))


def winding(run):
    """The warning, made for one who stands in front: the horns go down and the hump comes up behind them; one forehoof tears the ground, the head swings with it, once, and again harder; then he sinks back on his hocks, everything still, and goes."""
    n, n2, hd = style.low; T = 1.5; go = T - .27; a, b = .30, .74
    scrape = lambda t, d, m: [(t, dict(RF=(0,) * 6)), (t + .11, dict(RF=(0, .15, .17, 36, 60, -8), chest=(9, 3 * m, 3), neck=(n - 3, 9 * m), head=(hd, 5 * m, 8 * m))), (t + .17, dict(RF=(0, .012, .19, 0, 10, -12))), (t + .33, dict(RF=(0, .004, -d, 40, 14, 10), at=(.034, -.085, -.045), chest=(11, -2 * m, 4), neck=(n + 4, -9 * m), head=(hd + 4, -5 * m, -8 * m), belly=(5, 0))), (t + .42, dict(RF=(0, .02, -d + .04, 30, 20, 6)))]
    keys = [(.22, dict(at=(.030, -.055, -.03), hips=(2, 0, 0), spine=(2, 0), chest=(8, 0, 3), neck=(n, 0), neck2=(n2, 0), head=(hd, 0, 0), ears=(40, 40), jaw=(4,), belly=(0, 0), tail=(20, 0), **herd.NONE))] + scrape(a, .17, 1) + scrape(b, .24, -1) + [(1.24, dict(at=(0, -.150, -.155), hips=(-5, 0, 0), spine=(7, 0), chest=(9, 0, 0), neck=(n + 6, 0), neck2=(n2, 0), head=(hd + 6, 0, 0), RF=(0, .0, .0), belly=(-4, 0), tail=(36, 0), tail2=(10, 0), ears=(50, 50))), (9., {})]
    lash = [(.45, dict(tail=(26, 24), tail2=(6, 34))), (.80, dict(tail=(28, -24), tail2=(8, -36))), (1.08, dict(tail=(30, 18), tail2=(8, 26)))]
    first = prowl.play(sorted(keys + lash, key=lambda k: k[0]), 9., home=HOME)

    def fn(s, t, _):
        if t <= go: return first(s, t, 9.)
        p = horned.toward(first(s, go, 9.), run(s, 0., CHARGE[1] / 30), smooth((t - go) / (T - go))); p.turns.setdefault('Jaw', (0, 0, 0))
        for leg, lead in (('LF', 0), ('RF', .03), ('LH', .12), ('RH', .09)):
            if t < T: p.feet[leg]['y'] = p.feet[leg].get('y', 0) + .08 * s.size * bump(t, go + lead, T)
            if t < T and t <= go + lead: p.feet[leg] = first(s, go, 9.).feet[leg]
        return p
    return fn


def heaving():
    """Too heavy to fly. He bows down, heaves the front over with a jerk of the horns, drags the behind after it with the legs hanging, and the landing drives him to his knees almost."""
    leg = lambda y, z, p, f: (0, y, z, p, f)
    keys = [(.28, dict(at=(0, -.130, -.05), hips=(-1, 0, 0), spine=(5, 0), chest=(6, 0, 0), neck=(40, 0), neck2=(12, 0), head=(-6, 0), ears=(20, 20), **herd.NONE)), (.40, dict(at=(0, -.030, .0), hips=(-15, 0, 0), spine=(-2, 0), chest=(-2, 0, 0), neck=(4, 0), neck2=(0, 0), head=(-4, 0), LF=leg(.20, .06, 64, 70), RF=leg(.16, .04, 60, 62), LH=(0, 0, 0, 14), RH=(0, 0, 0, 14))), (.4667, dict(at=(0, .040, .03), hips=(-14, 0, 0), LF=leg(.27, .07, 66, 76), RF=leg(.25, .05, 66, 74), LH=leg(0, 0, 36, 0), RH=leg(0, 0, 36, 0), tail=(20, 0))),
            (.64, dict(at=(0, .130, .03), hips=(0, 0, 0), spine=(3, 0), chest=(4, 0, 0), neck=(20, 0), neck2=(6, 0), head=(-10, 0), LF=leg(.20, .13, 40, 46), RF=leg(.18, .10, 42, 48), LH=leg(.16, -.10, 60, -8), RH=leg(.14, -.13, 60, -8), tail=(44, 0), belly=(-6, 0))), (.8333, dict(at=(0, -.015, .02), hips=(10, 0, 0), spine=(2, 0), chest=(2, 0, 0), neck=(18, 0), LF=leg(.01, .06, 0, 0), RF=leg(0, .03, 0, 0), LH=leg(.17, .0, 46, -10), RH=leg(.15, -.03, 46, -10))),
            (.98, dict(at=(0, -.165, .02), hips=(3, 0, 0), spine=(5, 0), chest=(8, 0, 0), neck=(46, 0), neck2=(12, 0), head=(-6, 0), jaw=(9,), LF=leg(0, .06, 0, 0), RF=leg(0, .03, 0, 0), LH=(0,) * 6, RH=(0,) * 6, tail=(4, 0), tail2=(24, 0), belly=(9, 0))), (1.13, dict(at=(0, -.02, 0), hips=(0, 0, 0), chest=(0, 0, 0), spine=(0, 0), neck=(16, 0), LF=leg(.03, .03, 12, 14), jaw=(2,), belly=(-3, 0))), (1.24, dict(**herd.NONE, belly=(0, 0)))]
    return prowl.play(keys, 38 / 30, home=HOME)


def hooking():
    """He lowers the head, comes in under you with all his weight, and then the neck, which is the strongest part of him, throws horn and man up over the shoulder."""
    e = style.hit
    keys = [(.20, dict(at=(0, -.060, -.075), hips=(-2, 0, 0), spine=(4, 0), chest=(6, 0, 0), neck=(44, 7), neck2=(18, 6), head=(16, 4, 10), ears=(36, 36), tail=(16, 0), **herd.NONE)), (.55, dict(at=(0, -.105, -.145), hips=(-4, 0, 0), spine=(6, 0), chest=(8, 0, 0), neck=(48, 9), neck2=(20, 7), head=(20, 4, 14), LF=(0, .06, .05, 18, 24), tail=(30, 0))), (.68, dict(at=(0, -.11, -.05), LF=(0, .07, .12, 14, 20, -8), neck=(50, 4), head=(18, 2, 8))), (e, dict(at=(0, -.10, .10), hips=(2, 0, 0), spine=(-1, 0), chest=(9, 0, 0), neck=(50, 0), neck2=(16, 0), head=(8, 0, 0), LF=(0, 0, .16, 0, 0, -8), LH=(0, 0, 0, 24), RH=(0, 0, 0, 24), tail=(44, 0), belly=(7, 0))),
            (.98, dict(at=(-.012, -.060, .040), hips=(-2, 0, 2), spine=(-2, 0), chest=(-7, -5, -4), neck=(-10, -14), neck2=(-10, -10), head=(-14, -6, -22), jaw=(14,), LF=(0, 0, .16, 0, 0, 0), tail=(50, 14), tail2=(20, 16), belly=(-6, 0))), (1.14, dict(at=(0, -.030, .04), chest=(0, 0, 0), neck=(4, -10), neck2=(-2, -8), head=(-12, -4, -14), LH=(0,) * 6, RH=(0,) * 6)), (1.34, dict(at=(0, -.02, .01), hips=(0, 0, 0), spine=(0, 0), neck=(28, 2), neck2=(5, 0), head=(-10, 0), jaw=(3,), LF=(0, .05, .07, 20, 24), belly=(0, 0))), (1.46, dict(LF=(0,) * 6, ears=(20, 20))), (1.6, dict(ears=(0, 0)))]
    return prowl.play(herd.sure(style, keys, e, 'Head', BROW, BUTT, HOME), 1.6, home=HOME)


def menacing():
    """He makes himself broad: hump up, horns down, and swings them slowly from side to side, breathing so that the flanks go."""
    n, n2, hd = style.low; base = dict(at=(0, -.050, -.03), hips=(2, 0, 0), spine=(3, 0), chest=(7, 0, 0), neck=(n - 2, 0), neck2=(n2 - 4, 0), head=(hd - 8, 0), ears=(34, 34), jaw=(4,), tail=(14, 0), LF=(.05, 0, .06, 0, 0, -5), RF=(.05, 0, -.02, 0, 0, 0), LH=(.02,), RH=(.02,)); sway = lambda t, m, b: (t, dict(at=(.026 * m, -.054, -.03), chest=(7, 0, 3 * m), neck=(n, 12 * m), neck2=(n2 - 4, 9 * m), head=(hd - 6, 6 * m, 9 * m), belly=(b, 0)))
    return prowl.play(sorted([(0, base), sway(.5, 1, 6), (1., base | dict(belly=(-4, 0))), sway(1.5, -1, 6), (2., base), (.3, dict(tail=(24, 22), tail2=(6, 30))), (.7, dict(tail=(24, -22), tail2=(6, -34))), (1.3, dict(tail=(16, 10), tail2=(2, 14)))], key=lambda k: k[0]), 2., loop=True)


def shrugging():
    """It hardly moves him. The skin jumps, the head goes round to the place with a horn first, and he snorts."""
    keys = [(.10, dict(at=(-.022, -.022, -.018), chest=(3, -3, -3), neck=(14, -10), neck2=(0, -6), head=(-14, -6, 8), jaw=(9,), ears=(40, 40), belly=(7, 0, -5), tail=(14, 0), **herd.NONE)), (.26, dict(at=(-.014, -.045, -.02), chest=(5, 4, 1), neck=(32, 16), neck2=(8, 12), head=(-4, 8, 14), jaw=(3,), belly=(-4, 0, 3))), (.42, dict(at=(0, -.018, 0), chest=(1, 0, 0), neck=(27, 5), neck2=(5, 4), head=(-12, 2, 3), belly=(2, 0, 0))), (.6667, dict(ears=(0, 0), belly=(0, 0, 0)))]
    return prowl.play(keys, 20 / 30, home=HOME)


def foundering():
    """The forelegs go first. He is down on both knees and still pushes, the horns plough the ground, the hind legs shove him on; then they give too and the whole hill slides over."""
    knee = herd.kneel
    keys = [(.16, dict(at=(0, -.03, -.02), chest=(-2, 0, 2), neck=(6, 5), neck2=(-4, 4), head=(-16, 0, 8), jaw=(16,), ears=(36, 36), **herd.NONE)), (.40, dict(at=(0, -.15, .03), hips=(5, 0, 0), spine=(1, 0), chest=(1, 0, 0), neck=(26, 0), neck2=(6, 0), head=(-20, 0, 0), jaw=(8,), LF=knee(.7), RF=knee(.6))), (.58, dict(at=(0, -.195, .08), hips=(7, 0, 0), chest=(0, 0, 0), neck=(32, -3), neck2=(6, 0), head=(-34, 0, -5), LF=knee(1.), RF=knee(1.), LH=(0, 0, 0, 18), RH=(0, 0, 0, 18), belly=(6, 0), tail=(16, 0))), (.84, dict(at=(.01, -.205, .125), hips=(7, 0, -3), neck=(30, 5), head=(-32, 0, 6), LH=(0, 0, 0, 26), RH=(0, 0, 0, 24), belly=(-3, 0), tail=(28, 0))), (1.02, dict(at=(.02, -.25, .125), hips=(4, 0, -10), neck=(28, 6), neck2=(6, 2), belly=(4, 0)))]
    return herd.dying(keys, (.98, 1.50), home=HOME, limp=2.2, bounce=.02, after=lambda p, t: p.add(Neck=(-4 * bump(t, 1.25, 1.62), 0), Tail=(0, 10 * bump(t, 1.2, 1.63)), Belly=(0, 0, 9 * bump(t, 1.3, 1.63))))


def heaved():
    """Like all cattle he gets up behind first: the croup goes up, he hangs on his knees with the horns at the ground, blows, and then sets one forefoot after the other."""
    def more(p, t, T): p.add(Neck=(8 * bump(t, 1.2, 1.9), 0), Head=(-10 * bump(t, 1.2, 1.9), 0), Jaw=(9 * bump(t, 1.55, 1.8), 0), Tail=(0, 26 * sin(7 * t) * bump(t, 1.2, 2.6)), Tail2=(0, 34 * sin(7 * t - .8) * bump(t, 1.2, 2.7)), Belly=(8 * bump(t, .9, 1.25) - 6 * bump(t, 2.1, 2.5), 0))
    rise = herd.behind_first(style, sit=-.21, heave=20)
    return herd.getting(rise, ((0, 0), (.60, .27), (1.22, .53), (1.70, .57), (2.10, .74), (2.28, .77), (2.62, .92), (86 / 30, 1)), more)


def stamping():
    """He gathers himself, the whole front goes up with the horns thrown back, hangs, and comes down with both hooves at once; the shock runs through him from the hooves to the tail."""
    e = style.crash; arm = lambda y, z, p, f: (0, y, z, p, f)
    keys = [(.26, dict(at=(0, -.095, -.05), hips=(3, 0, 0), spine=(5, 0), chest=(7, 0, 0), neck=(42, 0), neck2=(10, 0), head=(0, 0), ears=(34, 34), **herd.NONE)), (.70, dict(at=(0, -.055, -.085), hips=(-24, 0, 0), spine=(-3, 0), chest=(-4, 0, 0), neck=(4, 0), neck2=(-4, 0), head=(6, 0), jaw=(10,), LF=arm(.44, .10, 62, 80), RF=arm(.40, .07, 60, 78), LH=(0,) * 6, RH=(0,) * 6, tail=(6, 0), belly=(5, 0))), (.86, dict(at=(0, -.050, -.080), hips=(-26, 0, 0), neck=(0, 0), LF=arm(.47, .13, 44, 62), RF=arm(.45, .10, 44, 62))),
            (e, dict(at=(0, -.105, .045), hips=(4, 0, 0), spine=(3, 0), chest=(7, 0, 0), neck=(40, 0), neck2=(8, 0), head=(-6, 0), LF=(0,) * 6, RF=(0,) * 6, tail=(30, 0), belly=(-7, 0))), (1.09, dict(at=(0, -.150, .035), hips=(3, 0, 0), chest=(10, 0, 0), neck=(52, 0), neck2=(12, 0), head=(-2, 0), jaw=(14,), tail=(48, 0), tail2=(20, 0), belly=(10, 0))), (1.24, dict(at=(0, -.100, .02), jaw=(3,), belly=(-6, 0), tail2=(40, 0))), (1.50, dict(at=(0, -.02, 0), hips=(0, 0, 0), spine=(0, 0), chest=(0, 0, 0), neck=(18, 5), neck2=(3, 4), head=(-12, 2, 4), belly=(2, 0), tail=(4, 0), tail2=(-8, 0))), (1.8, dict(ears=(0, 0), belly=(0, 0)))]
    return prowl.play(keys, 1.8, home=HOME)


def reeling():
    """He ran into something that did not give way. Legs apart, the head hangs at the knees and swings round, the body goes after it a little too late, and twice a hoof has to be set anew so that he does not fall."""
    base = dict(at=(0, -.085, -.02), hips=(2, 0, 0), spine=(3, 0), chest=(6, 0, 0), neck=(48, 0), neck2=(14, 0), head=(-16, 0, 0), jaw=(9,), ears=(46, 46), tail=(-6, 0), LF=(.10, 0, .07, 0, 0, -5), RF=(.10, 0, -.02, 0, 0, 1), LH=(.08, 0, -.02), RH=(.08, 0, .04)); lean = lambda t, m: (t, dict(at=(.062 * m, -.095, -.02), hips=(2, 2 * m, -4 * m), chest=(6, -3 * m, -5 * m))); hang = lambda t, m, d: (t, dict(neck=(48 + d, 17 * m), neck2=(14 + d, 13 * m), head=(-16, 8 * m, 16 * m)))
    keys = [(0, base), hang(.38, 1, 0), lean(.55, 1), hang(.70, .3, 8), hang(1.12, -1, 0), lean(1.32, -1), hang(1.55, -.5, 8), (.42, dict(RF=(.10, 0, -.02, 0, 0, 1))), (.54, dict(RF=(.12, .06, .03, 24, 30))), (.66, dict(RF=(.10, 0, -.02, 0, 0, 1))), (1.18, dict(LF=(.10, 0, .07, 0, 0, -5))), (1.30, dict(LF=(.13, .06, .04, 24, 30))), (1.42, dict(LF=(.10, 0, .07, 0, 0, -5))), (2., base)]
    return prowl.play(sorted(keys, key=lambda k: k[0]), 2., loop=True)


def clips(s):
    more = {k: v[3] for k, v in horned.clips(s).items()}
    run = herd.soften(dict(Charge=charging()), SOFT)['Charge'][0]   # the start ends in the pose that the game shows, with belly and tail as they swing
    return herd.soften(dict(Standing=(brooding(), 151, True, {}), Eating=(cropping(), 151, True, {}), Walking=rolling(), Running=trotting(), Leaping=(heaving(), 39, False, more['Leaping']), Striking=(hooking(), 49, False, more['Striking']), Casting=(menacing(), 61, True, {}), Hurt=(shrugging(), 21, False, {}), Falling=(foundering(), 50, False, {}), Rising=(herd.homing(heaved(), HOME, 0, .3), 87, False, {}),
                            Charge=(*charging()[:3], charging()[3] | dict(by='Brow')), ChargeStart=(winding(run), 46, False, {}), Stomp=(stamping(), 55, False, dict(hits=[s.crash], by='Crash')), Dazed=(reeling(), 61, True, {})), SOFT)


rig = Rig(J, four.legs(FRONT, HIND))
style = horned.Style(size=1.45, rig=rig, walk=(.94, 40, 26 / 40, .085), run=(1.70, 20, 8 / 20, .13), calm=.6, carry=(12, 5, -9), drop=(.035, .045), graze=(26, 70, 30, -88), dead=((0, -4, 0), (0, -6, 0), (0, 0, 24)), lift=.20, sag=-.265, sit=-.43, heave=-14, back=-.18, ear=.7,
                     rear=17, hit=.80, hook=1, low=(38, 20, 26), bulk=.6, slow=1.25, charge=(3.31, 16, 3 / 16, .15), crash=1.0, still=horned.brooding)
anchors = {'Cast.L': ('Head', (.362, 1.515, 1.235)), 'Cast.R': ('Head', (-.362, 1.515, 1.235)), 'Mouth': ('Head', there(.412, -.120, 0.)), 'Back': ('Spine', (0, 1.31, -.12)), 'HeadTop': ('Head', (0, 1.46, 1.04)), 'Brow': ('Head', there(.090, .070, 0.)), 'Crash': ('ForeFoot.L', (0, 0, .45))}
horned.build(HERE, 'bull', m, rig, clips, style, anchors, dict(height=1.52, shoulder=1.45, radius=.52, mass=850), held=('Curls', 'Nostrils', 'Tail'))
