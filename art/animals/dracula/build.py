"""Dracula: the lord of the vampires, a tall collar round a pale head, a mantle with points on the shoulders and a cape that trails behind him. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py"""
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
from two import Gait, Style, act, lying
from upright import sheet

SKIN, PALE, DEEP, HOLLOW = color(178, 164, 158), color(208, 195, 184), color(112, 90, 98), color(66, 44, 58)   # pale, but dark enough that brow, sockets and cheeks show from above
STEEL, BRIGHT, DULL, STAIN = color(134, 131, 123), color(148, 145, 135), color(116, 113, 106), color(118, 106, 93)
TUNIC, WORN, SHADE = color(74, 56, 66), color(104, 84, 92), color(50, 38, 48)
COLLAR = color(104, 2, 36)   # the red of the lining, darker, with a little blue: the warm light of his hall lies over it like a haze, which makes plain red orange and nearly black brown
CAPE, FADED, LINING, FOLDED = color(62, 55, 72), color(92, 82, 104), color(172, 38, 38), color(122, 26, 32)   # nearly black, but lighter than the floor of his hall
FUR, TIP, LEATHER, STRAP, SOLE, BRASS = color(118, 102, 86), color(134, 118, 100), color(60, 46, 50), color(108, 80, 58), color(40, 32, 36), color(204, 162, 86)
HAIR, WHITE, NAIL, EYE, PIT, MOUTH = color(58, 53, 64), color(172, 164, 170), color(84, 62, 64), color(255, 120, 60) * 1.7, color(34, 20, 26), color(112, 26, 30)

k = 1.91 / 1.75
J = cloak.hinge(two.fingers(two.toes(upright.joints(tall=1.91, wide=1.12), .108 * k, .022 * k), (.032, -.068)), k)
J = cloak.columns(J, wide=.240, top=1.560, mid=.900, back=-.105, deep=-.170); LOW = .13
for s, g in cloak.SIDES:   # shoulder blades carry the arms and the points of the mantle; the two wings of the collar come late
    J['Shoulder' + s] = 'Chest', np.array([g * .060, 1.440, -.020]) * k; J['UpperArm' + s] = 'Shoulder' + s, J['UpperArm' + s][1]; J['Collar' + s] = 'Chest', np.array([g * .050, 1.500, -.040]) * k
J = {n: J[n] for n in sorted(J, key=lambda n: (n.startswith(('Palms', 'Fingers', 'Toes', 'Hem')), not n.startswith(('Shoulder', 'Hips', 'Spine', 'Chest', 'Neck', 'Head'))))}   # each after the one that carries it
R = Rig(J, tip=.186 * k, heel=.074 * k, palm=1.12); at = R.at; m = Model(53); b = cloak.Body(m, R, k)
wave = lambda c, a, e, f=0.: math.sin(c[0] * a + f) + math.sin(c[1] * e + c[2] * a * .8)


def skin(c, n, i): return (DEEP if n[1] < -.6 or i == 5 and n[1] < .1 else PALE if n[1] > .35 or i == 4 else SKIN), 1


def tunic(c, n, i=0): t = wave(c, 23, 17, 1.); return (SHADE if t < -1.25 else WORN if n[1] > .45 or t > 1.1 else TUNIC), 0


def steel(c, n, i=0): t = wave(c, 34, 27, .7); return (DULL if n[1] < -.35 else BRIGHT if n[1] > .30 or t < -1.3 else STEEL), 0


# --- trunk: a long coat, narrow at the waist
TRUNK = [((-.100, .860), (.080, .850), .124), ((-.102, .940), (.078, .930), .126), ((-.080, 1.050), (.064, 1.040), .096), ((-.102, 1.170), (.084, 1.155), .124), ((-.126, 1.300), (.104, 1.280), .164), ((-.120, 1.400), (.086, 1.385), .184), ((-.090, 1.466), (.056, 1.448), .146), ((-.060, 1.505), (.038, 1.488), .066)]
W = [{'Hips': 1}, {'Hips': 1}, {'Hips': .35, 'Spine': .65}, {'Spine': .6, 'Chest': .4}, {'Chest': 1}, {'Chest': 1}, {'Chest': 1}, {'Chest': .8, 'Neck': .2}]
r_ = lambda rows: [ring((z0 * k, y0 * k), (z1 * k, y1 * k), w * k) for (z0, y0), (z1, y1), w in rows]
m.shell('Tunic', r_(TRUNK), W, tunic, rough=.003, caps=(.004, 0))
b.skirt('Skirts of the coat', [(.126, .990, .090, -.004, -.008), (.158, .840, .124, 0, -.006), (.186, .660, .150, 0, -.008)], np.array([.44, .36, .41, .30, .38, .28, .36, .31, .42, .35, .40, .46]), tunic, follow=(0, .35, .70, .92), thick=(.006, .006, .005, .004), last=(.226, .196, -.012), open_=18, rough=.005, knee=.12)

# --- neck and head: broad, hollow under the eyes, grey hair and a short beard
m.shell('Neck', upright.rod([b.p(0, 1.450, -.018), b.p(0, 1.520, -.004), b.h(0, 1.580, .008), b.h(0, 1.640, .012)], [(.066 * k, .066 * k), (.057 * k, .056 * k), (.056 * k, .054 * k), (.056 * k, .050 * k)], 6), [{'Chest': .7, 'Neck': .3}, {'Neck': 1}, {'Head': 1}, {'Head': 1}], lambda c, n, i: (DEEP if n[2] < .1 else SKIN, 1), rough=.002)


def stern(x, y, z):
    s = abs(x)
    if y < 1.640 and s > .03: x *= .98; z -= .003 * (z > .02)
    if 1.64 < y < 1.66 and s > .05: x *= 1.05
    if 1.69 < y < 1.70 and z > .09: z += .003
    return x, y, z


def face(c, n, i):
    y = (c[1] - at['Head'][1]) / k + 1.54; z = (c[2] - at['Head'][2]) / k + .016; x = abs(c[0]) / k
    if z > .05 and i in (3, 4) and .010 < x < .054: return PIT * (1.5 if i == 3 else 2.2), 0
    if z > .06 and i == 2 and .012 < x < .050: return HOLLOW, 1
    if i in (0, 1) and .030 < x and 0 < z < .115: return (HOLLOW * 1.25 if i == 0 else DEEP), 1          # the cheeks fall in
    if i == 2 and x >= .046 and z > .03: return PALE, 1                     # cheekbones
    return (PALE if i == 5 and z > .07 else SKIN), 1


grey = lambda c, n, i: (WHITE if .046 * k < abs(c[0]) < .080 * k and c[1] > at['Head'][1] + .09 * k and (c[2] > at['Head'][2] - .01 * k or math.sin(c[2] * 60) > -.5) else HAIR * (.8 if n[1] < -.3 else 1.25 if n[1] > .6 else 1), 0)   # dark, with grey at the temples: so the hairline shows
b.face(face, lambda c, n, i: (DEEP if n[1] < -.4 or c[2] < .05 else SKIN, 1), MOUTH, stern, nose=lambda x, y, z: (x * 1.08, y - .003 * (y < 1.66), z + .005 * (1.66 < y < 1.68)), ears=0)
b.eyes(EYE, PIT, size=.90, z=.1075, iris=color(120, 20, 16))
b.hair('Hair', [[(0, 1.768, .114), (.023, 1.777, .098), (.050, 1.771, .070), (.068, 1.744, .056)], [(0, 1.798, .076), (.030, 1.798, .066), (.058, 1.779, .040), (.076, 1.716, .032)], [(0, 1.809, .008), (.036, 1.804, .002), (.065, 1.774, -.006), (.084, 1.690, .000)], [(0, 1.796, -.062), (.038, 1.790, -.060), (.068, 1.752, -.050), (.090, 1.650, -.030)],
                [(0, 1.735, -.110), (.042, 1.728, -.105), (.072, 1.690, -.085), (.092, 1.590, -.036)], [(0, 1.650, -.124), (.046, 1.645, -.118), (.076, 1.610, -.098), (.092, 1.530, -.044)], [(0, 1.565, -.132), (.048, 1.560, -.126), (.078, 1.535, -.106), (.088, 1.490, -.064)], [(0, 1.490, -.142), (.036, 1.488, -.138), (.058, 1.480, -.124), (.064, 1.472, -.106)]],
       grey, [{'Head': 1}] * 5 + [{'Head': .85, 'Neck': .15}, {'Head': .5, 'Neck': .5}, {'Head': .2, 'Neck': .5, 'Chest': .3}])
b.hair('Beard', [[(0, 1.590, .139), (.022, 1.590, .134), (.041, 1.596, .108), (.052, 1.612, .070), (.058, 1.634, .034)], [(0, 1.560, .146), (.023, 1.562, .138), (.040, 1.566, .106), (.048, 1.574, .066), (.050, 1.590, .034)], [(0, 1.518, .142), (.018, 1.520, .133), (.030, 1.528, .106), (.034, 1.538, .072), (.033, 1.550, .046)], [(0, 1.474, .126), (.007, 1.478, .120), (.011, 1.484, .106), (.011, 1.490, .092), (.008, 1.496, .084)]], grey, {'Jaw': 1})
for s, sg in cloak.SIDES:
    b.strand('Moustache', [(sg * x, y, z) for x, y, z in ((.002, 1.627, .144), (.020, 1.623, .140), (.036, 1.606, .124), (.045, 1.570, .114))], [.007, .009, .008, .003], .008, grey, {'Head': 1}, flat=(0, 1, .2))
    b.strand('Brows', [(sg * x, y, z) for x, y, z in ((.010, 1.697, .138), (.032, 1.703, .134), (.058, 1.702, .106))], [.006, .007, .003], .008, grey, {'Head': 1}, flat=(0, 1, 0))

# --- limbs
for s, sg in cloak.SIDES:
    b.limb('Sleeves', s, 1, [(-1, (-.050, .010, -.004), (.066, .062)), (.02, (.004, .020, 0), (.070, .062)), (.28, (.006, 0, 0), (.054, .049)), (.70, (.002, 0, .002), (.042, .039)), (1.0, (0, 0, -.006), (.044, .040)), (1.30, (.002, 0, 0), (.040, .036)), (1.60, (0, 0, 0), (.036, .034))], tunic, rough=.0026, base='Shoulder' + s)
    b.limb('Cuffs', s, 1, [(1.24, (0, 0, 0), (.044, .040)), (1.36, (0, 0, 0), (.058, .054)), (1.72, (0, 0, -.004), (.078, .082))], lambda c, n, i: (LINING if i else TUNIC, 0), rough=.0014, caps=(-.010, -.010))
    b.limb('Wrists', s, 1, [(1.70, (0, 0, 0), (.029, .030)), (1.93, (0, 0, 0), (.028, .031)), (2, (0, -.014, 0), (.025, .034))], lambda c, n, i: (SKIN, 1), rough=.001)
    b.hand(s, skin, NAIL, size=1.24, curl=1.6, long=1.34, claw=.026, thick=.98)
    b.limb('Hose', s, 0, [(-1, (-.018, .020, -.006), (.094, .088)), (.10, (-.006, 0, 0), (.098, .088)), (.50, (.004, 0, .004), (.082, .074)), (.86, (0, 0, .002), (.066, .061)), (1.06, (0, 0, .004), (.063, .058)), (1.30, (.002, 0, -.006), (.056, .052))], lambda c, n, i: (SHADE * 1.15, 0), rough=.003, caps=(0, -.010))
    b.boot(s, lambda c, n, i: (LEATHER * (1.3 if n[1] > .5 else .8 if n[2] < -.5 else 1), 0), lambda c, n, i: (SOLE, 0), top=1.12, wide=1.04, cuff=1.16)

# --- the cloak: from the shoulders to the ankles, dull red inside, a worn pelt over it
cape = lambda c, n, i: (((FOLDED if wave(c, 30, 7) > .7 else LINING) if i > 1 and n[0] * c[0] + n[2] * (c[2] - .60) < (-.16 if i < 10 else -.42) else FADED * .92 if i >= 11 else CAPE * (1.12 if math.sin(math.atan2(c[0], .6 - c[2]) * 26) > 0 else .96)), 0)
cloak.cape(m, 'Cloak', J, [(1.630, .140, .046, -.108), (1.622, .200, .030, -.136), (1.580, .280, -.010, -.158), (1.440, .292, -.064, -.178), (1.260, .345, -.096, -.214), (1.090, .450, -.110, -.270), (.960, .535, -.100, -.326), (.830, .590, -.084, -.370), (.690, .628, -.066, -.408), (.540, .656, -.046, -.442), (.380, .684, -.024, -.480), (.290, .704, -.012, -.506), (0, .770, .010, -.600)],
           np.array([.26, .12, .22, .09, .17, .06, .05, .08, .15, .07, .23, .11, .25]), cape, folds=.004, thick=.008, bend=(.09, .22), rough=.005, alike=True)
# it does not fall alike on both sides: the left one sweeps out and back, the right one hangs steeper and closer
for p in m.parts['Cloak']:
    v = p['v']; t = np.clip((.86 - v[:, 1]) / .70, 0, 1); a_ = np.arctan2(v[:, 0], .05 - v[:, 2]); far = np.hypot(v[:, 0], v[:, 2] - .05) * (1 + t * np.where(a_ > 0, .10, -.12)); a_ = a_ * (1 + t * np.where(a_ > 0, .34, .16))   # below the hands it closes round him like a bell
    v[:, 0], v[:, 2] = far * np.sin(a_), .05 - far * np.cos(a_)
# the mantle: short, stiff, its edge cut into a few long points like the wing of a bat; it makes his shoulders
t_ = np.linspace(.62, 2 * math.pi - .62, 15); EDGE = (.05, .15, .02, .13, .25, .07, .11, .21, .09, .05, .22, .12, .01, .17, .06)
on = lambda x: (lambda a: {'Chest': 1 - a, 'Shoulder' + ('.L' if x > 0 else '.R'): a} if a > .01 else {'Chest': 1.})(.85 * two.smooth((abs(x) / .30 - .25) / .6))
wing = lambda t, g: (lambda a, u: {n: w for n, w in (('Chest', 1 - g), ('Collar.L', g * u), ('Collar.R', g * (1 - u))) if w > .01})(math.sin(t), two.smooth(.5 + math.sin(t) * .9))
sheet(m, 'Mantle', [[b.p(w * math.sin(t) * (1 + (.07 if g == 3 and abs(math.sin(t)) > .8 else 0)), y + rise * abs(math.sin(t)) ** 3 - (EDGE[j] if g == 3 else .0), z0 + (d if math.cos(t) < 0 else d * .80) * math.cos(t)) for j, t in enumerate(t_)] for g, (w, d, y, rise, z0) in enumerate(((.098, .088, 1.508, .0, -.026), (.220, .146, 1.504, .034, -.032), (.312, .186, 1.436, .060, -.040), (.338, .212, 1.330, .026, -.048)))],
      [[on(w * math.sin(t)) for t in t_] for w in (.098, .220, .312, .338)], lambda c, n, i: ((FADED if n[1] > .5 and i < 2 else CAPE) * (.82 if i == 2 else 1), 0), (.010, .010, .008, .004), rough=.004)
# the collar: open before the face, high beside it, lower behind, so that the pale head shows from every side
u = np.linspace(.60, 2 * math.pi - .60, 11); HIGH = (.20, .33, .43, .44, .37, .34, .39, .46, .42, .31, .21)
sheet(m, 'Collar', [[b.p(r * math.sin(t), 1.496 + .70 * HIGH[j] * g - .014 * max(0, math.cos(t)), z0 + r2 * math.cos(t)) for j, t in enumerate(u)] for r, r2, z0, g in ((.090, .078, -.020, 0.), (.150, .135, -.034, .40), (.290, .235, -.056, 1.))], [[wing(t, g) for t in u] for g in (0, .45, 1)], lambda c, n, i: ((COLLAR if n @ (np.array([0, c[1], -.02]) - c) > 0 else FADED if i else CAPE), 0), (.012, .009, .005), rough=.003)
# one brooch in the middle: two clasps with a chain between them looked like a laughing face
m.shell('Clasps', [np.array([0, 1.522, z]) + np.array([[r * math.cos(a), r * 1.25 * math.sin(a), 0] for a in np.arange(6) * math.pi / 3 + math.pi / 6]) for r, z in ((.036, .128), (.040, .164), (.022, .180))], {'Chest': 1}, lambda c, n, i: (BRASS if i < 2 and n[2] < .8 else color(114, 28, 42), 0), caps=(0, .004))
for s, sg in cloak.SIDES: m.shell('Chain', upright.rod([np.array(q) for q in ((sg * .112, 1.558, .104), (sg * .066, 1.540, .140), (sg * .020, 1.526, .150))], [.0095] * 3, 4), {'Chest': 1}, lambda c, n, i: (LEATHER * 1.1, 0))

# --- how it moves: upright and sparing, long still; then everything happens within a few pictures. The eyes stay on whom he faces, the cloth comes last
s = Style(R, low=.030, back=0, lean=(0, 0, 0), stoop=(1, 0, 0), look=(2, 0, 0), hands=((-.06, -.50, .42), (.24, -.90, .18)), elbows=((1, -.3, -.5), (.6, 0, -1)), feet=((.05, .09), (.05, -.07)), knees=((.3, 0, 1), (.3, 0, 1)), more=dict(openL=(-4,), openR=(8,)), slow=1.25, wind=.72, blow=.11, alert=.55, breath=.8, leap=.18, late=dict(hips=-.03, head=-.02, handL=.05, elbowL=.05, handR=.03, openL=.07, openR=.05),
          walk=Gait(stride=1.40, frames=33, lift=(.075, .075), heel=(38, 38), back=(50, 50), low=.066, bob=.006, sway=.018, twist=5, turn=3, tilt=1, lean=2, chest=-2, look=2, hands=((-.06, -.50, .42), (.30, -.84, .06)), elbows=((1, -.3, -.5), (.7, 0, -1)), swing=(.01, .12), rise=.02, narrow=.35, also=two.weight(sway=.040, drop=.016, rise=.014, surge=.012, roll=3.5, twist=8, turn=7, nod=0, shrug=3, arms=.03)),
          run=Gait(stride=2.45, frames=20, duty=(8 / 20, 8 / 20), lift=(.17, .17), heel=(46, 46), back=(74, 74), land=(-8, -8), low=.115, bob=-.020, sway=.02, twist=10, turn=5, tilt=2, lean=16, chest=14, look=-20, hands=((.56, -.44, -.30), (.56, -.44, -.30)), elbows=((.9, .2, -1), (.9, .2, -1)), swing=(.05, .05), rise=.03, narrow=.3, also=two.weight(sway=.030, drop=.020, rise=.012, surge=.015, roll=5, twist=13, turn=10, nod=0, shrug=5, arms=.05), over=dict(openL=(28,), openR=(28,))),
          cast=dict(hips=(0, -.07, 0), lean=(2, 0, 0), chest=(2, 0, 0), handL=(.24, .02, .74), handR=(.24, .02, .74), elbowL=(1, -.4, -.4), elbowR=(1, -.4, -.4), openL=(28,), openR=(28,), jaw=(0,)))
both = lambda hand, elbow, open_: {c + t: v for t in 'LR' for c, v in (('hand', hand), ('elbow', elbow), ('open', (open_,)))}


def bats(s, wind=.86, blow=.12):
    """Throws the cape open at once, as wide as the arms, and stands there as one red wing; then both arms beat forward and the bats come out of it. A shut cape means the mist and nothing else. The arms sink late."""
    h = round((wind + blow) * 30) / 30; w = h - blow; open_ = dict(hips=(0, .004, -.05), lean=(-3, 0, 0), chest=(-12, 0, 0), head=(-2, 0, 0), **both((.90, .20, .10), (.6, -.8, -.4), 34)); wide = dict(hips=(0, -.07, .12), lean=(0, 0, 0), chest=(-18, 0, 0), head=(-12, 0, 0), jaw=(16,), **both((.86, .26, .20), (.6, -.8, -.4), 34))
    return act(s, [(.10, dict(hips=(0, .004, .02), head=(-5, 0, 0))), (.27, open_), (.55, open_ | dict(chest=(-15, 0, 0))), (w - .04, open_ | dict(hips=(0, -.05, -.10), lean=(-5, 0, 0), chest=(-22, 0, 0), head=(4, 0, 0), **both((.88, .42, -.16), (.6, -.8, -.4), 40), shrugL=(10, -8), shrugR=(10, -8))), (h - .05, dict(hips=(0, -.09, .06), chest=(-16, 0, 0))), (h, wide | dict(shrugL=(0, 8), shrugR=(0, 8), **both((.60, .10, .66), (.8, -.6, -.3), 40))),
                   (h + .09, dict(hips=(0, -.03, .15), chest=(-25, 0, 0), head=(-20, 0, 0), jaw=(24,), **both((.44, .06, .80), (.8, -.6, -.3), 44))), (h + .32, wide), (h + .62, wide | dict(hips=(0, -.06, .10), chest=(-16, 0, 0), head=(-4, 0, 0), jaw=(4,))), (h + .84, dict(hips=(0, -.07, .02), chest=(4, 0, 0), head=(4, 0, 0), **both((.66, -.24, .26), (1, 0, -.6), 20))), (h + 1.06, dict(chest=(2, 0, 0), head=(1, 0, 0), jaw=(0,), **both((.40, -.56, .30), (1, 0, -.6), 10))), (h + 1.45, {})],
               [('L', w - .02, h, .03, .22, .07), ('L', h + .74, h + 1.06, 0, 0, .05)], hits=[h], by='Bats', shake=[('handL', (0, .03, .02), 5, h, h + .7), ('handR', (0, .03, .02), 5, h, h + .7)])


def call(s, up=35 / 30, hold=1.8):
    """Lifts the dead out of the ground. Both hands go down with open palms, take hold of something heavy and raise it against its weight: hips first, then back and shoulders, the hands last, sagging and pulling by turns. They are highest as the dead stand
    (.85 s after the hold begins), then they drop. The hold begins and ends at the same half raised pose, so that a second round is a second pull."""
    e = up + hold; top = up + .86
    half = dict(hips=(0, -.10, -.03), lean=(3, 0, 0), chest=(5, 0, 0), head=(4, 0, 0), jaw=(5,), **both((.50, -.44, .50), (1, -.5, -.3), 40), shrugL=(8, 2), shrugR=(8, 2))
    low = dict(hips=(0, -.20, .02), lean=(12, 0, 0), chest=(22, 0, 0), head=(6, 0, 0), jaw=(0,), **both((.38, -.84, .44), (1, -.1, -.5), 34), shrugL=(-6, 8), shrugR=(-6, 8))
    high = dict(hips=(0, .004, -.05), lean=(-4, 0, 0), chest=(-17, 0, 0), head=(-12, 0, 0), jaw=(14,), **both((.58, .50, .34), (.8, -.8, -.2), 46), shrugL=(14, 0), shrugR=(14, 0))
    return act(s, [(.12, dict(hips=(0, -.03, 0), head=(8, 0, 0), chest=(5, 0, 0))), (.34, low), (.52, low | dict(hips=(0, -.23, .02), chest=(25, 0, 0), **both((.40, -.82, .45), (1, -.1, -.5), 6))), (.72, low | dict(hips=(0, -.17, 0), lean=(9, 0, 0), chest=(17, 0, 0), head=(8, 0, 0), **both((.43, -.74, .47), (1, -.2, -.4), 26), shrugL=(4, 6), shrugR=(4, 6))), (up, half),
                   (up + .42, dict(hips=(0, -.045, -.04), lean=(-1, 0, 0), chest=(-5, 0, 0), head=(-2, 0, 0), jaw=(9,), **both((.55, .02, .48), (.9, -.7, -.2), 42), shrugL=(13, 0), shrugR=(13, 0))), (top, high), (top + .20, high | dict(chest=(-19, 0, 0), **both((.60, .56, .30), (.8, -.8, -.2), 48))),
                   (top + .32, dict(hips=(0, -.03, -.02), chest=(-10, 0, 0))), (top + .50, dict(hips=(0, -.12, 0), lean=(5, 0, 0), chest=(13, 0, 0), head=(12, 0, 0), jaw=(6,), **both((.44, -.66, .40), (1, -.2, -.5), 16), shrugL=(-6, 2), shrugR=(-6, 2))), (e, half),
                   (e + .24, dict(hips=(0, -.05, 0), chest=(3, 0, 0), jaw=(0,), **both((.26, -.50, .42), (1, -.3, -.5), 4))), (e + .48, dict(hips=(0, -.01, 0), chest=(-2, 0, 0), head=(-3, 0, 0))), (e + .85, {})],
               hold=[up, e], shake=[('handL', (.010, .030, .012), 6, .40, up), ('handR', (.010, .030, .012), 6.7, .40, up), ('openL', (9,), 4, .40, up), ('openR', (9,), 4.6, .40, up), ('chest', (1.2, 0, 1.2), 5, .44, up)],
               waves=[('handL', (.014, .050, .016), 3, 0), ('handR', (.014, .050, .016), 3, .5), ('openL', (11,), 7, 0), ('openR', (11,), 7, .4), ('shrugL', (5, 0), 3, 0), ('shrugR', (5, 0), 3, .5), ('chest', (1.2, 2.5, 2.2), 3, 0), ('hips', (.012, .006, 0), 3, .1), ('head', (1.5, 5, 0), 2, 0)])


W = lambda **q: two.key(s, **q)
HIT = (-.1491 / R.leg, 1.3198 / R.leg, 1.0485 / R.leg)   # palm at the claw's blow, in legs: the place of the rules
SEEN = (-.1274 / R.leg, 1.4591 / R.leg, .8847 / R.leg)   # palm while he holds somebody with his eyes
NECK = (-.004, -.012, .037)   # brings the mouth to its place in the bite, in legs
GRIP = dict(handL=(-.06, -.50, .42), elbowL=(1, -.3, -.5), openL=(-4,))   # the left hand keeps the cape shut before the breast


def standing(T=134 / 30):
    """He owns the room and is in no haste: still, the eyes on whoever is before him. At once the head tilts, as at something amusing; the weight goes to one leg, the right hand weighs what is not there yet, and snaps shut on it."""
    a = W(hips=(0, 0, 0), lean=(0, 0, 0), chest=(1, 0, 0), head=(2, 0, 0), handR=s.base['handR'], openR=(8,), **GRIP); eye = lambda *q: W(head=q)
    return act(s, [(0, a), (.78, W(head=(1, 0, 0), chest=(0, 0, 0), hips=(.004, 0, 0))), (.93, W(head=(-5, -9, -10), chest=(-1, -5, 0))), (1.45, W(head=(-5, -10, -9), chest=(-1, -5, 0), hips=(.006, 0, 0), lean=(0, 0, 0), handR=s.base['handR'])), (1.85, W(hips=(.060, -.014, .006), lean=(0, 3, 2.4), chest=(0, 3, -1.4))), (2.05, W(handR=(.31, -.56, .46), elbowR=(1, -.1, -.6), openR=(36,))), (2.25, W(head=(-2, -4, -4))),
                   (2.45, W(head=(4, 7, 5), chest=(0, 7, -1), handR=(.27, -.42, .56), openR=(42,))), (3.02, W(head=(5, 8, 5), handR=(.26, -.39, .57), openR=(40,), hips=(.064, -.016, .008))), (3.11, W(handR=(.25, -.46, .50), openR=(-12,), head=(9, 1, 0), shrugR=(4, 0))), (3.50, W(head=(8, 0, 0), chest=(2, 2, 0), handR=(.25, -.48, .49), openR=(-12,), hips=(.056, -.014, .006), lean=(0, 2.6, 2), shrugR=(0, 0))),
                   (3.95, W(hips=(.008, -.003, 0), lean=(0, .4, .3), handR=(.27, -.84, .26), openR=(14,))), (T, a)], loop=True, waves=[('chest', (1.5, 0, 0), 2, 0), ('shrugL', (2.5, 1), 2, .05), ('shrugR', (2.5, 1), 2, .05), ('handL', (.006, .010, .004), 2, .2)])


KNEEL = dict(footL=(.04, 0, .18), footR=(.03, 0, -.44), toeL=(0, 0), toeR=(66, 0), kneeL=(.35, 0, 1), kneeR=(.35, -.5, 1))


def eating(T=134 / 30):
    """On one knee with a straight back, as at a table: he lifts what he drinks to his mouth, sets it down, and looks up at whoever dares to watch."""
    drink = W(hips=(0, -.50, -.06), lean=(14, 0, 0), chest=(40, 0, 0), head=(44, 6, 8), handL=(-.06, -.30, .40), handR=(-.04, -.28, .42), elbowL=(1, .1, -.3), elbowR=(1, .1, -.3), openL=(4,), openR=(4,), jaw=(16,)) | KNEEL
    return act(s, [(0, drink), (1.1, W(head=(50, 8, 10), chest=(43, 0, 0))), (1.9, drink), (2.3, W(chest=(24, -6, 0), head=(4, -26, 0), jaw=(2,), handL=(.0, -.58, .44), handR=(.02, -.58, .46))), (3.3, W(chest=(22, -4, 0), head=(0, 22, 0), jaw=(0,), handL=(.0, -.58, .44), handR=(.02, -.58, .46))), (3.7, W(head=(6, 24, 0))), (T, drink)], loop=True)


def leaping():
    """The arms throw the cape wide, and it carries him over."""
    k = s.slow ** .4; up = s.leap; far = dict(elbowL=(1, .2, -.5), elbowR=(1, .2, -.5), openL=(30,), openR=(30,))
    return two.aloft(act(s, [(.15 * k, W(hips=(0, -.30, -.08), lean=(14, 0, 0), chest=(30, 0, 0), head=(16, 0, 0), handL=(-.06, -.44, .40), handR=(-.06, -.48, .38))), (.28 * k, W(hips=(0, .02, .08), lean=(6, 0, 0), chest=(4, 0, 0), head=(-4, 0, 0), handL=(.62, -.20, .16), handR=(.62, -.20, .16), toeL=(46, 0), toeR=(46, 0), **far)),
                             (.44 * k, W(hips=(0, up, .06), lean=(12, 0, 0), chest=(10, 0, 0), head=(6, 0, 0), handL=(.80, .18, .06), handR=(.80, .18, .06), toeL=(40, 0), toeR=(44, 0), **far)), (.60 * k, W(hips=(0, -.10, -.02), lean=(12, 0, 0), chest=(18, 0, 0), handL=(.72, -.10, .10), handR=(.72, -.10, .10), toeL=(0, 0), toeR=(0, 0))),
                             (.72 * k, W(hips=(0, -.32, -.04), lean=(18, 0, 0), chest=(34, 0, 0), head=(20, 0, 0), handL=(.40, -.50, .26), handR=(.44, -.60, .24))), (.92 * k, W(hips=(0, -.06, 0), lean=(3, 0, 0), chest=(6, 0, 0), head=(2, 0, 0))), (36 / 30, {})],
                         [('L', .28 * k, .60 * k, 0, 0, .62 * up + .20), ('R', .30 * k, .63 * k, 0, 0, .62 * up + .16)]), s)


POINT = dict(handL=(.10, .10, .90), elbowL=(1, -.3, -.3), openL=(6,))   # the left hand points at whom the claw is for


def striking(h=25 / 30):
    """The hips turn away first and the arm lifts the cape like a wing beside him; it stays high, and for a moment all of him is still. Then hip, breast, nails, within three pictures. The other hand points at his foe until then. He ends far out over the front foot with his arm across: that is the time to strike. Then he draws himself up, the head first."""
    x, y, z = HIT; top = dict(handR=(.50, .74, -.18), elbowR=(1, .1, -.7), wristR=(-32, 0, 0), openR=(46,))
    return act(s, [(.10, W(hips=(.02, -.03, .02), lean=(2, 5, 0), chest=(4, 6, 0), head=(4, 0, 0))), (.27, W(hips=(-.03, -.01, -.06), lean=(-3, -14, 0), chest=(-8, -28, 0), head=(2, -2, -6), handR=(.72, .46, -.20), elbowR=(1, .1, -.6), openR=(36,), **POINT)), (.50, W(hips=(-.05, -.03, -.13), lean=(-6, -22, 0), chest=(-16, -50, -7), head=(3, -4, -11), jaw=(6,), spotR=(.4, y + .6, .2, 0), **top)),
                   (h - .12, W(hips=(-.05, -.05, -.14), lean=(-6, -23, 0), chest=(-18, -54, -8), head=(4, -4, -12), shrugR=(8, 0), **top | dict(handR=(.48, .78, -.24)))), (h - .07, W(hips=(0, -.11, .06), lean=(4, -6, 0), chest=(-4, -32, -3))), (h - .04, W(handR=(.56, .50, .44), chest=(8, -4, 0))),
                   (h, W(hips=(.03, -.16, .20), lean=(14, 16, 0), chest=(26, 30, 5), head=(8, 4, 4), handR=(.06, -.06, .92), elbowR=(1, .1, -.2), spotR=(x, y, z, 1), wristR=(12, 0, 0), handL=(.50, -.36, -.36), elbowL=(1, .1, -.6), openL=(20,), openR=(34,), jaw=(22,), toeR=(30, 0), shrugR=(0, 0))),
                   (h + .08, W(hips=(.05, -.20, .24), lean=(18, 27, 0), chest=(35, 48, 7), head=(4, -8, 5), handR=(-.60, -.44, .46), spotR=(x - .5, y - .45, z - .30, .4), handL=(.60, -.20, -.44), toeR=(37, 0))), (h + .18, W(hips=(.05, -.22, .24), chest=(36, 50, 7), head=(4, -9, 5), handR=(-.66, -.50, .40), spotR=(x - .5, y - .5, z - .4, 0), jaw=(12,))),
                   (h + .36, W(hips=(.05, -.21, .22), lean=(17, 25, 0), chest=(33, 46, 6), head=(0, -10, 3), handR=(-.60, -.54, .38), toeR=(34, 0), handL=(.52, -.44, -.26))), (h + .50, W(hips=(.02, -.11, .11), lean=(7, 11, 0), head=(-6, 2, 0), chest=(20, 32, 4), jaw=(2,))), (h + .62, W(hips=(0, -.04, .03), chest=(4, 8, 0), lean=(1, 2, 0), head=(-5, 0, 0), handR=(.06, -.74, .34), elbowR=(.8, 0, -.8), wristR=(0, 0, 0), toeR=(4, 0), jaw=(0,), **GRIP)), (50 / 30, {})],
               [('L', h - .15, h - .01, .02, .32, .05), ('L', h + .42, h + .66, 0, 0, .05)], hits=[h], by='Cast.R')


def casting(T=2.):
    """The left hand keeps the cape, the right one is enough."""
    q = W(hips=(0, -.03, .02), lean=(1, 8, 0), chest=(-2, 18, 0), head=(4, -2, 0), handR=(.10, .06, .88), elbowR=(1, -.3, -.3), wristR=(-20, 0, 0), openR=(40,), jaw=(0,), **GRIP)
    return act(s, [(0, q), (1., W(chest=(-4, 20, 0), handR=(.10, .10, .86), openR=(30,), hips=(0, -.03, .03))), (T, q)], loop=True)


def hurt():
    """It offends him more than it hurts: the head flies aside, a shoulder gives, the cape comes up before him. The eyes are back first, and only then the rest of him."""
    return act(s, [(.06, W(hips=(-.02, -.04, -.08), lean=(-4, -12, 0), chest=(-8, -30, -8), head=(-10, -44, -16), jaw=(16,), shrugL=(12, 8))), (.13, W(hips=(-.04, -.09, -.14), lean=(-5, -19, 0), chest=(-2, -40, -7), handL=(-.10, .02, .50), elbowL=(1, .2, -.2), handR=(.62, -.44, .0), openR=(40,))), (.25, W(hips=(-.03, -.12, -.12), lean=(3, -13, 0), chest=(16, -26, -4), head=(12, -2, -3), handL=(-.10, .03, .48), handR=(.46, -.62, .10), jaw=(3,), shrugL=(0, 0))),
                   (.40, W(hips=(-.01, -.05, -.05), chest=(8, -10, 0), head=(9, 2, 0), handL=(-.08, -.22, .46))), (19 / 30, {})],
               [('R', .02, .15, .03, -.20, .05), ('R', .34, .56, 0, 0, .04)])


def falling():
    """He does not believe it: thrown back, he stands a moment longer. Then the knees give at once, he still reaches for the one before him with a shaking hand, it sinks, and he tips slowly and falls fast; the cape comes down last."""
    q = lying(s); on = dict(toeL=(58, 0), toeR=(62, 0), footL=(0, 0, 0), footR=(0, 0, 0), kneeL=(.4, -.3, 1), kneeR=(.5, -.3, 1))
    return act(s, [(.08, W(hips=(-.01, -.03, -.10), lean=(-8, -4, 0), chest=(-22, -8, -4), head=(-36, 0, 6), jaw=(28,), handL=(-.04, -.16, .44), handR=(.66, -.24, .06), openL=(40,), openR=(44,), toeL=(0, 0), toeR=(0, 0), footL=(0, 0, 0), footR=(0, 0, 0))), (.24, W(hips=(0, -.05, -.07), lean=(-4, 0, 0), chest=(-12, 0, 0), head=(-14, 0, 6), toeL=(6, 0), toeR=(6, 0))), (.37, W(hips=(0, s.down(.80), .02), lean=(0, 0, 0), chest=(8, 0, 0), head=(10, 0, 4), toeL=(32, 0), toeR=(36, 0))),
                   (.49, on | W(hips=(.01, s.down(.51), .17), lean=(6, 0, 2), chest=(28, 6, 2), head=(22, 0, 4), handL=(-.10, -.44, .36), handR=(.20, -.50, .66), elbowR=(1, -.1, -.3), openR=(30,), jaw=(14,))), (.58, on | W(hips=(.01, s.down(.54), .15), chest=(16, 9, 2), head=(-2, 0, 4))), (.72, on | W(hips=(.02, s.down(.52), .19), lean=(7, 0, 3), chest=(24, 14, 3), head=(-4, 0, 4), handR=(.06, .16, .88), openR=(46,))), (.88, on | W(hips=(.02, s.down(.50), .22), lean=(12, 0, 4), chest=(34, 14, 4), head=(16, 0, 8), handR=(.10, -.12, .80), openR=(10,))),
                   (1.10, q | dict(handL=(.50, .02, .66), toeL=(100, 8), toeR=(108, 12))), (1.17, q | dict(chest=(84 - s.base['chest'][0], 8, 6), handR=(.58, .06, -.44))), (1.27, q | dict(chest=(90 - s.base['chest'][0], 8, 6), handR=(.58, -.06, -.44))), (46 / 30, q)], shake=[('handR', (.012, .02, 0), 9, .58, .92)], floor=lambda t: two.smooth((t - .14) / .28))


def rising():
    """Pushes himself to one knee and stays there with a bowed head while the cape falls into place; then he grows to his full height, the face last."""
    q = lying(s); mid = (at['Chest'][1] - R.high + .22 * R.arm) / R.leg; palm = (.34, .09, .30 + mid); rest = lambda t: s.base['knee' + t]
    return act(s, [(0, q), (.12, q), (.42, W(hips=(0, s.down(.18), .16), chest=(80, 2, 0), head=(50, 20, 14), handL=(.40, -.3, .25), handR=(.42, -.3, .15), elbowL=(1, .7, -.6), elbowR=(1, .7, -.6), spotL=(*palm, 1), spotR=(*palm, 1), footL=(.06, 0, -.68), footR=(.04, 0, -.60), jaw=(0,))),
                   (.74, W(hips=(0, s.down(.50), -.02), lean=(62, 0, 0), chest=(60, 0, 0), head=(56, 0, 0), elbowL=(1, .2, -.6), elbowR=(1, .2, -.6), spotL=(*palm, 1), spotR=(*palm, 1), footL=(.02, 0, -.46), footR=(.02, 0, -.42), toeL=(74, 0), toeR=(78, 0), kneeL=(.4, -.8, .7), kneeR=(.4, -.8, .7))),
                   (.88, W(footL=(.05, .13, -.10), toeL=(40, 0), kneeL=(.6, 0, 1))), (1.04, W(hips=(0, s.down(.60), .02), lean=(28, 0, 0), chest=(36, 6, 0), head=(48, 0, 0), handL=(-.02, -.60, .44), elbowL=(1, -.1, -.4), spotR=(*palm, .7), spotL=(palm[0], .30, palm[2] * .9, 0), footL=(.02, 0, .10), toeL=(0, 0))),
                   (1.20, W(hips=(0, s.down(.61), .02), chest=(34, 6, 0), head=(50, 0, 0), handR=(.22, -.80, .36), elbowR=(.8, .1, -.6), spotR=(palm[0], .40, palm[2] * .8, 0), footR=(.02, 0, -.38), toeR=(70, 0))), (1.36, W(footR=(.03, .10, -.16), toeR=(40, 0), kneeR=rest('R'))),
                   (1.52, W(hips=(0, s.down(.90), .0), lean=(8, 0, 0), chest=(14, 0, 0), head=(44, 0, 0), footR=(0, 0, 0), toeR=(0, 0), kneeL=rest('L'))), (1.64, W(footL=(.01, .04, .05))), (1.74, W(footL=(0, 0, 0), chest=(0, 0, 0), lean=(0, 0, 0), hips=(0, .0, 0), head=(36, 0, 0))), (1.84, W(head=(28, 0, 0))), (2., {})], floor=lambda t: 1. if t < .8 else 1 - two.smooth((t - .8) / .24))


def drinking(h=32 / 30, e=80 / 30):
    """Both hands reach out low for him, the mouth is open from the start; then he seizes the shoulders, bends the neck aside and drinks without haste under his own cape."""
    o = np.array(NECK); bite = W(hips=tuple(o + (0, -.12, .18)), lean=(14, 0, 0), chest=(42, -8, -6), head=(34, 22, -22), jaw=(22,), toeR=(24, 0), handL=(-.02, -.12, .58), handR=(.02, -.02, .60), elbowL=(1, .2, -.2), elbowR=(1, .4, -.2), openL=(8,), openR=(8,))
    reach = dict(handL=(.20, -.34, .84), handR=(.20, -.30, .86), elbowL=(1, -.1, -.3), elbowR=(1, -.1, -.3), openL=(44,), openR=(44,))
    return act(s, [(.12, W(hips=(0, -.03, -.01), chest=(6, 0, 0), head=(8, 0, 0), handL=(-.10, -.42, .44), handR=(.0, -.50, .44))), (.32, W(hips=(0, -.08, .02), lean=(10, 0, 0), chest=(18, 0, 0), head=(-18, 0, 5), jaw=(26,), **reach)), (.62, W(hips=(0, -.13, -.03), lean=(13, 0, 0), chest=(24, 0, 0), head=(-24, 0, 10), jaw=(34,), shrugL=(4, 8), shrugR=(4, 8), **reach | dict(handL=(.30, -.40, .74), handR=(.30, -.36, .76)))), (.72, W(hips=(0, -.12, .06), lean=(10, 0, 0), chest=(18, 0, 0))), (.82, W(hips=(0, -.09, .12), lean=(8, 0, 0), chest=(12, 0, 0), head=(-16, 10, -10), handL=(.02, -.06, .88), handR=(.02, .02, .88), openL=(10,), openR=(10,), jaw=(36,), shrugL=(0, 6), shrugR=(0, 6))),
                   (.94, W(head=(-20, 14, -14), chest=(14, -2, -2), handL=(.0, -.08, .72), handR=(.02, .0, .74))), (h, bite | dict(shrugL=(0, 0), shrugR=(0, 0))), (e, bite),
                   (e + .18, W(hips=(0, -.02, .0), lean=(-4, 0, 0), chest=(-14, 4, 0), head=(-34, 4, 4), jaw=(18,), handL=(.38, -.26, .56), handR=(.38, -.22, .56), openL=(38,), openR=(38,))), (e + .34, W(hips=(0, -.03, -.01), chest=(-11, 2, 0), head=(-28, 0, 0), jaw=(3,))), (e + .48, W(head=(6, 0, 0), chest=(2, 0, 0), lean=(0, 0, 0), jaw=(0,), handR=(.10, -.40, .50))), (101 / 30, {})],
               [('L', .58, .84, .02, .32, .05), ('L', e + .20, e + .46, 0, 0, .04)], hits=[h], by='Mouth', hold=[h, e], waves=[('jaw', (-5,), 3, .0), ('head', (2.2, 0, 0), 3, .1), ('chest', (2.0, 0, 0), 3, .2), ('hips', (0, .006, 0), 3, 0)])


def misty(a=18 / 30, b=28 / 30):
    """Turns on the spot, the cape goes round him and over his face, and he sinks into it. He comes out of it low, with open hands, as if he were already on his way."""
    return act(s, [(.20, W(hips=(0, .005, 0), lean=(0, -22, 0), chest=(-8, -52, 0), head=(0, -20, 0), handL=(.66, .10, .34), handR=(.76, -.10, .0), elbowL=(1, .2, -.5), elbowR=(1, .1, -.6))), (.42, W(hips=(0, -.22, -.06), lean=(14, 16, 0), chest=(38, 40, 0), head=(30, 20, 0), handL=(-.22, .0, .38), handR=(-.26, .02, .36), elbowL=(1, .1, 0), elbowR=(1, .1, 0))), (a, cloak.FOLD), (b, cloak.FOLD),
                   (b + .17, W(hips=(0, -.20, .02), lean=(12, 0, 0), chest=(18, 0, 0), head=(4, 0, 0), jaw=(8,), handL=(.72, -.12, .22), handR=(.74, -.10, .18), elbowL=(1, 0, -.6), elbowR=(1, 0, -.6), openL=(34,), openR=(34,), toeL=(0, 0), toeR=(0, 0))), (b + .40, W(hips=(0, -.17, .02), lean=(10, 0, 0), chest=(15, 0, 0), head=(6, 0, 0), jaw=(0,), handL=(.56, -.40, .24), handR=(.60, -.46, .20))), (1.6, W(hips=(0, -.13, .05), lean=(8, -4, 0), chest=(13, -14, 0), head=(3, 2, 0), handR=(.44, -.44, .22), elbowR=(1, .1, -.7), openR=(34,), **GRIP))], hold=[a, b])


def gazing(h=.9, e=2.7):
    """The cape comes up before the face until only the eyes are left; then he throws it aside, the hand goes out, and whoever looks at him stays."""
    veil = W(hips=(0, -.02, -.05), lean=(2, -12, 0), chest=(8, -38, 0), head=(12, -4, 0), handL=(-.24, .22, .46), elbowL=(1, .5, -.1), openL=(-4,), handR=(.16, -.66, .30), elbowR=(.8, -.1, -.8))
    held = W(hips=(0, -.07, .15), lean=(6, 12, 0), chest=(4, 30, 0), head=(6, 4, 0), handL=(.66, -.06, -.06), elbowL=(1, .1, -.7), openL=(24,), handR=(.04, .08, .92), elbowR=(1, -.3, -.2), spotR=(*SEEN, 1), wristR=(-24, 0, 0), openR=(38,))
    return act(s, [(.10, W(hips=(.01, -.02, .02), chest=(0, 8, 0), head=(0, 3, 0))), (.30, veil), (h - .12, veil | W(hips=(0, -.06, -.08), lean=(3, -15, 0), chest=(12, -48, 0), head=(17, -4, 0), shrugL=(10, 6), spotR=(.1, .9, .3, 0))), (h - .05, W(hips=(0, -.06, .09), chest=(6, 2, 0), lean=(5, 4, 0))), (h, held | dict(shrugL=(0, 0))), (e, held), (e + .14, W(openR=(-12,), wristR=(0, 0, 0), head=(-6, 2, 0), jaw=(0,))), (e + .32, W(hips=(0, -.03, .04), lean=(1, 3, 0), chest=(-2, 8, 0), head=(-5, 0, 0), handR=(.20, -.44, .56), spotR=(SEEN[0], SEEN[1] - .2, SEEN[2] - .2, 0), openR=(-8,))), (103 / 30, {})],
               [('L', .70, .88, .02, .30, .05), ('L', e + .28, e + .54, 0, 0, .04)], hits=[h], by='Cast.R', hold=[h, e], waves=[('openR', (5,), 3, 0), ('head', (1.2, 0, 1.5), 1, 0), ('chest', (1., 0, 0), 2, .2)])


# --- for the fight: the second claw, how he waits, goes about his foe, slips away and lies to him
OVER = dict(hips=(.05, -.21, .22), lean=(17, 25, 0), chest=(33, 46, 6), head=(0, -10, 3), handR=(-.60, -.54, .38), elbowR=(1, .1, -.2), openR=(20,))   # far out over the front foot, as Striking leaves him


def claw(h=.5, T=1.25, wait=0.):
    """The other hand. It is up beside his head while the first one is still low; hips and breast turn back and it tears across. wait: he draws himself up first as if he had finished, but the hand stays up."""
    x, y, z = HIT; raised = dict(handL=(.50, .70, -.10), elbowL=(1, .1, -.7), wristL=(-32, 0, 0), openL=(46,)); w = h - .13
    tall = [(.16, W(**raised)), (wait + .06, W(hips=(.01, -.03, .03), lean=(-1, 12, 0), chest=(-4, 24, 3), head=(-4, -12, 4), handR=(.20, -.78, .26), openR=(8,), handL=(.54, .58, -.08))), (wait + .16, W(hips=(.02, -.03, -.02), chest=(-6, 30, 4)))] if wait else []
    return act(s, [(0, W(**OVER, handL=(.54, .30, -.16), elbowL=(1, .1, -.7), openL=(30,), jaw=(8,))), *tall, (w - .10, W(hips=(.05, -.10, -.06), lean=(2, 24, 0), chest=(2, 52, 8), head=(5, -8, 9), jaw=(6,), handR=(.08, .06, .88), elbowR=(1, -.3, -.3), openR=(6,), spotL=(.4, y + .6, .2, 0), **raised)), (w, W(hips=(.05, -.11, -.07), chest=(0, 56, 9), head=(5, -6, 10), shrugL=(8, 0), **raised | dict(handL=(.48, .76, -.20)))),
                   (h - .07, W(hips=(0, -.12, .07), lean=(6, 6, 0), chest=(6, 30, 3))), (h - .04, W(handL=(.56, .46, .46), chest=(12, 2, 0))), (h, W(hips=(-.03, -.17, .21), lean=(15, -16, 0), chest=(27, -30, -5), head=(8, -4, -4), handL=(.06, -.06, .92), elbowL=(1, .1, -.2), spotL=(x, y, z, 1), wristL=(12, 0, 0), openL=(34,), handR=(.50, -.36, -.36), elbowR=(1, .1, -.6), openR=(20,), jaw=(24,), toeL=(30, 0), shrugL=(0, 0))),
                   (h + .08, W(hips=(-.05, -.21, .25), lean=(18, -27, 0), chest=(36, -48, -7), head=(4, 8, -5), handL=(-.60, -.44, .46), spotL=(x - .5, y - .45, z - .30, .4), handR=(.60, -.16, -.40), toeL=(37, 0))), (h + .18, W(hips=(-.05, -.22, .24), chest=(37, -50, -7), head=(4, 9, -5), handL=(-.66, -.50, .40), spotL=(x - .5, y - .5, z - .4, 0), jaw=(12,))),
                   (h + .34, W(hips=(-.05, -.21, .22), lean=(17, -25, 0), chest=(33, -46, -6), head=(0, 10, -3), handL=(-.60, -.54, .38), handR=(.52, -.10, -.22), elbowR=(1, .1, -.7), openR=(36,), toeL=(34, 0))), (h + .50, W(hips=(-.02, -.11, .11), lean=(7, -11, 0), chest=(20, -30, -4), head=(-6, -2, 0), jaw=(2,), handR=(.46, -.46, -.02))), (h + .62, W(hips=(0, -.04, .03), lean=(1, -2, 0), chest=(4, -8, 0), head=(-5, 0, 0), wristL=(0, 0, 0), toeL=(4, 0), jaw=(0,), **GRIP)), (T, {})],
               [('L', -.10, -.01, .02, .32, .0), ('L', .04, .20, 0, -.02, .05), ('R', h - .24, h - .01, .02, .34, .06), ('R', h + .42, h + .64, 0, 0, .05)], hits=[h], by='Cast.L')


SIDEWAYS = W(hips=(0, -.030, 0), lean=(1, 9, 0), chest=(-1, 20, 0), head=(3, -4, 0), handR=(.20, -.44, .52), elbowR=(1, -.1, -.6), openR=(22,), **GRIP)   # one shoulder ahead, one hand half open


def ready(T=3.):
    """One shoulder ahead, heels close, one hand half open before him. Nothing of him moves but what has to: a finger, the head, the weight, and then again nothing."""
    near = dict(footL=(-.03, 0, -.02), footR=(-.02, 0, .0)); a = SIDEWAYS | near
    return act(s, [(0, a), (.20 * T, W(hips=(.004, -.028, 0), head=(3, -4, 0))), (.25 * T, W(head=(1, -6, -8), openR=(34,))), (.30 * T, W(handR=(.18, -.39, .54), openR=(40,))), (.46 * T, W(hips=(.030, -.034, .010), head=(1, -7, -8), chest=(-1, 22, 0))), (.52 * T, W(openR=(4,), handR=(.20, -.43, .52))), (.56 * T, W(head=(5, -2, 0), openR=(6,))), (.72 * T, W(hips=(.026, -.034, .008), chest=(-1, 20, 0), openR=(24,))), (.90 * T, W(hips=(.002, -.030, 0), head=(4, -3, 0))), (T, a)], loop=True, waves=[('chest', (1.4, 0, 0), 2, 0), ('shrugL', (2.5, 1), 2, .05), ('shrugR', (2.5, 1), 2, .05)])


def beside(T=.9):
    """To his left, feet crossing, the head on one level as if he glided; the hips turn into the way and back, the breast stays on his foe."""
    base = SIDEWAYS | W(hips=(-.01, -.155, .0), lean=(4, 4, 0), chest=(3, 10, 0), head=(2, -3, 0))
    body = act(s, [(0, base | W(lean=(4, 26, -2), chest=(3, 6, 1))), (.25 * T, W(hips=(.0, -.150, .0), lean=(4, 8, 0), chest=(3, 12, 0))), (.48 * T, W(hips=(.03, -.160, .0), lean=(4, -8, 2), chest=(3, 15, -1))), (.72 * T, W(hips=(.01, -.150, .0), lean=(4, 12, 0), chest=(3, 10, 0))), (T, base | W(lean=(4, 26, -2), chest=(3, 6, 1)))], loop=True, waves=[('handR', (.01, .012, .01), 1, .2)])
    return two.paces(s, body, ((.02, .46), (.50, .96)), way=(1.50, 0), lift=(.055, .075), land=(8, 8), off=(30, 30), high=(34, 30), home=((-.11, -.06), (-.11, .06)), front=(-.15, .17))


def backward(T=.9):
    """Out again, on the balls of his feet: long light steps straight back, the breast over the hips, the hand still before him."""
    base = SIDEWAYS | W(hips=(.02, -.105, .02), lean=(2, 2, 0), chest=(-1, 14, 0), head=(4, -4, 0))
    body = act(s, [(0, base), (.25 * T, W(hips=(.012, -.085, .01), lean=(2, 9, 0))), (.5 * T, W(hips=(-.02, -.105, .02), lean=(2, 14, 0), chest=(-1, 10, 0))), (.75 * T, W(hips=(-.012, -.085, .01), lean=(2, 7, 0))), (T, base)], loop=True, waves=[('handR', (0, .015, .012), 2, .1)])
    return two.paces(s, body, ((.54, .98), (.04, .48)), way=(0, -1.50), lift=(.08, .08), land=(30, 30), off=(10, 10), high=(34, 34), home=((-.03, .02), (-.03, .0)))


def dodge(T=.4):
    """One long step to his left. The breast leans out of the way of the blade before the feet go; he lands with crossed feet, and his face has not moved."""
    end = SIDEWAYS | W(hips=(.05, -.15, .0), lean=(4, 20, -3), chest=(3, 8, 2), head=(2, -3, 2))
    return act(s, [(0, SIDEWAYS), (.07, W(hips=(-.04, -.13, -.02), lean=(2, 4, -6), chest=(-6, 16, -14), head=(4, 0, 12))), (.17, W(hips=(.10, -.10, -.10), lean=(-4, 10, -12), chest=(-14, 10, -18), head=(10, 0, 20), handR=(.50, -.30, .30), openR=(36,))), (.29, W(hips=(.10, -.19, -.03), lean=(2, 18, -6), chest=(-2, 8, -4), head=(5, 0, 6), handR=(.34, -.48, .42))), (T, end)],
               [('L', .04, .20, .34, .0, .07), ('L', .33, .40, .16, .0, .0), ('R', .13, .33, -.46, .20, .09)])


def turning(T=.6):
    """A quarter turn to his left on the ball of one foot; the other draws a curve round it. Eyes first, cape last."""
    base = SIDEWAYS | W(hips=(.02, -.06, 0), lean=(1, 14, 0), chest=(-1, 16, 0), head=(3, 14, 0))
    body = act(s, [(0, base), (.3 * T, W(hips=(.03, -.07, 0), lean=(1, 20, 0), head=(3, 20, 0))), (.62 * T, W(hips=(-.01, -.06, 0), lean=(1, 8, 0), chest=(-1, 20, 0), head=(3, 6, 0))), (T, base)], loop=True)
    return two.paces(s, body, ((.56, .96), (.04, .52)), turn=90, lift=(.02, .05), land=(22, 6), off=(24, 20), high=(24, 24), home=((-.03, -.02), (-.02, .0)))


def feint(T=.6):
    """Shoulder and hand jerk ahead and the collar with them; the weight stays on the rear foot, and he has not been there."""
    return act(s, [(0, SIDEWAYS), (.10, W(hips=(.01, -.05, -.10), lean=(0, -4, 0), chest=(-10, -22, -3), head=(2, 14, 0), handR=(.50, .62, -.06), elbowR=(1, .1, -.6), openR=(46,), shrugR=(8, 0))), (.20, W(hips=(0, -.12, -.05), lean=(9, 14, 0), chest=(22, 40, 3), head=(-8, -12, 0), handR=(.06, .16, .94), elbowR=(1, .1, -.3), openR=(50,), jaw=(20,), toeL=(-16, 0), shrugR=(0, 10))), (.27, W(chest=(20, 38, 3), handR=(.08, .12, .90))), (.40, W(hips=(0, -.06, -.10), lean=(-1, 8, 0), chest=(-6, 18, 0), head=(4, -2, 0), handR=(.22, -.36, .50), jaw=(0,), toeL=(0, 0))), (T, SIDEWAYS)], [('L', .06, .19, .0, .22, .09), ('L', .30, .48, 0, 0, .04)])


table = two.clips(s, striking()) | {'Standing': standing(), 'Eating': eating(), 'Leaping': leaping(), 'Casting': casting(), 'Hurt': hurt(), 'Falling': falling(), 'Rising': rising(), 'Drink': drinking(), 'Bats': bats(s), 'Mist': misty(), 'CallDead': call(s), 'Gaze': gazing()} | {'Claw': claw(), 'LateClaw': two.rest(claw(.75, 1.5, .25), .75), 'Ready': ready(), 'SideStep': beside(), 'BackStep': backward(), 'Turning': turning(), 'Dodge': dodge(), 'Feint': feint()}
WRAP = {'Cloak': (-6, 0, 9), 'Hem': (-5, 0, -8), 'Cloak.': (5, 0, 0), 'Hem.': (-14, 0, 0)}; SHUT = {'Cloak': (-10, -20, 4), 'Hem': (-4, 0, 0)}; WIDE = {'Cloak': (8, 40, 58), 'Hem': (0, 12, 3), 'Hem.': (0, 0, 0)}
LIFT = {'Cloak': (13, 0, 0), 'Cloak.': (13, 0, 0)}; NONE = {'Cloak': (0, 0, 0), 'Cloak.': (0, 0, 0)}
# while he lifts the dead the cape opens slowly with his arms and never hangs still: the ground breathes under it
tau = 2 * math.pi
LIFTS = lambda t: two.K(t, (.34, 0), (35 / 30, .40), (35 / 30 + .86, 1), (35 / 30 + 1.06, 1), (35 / 30 + 1.45, .30), (35 / 30 + 1.8, .40), (3.5, 0))
PULL = [(t, {'Cloak': (3 + 5 * math.sin(tau * (t - 35 / 30) / .6), 30 * LIFTS(t), 26 * LIFTS(t) + 3 * math.sin(tau * (t - 35 / 30) / .6 + .9)), 'Hem': (-7 * math.sin(tau * (t - 35 / 30) / .6 - .8), 9 * LIFTS(t), 4 * LIFTS(t))}) for t in (35 / 30 - .75 + .15 * n for n in range(20))]
also = cloak.sweep({'Rising': [(.30, NONE), (.60, LIFT), (1.05, LIFT), (1.45, NONE)], 'Falling': [(.75, NONE), (1.0, LIFT), (1.15, LIFT), (1.45, NONE)],
                    'Mist': [(.24, {'Cloak': (4, 30, 28), 'Hem': (0, 8, 0)}), (18 / 30, WRAP), (28 / 30, WRAP), (1.24, {'Cloak': (4, 24, 22), 'Hem': (0, 6, 0)})],
                    'Bats': [(.05, NONE), (.28, WIDE), (1.58, WIDE)],
                    'CallDead': PULL})
pads = [('Hips', (x, .84, -.005), (x, 1.22 - abs(x) * .6, -.005), .205 - abs(x) * .2) for x in (0, .12, -.12)] + [(a + t, tuple(at[a + t]), tuple(at[z + t]), r) for t, _ in cloak.SIDES for a, z, r in (('Thigh', 'Shin', .200), ('Shin', 'Foot', .125))] + [('Foot' + t, tuple(at['Foot' + t]), tuple(R.heel[t[1]] + [0, .03, 0]), .10) for t, _ in cloak.SIDES]
table = cloak.drape(s, table, J, LOW, m, pads=pads, also=also, spread=(.05, .14), drop=.62, wind=(2.4, 4.2), wave=(1.4, 5.), drag=6.5, kink=38., flow={'SideStep': (.75, 0), 'BackStep': (0, -.30)}, begins={'Claw': ('Striking', 35 / 30), 'LateClaw': ('Striking', 35 / 30)})
palm = lambda t: ('Hand.' + t, at['Hand.' + t] + R.palm[t])
# the collar stands up like the hood of a snake when he threatens, and folds over him in the mist
up_ = lambda a: {'Collar': (0, 0, -a)}
CLAW = lambda h: [(0, {'Collar': (-32, 0, -14)}), (h - .22, up_(9)), (h - .08, up_(13)), (h + .03, {'Collar': (-16, 0, -6)}), (h + .15, {'Collar': (-36, 0, -16)}), (h + .37, {'Collar': (-32, 0, -14)}), (h + .65, {'Collar': (3, 0, 2)}), (h + .74, up_(0))]
flare = cloak.sweep({'Claw': CLAW(.5), 'LateClaw': CLAW(.75), 'Feint': [(.02, up_(0)), (.10, up_(15)), (.20, {'Collar': (-20, 0, -8)}), (.32, {'Collar': (-14, 0, -6)}), (.5, up_(0))], 'Striking': [(.10, up_(0)), (.45, up_(13)), (.74, up_(15)), (.86, {'Collar': (-16, 0, -6)}), (.98, {'Collar': (-36, 0, -16)}), (1.20, {'Collar': (-32, 0, -14)}), (1.48, {'Collar': (3, 0, 2)}), (1.6, up_(0))], 'Drink': [(.12, up_(0)), (.40, up_(16)), (.72, up_(16)), (1.0, up_(4))], 'Bats': [(.05, up_(0)), (.27, up_(16)), (.84, up_(18)), (.98, up_(20)), (1.55, up_(12))], 'Gaze': [(.30, up_(-5)), (.78, up_(-5)), (.92, up_(17)), (2.7, up_(17)), (3.0, up_(2))], 'CallDead': [(.34, up_(-5)), (.6, up_(-3)), (35 / 30, up_(6)), (2.03, up_(18)), (2.25, up_(18)), (2.55, up_(0)), (35 / 30 + 1.8, up_(6)), (3.4, up_(0))], 'Mist': [(.20, up_(6)), (.60, up_(-9)), (.93, up_(-9)), (1.1, up_(10))]})
HANGS = [two.Hang('Collar' + t, tuple(J['Collar' + t][1] + np.array([g * .22, .28, -.02])), stiff=240, weight=0, drag=8, wind=.25, most=18) for t, g in cloak.SIDES]
two.build(HERE, 'dracula', m, s, table, {'Cast.L': palm('L'), 'Cast.R': palm('R'), 'Mouth': ('Head', b.h(0, 1.600, .134)), 'Back': ('Chest', b.p(0, 1.36, -.190)), 'HeadTop': ('Head', b.h(0, 1.86, .02)), 'Bats': ('Chest', b.p(0, 1.26, .30))},
          dict(height=1.95, shoulder=1.56, radius=.36, mass=90), bare=('Cloak',), held=('Cloak',), hangs=HANGS, also=flare)
