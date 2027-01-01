"""Cow of an old country breed. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Level bony back, hook bones and hollow flank, broad low belly, thin neck, long pale face with a wide muzzle, short upturned horns, udder, tail with a tassel; red brown coat."""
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

RED, WARM, SHADE, DEEP, PALE, CREAM = color(112, 67, 48), color(127, 80, 57), color(90, 55, 42), color(68, 44, 36), color(190, 172, 146), color(160, 140, 116)
PINK, TEAT, NOSE, HOOF, EYE, HORN, TIP, INNER = color(176, 132, 114), color(150, 104, 90), color(128, 96, 86), color(54, 46, 41), color(22, 16, 14), color(170, 154, 126), color(74, 63, 54), color(150, 112, 94)

there = horned.Skull(.930, 1.405, 54, 1.04); on = horned.Skull(0, 0, 54, 1.04 * 1.12); on.o = np.array(there(.440, -.110)) - np.array(on(.440, -.110))   # the head is larger than life; it grows about the mouth
J = {'Hips': (None, (0, 1.12, -.45)), 'Spine': ('Hips', (0, 1.12, -.18)), 'Belly': ('Spine', (0, .84, -.05)), 'Chest': ('Spine', (0, 1.10, .14)), 'Neck': ('Chest', (0, 1.10, .53)), 'Neck2': ('Neck', (0, 1.205, .74)),
     'Head': ('Neck2', on(.030, -.090, 0.)), 'Jaw': ('Head', on(.110, -.130, 0.)), 'Tail': ('Hips', (0, 1.265, -.775)), 'Tail2': ('Tail', (0, .930, -.850))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Ear' + s: ('Head', on(.050, -.045, m * .085)),
          'Shoulder' + s: ('Chest', (m * .15, 1.18, .36)), 'Upper' + s: ('Shoulder' + s, (m * .19, .87, .585)), 'Fore' + s: ('Upper' + s, (m * .185, .72, .40)),
          'Cannon' + s: ('Fore' + s, (m * .165, .40, .435)), 'ForeFoot' + s: ('Cannon' + s, (m * .160, .135, .425)),
          'Thigh' + s: ('Hips', (m * .14, 1.06, -.50)), 'Shin' + s: ('Thigh' + s, (m * .20, .78, -.33)), 'Hock' + s: ('Shin' + s, (m * .155, .52, -.665)), 'Foot' + s: ('Hock' + s, (m * .150, .14, -.615))}
FRONT, HIND = (.160, .520), (.150, -.520)

m = Model(43)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)

CROUP = ((0, 0), (.002, .20), (.09, .74), (.27, 1), (.52, .92), (.78, .66), (.96, .32), (1, 0))
BARREL = ((0, 0), (.004, .15), (.09, .56), (.32, .88), (.60, 1), (.84, .84), (.97, .44), (1, 0))
GIRTH = ((0, 0), (.004, .16), (.08, .56), (.30, .92), (.54, 1), (.78, .74), (.95, .34), (1, 0))
NECK = ((0, 0), (.02, .30), (.12, .70), (.32, .96), (.54, 1), (.78, .70), (.94, .30), (1, 0))
trunk = [((-.800, 1.220), (-.765, .930), .075, CROUP), ((-.745, 1.312), (-.735, .800), .180, CROUP), ((-.600, 1.325), (-.600, .720), .235, CROUP), ((-.440, 1.345), (-.440, .660), .255, CROUP), ((-.240, 1.315), (-.240, .575), .290, BARREL), ((-.020, 1.300), (-.020, .525), .325, BARREL), ((.180, 1.312), (.190, .545), .295, BARREL),
         ((.340, 1.345), (.360, .590), .238, GIRTH), ((.460, 1.340), (.520, .620), .200, GIRTH), ((.560, 1.325), (.700, .710), .160, NECK), ((.670, 1.335), (.795, .880), .124, NECK), ((.780, 1.370), (.856, 1.030), .100, NECK), ((.870, 1.395), (.900, 1.130), .086, NECK)]
WIDE, HIGH, LOW = (1.0, 1.02, 1.04, 1.06, 1.14, 1.22, 1.22, 1.14, 1.08, 1.06, 1.05, 1.08, 1.1), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0.02, 0.05, 0.07, 0.06, 0.03, 0.02, 0.02, 0.02, 0.01, 0)   # where the mass sits: share of the width, and how far back and belly stand out
trunk = [((a[0], a[1] + u), (b[0], b[1] - d), w * k, out) for (a, b, w, out), k, u, d in zip(trunk, WIDE, HIGH, LOW)]
rows = []
for i, (a, b, w, out) in enumerate(trunk):
    r = ring(a, b, w, out); n = len(r)
    for k in range(n):
        j = min(k, n - k)
        if i == 3 and j == 2: r[k] += [0, .030, 0]; r[k, 0] *= 1.16  # hook bones
        if i == 1 and j == 2: r[k] += [0, .010, 0]; r[k, 0] *= 1.14  # pin bones
        if i == 4 and j in (2, 3): r[k, 0] *= .84  # hollow flank
        if 0 < j < n // 2: r[k] += m.rng.uniform(-.009, .009, 3)
    rows.append(r)


# White patches, large enough to be seen from high above, and not the same on both sides.
PATCHES = ((.08, 1.34, -.02, .34, .30, .25), (-.26, 1.18, -.60, .26, .34, .20), (.38, .98, -.28, .22, .24, .24), (-.36, 1.00, .30, .22, .34, .22))
def coat(c, n, i):
    x, y, z = c
    if masses.blot(PATCHES, c): return PALE, 1
    if n[1] < -.62 and z < .34: return CREAM * .92, 1
    if y < .70 and -.36 < z < .20: return CREAM, 1  # pale belly
    if i >= 9 and (n[1] < -.25 or y < .84): return SHADE, 1
    if i == 0: return SHADE * 1.05, 1
    return (WARM if n[1] > .55 else RED if y > .88 else SHADE), 1


m.shell('Body', rows, [{'Hips': 1}, {'Hips': 1}, {'Hips': 1}, {'Hips': 1}, mix('Hips', 'Spine', .5), mix('Spine', 'Chest', .25), mix('Spine', 'Chest', .8), {'Chest': 1}, mix('Chest', 'Neck', .3), {'Neck': .85, 'Neck2': .15}, mix('Neck', 'Neck2', .6), mix('Neck2', 'Head', .25), mix('Neck2', 'Head', .75)], coat, caps=(.014, .006))

masses.muscle(m, 'Muscles', 'Body', 1.030, -.520, .240, .180, .038, [{'Hips': .5, 'Thigh.L': .5}] * 3, coat, tilt=-12)
masses.muscle(m, 'Muscles', 'Body', 1.040, .400, .250, .130, .034, [{'Chest': .5, 'Shoulder.L': .5}] * 3, coat, tilt=-18)

masses.apart(m, ('Body', 'Muscles'), 'Patches', lambda c: masses.blot(PATCHES, c))

SKULL = ((0, 0), (0, .62), (.20, 1), (.52, .92), (.84, .62), (1, .30), (1, 0))
MUZZLE = ((0, 0), (0, .66), (.24, 1), (.66, .94), (1, .56), (1, 0))
skull = [((-.026, -.030), (.030, -.150), .072), ((.030, .022), (.080, -.190), .098), ((.110, .024), (.140, -.186), .108), ((.190, .012), (.205, -.160), .088), ((.290, -.006), (.292, -.126), .070), ((.370, -.010), (.368, -.112), .070), ((.420, -.014), (.414, -.108), .072), ((.456, -.040), (.446, -.096), .050)]


def face(c, n, i):
    if i >= 6 or i == 5 and n[2] > .6: return NOSE, 0
    if on.up(n) > .5 or i >= 3: return PALE * (1 if i < 5 else .94), 1
    return (RED if i < 2 else WARM * .6 + PALE * .4 if n[1] > -.2 else SHADE), 1


m.shell('Head', on.rings(skull, SKULL), {'Head': 1}, face, rough=.002, caps=(0, .006))
JAW = ((0, 0), (0, .9), (.55, 1), (1, .5), (1, 0))
m.shell('Jaw', on.rings([((.140, -.120), (.156, -.206), .066), ((.250, -.108), (.258, -.172), .056), ((.345, -.098), (.346, -.150), .050), ((.410, -.096), (.406, -.138), .046), ((.436, -.096), (.430, -.124), .030)], JAW), {'Jaw': 1}, lambda c, n, i: (SHADE if i < 1 else PALE * .86, 1), rough=.0015)
four.patch(m, 'Head', on, [(.172, -.044), (.152, -.060), (.124, -.056), (.108, -.034), (.126, -.016), (.156, -.022)], (.003, .007), EYE, 0, 'Eyes')
four.patch(m, 'Head', on, [(.440, -.040), (.424, -.050), (.408, -.038), (.422, -.026)], (.002, .003), NOSE * .4, 0, 'Nostrils')
horned.ear(m, on(.046, -.050, .078), (.92, -.12, -.24), .060, .235, .030, RED, INNER)
m.shell('Poll', [ring(on(-.050, .004), on(-.030, -.070), .050), ring(on(-.006, .046), on(.006, -.060), .074), ring(on(.060, .046), on(.070, -.030), .056), ring(on(.120, .034), on(.116, .000), .026)], {'Head': 1}, flat(RED * .95, 1), rough=.004)

line = [(.050, 1.385, .955), (.130, 1.415, .955), (.205, 1.440, .985), (.242, 1.500, 1.025), (.236, 1.570, 1.035)]
horned.horn(m, line, (.050, .047, .041, .030, .015), 8, lambda c, n, i: (TIP if i >= 5 else HORN, 0), front=(0, 1, 0), flat=.95)

# udder between the thighs
SKIN = {'Hips': .75, 'Belly': .25}
m.shell('Udder', [oval(0, .690, -.365, .100, .130, 8), oval(0, .610, -.385, .128, .150, 8), oval(0, .535, -.395, .112, .125, 8), oval(0, .505, -.395, .060, .070, 8)], SKIN, flat(PINK, 1), rough=.004)
for z in (-.335, -.450): m.shell('Teats', [oval(.058, .540, z, .017, .017, 4), oval(.062, .492, z, .015, .015, 4), oval(.064, .455, z, .009, .009, 4)], SKIN, flat(TEAT), mirror=True)

m.shell('Tail', [oval(0, 1.285, -.760, .036, .030, 5), oval(0, 1.180, -.822, .028, .022, 5), oval(0, .930, -.850, .018, .017, 5), oval(0, .700, -.850, .016, .015, 5), oval(0, .600, -.850, .038, .032, 5), oval(0, .500, -.850, .030, .026, 5), np.array([[0, .410, -.848]])],
        [mix('Hips', 'Tail', .5), {'Tail': 1}, mix('Tail', 'Tail2', .5)] + [{'Tail2': 1}] * 4, lambda c, n, i: (DEEP if i >= 3 else RED, 1), rough=.002)


def leg(c, n, i):
    y = c[1]
    if y > .74: return (RED if y > .90 else RED * .55 + SHADE * .45), 1
    if y > .40: return SHADE, 1
    return (SHADE * .5 + DEEP * .5 if y > .22 else CREAM * .9), 1


fore = [(.110, 1.200, .350, .035, .070), (.157, 1.050, .395, .062, .130, 6, 8), (.198, .890, .475, .074, .140, 6, 4), (.190, .750, .435, .066, .106), (.177, .600, .415, .050, .066), (.168, .460, .432, .040, .046), (.165, .400, .440, .045, .050),
        (.163, .340, .432, .033, .036), (.161, .210, .426, .031, .035), (.160, .135, .427, .040, .046), (.160, .050, .465, .030, .033)]
hind = [(.080, 1.200, -.500, .040, .080), (.160, 1.060, -.520, .076, .180, 6, 10), (.198, .905, -.490, .088, .200, 6, 8), (.190, .770, -.470, .072, .155, 6, 6), (.172, .650, -.545, .052, .095, 6, 14), (.158, .575, -.625, .040, .060, 6, 22), (.155, .515, -.660, .044, .056, 6, 10),
        (.153, .430, -.648, .034, .040), (.151, .230, -.622, .032, .037), (.150, .140, -.615, .041, .047), (.150, .050, -.575, .030, .033)]
horned.limbs(m, fore, hind, leg, rough=.004)
four.hooves(m, FRONT, HIND, .052, .128, .092, flat(HOOF))


# ---- movement

from math import sin

HOME = dict(neck=(20,), neck2=(5,), head=(-7,), tail=(-4,), ears=(14, 14))     # the back is level, the head hangs a little lower, the ears lie out to the sides
BROW, BUTT = there(.090, .040, 0.), (0., .615, 1.113)                          # the forehead, and where it is at the butt, from the rules
SOFT = dict(Belly=(9, 10), Tail2=(12, -16))
chewing = lambda t, n, d=.19, w=8: [(t + d * i, dict(jaw=((1, 6, 3)[i % 3], 0, (-w, 0, w)[i % 3]))) for i in range(n)]
merge = lambda *keys: sorted((k for q in keys for k in q), key=lambda k: k[0])
swat = lambda t, m, top=26: [(t, dict(tail=(-3, 0), tail2=(0, 0))), (t + .24, dict(tail=(10, top * m), tail2=(4, 34 * m))), (t + .52, dict(tail=(12, -top * m), tail2=(8, -36 * m))), (t + .80, dict(tail=(9, .7 * top * m), tail2=(4, 26 * m))), (t + 1.15, dict(tail=(-3, 0), tail2=(0, -4 * m)))]


def ruminating():
    """She stands on all four, for she is milked, and chews. A lump goes down, she waits, the next comes up. The tail goes from flank to flank by itself; late and slowly she looks who is there."""
    keys = merge([(0, dict(ears=(14, 14), belly=(0, 0))), (.7, dict(neck=(20, 2), ears=(14, 44), belly=(2, 0))), (.95, dict(ears=(14, 10))), (1.5, dict(neck=(21, 2), head=(-7, 1), belly=(-2, 0))), (2.1, dict(neck=(18, -3), neck2=(3, -4), head=(-12, -3), belly=(2, 0))), (3.0, dict(neck=(17, -12), neck2=(3, -14), head=(-9, -12, -3), ears=(-4, -4), belly=(-2, 0))), (3.8, dict(neck=(17, -12), neck2=(3, -14), head=(-9, -12, -4), ears=(30, -4))), (4.05, dict(ears=(-2, -4), belly=(2, 0))), (5., {})],
                 chewing(.12, 10), [(2.05, dict(jaw=(1, 0, 0))), (2.75, dict(jaw=(1, 0, 0)))], chewing(3.0, 10), swat(.5, 1), swat(3.1, -1))
    return prowl.play(keys, 5., home=HOME, loop=True)


def cropping():
    """The tongue goes round a bunch of grass, the head jerks forward and up, and it tears; three times, a small shift of the muzzle between, then she lifts it a little and chews with her eyes on nothing."""
    low = dict(at=(0, -.024, .012), hips=(2, 0, 0), spine=(2, 0), chest=(8, 0, 0), neck=(70, 0), neck2=(28, 0), head=(-56, 0, 0), LF=(0, 0, .11, 0, 0, -5), RF=(0, 0, -.08, 4, 0, 3), LH=(0, 0, -.04), RH=(0, 0, .05), jaw=(2, 0, 0), ears=(20, 20), tail=(-4, 0))
    keys = [(0, low)]
    for i, m in enumerate((1, .1, -1)): t = .10 + .88 * i; keys += [(t + .22, dict(neck=(70, 7 * m), neck2=(28, 6 * m), head=(-56, 4 * m, 14), jaw=(10, 0, 0))), (t + .38, dict(head=(-56, 4 * m, -8), jaw=(2, 0, 0))), (t + .56, dict(neck=(65, 7 * m), neck2=(24, 6 * m), head=(-40, 4 * m, 0), chest=(7, 0, 0))), (t + .76, dict(neck=(69, 4 * m), neck2=(28, 3 * m), head=(-52, 2 * m, 0), chest=(8, 0, 0)))]
    keys += [(3.05, dict(neck=(58, -5), neck2=(20, -5), head=(-40, -4, 0), ears=(12, 40))), (4.55, dict(neck=(58, -7), neck2=(20, -7), head=(-40, -5, 0), ears=(16, 16))), (5., low)]
    return prowl.play(merge(keys, chewing(3.05, 8, .18), swat(1.2, 1), swat(3.3, -1)), 5., loop=True)


WALK, RUN = (1.00, 40), (1.70, 20)


def plodding():
    """One foot after the other, as if each had to be thought of. The hip on the side that stands goes up and the other hangs, the belly swings across, and the head nods at every step of a forefoot."""
    sp = herd.spans(40, 27 / 40, 0, .5, 9 / 40, 29 / 40); n = lambda a, x, y: [(a, x), (a + .25, y), (a + .5, x), (a + .75, y)]
    return prowl.gait(style, *WALK, sp, (.090, .080), dict(at=[(.05, (.004, -.052, .006)), (.32, (.026, -.038, -.004)), (.55, (-.004, -.052, .006)), (.82, (-.026, -.038, -.004))], hips=[(.05, (.5, -5, 0)), (.32, (-.5, 0, 4.6)), (.55, (.5, 5, 0)), (.82, (-.5, 0, -4.6))], spine=[(.05, (0, 4, 0)), (.32, (0, 0, -3)), (.55, (0, -4, 0)), (.82, (0, 0, 3))], chest=[(.28, (.5, 2, -1)), (.78, (.5, -2, 1))],
        neck=n(.26, (30, 0), (19, 0)), neck2=n(.30, (8, 0), (3, 0)), head=n(.32, (-2, 0), (-13, 0)), jaw=[(0, (2,))], ears=n(.28, (30, 30), (10, 10)), tail=[(.1, (-3, 12)), (.6, (-3, -12))], tail2=[(.25, (0, 16)), (.75, (0, -16))], belly=[(.40, (2, 0, 6)), (.90, (2, 0, -6))]),
        reach=dict(LF=.015, RF=.015, LH=.02, RH=.02), out=dict(LF=.015, RF=.015, LH=.045, RH=.045), back=((24, 46), (20, 40)), blade=7., fold=46)


def galumphing():
    """She is not made for it. The behind goes up and swings out, the hind legs fly outwards past the udder, the belly comes after, and the tail stands up like a pump handle."""
    sp = herd.spans(20, 7 / 20, 0, 3 / 20, 9 / 20, 13 / 20)
    return prowl.gait(style, *RUN, sp, (.14, .17), dict(at=[(.10, (.010, -.070, 0)), (.36, (0, -.036, .006)), (.62, (-.010, -.086, 0)), (.88, (0, -.024, -.006))], hips=[(.08, (-5, 5, 3)), (.36, (3, 2, 0)), (.62, (9, -5, -3)), (.88, (1, 0, 0))], spine=[(.12, (4, -3, 0)), (.62, (-4, 3, 0))], chest=[(.10, (2, -2)), (.40, (-1, 0)), (.66, (-3, 2)), (.92, (3, 0))], neck=[(.12, (15, 3)), (.40, (24, 0)), (.66, (37, -3)), (.92, (22, 0))], neck2=[(.20, (0, 2)), (.72, (9, -2))], head=[(.20, (-18, 3)), (.72, (-24, -3))], jaw=[(.2, (9,)), (.7, (4,))],
        ears=[(.2, (12, 12)), (.7, (46, 46))], tail=[(.15, (62, 10)), (.65, (78, -10))], tail2=[(.3, (-34, 14)), (.8, (-50, -14))], belly=[(.15, (-7, 0, 4)), (.65, (8, 0, -4))]), reach=dict(LF=.02, RF=.02, LH=.03, RH=.03), out=dict(LH=.10, RH=.10, LF=.02, RF=.02), back=((28, 64), (26, 60)), blade=9., brief=(3, 3), fold=56, peak=(.42, .42))


def hopping():
    """A gate, a ditch: she stops, she does not want to, and then everything goes over at once with the tail up, and lands with a grunt."""
    leg = lambda y, z, p, f, x=0: (x, y, z, p, f)
    keys = [(.30, dict(at=(0, -.110, -.055), hips=(-2, 0, 0), spine=(5, 0), chest=(4, 0, 0), neck=(28, 0), neck2=(8, 0), head=(-20, 0), ears=(-6, -6), belly=(6, 0), **herd.NONE)), (.40, dict(at=(0, -.020, .0), hips=(-12, 0, 0), spine=(-2, 0), chest=(-2, 0, 0), neck=(2, 0), neck2=(-3, 0), head=(-10, 0), LF=leg(.19, .05, 60, 66), RF=leg(.14, .03, 56, 58), LH=(0, 0, 0, 14), RH=(0, 0, 0, 14))), (.4667, dict(at=(0, .040, .025), hips=(-11, 0, 0), LF=leg(.25, .06, 62, 70), RF=leg(.22, .04, 62, 68), LH=leg(0, 0, 36, 0), RH=leg(0, 0, 36, 0), tail=(40, 0))),
            (.65, dict(at=(0, .125, .03), hips=(3, 0, 0), spine=(3, 0), chest=(2, 0, 0), neck=(18, 0), neck2=(4, 0), head=(-18, 0), jaw=(10,), LF=leg(.19, .12, 40, 44), RF=leg(.16, .08, 42, 46), LH=leg(.16, -.10, 60, -8, .05), RH=leg(.12, -.15, 64, -8, .05), tail=(74, 0), tail2=(-30, 0), belly=(-8, 0))), (.8333, dict(at=(0, -.010, .02), hips=(11, 0, 0), spine=(1, 0), chest=(1, 0, 0), neck=(16, 0), LF=leg(.01, .06, 0, 0), RF=leg(0, .03, 0, 0), LH=leg(.20, .0, 48, -10, .04), RH=leg(.17, -.04, 48, -10, .04))),
            (.98, dict(at=(0, -.130, .02), hips=(3, 0, 0), spine=(5, 0), chest=(6, 0, 0), neck=(42, 0), neck2=(12, 0), head=(-14, 0), jaw=(3,), LF=leg(0, .06, 0, 0), RF=leg(0, .03, 0, 0), LH=(0,) * 6, RH=(0,) * 6, ears=(44, 44), tail=(20, 0), tail2=(20, 0), belly=(11, 0))), (1.13, dict(at=(0, -.015, 0), hips=(0, 0, 0), chest=(0, 0, 0), spine=(0, 0), neck=(16, 0), LF=leg(.03, .03, 12, 14), belly=(-4, 0))), (1.2333, dict(**herd.NONE, ears=(14, 14), belly=(0, 0)))]
    return prowl.play(keys, 38 / 30, home=HOME)


def shoving():
    """No fighter. She turns the head away first, for she has asked nicely, then puts the forehead down and leans on you with all she weighs."""
    e = style.hit
    keys = [(.22, dict(at=(0, -.015, -.045), hips=(-1, 0, 0), chest=(1, 0, 0), neck=(12, 12), neck2=(0, 12), head=(-12, 8, 6), ears=(30, 30), jaw=(8,), **herd.NONE)), (.54, dict(at=(0, -.065, -.110), hips=(-3, 0, 0), spine=(5, 0), chest=(6, 0, 0), neck=(44, 5), neck2=(16, 4), head=(4, 2, 4), jaw=(1,), LF=(0, .05, .05, 18, 24), tail=(16, 0), ears=(40, 40))), (.68, dict(at=(0, -.07, -.03), LF=(0, .06, .11, 14, 20, -8), neck=(46, 2), head=(6, 1, 2))), (e, dict(at=(0, -.06, .10), hips=(2, 0, 0), spine=(-1, 0), chest=(7, 0, 0), neck=(46, 0), neck2=(14, 0), head=(4, 0, 0), LF=(0, 0, .15, 0, 0, -8), LH=(0, 0, 0, 22), RH=(0, 0, 0, 22), tail=(34, 0), belly=(8, 0))),
            (1.02, dict(at=(0, -.055, .075), neck=(40, 0), neck2=(10, 0), head=(0, 0, 0), tail2=(24, 0), belly=(-6, 0))), (1.22, dict(at=(0, -.030, .02), hips=(0, 0, 0), spine=(0, 0), chest=(1, 0, 0), neck=(16, -6), neck2=(2, -6), head=(-14, -4, -6), LF=(0, .05, .07, 20, 24), LH=(0,) * 6, RH=(0,) * 6, tail=(0, 0), tail2=(0, 0), belly=(0, 0))), (1.38, dict(at=(0, -.01, 0), LF=(0,) * 6, ears=(4, 4))), (1.6, dict(ears=(14, 14)))]
    return prowl.play(herd.sure(style, keys, e, 'Head', BROW, BUTT, HOME), 1.6, home=HOME)


def lowing():
    """She calls: the neck is stretched out long and flat, the nose goes up, the mouth opens, and one sees the flanks work."""
    base = dict(at=(0, -.010, .010), chest=(1, 0, 0), neck=(16, 0), neck2=(-6, 0), head=(-36, 0), jaw=(8,), ears=(34, 34), tail=(6, 0), belly=(0, 0), LF=(0, 0, .05, 0, 0, -4), RF=(0, 0, -.03, 0, 0, 2)); out = lambda t, m, j, b: (t, dict(neck=(12, 5 * m), neck2=(-10, 5 * m), head=(-42, 3 * m), jaw=(j,), belly=(b, 0), at=(.006 * m, -.014, .020)))
    keys = merge([(0, base), out(.32, 1, 22, 7), out(.75, .6, 24, 9), (1.0, dict(jaw=(7,), belly=(-5, 0), head=(-34, 0))), out(1.30, -1, 22, 6), out(1.65, -.4, 20, 8), (2., base)], [(.3, dict(tail=(12, 16), tail2=(4, 24))), (.8, dict(tail=(12, -16), tail2=(4, -26))), (1.4, dict(tail=(8, 8), tail2=(2, 12)))])
    return prowl.play(keys, 2., loop=True)


def starting():
    """It takes a moment until it arrives. Then all of her jumps aside, the head flies up, the eyes and the ears look for who did it."""
    keys = [(.08, dict(ears=(-10, -10), **herd.NONE)), (.20, dict(at=(-.030, -.020, -.030), hips=(-1, 4, -4), spine=(0, -4, 0), chest=(-2, -4, -2), neck=(-2, 10), neck2=(-8, 10), head=(-14, 8, 8), jaw=(12,), LF=(0, .05, 0, 16, 26), belly=(4, 0, -8), tail=(26, 14), ears=(50, 50))), (.34, dict(at=(-.022, -.055, -.02), hips=(1, 2, 2), chest=(3, 0, 1), neck=(20, 12), neck2=(2, 12), head=(-16, 8, 2), LF=(0,) * 6, jaw=(3,), belly=(-3, 0, 6), tail=(8, 0))), (.50, dict(at=(-.006, -.012, 0), hips=(0, 0, 0), spine=(0, 0), chest=(0, 0, 0), neck=(18, 4), neck2=(3, 4), belly=(1, 0, -2))), (.6667, dict(ears=(14, 14), belly=(0, 0, 0)))]
    return prowl.play(keys, 20 / 30, home=HOME)


def sagging():
    """The behind gives first and she sits down with a bump, astonished, the forelegs still up; they slide out in front of her; then the big belly pulls her over."""
    hock = lambda q: (.03 * q, 0, .10 * q, 30 * q)
    keys = [(.16, dict(at=(0, -.03, -.015), hips=(-4, 0, 2), chest=(1, 0, 0), neck=(4, 4), neck2=(-6, 4), head=(-14, 0, 6), jaw=(14,), ears=(40, 40), **herd.NONE)), (.44, dict(at=(0, -.24, -.05), hips=(-15, 0, -2), spine=(5, 0), chest=(5, 0, 0), neck=(2, 0), neck2=(-8, 0), head=(-10, 0, 0), LH=hock(.7), RH=hock(.7), LF=(.02, 0, .06, 0, 0, -6), RF=(.02, 0, .04, 0, 0, -5), belly=(9, 0), tail=(34, 10))), (.60, dict(at=(0, -.30, -.06), hips=(-17, 0, 2), LH=hock(1.), RH=hock(1.), jaw=(5,), belly=(-6, 0), LF=(.03, 0, .10, 0, 0, -8), RF=(.03, 0, .08, 0, 0, -8))),
            (.92, dict(at=(.008, -.32, -.05), hips=(-8, 0, -4), spine=(4, 0), chest=(5, 0, -2), neck=(20, 8), neck2=(6, 8), head=(-8, 0, 8), belly=(4, 0), LF=herd.kneel(.7), RF=herd.kneel(.8))), (1.06, dict(at=(.014, -.34, -.045), hips=(-3, 0, -9), LF=herd.kneel(1.), RF=herd.kneel(1.), neck=(26, 8)))]
    return herd.dying(keys, (1.00, 1.52), home=HOME, limp=2.2, bounce=.03, after=lambda p, t: p.add(Neck=(-5 * bump(t, 1.26, 1.63), 0), Tail=(0, 12 * bump(t, 1.2, 1.63)), Belly=(0, 0, 14 * bump(t, 1.28, 1.63))))


def rousing():
    """First she rocks, then the croup goes up and swings out, she stays on her knees to rest and swats a fly, and only then comes the front."""
    def more(p, t, T): p.add(Neck=(7 * bump(t, .45, 1.0) - 6 * bump(t, 1.2, 1.8), 6 * bump(t, 1.3, 2.0)), Head=(0, 6 * bump(t, 1.3, 2.0), 0), Tail=(8 * bump(t, 1.2, 2.2), 30 * sin(8 * t) * bump(t, 1.1, 2.3)), Tail2=(0, 36 * sin(8 * t - .9) * bump(t, 1.1, 2.4)), Belly=(7 * bump(t, .9, 1.25) - 5 * bump(t, 2.2, 2.6), 0, 8 * bump(t, .5, .9)), **{'Ear.L': (0, 0, 20 * bump(t, 1.5, 1.8))})
    rise = herd.behind_first(style, sit=-.24, heave=16)
    return herd.getting(rise, ((0, 0), (.62, .26), (1.10, .50), (1.95, .57), (2.35, .76), (2.62, .90), (86 / 30, 1)), more)


def clips(s):
    more = {k: v[3] for k, v in horned.clips(s).items()}
    return herd.soften(dict(Standing=(ruminating(), 151, True, {}), Eating=(cropping(), 151, True, {}), Walking=plodding(), Running=galumphing(), Leaping=(hopping(), 39, False, more['Leaping']), Striking=(shoving(), 49, False, more['Striking']), Casting=(lowing(), 61, True, {}), Hurt=(starting(), 21, False, {}), Falling=(sagging(), 50, False, {}), Rising=(herd.homing(rousing(), HOME, 0, .3), 87, False, {})), SOFT)


rig = Rig(J, four.legs(FRONT, HIND))
style = horned.Style(size=1.35, rig=rig, walk=(1.00, 40, 26 / 40, .09), run=(1.70, 20, 8 / 20, .13), calm=.6, drop=(.035, .045), graze=(26, 74, 30, -92), dead=((0, 2, 0), (0, 3, 0), (0, 0, 24)), lift=.22, sag=-.36, sit=-.44, heave=-14, back=-.18, ear=.7, rear=0, hit=.80, bulk=.6, slow=1.25, still=horned.chewing)
anchors = {'Cast.L': ('Head', (.236, 1.570, 1.035)), 'Cast.R': ('Head', (-.236, 1.570, 1.035)), 'Mouth': ('Head', there(.440, -.110, 0.)), 'Back': ('Spine', (0, 1.31, -.12)), 'HeadTop': ('Head', (0, 1.50, .98)), 'Brow': ('Head', there(.090, .040, 0.)), 'Udder': ('Hips', (0, .46, -.392))}
horned.build(HERE, 'cow', m, rig, clips, style, anchors, dict(height=1.57, shoulder=1.35, radius=.45, mass=550), held=('Teats', 'Poll', 'Nostrils', 'Tail'))
