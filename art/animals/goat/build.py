"""Farm goat. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Lean and bony: sharp hips, hollow flanks over a hanging belly, thin upright neck, long beard, short horns swept back, cocked tail, coat in patches of brown, white and black."""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import four
import horned
import herd
import prowl
from motion import K, bump, smooth
from rig import Rig
from shape import Model, color, mix, oval, ring

WHITE, DUSTY, BROWN, RUST, BLACK, SOCK = color(192, 178, 154), color(160, 145, 122), color(112, 78, 54), color(130, 92, 63), color(54, 45, 41), color(66, 54, 47)
NOSE, HOOF, EYE, HORN, GROOVE, TIP, INNER = color(62, 50, 46), color(46, 40, 37), color(22, 16, 14), color(116, 101, 82), color(92, 79, 64), color(68, 58, 50), color(158, 124, 104)

there = horned.Skull(.412, .915, 44, .92); on = horned.Skull(0, 0, 44, .92 * 1.18); on.o = np.array(there(.297, -.066)) - np.array(on(.297, -.066))   # the head is larger than life; it grows about the mouth
J = {'Hips': (None, (0, .560, -.245)), 'Spine': ('Hips', (0, .572, -.095)), 'Chest': ('Spine', (0, .572, .065)), 'Neck': ('Chest', (0, .588, .245)), 'Neck2': ('Neck', (0, .712, .335)),
     'Head': ('Neck2', on(.020, -.055, 0.)), 'Jaw': ('Head', on(.075, -.075, 0.)), 'Tail': ('Hips', (0, .655, -.380))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Ear' + s: ('Head', on(.030, -.020, m * .052)),
          'Shoulder' + s: ('Chest', (m * .068, .615, .183)), 'Upper' + s: ('Shoulder' + s, (m * .093, .475, .293)), 'Fore' + s: ('Upper' + s, (m * .090, .382, .198)),
          'Cannon' + s: ('Fore' + s, (m * .083, .222, .220)), 'ForeFoot' + s: ('Cannon' + s, (m * .082, .072, .213)),
          'Thigh' + s: ('Hips', (m * .066, .545, -.268)), 'Shin' + s: ('Thigh' + s, (m * .099, .405, -.183)), 'Hock' + s: ('Shin' + s, (m * .082, .257, -.347)), 'Foot' + s: ('Hock' + s, (m * .082, .075, -.318))}
FRONT, HIND = (.082, .263), (.082, -.266)

m = Model(42)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)

CROUP = ((0, 0), (.004, .16), (.12, .66), (.30, .96), (.52, .90), (.78, .66), (.96, .32), (1, 0))
BARREL = ((0, 0), (.006, .13), (.11, .52), (.36, .84), (.64, 1), (.85, .84), (.97, .42), (1, 0))
GIRTH = ((0, 0), (.006, .16), (.09, .54), (.32, .90), (.54, 1), (.76, .72), (.94, .34), (1, 0))
NECK = ((0, 0), (.03, .40), (.14, .72), (.34, .95), (.56, 1), (.78, .84), (.94, .48), (1, 0))
trunk = [((-.395, .605), (-.380, .490), .038, CROUP), ((-.352, .664), (-.355, .430), .092, CROUP), ((-.262, .706), (-.265, .395), .120, CROUP), ((-.165, .686), (-.165, .345), .112, BARREL), ((-.035, .674), (-.035, .292), .142, BARREL), ((.072, .684), (.080, .300), .138, BARREL),
         ((.155, .712), (.188, .322), .116, GIRTH), ((.215, .720), (.292, .385), .100, GIRTH), ((.255, .762), (.374, .490), .083, NECK), ((.300, .826), (.418, .622), .068, NECK), ((.345, .886), (.446, .728), .058, NECK), ((.386, .914), (.462, .802), .048, NECK)]
# corners slid along the flank, so that the edges of the patches run round: (ring, corner), left ones first
SLIDE = {(5, 2): -.035, (5, 3): .010, (5, 4): .018, (5, 5): -.025, (3, 2): .028, (3, 3): .006, (4, 12): .026, (4, 11): .014, (4, 10): -.030}
WIDE, HIGH, LOW = (1.0, 1.02, 1.04, 0.88, 1.06, 1.08, 1.06, 1.0, 0.98, 1.0, 1.05, 1.05), (0, 0.012, 0.022, 0, -0.01, 0, 0.012, 0.01, 0, 0, 0, 0), (0, 0, 0, -0.03, 0.035, 0.03, 0, 0, 0, 0, 0, 0)   # where the mass sits: share of the width, and how far back and belly stand out
trunk = [((a[0], a[1] + u), (b[0], b[1] - d), w * k, out) for (a, b, w, out), k, u, d in zip(trunk, WIDE, HIGH, LOW)]
rows = []
for i, (a, b, w, out) in enumerate(trunk):
    r = ring(a, b, w, out); n = len(r)
    for k in range(n):
        j = min(k, n - k)
        if i == 2 and j == 2: r[k] += [0, .026, 0]; r[k, 0] *= 1.20  # hip bones
        if i == 3 and j in (2, 3): r[k, 0] *= .80  # hollow flank
        r[k, 2] += SLIDE.get((i, k), 0)
        if 0 < j < n // 2: r[k] += m.rng.uniform(-.005, .005, 3)
    rows.append(r)

# One letter a facet of four corners, from the back down to the belly; columns run from the rump to the head.
LEFT = ('WWWWWWKKKKK', 'WWWWWWKKKKK', 'WWWWWKKKKKK', 'WWWWWKKKKKK', 'WWWWKKKKKKK', 'DDDDKKKKKKK', 'DDDDDKKKKKK')
RIGHT = ('WBBWWWKKKKK', 'BBBBWWKKKKK', 'BBBBWWWKKKK', 'WBBWWWWKKKK', 'WWWWWWKKKKK', 'DDDDDKKKKKK', 'DDDDDKKKKKK')
TONE = dict(B=BROWN, S=BROWN * .92, K=BLACK, W=WHITE, D=DUSTY)
turn = iter(range(10 ** 6))


def coat(c, n, i):
    k = next(turn); body = 28 * (len(rows) - 1)  # shell paints two triangles a facet, ring by ring, then the fans of the two caps
    j = (k // 2 if k < body else k - body) % 14
    return TONE[LEFT[j][i] if j < 7 else RIGHT[13 - j][i]], 1


m.shell('Body', rows, [{'Hips': 1}, {'Hips': 1}, {'Hips': 1}, mix('Hips', 'Spine', .25), mix('Spine', 'Chest', .25), mix('Spine', 'Chest', .8), {'Chest': 1}, mix('Chest', 'Neck', .35), {'Neck': .85, 'Neck2': .15}, mix('Neck', 'Neck2', .6), mix('Neck2', 'Head', .25), mix('Neck2', 'Head', .75)], coat, caps=(.008, .004))

SKULL = ((0, 0), (0, .55), (.22, 1), (.55, .92), (.86, .62), (1, .28), (1, 0))
skull = [((-.022, -.030), (.028, -.112), .040), ((.022, .010), (.062, -.134), .059), ((.070, .020), (.098, -.132), .066), ((.125, .008), (.145, -.108), .054), ((.190, -.012), (.195, -.080), .038), ((.248, -.020), (.248, -.066), .033), ((.288, -.026), (.285, -.064), .031), ((.310, -.042), (.303, -.062), .019)]


def face(c, n, i):
    if i == 6 or i == 5 and n[2] > .55: return NOSE, 0
    if on.up(n) > .62 and 1 < i < 6 or i == 5: return WHITE * .95, 1  # blaze and pale muzzle
    if on.up(n) < -.6: return BROWN * .85, 1
    return (BROWN if i < 3 else RUST), 1


m.shell('Head', on.rings(skull, SKULL), {'Head': 1}, face, rough=.0015, caps=(0, .004))
JAW = ((0, 0), (0, .9), (.55, 1), (1, .5), (1, 0))
m.shell('Jaw', on.rings([((.100, -.075), (.108, -.134), .038), ((.168, -.064), (.174, -.110), .033), ((.232, -.054), (.234, -.092), .027), ((.275, -.054), (.273, -.086), .024), ((.297, -.056), (.292, -.076), .015)], JAW), {'Jaw': 1}, lambda c, n, i: (BROWN * .9 if i < 1 else DUSTY, 1), rough=.001)
beard = [((.160, -.090), (.262, -.076), .019), ((.182, -.150), (.270, -.130), .025), ((.214, -.225), (.284, -.205), .018)]
m.shell('Beard', [[on(*a, w * .5), on((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, w), on(*b, w * .5), on(*b, -w * .5), on((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, -w), on(*a, -w * .5)] for a, b, w in [(a, b, w * 2.0) for a, b, w in beard]] + [[on(.305, -.400, 0)]], {'Jaw': 1}, flat(DUSTY * 1.06, 1), rough=.002)
four.patch(m, 'Head', on, [(.126, -.036), (.112, -.047), (.092, -.044), (.080, -.028), (.094, -.015), (.114, -.020)], (.002, .005), EYE, 0, 'Eyes')
four.patch(m, 'Head', on, [(.291, -.041), (.279, -.047), (.269, -.039), (.279, -.031)], (.002, .002), NOSE * .5, 0, 'Nostrils')
horned.ear(m, on(.026, -.024, .046), (.92, -.34, -.12), .044, .215, .020, BROWN * .95, INNER)

line = [(.030, .885, .412), (.054, .962, .398), (.096, 1.016, .342), (.142, 1.028, .268), (.182, 1.000, .202)]
horned.horn(m, line, (.038, .037, .033, .025, .012), 10, lambda c, n, i: ((TIP if i >= 7 else HORN * (1.5 - .05 * i)), 0), flat=.76, knobs=.08, smooth_tip=.3)

m.shell('Tail', [oval(0, .652, -.366, .034, .026, 5), oval(0, .706, -.412, .050, .024, 5), oval(0, .764, -.424, .042, .018, 5), np.array([[0, .836, -.396]])], [mix('Hips', 'Tail', .5)] + [{'Tail': 1}] * 3, lambda c, n, i: (WHITE if n[2] < 0 else BLACK, 1), rough=.002)


def leg(c, n, i):
    if i > 4: return SOCK, 1
    if c[2] < 0 and c[0] < 0: return (WHITE if i < 2 else DUSTY), 1  # the right hind leg is white
    return BROWN * (1 if i < 3 else .85), 1


fore = [(.054, .625, .178, .019, .035), (.086, .555, .204, .034, .070, 6, 8), (.101, .474, .238, .040, .072, 6, 4), (.095, .402, .218, .034, .055), (.087, .324, .209, .026, .034), (.083, .253, .218, .020, .024), (.082, .222, .223, .024, .028),
        (.082, .187, .218, .017, .020), (.082, .113, .214, .016, .019), (.082, .072, .214, .022, .025), (.082, .027, .235, .015, .017)]
hind = [(.039, .625, -.268, .019, .037), (.078, .553, -.276, .038, .088, 6, 10), (.097, .471, -.261, .046, .100, 6, 8), (.094, .402, -.253, .038, .078, 6, 6), (.088, .339, -.290, .028, .049, 6, 14), (.083, .290, -.329, .021, .031, 6, 22), (.082, .254, -.347, .024, .030, 6, 10),
        (.082, .214, -.340, .018, .021), (.082, .117, -.323, .017, .019), (.082, .075, -.318, .022, .025), (.082, .027, -.296, .015, .017)]
horned.limbs(m, fore, hind, leg)
four.hooves(m, FRONT, HIND, .025, .068, .052, flat(HOOF))


# ---- movement

from math import sin
HOME = dict(neck=(-4,), neck2=(6,), head=(2,), tail=(-8,), ears=(4, 4))     # the tail stands up, always
BROW, BUTT = (0, .985, .458), (0., .3586, .7855)                            # the forehead, and where it is at the butt, from the rules
SOFT = dict(Tail=(12, 8), Beard=(14, 10))
merge = lambda *keys: sorted((k for q in keys for k in q), key=lambda k: k[0])
CHEW = lambda t, n, d=.13, w=9: [(t + d * i, dict(jaw=((1, 8, 3)[i % 3], 0, (-w, 0, w)[i % 3]))) for i in range(n)]
FLICK = lambda t, m=1: [(t, dict(tail=(-8, 0))), (t + .08, dict(tail=(-14, 26 * m))), (t + .17, dict(tail=(-14, -26 * m))), (t + .26, dict(tail=(-14, 20 * m))), (t + .38, dict(tail=(-8, 0)))]


def pilfering():
    """What is that, and can one eat it? The neck grows long towards you, the lip feels, pulls at it twice, and then the goat looks away and chews as if nothing had been."""
    reach = dict(at=(0, -.030, .055), hips=(3, 0, 0), chest=(5, 0, 0), neck=(38, 9), neck2=(2, 6), head=(-22, 4, 8), ears=(-8, -8)); keys = [(.20, HOME | dict(at=(0, 0, 0), hips=(0, 0, 0), chest=(0, 0, 0))), (.62, reach | dict(jaw=(4,)))]
    for t in (.78, 1.18): keys += [(t, reach | dict(jaw=(12,))), (t + .10, reach | dict(jaw=(1,))), (t + .22, reach | dict(at=(0, -.020, .012), neck=(26, 9), head=(-12, 4, -12), jaw=(1,)))]
    keys += [(1.55, reach | dict(jaw=(2,))), (1.80, HOME | dict(at=(-.012, 0, 0), hips=(0, 0, -1), chest=(0, 0, 0), neck=(-10, -18), neck2=(4, -16), head=(6, -12, -9))), (3.15, HOME | dict(at=(-.012, 0, 0), hips=(0, 0, -1), neck=(-10, -18), neck2=(4, -16), head=(6, -12, -9), ears=(4, 30))), (3.40, HOME | dict(at=(0, 0, 0), hips=(0, 0, 0)))]
    return prowl.play(merge(keys, CHEW(1.90, 11), FLICK(1.95), FLICK(2.7, -1)), 4., home=HOME, loop=True)


def ransacking():
    """It scrapes with the hoof to see what is under it, tears at it with the whole neck, and lifts the head to chew with its mouth full."""
    low = dict(at=(0, -.055, .02), hips=(4, 0, 0), spine=(2, 0), chest=(12, 0, 0), neck=(80, 0), neck2=(36, 0), head=(-60, 0, 0), jaw=(3,), ears=(18, 18), LF=(0, 0, .09, 0, 0, -6)); up = HOME | dict(at=(0, 0, 0), hips=(0, 0, 0), spine=(0, 0), chest=(0, 0, 0), jaw=(1,), LF=low['LF']); keys = [(0, low)]
    paw = lambda t: [(t, dict(RF=(0,) * 6)), (t + .10, dict(RF=(0, .12, .10, 30, 50), at=(.018, -.050, .01))), (t + .19, dict(RF=(0, .004, .10, 0, 0))), (t + .31, dict(RF=(0, .004, -.12, 14, 0), at=(.010, -.055, .02))), (t + .42, dict(RF=(0,) * 6))]
    for t, m in ((.95, 1), (1.42, -1)): keys += [(t, low), (t + .08, low | dict(jaw=(13,))), (t + .15, low | dict(jaw=(1,))), (t + .28, low | dict(at=(0, -.035, -.045), neck=(66, 9 * m), head=(-40, 6 * m, 20 * m), jaw=(1,)))]
    keys += [(1.92, low), (2.20, up | dict(neck=(-8, 12), neck2=(5, 10), head=(3, 8, 6))), (3.50, up | dict(neck=(-8, 12), neck2=(5, 10), head=(3, 8, 6))), (3.90, low), (4., low)]
    return prowl.play(merge(keys, paw(.08), paw(.48), CHEW(2.25, 9), FLICK(1.0), FLICK(2.6, -1)), 4., loop=True)


WALK, RUN = (1.04, 28), (2.45, 14)


def sauntering():
    """Hips from side to side, tail up, the beard swinging, and the nose a little ahead of its owner: quick, light, on its way to do something that is not allowed."""
    sp = herd.spans(28, 17 / 28, 0, .5, 7 / 28, 21 / 28); n = lambda a, x, y: [(a, x), (a + .25, y), (a + .5, x), (a + .75, y)]
    return prowl.gait(style, *WALK, sp, (.135, .115), dict(at=[(.05, (.014, -.050, .006)), (.31, (.022, -.018, -.004)), (.55, (-.014, -.050, .006)), (.81, (-.022, -.018, -.004))], hips=[(.05, (.6, -7, 0)), (.31, (-.6, 0, 6)), (.55, (.6, 7, 0)), (.81, (-.6, 0, -6))], spine=[(.05, (0, 6, 0)), (.55, (0, -6, 0))], chest=[(.28, (0, 3, -3)), (.78, (0, -3, 3))], neck=[(.05, (12, 5)), (.30, (2, 0)), (.55, (12, -5)), (.80, (2, 0))], neck2=n(.28, (7, 0), (3, 0)), head=[(.08, (-6, 0, 7)), (.33, (2, 0, 0)), (.58, (-6, 0, -7)), (.83, (2, 0, 0))],
        ears=[(.1, (14, -4)), (.6, (-4, 14))], tail=[(.2, (-10, 14)), (.7, (-10, -14))]), reach=dict(LF=.02, RF=.02, LH=.02, RH=.02), wide=dict(LF=-.02, RF=-.02, LH=-.015, RH=-.015), back=((26, 66), (24, 56)), blade=8., fold=66, peak=(.42, .46))


def scampering():
    """A gallop that cannot be serious: every round the hind end is thrown up and out to one side, and the head goes the other way."""
    sp = herd.spans(14, 4 / 14, 0, 2 / 14, 7 / 14, 8 / 14)
    return prowl.gait(style, *RUN, sp, (.22, .28), dict(at=[(.10, (.02, -.100, 0)), (.36, (0, .030, .008)), (.60, (-.02, -.085, 0)), (.86, (0, .075, -.008))], hips=[(.05, (-12, 0, 4)), (.34, (0, -6, 0)), (.60, (17, -9, -6)), (.86, (7, 9, 7))], spine=[(.12, (7, 0)), (.40, (-7, 4)), (.66, (-4, 5)), (.92, (9, -5))], chest=[(.12, (4,)), (.40, (-6,)), (.66, (-3,)), (.92, (5,))],
        neck=[(.12, (4, 0)), (.40, (-14, 6)), (.66, (16, 4)), (.92, (0, -6))], neck2=[(.2, (0,)), (.7, (8,))], head=[(.14, (4, 0, 0)), (.42, (12, 0, -10)), (.90, (6, 0, 12))], jaw=[(0, (4,))], ears=[(.1, (36, 36)), (.6, (6, 6))], tail=[(.15, (-16, 12)), (.65, (6, -12))]), reach=dict(LF=.02, RF=.02, LH=.05, RH=.05), back=((34, 84), (34, 82)), blade=12., brief=(3, 3), fold=82, peak=(.44, .44), out=dict(LH=.05, RH=-.01))


def capering():
    """For joy, and crooked: in the air the hind end goes to the left, the head to the right, and one hind leg kicks at nobody."""
    leg = lambda y, z, p, f, x=0: (x, y, z, p, f)
    keys = [(.24, dict(at=(0, -.170, -.03), hips=(2, 0, 0), spine=(7, 0), chest=(5, 0, 0), neck=(16, 0), head=(4, 0), **herd.NONE)), (.3667, dict(at=(0, .090, .01), hips=(-10, 4, 4), spine=(-4, 0), chest=(-2, 0, 0), neck=(-12, 0), LF=leg(.18, .05, 60, 70), RF=leg(.12, .03, 46, 50), LH=leg(0, 0, 34, 0), RH=leg(0, 0, 34, 0))), (.50, dict(at=(0, .400, .01), hips=(9, 20, 20), spine=(3, -14), chest=(3, -12, -6), neck=(-4, -16), neck2=(4, -14), head=(10, -8, -22), jaw=(9,), ears=(40, -10), LF=leg(.52, .06, 80, 104), RF=leg(.50, .10, 66, 80), LH=leg(.60, -.26, 78, -12, .10), RH=leg(.46, .02, 76, -12, .04), tail=(-20, 26))),
            (.6667, dict(at=(0, .040, .01), hips=(8, 6, 4), spine=(0, -3), chest=(0, -3, 0), neck=(-8, -4), head=(4, 0, -4), LF=leg(.0, .02, 0, 0), RF=leg(.02, .0, 0, 0), LH=leg(.10, -.04, 24, -4), RH=leg(.07, -.02, 20, -4))), (.72, dict(LH=(0,) * 6, RH=(0,) * 6, LF=(0,) * 6, RF=(0,) * 6)), (.78, dict(at=(0, -.170, .01), hips=(1, 0, 0), spine=(7, 0), chest=(6, 0, 0), neck=(16, 0), head=(2, 0, 0), jaw=(1,), tail=(0, 0))), (.89, dict(at=(0, .012, 0), spine=(0, 0), chest=(0, 0, 0), neck=(-8, 0), head=(4, 0, 12))), (1., {})]
    return prowl.play(keys, 1., home=HOME)


def nudging():
    """Chin in, eyes on you, a little hop on both forelegs, and the forehead is in your stomach. Then it looks up to see how you took it."""
    e = style.hit
    keys = [(.13, dict(at=(0, -.010, -.05), neck=(-16, 0), neck2=(18, 0), head=(26, 0, 0), ears=(30, 30), **herd.NONE)), (.30, dict(at=(0, .020, -.115), hips=(-15, 0, 0), spine=(4, 0), chest=(0, 0, 0), neck=(4, 0), neck2=(26, 0), head=(44, 0, 12), LF=(0, .22, .10, 50, 70, -4), RF=(0, .18, .06, 46, 64, -4), LH=(0, 0, 0, 8), RH=(0, 0, 0, 8))), (e - .07, dict(LF=(0, .03, .17, 6, 6, -8), RF=(0, .02, .13, 6, 6, -6))), (e, dict(at=(0, -.12, .12), hips=(4, 0, 0), spine=(-1, 0), chest=(9, 0, 0), neck=(58, 0), neck2=(18, 0), head=(30, 0, 0), LF=(0, 0, .17, 0, 0, -8), RF=(0, 0, .13, 0, 0, -6), LH=(0, 0, 0, 28), RH=(0, 0, 0, 28), tail=(20, 0))),
            (e + .11, dict(at=(0, -.075, .075), hips=(0, 0, 0), chest=(3, 0, 0), neck=(30, 0), neck2=(4, 0), head=(-14, 0, 0), tail=(-16, 0))), (.84, dict(at=(0, -.02, .03), neck=(-6, 0), neck2=(4, 0), head=(2, 0, 22), ears=(-8, 24), LF=(0, 0, .17, 0, 0, -8), LH=(0,) * 6, RH=(0,) * 6)), (.92, dict(LF=(0, .06, .08, 26, 32), RF=(0, 0, .13, 0, 0, -6), head=(2, 0, 22))), (1.0, dict(LF=(0,) * 6, RF=(0, .05, .06, 22, 28), at=(0, 0, 0))), (1.07, dict(RF=(0,) * 6))]
    return prowl.play(herd.sure(style, keys, e, 'Head', BROW, BUTT, HOME), 34 / 30, home=HOME)


def begging():
    """It walks on its hind legs. Up there is something, there always is; the neck is long, the mouth goes for it, the forehooves tread the air."""
    paw = lambda a, b: (0, .74 + .06 * a, .20, 60 + 14 * a, 86 + 10 * b, -4); keys = []
    for t, m in ((0, 1), (.5, -1), (1., 1), (1.5, -1), (2., 1)): keys += [(t, dict(at=(.035 * m, -.035, -.10), hips=(-50, 4 * m, 3 * m), spine=(-3, 0), chest=(-4, 0, 0), neck=(6, 6 * m), neck2=(-8, 5 * m), head=(-14, 0, 9 * m), jaw=(3,), ears=(18, 18), tail=(6, 14 * m), LF=paw(m, 1), RF=paw(-m, 1), LH=(0,) * 6, RH=(0,) * 6)), (t + .25, dict(at=(0, .005, -.095), neck=(-2, 0), head=(-20, 0, 0), jaw=(17,)))]
    return prowl.play([k for k in keys if k[0] <= 2.], 2., loop=True)


def bolting():
    """All four feet are somewhere else at once, and it is offended."""
    leg = lambda y, x, p, f: (x, y, 0, p, f)
    keys = [(.12, dict(at=(.09, .080, -.03), hips=(-5, -9, 9), spine=(5, 7), chest=(0, 9, 4), neck=(-20, 12), neck2=(0, 10), head=(6, 6, -16), jaw=(18,), ears=(40, 40), tail=(20, 0), LF=leg(.24, .06, 44, 60), RF=leg(.20, .06, 40, 54), LH=leg(.18, .06, 34, -8), RH=leg(.16, .06, 30, -8))), (.24, dict(at=(.05, -.130, -.02), hips=(2, -3, -4), spine=(5, 2), chest=(5, 3, 0), neck=(10, 8), neck2=(8, 6), head=(10, 2, -4), jaw=(3,), LF=(.05, 0, 0), RF=(.05, 0, 0), LH=(.05, 0, 0), RH=(.05, 0, 0))), (.33, dict(LF=(0, .04, 0, 16, 20), LH=(.05, 0, 0), RF=(.05, 0, 0))), (.41, dict(LF=(0,) * 6, LH=(0, .03, 0, 12), RH=(.05, 0, 0), RF=(0, .03, 0, 14, 16), at=(.0, .0, 0), hips=(0, 0, 0), chest=(0, 0, 0), spine=(0, 0), neck=(-12, 0), head=(2, 0, 8))), (.49, dict(LH=(0,) * 6, RF=(0,) * 6, RH=(0,) * 6))]
    return prowl.play(keys, 16 / 30, home=HOME)


def buckling():
    """One bleat, straight up. The legs go in four directions, it stands on them for a moment like a table, and the table falls."""
    keys = [(.12, dict(at=(0, .02, -.02), neck=(-18, 0), neck2=(-4, 0), head=(-14, 0, 0), jaw=(24,), ears=(44, 44), tail=(10, 0), **herd.NONE)), (.22, dict(LF=(0, .05, .03, 18, 20), RF=(0, .03, -.02, 14, 16), LH=(0, .04, 0, 16), RH=(0, 0, 0, 0))), (.34, dict(at=(0, -.12, .0), hips=(3, 0, 7), spine=(2, 0), neck=(-10, -10), head=(-4, 0, -10), LF=(.10, 0, .11, 0, 0, -6), RF=(-.10, 0, .05, 0, 0, -4), LH=(.09, 0, -.08, 6), RH=(-.08, 0, .05, 0))), (.50, dict(at=(.02, -.22, .02), hips=(8, 0, -9), chest=(3, 0, 0), neck=(16, 10), neck2=(6, 8), head=(0, 0, 14), jaw=(6,), LF=(.10, 0, .13, 0, 0, -8), RF=herd.kneel(.8), RH=(-.06, 0, .06, 14))), (.62, dict(at=(.03, -.30, .02), hips=(5, 0, -16), LF=herd.kneel(.9), RF=herd.kneel(1.)))]
    return herd.dying(keys, (.56, 1.02), home=HOME, limp=1.9, bounce=.05, after=lambda p, t: p.add(Neck=(-10 * bump(t, .84, 1.2), 0), Tail=(10 * bump(t, .8, 1.2), 14 * bump(t, .95, 1.25))))


def bouncing_back():
    """Behind first, as if somebody pulled it up by the tail; it stays like that and thinks, nose on the ground, then the front jumps after."""
    def more(p, t, T): p.add(Neck=(14 * bump(t, .7, 1.4) - 8 * bump(t, 1.35, 1.8), 0), Head=(-6 * bump(t, .7, 1.4), 0, 16 * sin(30 * t) * bump(t, 1.70, 2.2)), Hips=(0, 0, 4 * sin(30 * t) * bump(t, 1.75, 2.24)), Tail=(-10 * bump(t, .8, 1.6), 22 * sin(34 * t) * bump(t, 1.6, 2.24)))
    return herd.getting(herd.homing(herd.behind_first(style, sit=-.28, heave=20), HOME, 0, .3), ((0, 0), (.28, .26), (.58, .52), (1.25, .62), (1.48, .82), (1.70, .93), (2.3, 1)), more)


def scrabbling():
    """Not like the ibex, who knows how. It jumps too short on purpose or not, hangs over the edge with the chest, the hind hooves drum on the wall, and it is up, and shakes itself, and that is how it was meant."""
    def fn(s, t, T):
        b, m, c, _ = horned.flight(s); R = s.rise; p = four.Pose(); k = lambda *x: K(t, *x); h = s.size; y = horned.bounding(s, t, T).move[1]; up = c + .22; late_ = up + .02
        p.move += [0, y + h * k((0, 0), (.20, .02), (b, 0), (c - .05, 0), (c + .06, -.13), (up, -.03), (up + .10, .04), (T - .08, 0), (T, 0)), h * k((0, 0), (.36, -.13), (b, .10), (m, .05), (c, -.05), (c + .08, -.03), (up, .05), (T, 0))]; q = bump(t, c - .02, up + .06)
        p.add(Hips=(k((0, 0), (.12, -4), (.36, -11), (b, -44), (m, -22), (c, -24), (c + .10, -26), (up, -4), (up + .12, 5), (T, 0)), 7 * sin(38 * (t - c)) * q, 7 * sin(38 * (t - c) + 1.2) * q), Spine=(k((0, 0), (.36, 8), (b, -6), (m, 5), (c, 8), (up, 9), (T, 0)), 0), Chest=(k((0, 0), (.36, 5), (b, -4), (m, 6), (up, 7), (T, 0)), 0),
              Neck=(k((0, 0), (.18, 14), (.36, 4), (b, 12), (m, 24), (c, 34), (up, 16), (up + .14, -8), (T, 0)), 0), Neck2=(k((0, 0), (.2, 4), (b, 0), (c, 2), (T, 0)), 0), Head=(k((0, 0), (.18, -12), (.36, -8), (b, 4), (c, -10), (up, 0), (T, 0)), 0, 15 * sin(34 * t) * bump(t, up + .08, T - .02)), Tail=(k((0, 0), (b, -14), (c, 24), (up, -14), (T, 0)), 20 * sin(34 * t) * bump(t, up, T - .02)))
        four.ears(p, s, k((0, 0), (.18, -10), (b, 40), (c, 8), (T, 0)), k((0, 0), (.18, -10), (b, 40), (c, 8), (T, 0)))
        for i, leg in enumerate(four.FEET):
            front = leg[1] == 'F'; late = .03 * (i % 2)
            go = (.36 if front else b) + late; land = (c - .02 if front else late_) + (late if front else 1.5 * late); near = -.06 * h if front else 0.
            if t < go: q = dict(y=0, z=0, pitch=0 if front else k((0, 0), (.36, 6), (b, 38)))
            elif t < land:
                fly = t - go; to = land - .11; down = smooth((t - to) / (land - to)); rise = smooth(fly / (.17 if front else .12)); drum = sin(6.2832 * 7 * (t - c) + 3.1416 * (i % 2)) * bump(t, c - .06, late_)
                under = y + h * (k((b, .46), (m, .40), (c, .22)) if front else k((b, .02), (b + .12, .12), (m, .20), (c, .04), (late_, .20)) + .13 * drum)
                q = dict(y=max(0, under * rise) * (1 - down) + R * down, z=(h * (k((go, 0), (b, .20), (m, .08), (c, .0)) if front else k((go, 0), (go + .12, -.28), (m, -.10), (c, -.22), (late_, -.14)))) * (1 - down) + near * down, pitch=(1 - down) * (k((go, 0), (b, 60), (m, 80), (land, 30)) if front else k((go, 38), (go + .12, 72), (m, 52), (c, 40), (late_, 46)) + 16 * drum), fold=(1 - down) * (k((go, 0), (b, 96), (m, 96), (land, 10)) if front else k((go, 0), (m, -10), (land, 0))))
            else:
                step = up + .08 + late; w = smooth((t - step) / .11) if front else 0.; q = dict(y=R + (.05 * h * sin(3.14159 * min(1, max(0, (t - step) / .11))) if front else 0), z=near * (1 - w), pitch=18 * bump(t, step, step + .11) if front else 0)
            p.feet[leg] = q
        return p
    return herd.homing(fn, HOME, .3, .3)


def clips(s):
    c = horned.clips(s) | {'Hop': horned.bound(s)}; more = {k: v[3] for k, v in c.items()}
    return herd.soften(dict(Standing=(pilfering(), 121, True, {}), Eating=(ransacking(), 121, True, {}), Walking=sauntering(), Running=scampering(), Leaping=(capering(), 31, False, more['Leaping']), Striking=(nudging(), 35, False, more['Striking']), Casting=(begging(), 61, True, {}), Hurt=(bolting(), 17, False, {}), Falling=(buckling(), 40, False, {}),
                            Rising=(bouncing_back(), 70, False, {}), Hop=(scrabbling(), c['Hop'][1], False, more['Hop'])), SOFT)


rig = Rig(J, four.legs(FRONT, HIND))
style = horned.Style(size=.70, rig=rig, walk=(1.04, 28, 17 / 28, .11), run=(2.45, 14, 4 / 14, .20), calm=.85, drop=(.045, .055), graze=(20, 70, 42, -72), dead=((0, 2, 0), (0, 2, 0), (0, 0, 26)), lift=.28, ear=1.1, rear=14, hit=.50, rise=.8, still=horned.nosing)
anchors = {'Cast.L': ('Head', (.090, 1.075, .250)), 'Cast.R': ('Head', (-.090, 1.075, .250)), 'Mouth': ('Head', there(.297, -.066, 0.)), 'Back': ('Spine', (0, .680, -.07)), 'HeadTop': ('Head', (0, 1.095, .330)), 'Brow': ('Head', (0, .985, .458))}
horned.build(HERE, 'goat', m, rig, clips, style, anchors, dict(height=1.09, shoulder=.70, radius=.25, mass=50), held=('Beard', 'Nostrils', 'Tail'))
