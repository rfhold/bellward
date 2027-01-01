"""Vampire: an old noble who starves, high shoulders in a long torn cloak, a narrow pale head. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py"""
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import cloak
import two
import upright
from motion import KK, bump
from rig import turn
from shape import Model, color, ring
from cloak import Rig
from upright import sheet
from two import Gait, Style, act, lying

SKIN, PALE, DEEP, HOLLOW = color(190, 180, 164), color(214, 206, 190), color(136, 124, 116), color(92, 78, 80)
COAT, WORN, SHADE = color(58, 52, 58), color(84, 76, 78), color(38, 34, 40)
VEST, RUST, LINEN, SOILED = color(70, 54, 54), color(54, 42, 44), color(150, 142, 126), color(112, 104, 94)
CAPE, FADED, LINING, FOLDED = color(50, 46, 54), color(82, 76, 82), color(92, 36, 38), color(64, 26, 30)
WOOL, BOOT, SOLE, HORN = color(54, 50, 54), color(48, 40, 40), color(28, 24, 24), color(120, 108, 86)
HAIR, GREY, NAIL, EYE, PIT, MOUTH = color(104, 100, 98), color(150, 146, 140), color(66, 58, 54), color(196, 182, 150), color(30, 24, 26), color(70, 26, 28)

k = 1.765 / 1.75
J = cloak.hinge(two.fingers(two.toes(upright.joints(tall=1.765, legs=1.02, arms=1.03), .105 * k, .022 * k), (.034, -.078)), k)
J = cloak.columns(J, wide=.200, top=1.455, mid=.830, back=-.096, deep=-.150); LOW = .10
R = Rig(J, tip=.181 * k, heel=.070 * k, palm=1.); at = R.at; m = Model(41); b = cloak.Body(m, R, k)
wave = lambda c, a, e, f=0.: math.sin(c[0] * a + f) + math.sin(c[1] * e + c[2] * a * .8)


def skin(c, n, i): return (DEEP if n[1] < -.6 or i == 5 and n[1] < .1 else PALE if n[1] > .35 or i == 4 else SKIN), 1


def coat(c, n, i=0): t = wave(c, 23, 17, 1.); return (SHADE if t < -1.25 else WORN if n[1] > .45 or t > 1.1 else COAT), 0


def cloth(c, n, i=0): return (SOILED * .52 if n[1] < -.2 or wave(c, 60, 50) > .9 else SOILED * .68), 0   # old and grey, or it would be a beard from afar
def linen(c, n, i=0): return (SOILED if n[1] < -.2 or wave(c, 60, 50) > .9 else LINEN), 0


# --- trunk: a long coat, open over a waistcoat
TRUNK = [((-.090, .860), (.070, .850), .110), ((-.094, .940), (.068, .930), .114), ((-.074, 1.050), (.058, 1.040), .088), ((-.094, 1.170), (.074, 1.155), .108), ((-.116, 1.300), (.092, 1.280), .136), ((-.112, 1.400), (.076, 1.385), .158), ((-.086, 1.470), (.046, 1.452), .134), ((-.054, 1.512), (.030, 1.492), .056)]
W = [{'Hips': 1}, {'Hips': 1}, {'Hips': .35, 'Spine': .65}, {'Spine': .6, 'Chest': .4}, {'Chest': 1}, {'Chest': 1}, {'Chest': 1}, {'Chest': .8, 'Neck': .2}]


def trunk(c, n, i):
    if c[2] > .03 and abs(c[0]) < .075: return (linen(c, n) if i > 4 else ((RUST if n[1] < -.1 or wave(c, 40, 30) > 1 else VEST), 0))
    return coat(c, n, i)


m.shell('Coat', [ring((z0 * k, y0 * k), (z1 * k, y1 * k), w * k) for (z0, y0), (z1, y1), w in TRUNK], W, trunk, rough=.003, caps=(.004, 0))
for s, sg in cloak.SIDES:  # edges of the coat, turned back
    path = [(.052, 1.474, .054), (.084, 1.395, .082), (.074, 1.290, .100), (.050, 1.160, .086), (.042, 1.040, .070), (.050, .930, .082)]
    m.shell('Edges', upright.rod([b.p(sg * x, y, z) for x, y, z in path], [(.016, .008), (.030, .009), (.028, .009), (.018, .008), (.014, .008), (.014, .008)], 4, up=(1, 0, 0)), [{'Chest': 1}, {'Chest': 1}, {'Chest': 1}, {'Spine': .6, 'Chest': .4}, {'Hips': .35, 'Spine': .65}, {'Hips': 1}], lambda c, n, i: (WORN if n[2] > .2 and i < 3 else COAT, 0), rough=.001)
for y, z in ((1.225, .090), (1.150, .080), (1.075, .068), (1.000, .070)):
    c = b.p(0, y, z); m.shell('Buttons', [c + np.array([[0, r, d], [r, 0, d], [0, -r, d], [-r, 0, d]]) for r, d in ((.011, -.004), (.010, .010))], {'Chest': 1} if y > 1.2 else {'Spine': .6, 'Chest': .4} if y > 1.1 else {'Hips': .35, 'Spine': .65} if y > 1.03 else {'Hips': 1}, lambda c, n, i: (HORN, 0), caps=(0, .001))
b.skirt('Skirts of the coat', [(.112, .980, .080, -.004, -.008), (.142, .840, .112, 0, -.006)], np.array([.50, .42, .47, .38, .45, .36, .44, .39, .48, .41, .46, .52]), coat, follow=(0, .40, .85), last=(.178, .150, -.010), open_=16, rough=.005)

# --- neck and head: long, hollow, the hair combed back from a high brow
m.shell('Neck', upright.rod([b.p(0, 1.450, -.018), b.p(0, 1.520, -.004), b.h(0, 1.580, .008), b.h(0, 1.640, .012)], [(.050 * k, .050 * k), (.036 * k, .034 * k), (.037 * k, .034 * k), (.046 * k, .040 * k)], 6), [{'Chest': .7, 'Neck': .3}, {'Neck': 1}, {'Head': 1}, {'Head': 1}], lambda c, n, i: (DEEP if n[2] < .1 else SKIN, 1), rough=.002)
m.shell('Neckcloth', upright.rod([b.p(x, y, z) for x, y, z in ((0, 1.494, -.060), (0, 1.520, -.012), (0, 1.538, .002))], [(.016, .050), (.064, .061), (.056, .053)], 7)[1:] , {'Chest': .5, 'Neck': .5}, cloth, rough=.002)
m.shell('Fall', upright.rod([b.p(0, 1.508, .052), b.p(.004, 1.462, .076), b.p(-.004, 1.400, .104), b.p(.002, 1.345, .118)], [(.016, .009), (.021, .009), (.025, .008), (.029, .005)], 4, up=(1, 0, 0)), [{'Chest': .6, 'Neck': .4}] + [{'Chest': 1}] * 3, cloth, rough=.002)


def gaunt(x, y, z):
    s = abs(x); x *= .90
    if y < 1.640 and z > .0 and s > .03: x *= .80; z -= .008
    if 1.64 < y < 1.66 and s > .05: x *= 1.05
    if 1.70 < y < 1.75 and s > .05: x *= .94
    if y > 1.73: y += .012
    return x, y, z


def face(c, n, i):
    y = (c[1] - at['Head'][1]) / k + 1.54; z = (c[2] - at['Head'][2]) / k + .016; x = abs(c[0]) / k
    if z > .06 and i == 3 and .012 < x < .052: return PIT * 1.6, 0
    if z > .06 and i == 2 and .012 < x < .052: return HOLLOW, 1
    if i in (0, 1) and .036 < x and 0 < z < .11: return DEEP, 1
    return (DEEP if i == 1 and z > .05 and x > .03 else PALE if n[1] > .1 or i in (4, 5, 6) and z > .05 else SKIN), 1


b.face(face, lambda c, n, i: (DEEP if n[1] < -.4 or c[2] < .05 else SKIN, 1), MOUTH, gaunt, nose=lambda x, y, z: (x * .84, y - .006 * (y < 1.66), z + .009 * (1.66 < y < 1.68)), chin=lambda x, y, z: (x * .90, y - .008 * (y < 1.59), z + .004 * (z > .09)))
b.eyes(EYE, PIT, size=.90, z=.1075, iris=color(96, 60, 44))
grey = lambda c, n, i: ((GREY if n[1] > .4 or math.sin(c[0] * 90) > .6 else HAIR * (.55 if n[1] < -.4 or math.sin(c[0] * 120 + 1) < -.7 else 1)), 0)
b.hair('Hair', [[(0, 1.800, .040), (.024, 1.798, .034), (.046, 1.782, .020), (.060, 1.744, .022)], [(0, 1.805, -.010), (.032, 1.800, -.012), (.056, 1.772, -.014), (.070, 1.706, .004)], [(0, 1.786, -.066), (.034, 1.780, -.064), (.060, 1.746, -.052), (.073, 1.670, -.024)],
                [(0, 1.728, -.104), (.036, 1.720, -.100), (.061, 1.682, -.080), (.071, 1.610, -.048)], [(0, 1.640, -.114), (.038, 1.632, -.108), (.060, 1.600, -.090), (.067, 1.545, -.058)], [(0, 1.560, -.116), (.036, 1.552, -.110), (.056, 1.530, -.096), (.061, 1.492, -.070)], [(.004, 1.452, -.128), (.030, 1.470, -.122), (.040, 1.440, -.112), (.048, 1.462, -.100)]],
       grey, [{'Head': 1}] * 5 + [{'Head': .7, 'Neck': .3}, {'Head': .3, 'Neck': .7}], rough=.003)
for x0, x1, y1, z1 in ((.070, .088, 1.440, .036), (-.072, -.080, 1.480, .044)): b.strand('Strands', [(x0 * .9, 1.735, .026), (x0 * 1.06, 1.660, .036), (x1, 1.560, .044), (x1 * 1.02, y1, z1)], (.013, .015, .013, .002), .006, grey, [{'Head': 1}, {'Head': 1}, {'Head': .8, 'Neck': .2}, {'Head': .5, 'Neck': .5}], flat=(0, 0, 1))

# --- limbs
for s, sg in cloak.SIDES:
    b.limb('Sleeves', s, 1, [(-1, (-.050, .018, -.004), (.056, .054)), (.02, (.004, .030, 0), (.060, .054)), (.26, (.006, .004, 0), (.044, .040)), (.70, (.002, 0, .002), (.034, .031)), (1.0, (0, 0, -.006), (.038, .034)), (1.30, (.002, 0, 0), (.034, .030)), (1.60, (0, 0, 0), (.030, .029))], coat, rough=.0026)
    b.limb('Cuffs', s, 1, [(1.34, (0, 0, 0), (.036, .034)), (1.42, (0, 0, 0), (.046, .043)), (1.68, (0, 0, -.004), (.060, .064))], lambda c, n, i: (WORN if i else COAT, 0), rough=.002, caps=(.002, -.012))
    b.limb('Linen', s, 1, [(1.52, (0, 0, 0), (.028, .028)), (1.76, (0, 0, 0), (.036, .038)), (1.83, (0, 0, -.004), (.032, .038))], linen, rough=.004, caps=(0, -.010))
    b.limb('Wrists', s, 1, [(1.60, (0, 0, 0), (.020, .021)), (1.93, (0, 0, 0), (.018, .021)), (2, (0, -.014, 0), (.017, .025))], lambda c, n, i: (SKIN, 1), rough=.001)
    b.hand(s, skin, NAIL, size=1.12, curl=1.9, long=1.46, claw=.030, thick=.80)
    b.limb('Breeches', s, 0, [(-1, (-.018, .020, -.006), (.074, .066)), (.10, (-.006, 0, 0), (.072, .064)), (.50, (.004, 0, .004), (.054, .047)), (.86, (0, 0, .002), (.043, .040)), (1.06, (0, 0, .004), (.046, .042)), (1.30, (.002, 0, -.006), (.042, .038))], lambda c, n, i: (WOOL * (1.18 if n[2] > .5 and i > 2 else .82 if wave(c, 40, 30) > .9 else 1), 0), rough=.003, caps=(0, -.010))
    b.boot(s, lambda c, n, i: (BOOT * (1.35 if n[1] > .5 else .8 if n[2] < -.5 else 1), 0), lambda c, n, i: (SOLE, 0), top=1.30, wide=.84, cuff=.86)

# --- the cloak: torn to strips at the hem, down to the ground, with a collar that stands
cape = lambda c, n, i: (((FOLDED if wave(c, 30, 7) > .6 else LINING) if i > 0 and not cloak.outer(c, n, (0, .55)) else CAPE * 1.35 if i >= 10 and wave(c, 40, 5) > .3 or n[1] > .5 else CAPE), 0)
before = m.rng.bit_generator.state
cloak.cape(m, 'Cloak', J, [(1.548, .100, .050, -.088), (1.545, .176, .044, -.122), (1.500, .262, .004, -.150), (1.380, .272, -.052, -.164), (1.220, .262, -.086, -.172), (1.060, .262, -.100, -.182), (.980, .267, -.105, -.188), (.900, .272, -.110, -.194), (.760, .284, -.117, -.206), (.640, .295, -.123, -.216), (0, .326, -.138, -.250)],
           np.array([.52, .36, .27, .33, .17, .10, .13, .21, .09, .15, .31, .26, .48]), cape, folds=.0018, thick=.008, bend=(.09, .22), train=(np.array([.34, .44, .54, .62, .66, .68, .68, .67, .64, .60, .52, .44, .34]), .38), rough=.005, alike=True)
m.rng.bit_generator.state = before; m.rng.uniform(size=(10, 13, 3)); [m.rng.choice(q) for q in [m.tones] * 258 + [(.98, 1.02)] * 516]   # so the parts below keep their corners and tones, however many rows the cape has
u = np.linspace(.50, 2 * math.pi - .50, 9)
sheet(m, 'Collar', [[b.p(r * math.sin(t) * (1 + .12 * (g > .5)), y0 + (y1 * (1. if 1 < j < 7 or g < .5 else .45) * (.70 if j == 6 and g > .5 else 1)) * g - .020 * max(0, math.cos(t)), z0 + r2 * math.cos(t)) for j, t in enumerate(u)] for r, r2, y0, y1, z0, g in ((.086, .072, 1.500, .0, -.020, 0.), (.104, .090, 1.500, .080, -.026, 1.), (.128, .112, 1.500, .205, -.040, 1.))], [[{'Chest': 1.}] * 9] * 3, lambda c, n, i: ((FOLDED if n @ (np.array([0, c[1], -.02]) - c) > 0 else FADED if i or n[1] > .4 else CAPE), 0), (.010, .008, .005), rough=.004)
m.shell('Cord', upright.rod([b.p(.060, 1.506, .044), b.p(0, 1.478, .066), b.p(-.060, 1.506, .044)], [.007] * 3, 4), {'Chest': 1}, lambda c, n, i: (HORN, 0))

# --- how it moves: upright and too still, then very fast
s = Style(R, low=.022, back=0, lean=(0, 0, 0), stoop=(14, 0, 0), look=(4, 0, 0), hands=((.06, -.84, .30), (.08, -.90, .20)), elbows=((.8, 0, -.8), (.7, 0, -.9)), feet=((.00, .05), (.00, -.04)), knees=((.25, 0, 1), (.25, 0, 1)), more=dict(openL=(14,), openR=(18,)), slow=1., wind=.42, blow=.08, alert=.45, breath=.25, leap=.30,
          walk=Gait(stride=1.518, frames=31, duty=(.60, .60), lift=(.040, .040), heel=(30, 30), back=(38, 38), land=(-6, -6), low=.062, bob=.003, sway=.010, twist=5, turn=1, tilt=.5, lean=5, chest=0, look=-5, nod=0, hands=((-.10, -.36, .40), (.10, -.88, .10)), elbows=((1, -.3, -.3), (.7, 0, -.9)), swing=(.0, .03), rise=.0, narrow=.25),
          run=Gait(stride=3.335, frames=21, duty=(.34, .34), lift=(.20, .20), heel=(56, 56), back=(80, 80), land=(-6, -6), low=.200, bob=-.030, sway=.015, twist=14, turn=4, tilt=2, lean=34, chest=22, look=-44, nod=1, hands=((.34, -.62, -.52), (.34, -.62, -.52)), elbows=((.8, .3, -1), (.8, .3, -1)), swing=(.03, .03), rise=.02, narrow=.25, over=dict(openL=(30,), openR=(30,), jaw=(12,))),
          cast=dict(hips=(0, -.06, 0), lean=(0, 0, 0), chest=(-3, 0, 0), head=(4, 0, 0), handL=(.30, -.10, .72), handR=(.30, -.10, .72), elbowL=(1, -.5, -.4), elbowR=(1, -.5, -.4), openL=(34,), openR=(34,), jaw=(0,)))


W = lambda **q: two.key(s, **q)
HIT = (-.1452 / R.leg, 1.2513 / R.leg, .941 / R.leg)  # palm at the blow, in legs
NECK = (0., .098, -.102)  # brings the mouth to its place, in legs


def standing(T=7.):
    """Does not breathe. The head alone turns to what has a pulse, stops, tilts; a finger or two feel for it. Then the head is back and nobody saw it go."""
    return act(s, [(0, W(hips=(0, 0, 0), lean=(0, 0, 0), chest=(14, 0, 0), head=(4, 0, 0), handL=(.06, -.84, .30), handR=(.08, -.90, .20), openL=(14,), openR=(18,), jaw=(0,))), (1.3, W(head=(4, 0, 0), openR=(18,), handR=(.08, -.90, .20), chest=(14, 0, 0), hips=(0, 0, 0), jaw=(0,))), (2.5, W(head=(5, 44, 0), chest=(14, 2, 0))), (3.1, W(head=(5, 45, 0), openR=(18,), handR=(.08, -.90, .20), hips=(0, 0, 0), jaw=(0,))),
                   (3.5, W(head=(12, 47, 20), openR=(44,), handR=(.10, -.86, .28))), (4.5, W(head=(12, 48, 21), chest=(17, 5, 0), hips=(.02, 0, .03), jaw=(7,), openR=(40,), handR=(.10, -.84, .30))), (4.8, W(head=(4, 46, 4), jaw=(0,), openR=(8,))), (4.93, W(head=(4, -8, 0), chest=(14, 0, 0), hips=(0, 0, 0))), (5.05, W(head=(4, 0, 0), handR=(.08, -.90, .20), openR=(18,))), (T, W(head=(4, 0, 0), chest=(14, 0, 0), hips=(0, 0, 0), handR=(.08, -.90, .20), openR=(18,), jaw=(0,)))], loop=True)


KNEEL = dict(footL=(.04, 0, .16), footR=(.03, 0, -.44), toeL=(0, 0), toeR=(66, 0), kneeL=(.35, 0, 1), kneeR=(.35, -.5, 1))


def eating(T=5.2):
    """On one knee, the cloak over his prey. He lifts it to the mouth with both hands and drinks in slow draughts; the face comes up, listens, and goes back."""
    low = KNEEL | dict(elbowL=(1, -.1, -.4), elbowR=(1, -.1, -.4)); drink = W(hips=(0, -.52, -.08), lean=(26, 0, 0), chest=(66, 0, 0), head=(74, 10, 12), handL=(-.10, -.52, .34), handR=(-.08, -.50, .36), openL=(4,), openR=(4,), jaw=(20,)) | low
    return act(s, [(0, drink), (1.0, W(hips=(0, -.53, -.07), chest=(69, 0, 0), head=(78, 12, 13))), (2.2, drink), (2.42, W(chest=(48, -10, 0), head=(18, -34, -6), hips=(0, -.50, -.10), jaw=(8,), handL=(-.08, -.72, .40), handR=(-.06, -.72, .42))), (3.4, W(chest=(48, -10, 0), head=(16, -40, -6), hips=(0, -.50, -.10), jaw=(3,))), (3.62, W(chest=(50, 6, 0), head=(18, 30, 4))), (4.3, W(chest=(50, 6, 0), head=(20, 33, 5), jaw=(3,), handL=(-.08, -.72, .40), handR=(-.06, -.72, .42))), (T, drink)],
               loop=True, shake=[('jaw', (5,), 1.7, .1, 2.1), ('head', (2, 0, 0), 1.7, .1, 2.1)])


def leaping():
    """No swing of the arms: he sinks into the cloak, is up with hanging feet, and comes down on both hands' width of ground without a sound."""
    return two.aloft(act(s, [(.18, W(hips=(0, -.34, -.06), lean=(20, 0, 0), chest=(46, 0, 0), head=(4, 0, 0), handL=(.10, -.80, .24), handR=(.10, -.82, .20))), (.32, W(hips=(0, .06, .06), lean=(4, 0, 0), chest=(4, 0, 0), head=(-6, 0, 0), handL=(.44, -.70, -.30), handR=(.44, -.70, -.30), toeL=(40, 0), toeR=(46, 0))), (.46, W(hips=(0, .32, .06), lean=(8, 0, 0), chest=(16, 0, 0), head=(12, 0, 0), handL=(.62, -.40, -.20), handR=(.62, -.40, -.20), openL=(34,), openR=(34,), toeL=(60, 0), toeR=(64, 0))),
                             (.62, W(hips=(0, -.12, -.02), lean=(18, 0, 0), chest=(38, 0, 0), toeL=(8, 0), toeR=(10, 0))), (.76, W(hips=(0, -.40, -.04), lean=(28, 0, 0), chest=(60, 0, 0), head=(10, 0, 0), handL=(.40, -.60, .30), handR=(.40, -.60, .30), toeL=(0, 0), toeR=(0, 0))), (.92, W(hips=(0, -.20, -.02), chest=(34, 0, 0), head=(2, 0, 0))), (1.1, {})],
                         [('L', .32, .58, 0, 0, .28), ('R', .33, .60, 0, 0, .24)]), s)


def striking(h=.5):
    """The head goes aside, the arm comes slowly out of the cloak and up behind it; a stillness; then he is there, and the nails have already gone through."""
    x, y, z = HIT; w = h - .0667
    return act(s, [(.22, W(hips=(-.04, -.05, -.10), lean=(-2, -16, 0), chest=(12, -40, -4), head=(8, 0, -14), handR=(.60, -.10, -.30), elbowR=(.8, .1, -1), handL=(.02, -.50, .44), elbowL=(1, -.3, -.4), openR=(30,))), (w, W(hips=(-.05, -.08, -.13), lean=(-3, -22, 0), chest=(9, -56, -8), head=(6, 0, -18), handR=(.58, .42, -.40), elbowR=(1, .0, -.8), wristR=(-34, 0, 0), openR=(46,), jaw=(8,), spotR=(.5, y + .2, .1, 0))),
                   (h, W(hips=(.03, -.20, .30), lean=(18, 18, 0), chest=(38, 34, 5), head=(12, 4, 6), handR=(.06, -.06, .92), elbowR=(1, .1, -.2), spotR=(x, y, z, 1), wristR=(12, 0, 0), handL=(.50, -.50, -.50), elbowL=(1, .1, -.6), jaw=(30,), toeR=(40, 0), openR=(34,))), (h + .10, W(hips=(.06, -.24, .33), lean=(22, 30, 0), chest=(48, 66, 8), head=(18, 10, 8), handR=(-.62, -.44, .46), spotR=(x - .55, y - .50, z - .30, .6), toeR=(48, 0))),
                   (h + .18, W(hips=(.06, -.24, .32), chest=(49, 68, 8), handR=(-.64, -.50, .40), spotR=(x - .6, y - .6, z - .4, 0), jaw=(16,))), (h + .46, W(hips=(0, -.08, .10), lean=(6, 6, 0), chest=(26, 14, 0), head=(8, 4, 10), handR=(.02, -.74, .34), handL=(.10, -.78, .20), wristR=(0, 0, 0), toeR=(8, 0), jaw=(2,))), (1.233, {})],
               [('L', w - .10, h - .01, .02, .44, .05), ('L', h + .30, h + .56, 0, 0, .04)], hits=[h], by='Cast.R')


def casting(T=2.8):
    """One hand calls, palm up, with fingers that close one after another; the other keeps the cloak shut. He leans towards it as if it cost nothing."""
    q = W(hips=(0, -.03, .02), lean=(4, 0, 0), chest=(16, -10, 0), head=(12, 6, 8), handR=(.16, -.22, .80), elbowR=(1, -.7, -.2), wristR=(20, 0, 0), openR=(40,), handL=(-.10, -.38, .40), elbowL=(1, -.3, -.3), openL=(6,), jaw=(0,))
    return act(s, [(0, q), (1.2, W(hips=(0, -.05, .08), chest=(20, -16, 0), head=(18, 10, 14), handR=(.12, -.10, .88), openR=(46,), jaw=(6,))), (1.7, W(openR=(2,), handR=(.12, -.16, .80), hips=(0, -.05, .07))), (2.0, W(chest=(12, -4, 0), head=(4, 2, 2), handR=(.14, -.26, .66), openR=(0,), jaw=(2,))), (T, q)], loop=True)


def hurt():
    """The head stays where it is and looks at the one who did it; only the body gives."""
    return act(s, [(.08, W(hips=(-.05, -.12, -.22), lean=(-10, -14, 0), chest=(34, -34, -10), head=(6, -4, -14), handL=(.10, -.30, .56), handR=(.46, -.60, .10), openL=(40,), openR=(44,), jaw=(26,))), (.22, W(hips=(-.04, -.18, -.20), lean=(4, -10, 0), chest=(44, -24, -6), head=(8, 0, -16), handL=(-.06, -.44, .40), jaw=(18,))), (.40, W(hips=(-.01, -.08, -.08), chest=(28, -8, -2), head=(6, 0, -8), jaw=(4,))), (.567, {})], [('R', .02, .13, .02, -.24, .05), ('R', .30, .48, 0, 0, .04)])


def falling():
    """Something goes through the breast. He clutches it, looks up, is drawn together over it on his knees and falls sideways into the cloak as something small."""
    q = lying(s); near = dict(handL=(-.22, -.34, .30), handR=(-.24, -.30, .32), elbowL=(1, -.5, .1), elbowR=(1, -.5, .1), openL=(-6,), openR=(-6,))
    return act(s, [(.09, W(hips=(0, .01, -.12), lean=(-10, 0, 0), chest=(-20, 0, 0), head=(-46, 0, 8), jaw=(36,), handL=(.20, -.24, .40), handR=(.18, -.20, .42), openL=(44,), openR=(44,), toeL=(16, 0), toeR=(16, 0))), (.30, near | W(hips=(0, s.down(.86), -.06), lean=(0, 0, 0), chest=(20, 0, 0), head=(-10, 0, 10), jaw=(30,), toeL=(30, 0), toeR=(34, 0))), (.52, near | W(hips=(.02, s.down(.54), .20), lean=(14, 0, 4), chest=(62, 6, 8), head=(70, 6, 10), jaw=(10,), toeL=(58, 0), toeR=(62, 0), kneeL=(.4, -.3, 1), kneeR=(.5, -.3, 1))), (.66, dict(hips=(.03, s.down(.49), .24))),
                   (.94, q | near | dict(hips=(0, s.down(.17), .20), handL=(.30, .02, .50), elbowL=(1, .25, 0), handR=(.20, -.10, .30), elbowR=(1, .3, 0), toeL=(100, 8), toeR=(108, 12))), (1.10, dict(handR=(.44, -.08, -.20))), (1.3, q)], floor=lambda t: two.smooth((t - .12) / .24))


def rising():
    """Lies, and then stands: the body comes up from the heels as stiff as a board, arms at its sides, the face last."""
    q = lying(s); stiff = dict(handL=(.12, -.98, .04), handR=(.12, -.98, .04), elbowL=(.6, .1, -1), elbowR=(.6, .1, -1))
    return act(s, [(0, q), (.34, q), (.60, stiff | W(hips=(0, s.down(.60), .22), lean=(74, 2, 0), chest=(76, 2, 0), head=(84, 10, 20), footL=(.02, 0, -.40), footR=(.02, 0, -.40), toeL=(70, 0), toeR=(72, 0), kneeL=(.25, -.2, 1), kneeR=(.25, -.2, 1), jaw=(4,))), (.92, stiff | W(hips=(0, s.down(.90), .10), lean=(34, 0, 0), chest=(38, 0, 0), head=(50, 0, 0), footL=(0, 0, -.22), footR=(0, 0, -.22), toeL=(42, 0), toeR=(42, 0))), (1.22, stiff | W(hips=(0, .012, .0), lean=(-3, 0, 0), chest=(4, 0, 0), head=(38, 0, 0), footL=(0, 0, 0), footR=(0, 0, 0), toeL=(0, 0), toeR=(0, 0))), (1.42, W(head=(36, 0, 0), chest=(10, 0, 0))), (1.52, W(head=(-4, 0, 6), jaw=(18,))), (1.733, {})], [('L', .74, 1.12, 0, 0, .03), ('R', .80, 1.20, 0, 0, .03)], floor=lambda t: 1. if t < .4 else 1 - two.smooth((t - .4) / .2))


def drinking(w=.62, hold=1.6):
    """Both hands are at the shoulders before the feet have moved; he draws the other in, lays the head aside and drinks, bent over it with an open back. Each draught lifts his shoulders."""
    h = round((w + .28) * 30) / 30; e = h + hold; o = np.array(NECK)
    bite = W(hips=tuple(o + (0, -.13, .20)), lean=(18, 0, 0), chest=(54, -8, -6), head=(30, 24, -24), jaw=(22,), toeR=(26, 0), handL=(-.02, -.16, .56), handR=(.02, -.04, .58), elbowL=(1, .1, -.2), elbowR=(1, .4, -.2), openL=(8,), openR=(8,))
    return act(s, [(.30, W(hips=(0, -.05, -.10), lean=(-4, 0, 0), chest=(6, 0, 0), head=(6, 0, 14), handL=(.30, -.30, .50), handR=(.30, -.26, .50), elbowL=(1, 0, -.4), elbowR=(1, 0, -.4), openL=(44,), openR=(44,))), (.44, W(hips=(0, -.12, .16), lean=(10, 0, 0), chest=(26, 0, 0), head=(-2, 4, 8), handL=(.06, -.04, .92), handR=(.06, .06, .92), jaw=(6,))), (w, W(hips=(0, -.11, .12), lean=(6, 0, 0), chest=(10, 0, 0), head=(-20, 10, -14), handL=(.02, -.08, .72), handR=(.02, .02, .74), openL=(8,), openR=(8,), jaw=(40,))), (w + .10, W(hips=(0, -.10, .11), head=(-22, 10, -15), jaw=(42,))), (h, bite), (e, bite),
                   (e + .16, W(hips=(0, -.06, .02), lean=(-4, 0, 0), chest=(-6, 4, 0), head=(-34, 6, 6), jaw=(30,), handL=(.26, -.34, .62), handR=(.26, -.28, .62), openL=(36,), openR=(36,))), (e + .40, W(chest=(2, 2, 0), head=(-20, 2, 6), jaw=(6,))), (e + .70, {})],
               [('L', .32, .44, .02, .32, .05), ('L', e + .20, e + .46, 0, 0, .04)], hits=[h], by='Mouth', hold=[h, e], waves=[('jaw', (-6,), 3, .0), ('head', (2.5, 0, 0), 3, .1), ('chest', (3.0, 0, 0), 3, .25), ('hips', (0, .008, 0), 3, 0)])


FAR = dict(handL=(.80, .46, .02), handR=(.80, .46, .02), elbowL=(1, .2, -.5), elbowR=(1, .2, -.5), openL=(36,), openR=(36,))


def bat(u): return W(hips=(0, u - .02, 0), lean=(50, 0, 0), chest=(92, 0, 0), head=(60, 0, 0), handL=(-.30, -.32, .34), handR=(-.30, -.40, .30), elbowL=(1, -.6, .3), elbowR=(1, -.6, .3), footL=(0, u + .62, .06), footR=(0, u + .62, .12), toeL=(50, 0), toeR=(50, 0), kneeL=(.05, .3, 1), kneeR=(.05, .3, 1), openL=(0,), openR=(0,))


def to_bat(rise=1.2):
    """Goes down inside the cloak until only the head is left, throws it open like wings, and is small and drawn together at the height of the bat."""
    u = rise / R.leg; end = bat(u)
    return two.aloft(act(s, [(.24, W(hips=(0, -.46, -.08), lean=(28, 0, 0), chest=(66, 0, 0), head=(28, 0, 0), handL=(-.20, -.50, .34), handR=(-.20, -.54, .32), elbowL=(1, -.3, 0), elbowR=(1, -.3, 0), toeL=(16, 0), toeR=(20, 0))), (.32, W(hips=(0, -.47, -.08), chest=(68, 0, 0), head=(20, 0, 0))), (.43, W(hips=(0, .06, .04), lean=(4, 0, 0), chest=(4, 0, 0), head=(-14, 0, 0), jaw=(24,), footL=(0, 0, 0), footR=(0, 0, 0), toeL=(48, 0), toeR=(48, 0), **FAR)),
                             (.60, W(hips=(0, u * .74, .02), lean=(10, 0, 0), chest=(14, 0, 0), head=(4, 0, 0), jaw=(10,), footL=(0, u * .74 + .10, -.12), footR=(0, u * .74 + .16, -.04), **FAR)), (.84, end | W(jaw=(0,))), (.90, end | W(jaw=(0,)))], rise=rise), s)


def swooping(leaves=.60, up=.20, back=1.50, h=1.90, rise=1.2):
    """Wraps himself and sinks lower and lower until his feet leave the ground: a hard hit still breaks it until then. Springs up as the bat; nobody sees the middle. Out of the bat he drops with one arm drawn far back and the cloak above him, tears down with it, lands with the blow on one knee over his foe and stays there with a bowed head before he stands up."""
    u = rise / R.leg; end = bat(u); x, y, z = HIT; down = dict(footL=(.04, 0, .30), footR=(.03, 0, -.30), toeL=(0, 0), toeR=(62, 0), kneeL=(.35, 0, 1), kneeR=(.35, -.4, 1))
    return two.aloft(act(s, [(.15, W(hips=(0, -.13, -.03), lean=(8, 0, 0), chest=(22, 0, 0), head=(-6, 0, 0), handL=(.62, -.34, .26), handR=(.62, -.38, .24), elbowL=(1, 0, -.6), elbowR=(1, 0, -.6), toeL=(5, 0), toeR=(6, 0))), (.30, W(hips=(0, -.28, -.06), lean=(16, 0, 0), chest=(38, 0, 0), head=(8, 0, 0), handL=(.34, -.40, .44), handR=(.34, -.44, .42), toeL=(10, 0), toeR=(12, 0))),
                             (.45, W(hips=(0, -.43, -.08), lean=(25, 0, 0), chest=(58, 0, 0), head=(26, 0, 0), handL=(-.06, -.48, .38), handR=(-.06, -.52, .36), elbowL=(1, -.3, 0), elbowR=(1, -.3, 0), toeL=(15, 0), toeR=(19, 0))),
                             (leaves - 1 / 30, W(hips=(0, -.56, -.10), lean=(33, 0, 0), chest=(78, 0, 0), head=(-8, 0, 0), handL=(-.26, -.44, .30), handR=(-.26, -.48, .28), footL=(0, 0, 0), footR=(0, 0, 0), toeL=(20, 0), toeR=(24, 0))), (leaves, W(footL=(0, .02, 0), footR=(0, .02, 0))),
                             (leaves + up, end | W(jaw=(0,))), (back, end | W(jaw=(0,))), (back + .17, W(hips=(-.04, u * .92, -.08), lean=(4, -20, 0), chest=(2, -48, -8), head=(16, 0, -10), handR=(.56, .56, -.44), elbowR=(1, .1, -.8), wristR=(-34, 0, 0), openR=(46,), handL=(.10, -.10, .80), elbowL=(1, -.3, -.2), openL=(40,), footL=(.02, u * .92 + .16, .10), footR=(.02, u * .92 + .30, -.26), toeL=(40, 0), toeR=(60, 0), kneeL=(.3, 0, 1), kneeR=(.3, 0, 1), jaw=(26,))),
                             (h - .10, W(hips=(-.05, u * .52, -.02), lean=(8, -22, 0), chest=(6, -54, -9), head=(24, 0, -10), handR=(.56, .60, -.42), spotR=(.4, y + 1.2, .1, 0), footL=(.03, u * .30, .26), footR=(.02, u * .42, -.24), toeL=(10, 0))),
                             (h, W(hips=(.03, -.10, .16), lean=(24, 14, 0), chest=(52, 30, 5), head=(30, 6, 6), handR=(.06, -.06, .92), elbowR=(1, .1, -.2), spotR=(x, y, z, 1), wristR=(12, 0, 0), handL=(.56, -.30, -.50), elbowL=(1, .2, -.6), openR=(34,), jaw=(34,), footL=(.04, .003, .30), footR=(.03, .10, -.26), toeL=(0, 0), toeR=(58, 0))), (h + 1 / 30, W(footL=(.04, 0, .30))),
                             (h + .13, down | W(hips=(.05, -.54, .06), lean=(30, 26, 0), chest=(74, 52, 6), head=(58, 16, 6), handR=(-.56, -.60, .40), spotR=(x - .5, .30, z - .35, .7), jaw=(14,))), (h + .34, down | W(hips=(.04, -.52, .02), lean=(26, 18, 0), chest=(66, 36, 4), head=(66, 10, 4), handR=(-.40, -.70, .36), spotR=(x - .5, .34, z - .4, 0), wristR=(0, 0, 0), jaw=(2,), handL=(.30, -.70, -.20))),
                             (h + .46, W(head=(4, 0, 0), chest=(56, 20, 0), hips=(.03, -.48, .02))), (h + .62, W(hips=(0, -.12, .02), lean=(8, 4, 0), chest=(28, 6, 0), head=(4, 0, 0), handR=(.04, -.86, .24), handL=(.08, -.84, .20), footL=(0, 0, .06), footR=(0, .04, -.10), toeR=(24, 0), kneeR=s.base['kneeR'], kneeL=s.base['kneeL']))
                             , (h + .75, {})], hits=[h], by='Cast.R'), s)


table = two.clips(s, striking()) | {'Standing': standing(), 'Eating': eating(), 'Leaping': leaping(), 'Casting': casting(), 'Hurt': hurt(), 'Falling': falling(), 'Rising': rising(), 'Drink': drinking(), 'Mist': cloak.mist(s), 'ToBat': to_bat(), 'Dash': swooping()}
WRAP = {'Cloak': (-6, 0, 9), 'Hem': (-5, 0, -8), 'Cloak.': (5, 0, 0), 'Hem.': (-14, 0, 0)}
also = cloak.sweep({'Mist': [(.20, {'Cloak': (4, 0, 34), 'Hem': (0, 0, 10)}), (16 / 30, WRAP), (26 / 30, WRAP), (1.14, {'Cloak': (4, 0, 26), 'Hem': (0, 0, 8)})],
                    'Walking': [(0, {'Cloak': (0, 0, -3)}), (1.033, {'Cloak': (0, 0, -3)})], 'Eating': [(0, {'Cloak': (0, 0, 20), 'Hem': (0, 0, 10)}), (5.2, {'Cloak': (0, 0, 20), 'Hem': (0, 0, 10)})],
                    'Dash': [(.15, {'Cloak': (4, 0, 36), 'Hem': (0, 0, 12)}), (.32, {'Cloak': (0, 0, 24), 'Hem': (-2, 0, 4)}), (.48, WRAP), (.60, {'Cloak': (-8, 0, 3), 'Hem': (-6, 0, -12), 'Cloak.': (7, 0, 0), 'Hem.': (-18, 0, 0)}), (.80, WRAP), (1.50, WRAP), (1.66, {'Cloak': (30, 0, 60), 'Hem': (10, 0, 16)}), (1.84, {'Cloak': (46, 0, 56), 'Hem': (16, 0, 12)}), (2.10, {'Cloak': (0, 0, 24), 'Hem': (0, 0, 10)}), (2.36, {'Cloak': (0, 0, 14), 'Hem': (0, 0, 4)})],
                    'ToBat': [(.24, WRAP), (.32, WRAP), (.44, {'Cloak': (6, 0, 62), 'Hem': (0, 0, 16)}), (.60, {'Cloak': (6, 0, 66), 'Hem': (0, 0, 14)}), (.84, WRAP), (.90, WRAP)]})
# as he lands the wide cloth folds deep; these small turns of the hem (left, right, middle, as vectors in degrees) keep its outside outside
LAND = [(1.4, (0,) * 9), (1.5, (14, -10, -48, 10, 35, 48, -9, 8, -7)), (1.62, (0, -5, -44, 0, 23, 10, 30, 10, -26)), (1.76, (2, 24, -52, -8, 11, -21, 56, 24, -38)), (1.88, (-2, 4, -14, 14, 2, 2, 37, 14, 6)), (2.0, (23, -11, -5, 9, 9, 7, 31, 17, -14)),
        (2.12, (51, -32, -6, 20, 22, 16, 46, 29, -22)), (2.26, (33, -30, 5, 19, 23, 15, 59, 30, -9)), (2.4, (30, -13, 3, 11, 18, 7, 43, 32, -12)), (2.56, (0,) * 9)]


def swept(p, clip, t, T, plan=also):
    plan(p, clip, t, T)
    if clip == 'Dash' and 2 < t < 2.5: q = p.turns.get('Cloak', (0, 0, 0)); p.turns['Cloak'] = (q[0] - 10 * bump(t, 2, 2.5), *q[1:])
    if clip != 'Dash' or not LAND[0][0] < t < LAND[-1][0]: return
    for j, v in zip(('Hem.L', 'Hem.R', 'Hem'), np.radians(KK(t, *LAND)).reshape(3, 3)):
        a = np.linalg.norm(v); x, y, z = v / (a or 1); c = np.array([[0, -z, y], [z, 0, -x], [-y, x, 0]]); m_ = turn(*p.turns.get(j, (0, 0, 0))) @ (np.eye(3) + math.sin(a) * c + (1 - math.cos(a)) * c @ c)
        p.turns[j] = tuple(math.degrees(q) for q in (math.asin(-m_[1, 2]), math.atan2(m_[0, 2], m_[2, 2]), math.atan2(m_[1, 0], m_[1, 1])))


pads = [('Hips', (x, .80, -.005), (x, 1.14 - abs(x) * .6, -.005), .165 - abs(x) * .2) for x in (0, .09, -.09)] + [(a + t, tuple(at[a + t]), tuple(at[z + t]), r_) for t, _ in cloak.SIDES for a, z, r_ in (('Thigh', 'Shin', .150), ('Shin', 'Foot', .100))] + [('Foot' + t, tuple(at['Foot' + t]), tuple(R.heel[t[1]] + [0, .03, 0]), .085) for t, _ in cloak.SIDES]
table = cloak.drape(s, table, J, LOW, m, pads=pads, also=swept, spread=(.05, .14), drop=.62, wind=(1.7, 2.3), wave=(1.2, 4.), drag=6., kink=38.)
palm = lambda t: ('Hand.' + t, at['Hand.' + t] + R.palm[t])
two.build(HERE, 'vampire', m, s, table, {'Cast.L': palm('L'), 'Cast.R': palm('R'), 'Mouth': ('Head', b.h(0, 1.600, .134)), 'Back': ('Chest', b.p(0, 1.36, -.150)), 'HeadTop': ('Head', b.h(0, 1.86, .02))},
          dict(height=1.80, shoulder=1.44, radius=.30, mass=70), bare=('Cloak',), held=('Cloak',))
