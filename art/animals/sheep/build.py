"""Upland sheep. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Without the part `Fleece` it is a shorn sheep."""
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

WOOL, SHADE, SHORN, DARK, LEG = color(214, 203, 180), color(158, 142, 118), color(178, 160, 134), color(52, 43, 40), color(48, 40, 37)
NOSE, HOOF, EYE, HORN, TIP, INNER = color(38, 32, 31), color(42, 36, 34), color(150, 112, 62), color(142, 122, 94), color(104, 88, 70), color(112, 84, 74)

J = {'Hips': (None, (0, .60, -.30)), 'Spine': ('Hips', (0, .61, -.13)), 'Chest': ('Spine', (0, .61, .05)), 'Neck': ('Chest', (0, .58, .23)), 'Neck2': ('Neck', (0, .71, .355)),
     'Head': ('Neck2', (0, .835, .45)), 'Jaw': ('Head', (0, .77, .505)), 'Tail': ('Hips', (0, .70, -.50))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Ear' + s: ('Head', (m * .046, .900, .438)),
          'Shoulder' + s: ('Chest', (m * .08, .67, .18)), 'Upper' + s: ('Shoulder' + s, (m * .105, .53, .29)), 'Fore' + s: ('Upper' + s, (m * .10, .42, .19)),
          'Cannon' + s: ('Fore' + s, (m * .09, .25, .207)), 'ForeFoot' + s: ('Cannon' + s, (m * .09, .078, .198)),
          'Thigh' + s: ('Hips', (m * .07, .58, -.32)), 'Shin' + s: ('Thigh' + s, (m * .11, .44, -.23)), 'Hock' + s: ('Shin' + s, (m * .092, .285, -.405)), 'Foot' + s: ('Hock' + s, (m * .092, .082, -.376))}
FRONT, HIND = (.09, .250), (.092, -.324)

m = Model(23)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)

trunk = [((-.475, .63), (-.47, .51), .045), ((-.42, .675), (-.42, .45), .098), ((-.30, .695), (-.30, .43), .128), ((-.13, .685), (-.14, .41), .138), ((.04, .688), (.03, .385), .146), ((.17, .705), (.18, .37), .128),
         ((.245, .725), (.31, .42), .106), ((.285, .78), (.40, .55), .080), ((.335, .85), (.45, .68), .062), ((.395, .90), (.49, .775), .048)]
m.shell('Body', [ring(*r) for r in trunk], [{'Hips': 1}, {'Hips': 1}, mix('Hips', 'Spine', .15), mix('Spine', 'Chest', .15), mix('Spine', 'Chest', .8), {'Chest': 1}, mix('Chest', 'Neck', .4), {'Neck': .85, 'Neck2': .15}, mix('Neck', 'Neck2', .8), mix('Neck2', 'Head', .7)],
        lambda c, n, i: (DARK if i >= 8 else SHORN, 1), rough=.004, caps=(.008, 0))

# the fleece parts along the back and breaks into heavy clumps; its lower edge hangs unevenly
CLUMPS = ((.045, 0), (0, .20), (.07, .60), (.27, .94), (.54, 1), (.80, .88), (1, .56), (.90, 0))
coat = [((-.560, .690), (-.545, .50), .090), ((-.500, .790), (-.515, .400), .205), ((-.375, .850), (-.380, .370), .272), ((-.215, .822), (-.215, .372), .268), ((-.06, .806), (-.06, .360), .284), ((.09, .836), (.09, .350), .290),
        ((.205, .872), (.225, .365), .268), ((.285, .895), (.345, .430), .222), ((.330, .926), (.425, .560), .172), ((.350, .945), (.455, .660), .124)]
rows = []
for i, r in enumerate(coat):
    q = ring(*r, CLUMPS); c = q.mean(0); n = len(q); half = n // 2; inner = 0 < i < len(coat) - 1
    for k in range(n):
        j = min(k, n - k)
        if inner and 1 < j < half: q[k] += (q[k] - c) * (m.rng.uniform(-.03, .04)); q[k, 2] += m.rng.uniform(-.018, .018) * (1 if i < 7 else .35)  # rings lie close at the neck
        if inner and j in (half - 1, half - 2): q[k, 1] += m.rng.uniform(-.024, .020)
        if j: q[k] += m.rng.uniform(-.006, .006, 3)
    rows.append(q)


def wool(c, n, i):
    groove = abs(c[0]) < .035 and n[1] > .3
    low = np.clip((c[1] - .34) / .30, 0, 1)
    if not groove: low = np.clip(low + .5 * np.sin(c[2] * 17 + c[1] * 23) * np.sin(c[2] * 9 - c[0] * 15), 0, 1)  # patches run over several facets
    return (SHADE * 1.05 if groove else SHADE * (1 - low) + WOOL * low), 1


m.shell('Fleece', rows, [{'Hips': 1}, {'Hips': 1}, mix('Hips', 'Spine', .15), mix('Hips', 'Spine', .7), mix('Spine', 'Chest', .4), {'Chest': 1}, {'Chest': 1}, mix('Chest', 'Neck', .45), {'Neck': .8, 'Neck2': .2}, mix('Neck', 'Neck2', .5)], wool, caps=(.012, -.02))
m.shell('Fleece', [oval(0, y, z, a, b, 7, 12) for y, z, a, b in ((.925, .462, .040, .040), (.950, .462, .050, .052), (.978, .455, .028, .030))], {'Head': 1}, flat(WOOL * .92, 1), rough=.005, caps=(0, .004))

tuft = lambda k: lambda c, n, i: ((WOOL * k if n[1] > .30 else (WOOL * .62 + SHADE * .38) * k, SHADE * 1.06 * k, SHADE * .62)[i], 1)
masses.pelt(m, 'Fleece', ((-.50, .66), (-.38, .70), (-.22, .66)), ((-.52, .39), (-.36, .315), (-.19, .36)), 3, .058, .062, tuft(.95), 'Fleece', seed=3)
masses.pelt(m, 'Fleece', ((-.02, .63), (.10, .68), (.23, .66)), ((-.05, .37), (.10, .295), (.27, .37)), 3, .058, .062, tuft(.93), 'Fleece', seed=7)
masses.pelt(m, 'Fleece', ((-.30, .76), (-.15, .775), (.03, .75)), ((-.31, .48), (-.13, .42), (.04, .47)), 3, .066, .064, tuft(1.02), 'Fleece', seed=12)
masses.pelt(m, 'Fleece', ((.16, .80), (.27, .85), (.38, .83)), ((.17, .54), (.30, .47), (.42, .57)), 3, .060, .060, tuft(1.03), 'Fleece', seed=21)

SKULL = ((0, 0), (.02, .52), (.26, 1), (.62, .88), (.96, .5), (1, 0))
skull = [((.398, .900), (.455, .780), .036), ((.428, .938), (.498, .772), .058), ((.480, .938), (.538, .765), .062), ((.545, .902), (.575, .760), .048), ((.615, .852), (.628, .750), .038), ((.668, .806), (.668, .738), .036), ((.692, .782), (.688, .742), .025)]
m.shell('Head', [ring(*r, SKULL) for r in skull], {'Head': 1}, lambda c, n, i: (NOSE if i >= 5 and n[2] > .1 else DARK * (1.25 if n[1] > .5 else 1), 0), rough=.0015, caps=(0, .004))
JAW = ((0, 0), (0, .9), (.55, 1), (1, .5), (1, 0))
m.shell('Jaw', [ring(*r, JAW) for r in (((.505, .790), (.518, .744), .038), ((.58, .768), (.588, .724), .031), ((.64, .752), (.642, .716), .024), ((.676, .744), (.673, .720), .017))], {'Jaw': 1}, flat(DARK * .85), rough=.001)
m.shell('Eyes', [oval(x, y, z, rx, rz, 4) for x, y, z, rx, rz in ((.053, .893, .508, .003, .007), (.058, .881, .514, .007, .016), (.055, .869, .519, .003, .008))], {'Head': 1}, flat(EYE), mirror=True)
m.shell('Ears', tube([(.040, .900, .438), (.095, .906, .428), (.150, .888, .424), (.190, .862, .424)], (.013, .028, .024), 4, flat=.40, up=(0, .3, 1)), [{'Head': .4, 'Ear.L': .6}] + [{'Ear.L': 1}] * 3, lambda c, n, i: (INNER if n[2] > .5 else DARK, 0), mirror=True)
horn = [(.030, .925, .468), (.078, .985, .440), (.140, .990, .375), (.192, .940, .325), (.222, .860, .330), (.226, .808, .385), (.200, .820, .446)]
m.shell('Horns', tube(horn, (.034, .036, .034, .031, .026, .017), 5), {'Head': 1}, lambda c, n, i: (HORN * (1.08 if i % 2 else .88) if i < 4 else TIP, 0), rough=.001, mirror=True)
m.shell('Tail', [oval(0, y, z, a, b, 5) for y, z, a, b in ((.715, -.515, .026, .022), (.650, -.568, .042, .028), (.560, -.578, .036, .024))] + [np.array([[0, .490, -.570]])], [mix('Hips', 'Tail', .5)] + [{'Tail': 1}] * 3, flat(SHADE, 1), rough=.005)

limb = lambda c, n, i: (SHORN * .8 if c[1] > .40 else LEG, 1)
fore = [oval(*q) for q in ((.055, .665, .185, .02, .035), (.095, .60, .205, .042, .080), (.108, .52, .235, .046, .088), (.103, .435, .208, .040, .060), (.095, .355, .200, .030, .038), (.090, .285, .206, .022, .025), (.090, .250, .210, .025, .029),
                          (.090, .215, .204, .018, .020), (.090, .125, .199, .016, .019), (.090, .080, .198, .021, .025), (.090, .045, .216, .017, .021))]
m.shell('Legs', fore, [{'Shoulder.L': 1}, {'Shoulder.L': 1}, mix('Shoulder.L', 'Upper.L', .5), {'Upper.L': .55, 'Fore.L': .45}, {'Fore.L': 1}, {'Fore.L': 1}, mix('Fore.L', 'Cannon.L', .5), {'Cannon.L': 1}, {'Cannon.L': 1}, mix('Cannon.L', 'ForeFoot.L', .5), {'ForeFoot.L': 1}], limb, rough=.0015, mirror=True)
hind = [oval(*q) for q in ((.040, .66, -.31, .02, .035), (.088, .585, -.315, .048, .095), (.108, .505, -.300, .052, .108), (.106, .435, -.295, .042, .085), (.100, .372, -.338, .031, .054, 6, 14), (.094, .322, -.382, .022, .034, 6, 22), (.092, .282, -.405, .024, .031, 6, 10),
                          (.092, .240, -.396, .018, .021), (.092, .130, -.380, .016, .019), (.092, .084, -.376, .021, .025), (.092, .047, -.357, .017, .021))]
m.shell('Legs', hind, [mix('Hips', 'Thigh.L', .5), {'Thigh.L': 1}, {'Thigh.L': 1}, mix('Thigh.L', 'Shin.L', .5), {'Shin.L': 1}, {'Shin.L': 1}, mix('Shin.L', 'Hock.L', .5), {'Hock.L': 1}, {'Hock.L': 1}, mix('Hock.L', 'Foot.L', .5), {'Foot.L': 1}], limb, rough=.0015, mirror=True)
four.hooves(m, FRONT, HIND, .021, .060, .050, flat(HOOF))


# ---- movement

from math import sin
HOME = dict(neck=(14,), neck2=(4,), head=(-8,), ears=(16, 16))
SOFT = dict(Tail=(16, 10))
merge = lambda *keys: sorted((k for q in keys for k in q), key=lambda k: k[0])
CHEW = lambda t, n, d=.17, w=7: [(t + d * i, dict(jaw=((1, 6, 3)[i % 3], 0, (-w, 0, w)[i % 3]))) for i in range(n)]


def wondering():
    """It chews and thinks of nothing. Then all of a sudden it has forgotten how to chew, stares, looks where the others are, and moves over to them by one small step."""
    keys = [(1.35, HOME | dict(at=(0, 0, 0), hips=(0, 0, 0))), (1.47, dict(neck=(-2, 0), neck2=(-2, 0), head=(2, 0, 0), ears=(-6, -6), jaw=(2, 0, 0))), (2.05, dict(neck=(-2, 0), neck2=(-2, 0), head=(2, 0, 0))), (2.25, dict(neck=(4, -20), neck2=(0, -18), head=(-4, -14, 0), ears=(-6, 20))), (2.55, dict(at=(0, 0, 0), hips=(0, 0, 0))), (2.80, dict(at=(-.030, -.012, 0), hips=(0, 0, -4))), (3.10, dict(at=(.0, 0, 0), hips=(0, 0, 0), neck=(4, -20), neck2=(0, -18), head=(-4, -14, 0)))]
    lift = [(2.55, dict(RF=(0,) * 6, RH=(0,) * 6)), (2.68, dict(RF=(.03, .08, 0, 24, 40))), (2.82, dict(RF=(.0, 0, 0), RH=(.02, .05, 0, 18, 0))), (2.98, dict(RH=(0,) * 6))]
    return prowl.play(merge(keys, lift, CHEW(.05, 8), [(3.35, dict(jaw=(1, 0, 0)))], CHEW(3.42, 4, .14), [(.6, dict(tail=(0, 0))), (.72, dict(tail=(4, 26))), (.84, dict(tail=(4, -26))), (.96, dict(tail=(4, 22))), (1.1, dict(tail=(0, 0)))]), 4., home=HOME, loop=True)


def mowing():
    """The head never comes up. It mows from left to right, short quick bites, and shuffles after its own mouth."""
    base = lambda m: dict(at=(.010 * m, -.030, .02), hips=(2, 0, 1.5 * m), spine=(2, 2 * m), chest=(15, 2 * m, 0), neck=(80, 11 * m), neck2=(42, 8 * m), head=(-72, 3 * m, 0), ears=(24, 24), LF=(0, 0, .10, 0, 0, -5), RF=(0, 0, -.07, 3, 0, 3)); keys = [(0, base(1)), (1.9, base(-1)), (4., base(1))]
    bites = [k for i in range(13) for k in ((.08 + .29 * i, dict(jaw=(2,))), (.16 + .29 * i, dict(jaw=(10,))), (.23 + .29 * i, dict(jaw=(1,))))]
    return prowl.play(merge(keys, bites, [(2.6, dict(tail=(0, 0))), (2.7, dict(tail=(4, 28))), (2.82, dict(tail=(4, -28))), (2.94, dict(tail=(4, 20))), (3.1, dict(tail=(0, 0)))]), 4., loop=True, shake=[('head', (6,), 3.45, 0, 1.95), ('head', (6,), 3.45, 1.95, 3.95)])


WALK, RUN = (1.0, 29), (2.3, 14)


def trudging():
    """Short stiff legs under a big load that swings after them; the head nods to every one of its own steps, yes, yes, yes."""
    sp = herd.spans(29, 18 / 29, 0, .5, 7 / 29, 21 / 29); n = lambda a, x, y: [(a, x), (a + .25, y), (a + .5, x), (a + .75, y)]
    return prowl.gait(style, *WALK, sp, (.095, .080), dict(at=[(.05, (.012, -.050, 0)), (.31, (.034, -.030, 0)), (.55, (-.012, -.050, 0)), (.81, (-.034, -.030, 0))], hips=[(.05, (0, -5, 0)), (.31, (0, 0, 6)), (.55, (0, 5, 0)), (.81, (0, 0, -6))], spine=[(.05, (0, 4, 0)), (.55, (0, -4, 0))], chest=[(.28, (0, 2, -3)), (.78, (0, -2, 3))], neck=n(.25, (26, 0), (8, 0)), neck2=n(.29, (8, 0), (0, 0)), head=n(.31, (-2, 0), (-13, 0)), ears=n(.28, (28, 28), (8, 8)), tail=[(.2, (0, 18)), (.7, (0, -18))]), reach=dict(LF=.01, RF=.01, LH=.02, RH=.02), back=((24, 46), (20, 38)), blade=6., fold=44)


def stampeding():
    """All the wool goes up and down, the legs beneath go so fast that they do not matter; nose up, to see the one in front."""
    sp = herd.spans(14, 4 / 14, 0, 2 / 14, 6 / 14, 8 / 14)
    return prowl.gait(style, *RUN, sp, (.15, .19), dict(at=[(.10, (0, -.090, 0)), (.36, (0, .020, 0)), (.60, (0, -.090, 0)), (.84, (0, .028, 0))], hips=[(.05, (-10, 0, 3)), (.36, (0, 0, 0)), (.60, (14, 0, -3)), (.88, (1, 0, 0))], spine=[(.12, (5, 0)), (.62, (-4, 0))], chest=[(.12, (3,)), (.62, (-4,))], neck=[(.12, (0,)), (.40, (-14,)), (.64, (16,)), (.90, (-6,))], neck2=[(.2, (-4,)), (.7, (4,))], head=[(.14, (-6,)), (.66, (-16,))], jaw=[(.2, (8,)), (.7, (2,))], ears=[(.1, (18, 18)), (.6, (52, 52))], tail=[(.1, (34, 0)), (.6, (-6, 0))]), reach=dict(LF=.02, RF=.02, LH=.04, RH=.04), back=((28, 68), (26, 60)), blade=9., brief=(3, 3), fold=58, peak=(.45, .45))


def popping():
    """One jumps, so it must jump too, higher than there is any need for, straight up with stiff legs."""
    leg = lambda y, z, p, f, x=0: (x, y, z, p, f)
    keys = [(.24, dict(at=(0, -.130, -.03), hips=(2, 0, 0), spine=(4, 0), chest=(5, 0, 0), neck=(30, 0), head=(-14, 0), **herd.NONE)), (.3333, dict(at=(0, .03, .01), hips=(-9, 0, 0), neck=(2, 0), LF=leg(.12, .03, 40, 40), RF=leg(.10, .02, 38, 38), LH=(0, 0, 0, 20), RH=(0, 0, 0, 20))), (.50, dict(at=(0, .36, .03), hips=(0, 0, 5), spine=(-3, 0), chest=(-2, 0, 0), neck=(-6, 0), neck2=(-4, 0), head=(-8, 0, 0), jaw=(10,), ears=(-14, -14), LF=leg(.30, .05, 26, 22), RF=leg(.32, .02, 24, 20), LH=leg(.32, -.05, 34, -4), RH=leg(.30, -.08, 32, -4), tail=(30, 0))), (.70, dict(at=(0, .0, .01), hips=(5, 0, 0), LF=leg(0, .03, 0, 0), RF=leg(0, .0, 0, 0), LH=leg(.05, -.02, 18, -4), RH=leg(.06, -.04, 18, -4), neck=(16, 0))), (.76, dict(LH=leg(0, 0, 0, 0), RH=leg(0, 0, 0, 0))), (.82, dict(at=(0, -.130, .01), hips=(1, 0, 0), spine=(4, 0), chest=(5, 0, 0), neck=(34, 0), neck2=(10, 0), head=(-12, 0), jaw=(1,), ears=(34, 34), tail=(-6, 0))), (.92, dict(at=(0, .015, 0), hips=(0, 0, 0), chest=(0, 0, 0), spine=(0, 0), neck=(10, 0), LF=(0,) * 6))]
    return prowl.play(keys, 1., home=HOME)


def bumping():
    """Three steps back in its mind, eyes shut, and then a heavy head with a heavy sheep behind it."""
    keys = [(.26, dict(at=(0, -.03, -.20), hips=(-6, 0, 0), spine=(4, 0), chest=(2, 0, 0), neck=(-4, 0), neck2=(4, 0), head=(20, 0), ears=(40, 40), LF=(0, .13, .02, 34, 50), RF=(0, .05, .0, 16, 24))), (.36, dict(at=(0, -.02, -.12), LF=(0, .12, .12, 30, 44), RF=(0, .0, 0, 0, 0))), (.50, dict(at=(0, -.055, .18), hips=(7, 0, 0), spine=(-2, 0), chest=(8, 0, 0), neck=(62, 0), neck2=(16, 0), head=(20, 0), LF=(0, 0, .20, 0, 0, -9), RF=(0, 0, 0, 12), LH=(0, 0, 0, 28), RH=(0, 0, 0, 28))), (.60, dict(at=(0, -.075, .13), hips=(2, 0, 0), neck=(54, 0), neck2=(18, 0), head=(26, 0), tail=(24, 0))), (.78, dict(at=(0, -.02, .02), hips=(0, 0, 0), chest=(0, 0, 0), spine=(0, 0), neck=(4, 0), neck2=(0, 0), head=(-2, 0, 0), LF=(0, 0, .20, 0, 0, -9), LH=(0,) * 6, RH=(0,) * 6, RF=(0,) * 6)), (.88, dict(LF=(0, .06, .10, 24, 36), head=(-4, 0, 16))), (.98, dict(LF=(0,) * 6, head=(-4, 0, -12), at=(0, 0, 0))), (1.06, dict(head=(-8, 0, 3)))]
    return prowl.play(keys, 34 / 30, home=HOME)


def bleating():
    """With the whole body. The mouth is the largest thing it has."""
    base = dict(at=(0, -.02, 0), hips=(0, 0, 0), chest=(1, 0, 0), neck=(10, 0), neck2=(0, 0), head=(-14, 0), jaw=(2,), ears=(20, 20)); out = lambda m: dict(at=(0, -.035, .03), hips=(2, 0, 0), chest=(3, 0, 0), neck=(4, 8 * m), neck2=(-6, 6 * m), head=(-30, 4 * m), jaw=(28,), ears=(44, 44))
    return prowl.play([(0, base), (.18, out(1)), (.72, out(.6)), (.92, base), (1.12, out(-1)), (1.70, out(-.6)), (1.9, base), (2., base)], 2., loop=True, shake=[('jaw', (5,), 8, .15, .85), ('head', (2.5,), 8, .15, .85), ('jaw', (5,), 8, 1.1, 1.85), ('head', (2.5,), 8, 1.1, 1.85)])


def shying():
    keys = [(.12, dict(at=(.045, .03, -.05), hips=(-2, -7, 6), chest=(0, 6, 2), neck=(-8, 14), neck2=(-4, 10), head=(0, 8, -8), jaw=(16,), ears=(50, 50), LF=(0, .11, 0, 22, 26), RF=(0, .10, 0, 22, 26), LH=(0,) * 6, RH=(0,) * 6, tail=(30, 0))), (.25, dict(at=(.03, -.09, -.03), hips=(1, -3, -4), chest=(3, 2, 0), neck=(28, 6), neck2=(8, 4), head=(-10, 0, 4), LF=(0,) * 6, RF=(0,) * 6, jaw=(4,))), (.40, dict(at=(0, .008, 0), hips=(0, 0, 0), chest=(0, 0, 0), neck=(6, 0), neck2=(2, 0), head=(-6, 0, 0), jaw=(0,), ears=(0, 0)))]
    return prowl.play(keys, 16 / 30, home=HOME)


def flopping():
    """It says nothing. All four legs fold at once and the wool sits down on the ground like a sack, and then the sack tips over."""
    keys = [(.12, dict(at=(0, .015, -.02), neck=(0, 0), neck2=(-2, 0), head=(4, 0), jaw=(8,), ears=(-10, -10), **herd.NONE)), (.40, dict(at=(0, -.30, 0), hips=(-3, 0, 2), spine=(3, 0), chest=(3, 0, 0), neck=(22, 4), neck2=(6, 4), head=(-4, 0, 4), LF=herd.kneel(.95), RF=herd.kneel(.9), LH=(.03, 0, .12, 26), RH=(.03, 0, .12, 26), ears=(40, 40))), (.52, dict(at=(0, -.27, 0), neck=(14, 4), jaw=(3,), tail=(24, 0))), (.68, dict(at=(.01, -.33, 0), hips=(-2, 0, -5), neck=(30, 8), neck2=(10, 6), LF=herd.kneel(1.), RF=herd.kneel(1.)))]
    return herd.dying(keys, (.64, 1.10), home=HOME, limp=2.0, bounce=.045, after=lambda p, t: p.add(Neck=(-6 * bump(t, .92, 1.26), 0), Tail=(0, 24 * bump(t, .95, 1.25))))


def scrambling():
    def more(p, t, T): p.add(Neck=(0, 10 * bump(t, .5, 1.1)), Head=(0, 0, 14 * sin(28 * t) * bump(t, 1.4, 1.86)), Hips=(0, 0, 5 * sin(28 * t) * bump(t, 1.4, 1.86)), Tail=(0, 30 * sin(28 * t) * bump(t, 1.35, 1.88)))
    return herd.getting(herd.homing(herd.behind_first(style, sit=-.26, heave=16), HOME, 0, .3), ((0, 0), (.42, .26), (.72, .50), (1.12, .58), (1.36, .78), (1.55, .91), (57 / 30, 1)), more)


def clips(s):
    return herd.soften(dict(Standing=(wondering(), 121, True, {}), Eating=(mowing(), 121, True, {}), Walking=trudging(), Running=stampeding(), Leaping=(popping(), 31, False, dict(air=[12 / 30, 19 / 30])), Striking=(bumping(), 35, False, dict(hits=[16 / 30])), Casting=(bleating(), 61, True, {}), Hurt=(shying(), 17, False, {}), Falling=(flopping(), 40, False, {}), Rising=(scrambling(), 58, False, {})), SOFT)


rig = Rig(J, four.legs(FRONT, HIND))
style = four.Style(size=.75, rig=rig, walk=(1.0, 29, .64, .10), run=(2.3, 14, .27, .20), graze=(20, 58, 42, -73), dead=((0, 9, 0), (0, 13, 0), (-10, 0, 24)), ram=True, lift=.26, ear=.7)
anchors = {'Cast.L': ('Head', (.190, .845, .436)), 'Cast.R': ('Head', (-.190, .845, .436)), 'Mouth': ('Head', (0, .744, .682)), 'Back': ('Spine', (0, .79, -.06)), 'HeadTop': ('Head', (0, 1.0, .44))}
finish.build(HERE, 'sheep', m, rig, clips, style, anchors, dict(height=1.0, shoulder=.78, radius=.30, mass=55), bare=('Fleece',))
