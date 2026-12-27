"""Dracula: an old warlord in a breastplate and a long dark cloak. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py"""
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

SKIN, PALE, DEEP, HOLLOW = color(178, 156, 134), color(198, 178, 154), color(134, 112, 96), color(104, 82, 74)
STEEL, BRIGHT, DULL, STAIN = color(134, 131, 123), color(148, 145, 135), color(116, 113, 106), color(118, 106, 93)
TUNIC, WORN, SHADE = color(98, 72, 60), color(122, 94, 76), color(70, 50, 44)
CAPE, FADED, LINING, FOLDED = color(74, 68, 72), color(98, 90, 90), color(134, 50, 44), color(108, 40, 38)
FUR, TIP, LEATHER, STRAP, SOLE, BRASS = color(118, 102, 86), color(134, 118, 100), color(86, 62, 46), color(108, 80, 58), color(48, 38, 32), color(146, 120, 74)
HAIR, WHITE, NAIL, EYE, PIT, MOUTH = color(122, 116, 108), color(160, 152, 140), color(112, 96, 74), color(180, 168, 144), color(44, 32, 28), color(80, 38, 34)

k = 1.91 / 1.75
J = cloak.hinge(two.fingers(two.toes(upright.joints(tall=1.91, wide=1.12), .108 * k, .022 * k), (.032, -.068)), k)
J = cloak.columns(J, wide=.240, top=1.560, mid=.900, back=-.105, deep=-.170); LOW = .13
R = Rig(J, tip=.186 * k, heel=.074 * k, palm=1.12); at = R.at; m = Model(53); b = cloak.Body(m, R, k)
wave = lambda c, a, e, f=0.: math.sin(c[0] * a + f) + math.sin(c[1] * e + c[2] * a * .8)


def skin(c, n, i): return (DEEP if n[1] < -.6 or i == 5 and n[1] < .1 else PALE if n[1] > .35 or i == 4 else SKIN), 1


def tunic(c, n, i=0): t = wave(c, 23, 17, 1.); return (SHADE if t < -1.25 else WORN if n[1] > .45 or t > 1.1 else TUNIC), 0


def steel(c, n, i=0): t = wave(c, 34, 27, .7); return (DULL if n[1] < -.35 else BRIGHT if n[1] > .30 or t < -1.3 else STEEL), 0


# --- trunk: a quilted tunic, the breastplate over it, two hoops of steel below the waist
TRUNK = [((-.108, .860), (.092, .850), .148), ((-.114, .940), (.094, .930), .152), ((-.104, 1.050), (.092, 1.040), .142), ((-.118, 1.170), (.100, 1.155), .156), ((-.132, 1.300), (.110, 1.280), .182), ((-.122, 1.400), (.092, 1.385), .190), ((-.090, 1.466), (.060, 1.448), .148), ((-.060, 1.505), (.040, 1.488), .072)]
W = [{'Hips': 1}, {'Hips': 1}, {'Hips': .35, 'Spine': .65}, {'Spine': .6, 'Chest': .4}, {'Chest': 1}, {'Chest': 1}, {'Chest': 1}, {'Chest': .8, 'Neck': .2}]
r_ = lambda rows: [ring((z0 * k, y0 * k), (z1 * k, y1 * k), w * k) for (z0, y0), (z1, y1), w in rows]
m.shell('Tunic', r_(TRUNK), W, tunic, rough=.003, caps=(.004, 0))
m.shell('Breastplate', r_([((-.106, 1.052), (.108, 1.030), .152), ((-.122, 1.130), (.130, 1.110), .160), ((-.138, 1.230), (.148, 1.215), .180), ((-.142, 1.320), (.140, 1.315), .192), ((-.130, 1.392), (.114, 1.392), .176), ((-.108, 1.436), (.082, 1.436), .128)]), [{'Hips': .2, 'Spine': .8}, {'Spine': .5, 'Chest': .5}, {'Chest': 1}, {'Chest': 1}, {'Chest': 1}, {'Chest': 1}], lambda c, n, i: ((DULL if i == 4 else STAIN if i == 0 else steel(c, n, i)[0]), 0), rough=.002, caps=(-.01, -.01))
for q, (y, w0, w1) in enumerate(((1.030, .156, .170), (.958, .166, .184))): m.shell('Hoop' + str(q), r_([((-w0 * .74, y + .008), (w0 * .72, y), w0), ((-w1 * .76, y - .072), (w1 * .76, y - .082), w1)]), {'Hips': 1} if q else {'Hips': .7, 'Spine': .3}, steel, rough=.0015, caps=(-.004, -.012))
m.shell('Belt', upright.rod([b.p(x, y, z) for x, y, z in [(.164 * math.sin(t), 1.034 - .010 * math.cos(t), .118 * math.cos(t) - .002) for t in np.linspace(.03, 2 * math.pi - .03, 13)]], [(.021, .010)] * 13, 4, up=(0, 1, 0)), {'Hips': .5, 'Spine': .5}, lambda c, n, i: (STRAP if n[1] > .3 else LEATHER, 0), rough=.001)
m.shell('Buckle', [b.p(0, 1.024, z) + np.array([[-x, -y, 0], [x, -y, 0], [x, y, 0], [-x, y, 0]]) for x, y, z in ((.034, .030, .118), (.030, .026, .136))], {'Hips': .5, 'Spine': .5}, lambda c, n, i: (BRASS, 0))
b.skirt('Skirts of the tunic', [(.150, .960, .112, -.004, -.006), (.176, .800, .138, 0, -.006), (.196, .640, .158, 0, -.006)], np.array([.470, .455, .445, .455, .440, .455, .450, .440, .455, .445, .460, .470]), tunic, thick=(.006, .006, .005, .004), follow=(0, .35, .70, .92), last=(.214, .178, -.004), open_=13, rough=.004, knee=.12)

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
    if z > .06 and i == 3 and .012 < x < .052: return PIT * 1.8, 0
    if z > .06 and i == 2 and .012 < x < .052: return HOLLOW, 1
    if i in (0, 1) and .036 < x and 0 < z < .11: return DEEP, 1
    return (PALE if n[1] > .3 or i in (4, 5) and z > .07 else SKIN), 1


grey = lambda c, n, i: (WHITE if n[1] > .5 or math.sin(c[0] * 80 + c[1] * 9) > .72 else HAIR * (.8 if n[1] < -.3 else 1), 0)
b.face(face, lambda c, n, i: (DEEP if n[1] < -.4 or c[2] < .05 else SKIN, 1), MOUTH, stern, nose=lambda x, y, z: (x * 1.08, y - .003 * (y < 1.66), z + .005 * (1.66 < y < 1.68)), ears=0)
b.eyes(EYE, PIT, size=.90, z=.1075, iris=color(84, 58, 44))
b.hair('Hair', [[(0, 1.768, .114), (.023, 1.777, .098), (.050, 1.771, .070), (.068, 1.744, .056)], [(0, 1.798, .076), (.030, 1.798, .066), (.058, 1.779, .040), (.076, 1.716, .032)], [(0, 1.809, .008), (.036, 1.804, .002), (.065, 1.774, -.006), (.084, 1.690, .000)], [(0, 1.796, -.062), (.038, 1.790, -.060), (.068, 1.752, -.050), (.090, 1.650, -.030)],
                [(0, 1.735, -.110), (.042, 1.728, -.105), (.072, 1.690, -.085), (.092, 1.590, -.036)], [(0, 1.650, -.124), (.046, 1.645, -.118), (.076, 1.610, -.098), (.092, 1.530, -.044)], [(0, 1.565, -.132), (.048, 1.560, -.126), (.078, 1.535, -.106), (.088, 1.490, -.064)], [(0, 1.490, -.142), (.036, 1.488, -.138), (.058, 1.480, -.124), (.064, 1.472, -.106)]],
       grey, [{'Head': 1}] * 5 + [{'Head': .85, 'Neck': .15}, {'Head': .5, 'Neck': .5}, {'Head': .2, 'Neck': .5, 'Chest': .3}])
b.hair('Beard', [[(0, 1.590, .139), (.022, 1.590, .134), (.041, 1.596, .108), (.052, 1.612, .070), (.058, 1.634, .034)], [(0, 1.560, .146), (.023, 1.562, .138), (.040, 1.566, .106), (.048, 1.574, .066), (.050, 1.590, .034)], [(0, 1.518, .142), (.018, 1.520, .133), (.030, 1.528, .106), (.034, 1.538, .072), (.033, 1.550, .046)], [(0, 1.474, .126), (.007, 1.478, .120), (.011, 1.484, .106), (.011, 1.490, .092), (.008, 1.496, .084)]], grey, {'Jaw': 1})
for s, sg in cloak.SIDES:
    b.strand('Moustache', [(sg * x, y, z) for x, y, z in ((.002, 1.627, .144), (.020, 1.623, .140), (.036, 1.606, .124), (.045, 1.570, .114))], [.007, .009, .008, .003], .008, grey, {'Head': 1}, flat=(0, 1, .2))
    b.strand('Brows', [(sg * x, y, z) for x, y, z in ((.010, 1.697, .138), (.032, 1.703, .134), (.058, 1.702, .106))], [.006, .007, .003], .008, grey, {'Head': 1}, flat=(0, 1, 0))

# --- limbs
for s, sg in cloak.SIDES:
    b.limb('Sleeves', s, 1, [(-1, (-.050, .004, -.004), (.074, .070)), (.02, (.004, .010, 0), (.079, .072)), (.30, (.006, 0, 0), (.069, .062)), (.70, (.002, 0, .002), (.058, .054)), (1.0, (0, 0, -.006), (.057, .052)), (1.30, (.002, 0, 0), (.052, .047)), (1.55, (0, 0, 0), (.044, .042))], tunic, rough=.0026)
    b.limb('Bracers', s, 1, [(1.20, (.002, 0, 0), (.060, .056)), (1.32, (.002, 0, 0), (.058, .054)), (1.62, (0, 0, 0), (.047, .044)), (1.86, (0, 0, 0), (.040, .040))], lambda c, n, i: (STRAP if i == 0 or n[1] > .4 else LEATHER, 0), rough=.0014, caps=(-.010, -.010))
    b.limb('Wrists', s, 1, [(1.70, (0, 0, 0), (.029, .030)), (1.93, (0, 0, 0), (.028, .031)), (2, (0, -.014, 0), (.025, .034))], lambda c, n, i: (SKIN, 1), rough=.001)
    b.hand(s, skin, NAIL, size=1.17, curl=1.55, long=1.0, claw=.008, thick=1.16)
    b.limb('Hose', s, 0, [(-1, (-.018, .020, -.006), (.094, .088)), (.10, (-.006, 0, 0), (.098, .088)), (.50, (.004, 0, .004), (.082, .074)), (.86, (0, 0, .002), (.066, .061)), (1.06, (0, 0, .004), (.063, .058)), (1.30, (.002, 0, -.006), (.056, .052))], lambda c, n, i: (SHADE * 1.15, 0), rough=.003, caps=(0, -.010))
    b.boot(s, lambda c, n, i: (LEATHER * (1.3 if n[1] > .5 else .8 if n[2] < -.5 else 1), 0), lambda c, n, i: (SOLE, 0), top=1.12, wide=1.04, cuff=1.16)

# --- the cloak: from the shoulders to the ankles, dull red inside, a worn pelt over it
cape = lambda c, n, i: (((FOLDED if wave(c, 30, 7) > .7 else LINING) if i > 1 and not cloak.outer(c, n, (0, .60)) else FADED if i == 11 or n[1] > .5 or wave(c, 31, 6, .5) > 1.2 else CAPE), 0)
cloak.cape(m, 'Cloak', J, [(1.618, .150, .050, -.110), (1.606, .214, .034, -.140), (1.560, .318, -.020, -.170), (1.400, .312, -.076, -.185), (1.240, .312, -.094, -.195), (1.090, .317, -.109, -.207), (.960, .324, -.118, -.217), (.830, .332, -.127, -.228), (.700, .342, -.133, -.240), (.560, .353, -.140, -.252), (.400, .366, -.145, -.264), (.250, .377, -.150, -.275), (0, .386, -.154, -.284)], np.array([.150, .115, .135, .105, .125, .110, .130, .108, .140, .112, .155]), cape, folds=.016, thick=.010, bend=(.10, .24), train=(np.array([.36, .48, .60, .72, .66, .75, .69, .74, .62, .50, .37]), .42))
t_ = np.linspace(.50, 2 * math.pi - .50, 13); lift = lambda t: max(0, -math.cos(t))
m.shell('Pelt', upright.rod([np.array([.190 * math.sin(t), 1.632 - .030 * abs(math.sin(t)) - .045 * max(0, math.cos(t)) + .004 * lift(t), -.034 + .128 * math.cos(t)]) for t in t_], [(.034, .056)] + [(.040 + .006 * (i % 2), .072 + .012 * (i % 2)) for i in range(11)] + [(.034, .056)], 6, up=(0, 1, 0)), {'Chest': 1}, lambda c, n, i: (TIP if n[1] > .72 and i % 2 or wave(c, 50, 60) > 1.3 else FUR * (.75 if n[1] < -.2 else 1), 0), rough=.009, caps=(.01, .01))
for s, sg in cloak.SIDES: m.shell('Clasps', [np.array([sg * .100, 1.560, z]) + np.array([[r * math.cos(a), r * math.sin(a), 0] for a in np.arange(6) * math.pi / 3]) for r, z in ((.028, .100), (.024, .134))], {'Chest': 1}, lambda c, n, i: (BRASS, 0), caps=(0, .004))
m.shell('Chain', upright.rod([np.array(q) for q in ((.100, 1.552, .120), (.050, 1.526, .146), (0, 1.516, .152), (-.050, 1.526, .146), (-.100, 1.552, .120))], [.0085] * 5, 4), {'Chest': 1}, lambda c, n, i: (BRASS * (.8 if i % 2 else 1), 0))

# --- how it moves: heavy, sure, never in haste
s = Style(R, low=.030, back=0, lean=(1, 0, 0), stoop=(5, 0, 0), look=(8, 0, 0), hands=((.20, -.86, .28), (.24, -.92, .16)), elbows=((.7, 0, -.9), (.6, 0, -1)), feet=((.05, .09), (.05, -.07)), knees=((.3, 0, 1), (.3, 0, 1)), more=dict(openL=(8,), openR=(8,)), slow=1.25, wind=.72, blow=.11, alert=.55, breath=.8, leap=.18,
          walk=Gait(stride=1.40, frames=33, lift=(.075, .075), heel=(38, 38), back=(50, 50), low=.066, bob=.012, sway=.040, twist=6, turn=6, tilt=2.5, lean=3, chest=4, look=0, swing=(.12, .12), rise=.05, narrow=.5),
          run=Gait(stride=2.45, frames=20, duty=(8 / 20, 8 / 20), lift=(.17, .17), heel=(46, 46), back=(74, 74), land=(-8, -8), low=.115, bob=-.020, sway=.03, twist=10, turn=9, tilt=3, lean=11, chest=18, look=-4, hands=(.24, -.62, .30), elbows=(.7, 0, -1), swing=(.24, .24), rise=.10, narrow=.4),
          cast=dict(hips=(0, -.07, 0), lean=(2, 0, 0), chest=(2, 0, 0), handL=(.24, .02, .74), handR=(.24, .02, .74), elbowL=(1, -.4, -.4), elbowR=(1, -.4, -.4), openL=(28,), openR=(28,), jaw=(0,)))
both = lambda hand, elbow, open_: {c + t: v for t in 'LR' for c, v in (('hand', hand), ('elbow', elbow), ('open', (open_,)))}


def bats(s, wind=.86, blow=.12):
    """Draws the cloak shut before the breast and bends over it; then it flies open as wide as the arms, and the bats come out."""
    h = round((wind + blow) * 30) / 30; w = h - blow; shut = dict(hips=(0, -.16, -.06), lean=(10, 0, 0), chest=(26, 0, 0), head=(22, 0, 0), **both((-.24, -.22, .46), (1, -.5, 0), 0)); wide = dict(hips=(0, -.07, .12), lean=(0, 0, 0), chest=(-18, 0, 0), head=(-12, 0, 0), jaw=(16,), **both((.86, .26, .20), (.6, -.8, -.4), 34))
    return act(s, [(.28, dict(hips=(0, -.03, 0), chest=(0, 0, 0), **both((.52, -.42, .40), (1, -.2, -.5), 20))), (w - .16, shut), (w, shut | dict(chest=(30, 0, 0))), (h, wide), (h + .60, wide | dict(chest=(-20, 0, 0))), (h + .95, dict(chest=(2, 0, 0), **both((.50, -.45, .30), (1, 0, -.6), 12))), (h + 1.45, {})],
               [('L', w - .02, h, .03, .22, .07), ('L', h + .78, h + 1.10, 0, 0, .05)], hits=[h], by='Bats', shake=[('handL', (0, .03, .02), 5, h, h + .7), ('handR', (0, .03, .02), 5, h, h + .7)])


def call(s, low=.55, up=35 / 30, hold=1.8):
    """Bends with both hands low over the ground, palms up, and draws them up as if they weighed much; there they stay."""
    top = dict(hips=(0, -.02, -.02), lean=(-3, 0, 0), chest=(-14, 0, 0), head=(-6, 0, 0), jaw=(8,), **both((.40, .22, .58), (1, -.7, -.1), 40)); e = up + hold
    return act(s, [(low, dict(hips=(0, -.26, -.06), lean=(18, 0, 0), chest=(38, 0, 0), head=(14, 0, 0), **both((.26, -.86, .34), (1, .1, -.4), 34))), (low + .12, dict(hips=(0, -.27, -.06), chest=(39, 0, 0))), (up, top), (e, top), (e + .32, dict(chest=(4, 0, 0), **both((.32, -.45, .46), (1, -.2, -.5), 10))), (e + .85, {})],
               hold=[up, e], waves=[('handL', (.02, .03, .01), 3, 0), ('handR', (.02, .03, .01), 3, .35), ('chest', (1.5, 0, 0), 1, 0), ('head', (0, 5, 0), 1, 0)])


gaze = two.reach(s, wind=.76, blow=.14, hold=1.8, by='Cast.R', hands='R', high=.06, far=.92, out=-.08, jaw=0, step=.22, openR=(36,), chest=(4, 20, 0), head=(2, 4, 0), handL=(.30, -.80, -.10))
table = two.clips(s, two.claw(s, high=.0)) | {'Drink': cloak.drink(s, wind=.80), 'Bats': bats(s), 'Mist': cloak.mist(s, 18 / 30, 28 / 30), 'CallDead': call(s), 'Gaze': gaze}
WRAP = {'Cloak': (-6, 0, 9), 'Hem': (-5, 0, -8), 'Cloak.': (5, 0, 0), 'Hem.': (-14, 0, 0)}; SHUT = {'Cloak': (-10, -20, 4), 'Hem': (-4, 0, 0)}; WIDE = {'Cloak': (6, 0, 72), 'Hem': (0, 0, 0), 'Hem.': (0, 0, 0)}
LIFT = {'Cloak': (13, 0, 0), 'Cloak.': (13, 0, 0)}; NONE = {'Cloak': (0, 0, 0), 'Cloak.': (0, 0, 0)}
also = cloak.sweep({'Rising': [(.30, NONE), (.60, LIFT), (1.05, LIFT), (1.45, NONE)], 'Falling': [(.75, NONE), (1.0, LIFT), (1.15, LIFT), (1.45, NONE)],
                    'Mist': [(.24, {'Cloak': (4, 0, 30), 'Hem': (0, 0, 6)}), (18 / 30, WRAP), (28 / 30, WRAP), (1.24, {'Cloak': (4, 0, 22), 'Hem': (0, 0, 4)})],
                    'Bats': [(.28, {'Cloak': (2, 0, 14), 'Hem': (0, 0, 2)}), (.70, SHUT), (.87, SHUT), (1.02, WIDE), (1.58, WIDE)],
                    'CallDead': [(.55, {'Cloak': (0, 0, 8), 'Hem': (0, 0, 0)}), (35 / 30, {'Cloak': (2, 0, 24), 'Hem': (0, 0, 4)}), (35 / 30 + 1.8, {'Cloak': (2, 0, 24), 'Hem': (0, 0, 4)})]})
pads = [('Hips', (x, .84, -.005), (x, 1.22 - abs(x) * .6, -.005), .205 - abs(x) * .2) for x in (0, .12, -.12)] + [(a + t, tuple(at[a + t]), tuple(at[z + t]), r) for t, _ in cloak.SIDES for a, z, r in (('Thigh', 'Shin', .200), ('Shin', 'Foot', .125))] + [('Foot' + t, tuple(at['Foot' + t]), tuple(R.heel[t[1]] + [0, .03, 0]), .10) for t, _ in cloak.SIDES]
table = cloak.drape(s, table, J, LOW, m, pads=pads, also=also, spread=(.05, .14), drop=.62, wind=(2.4, 4.2), wave=(1.4, 5.), drag=6.5, kink=38.)
palm = lambda t: ('Hand.' + t, at['Hand.' + t] + R.palm[t])
two.build(HERE, 'dracula', m, s, table, {'Cast.L': palm('L'), 'Cast.R': palm('R'), 'Mouth': ('Head', b.h(0, 1.600, .134)), 'Back': ('Chest', b.p(0, 1.36, -.190)), 'HeadTop': ('Head', b.h(0, 1.86, .02)), 'Bats': ('Chest', b.p(0, 1.26, .30))},
          dict(height=1.95, shoulder=1.56, radius=.36, mass=90), bare=('Cloak',), held=('Cloak',))
