"""Vampire: gaunt and pale, in worn clothes of an old cut and a short cloak. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py"""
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

SKIN, PALE, DEEP, HOLLOW = color(186, 168, 144), color(204, 187, 162), color(142, 122, 104), color(112, 90, 84)
COAT, WORN, SHADE = color(98, 74, 72), color(122, 95, 86), color(70, 52, 52)
VEST, RUST, LINEN, SOILED = color(128, 78, 58), color(108, 62, 48), color(188, 174, 146), color(154, 138, 110)
CAPE, FADED, LINING = color(84, 78, 78), color(108, 100, 94), color(80, 72, 70)
WOOL, BOOT, SOLE, HORN = color(112, 98, 80), color(82, 60, 46), color(48, 38, 32), color(140, 122, 92)
HAIR, GREY, NAIL, EYE, PIT, MOUTH = color(58, 48, 44), color(98, 90, 84), color(120, 106, 84), color(184, 172, 146), color(44, 32, 30), color(92, 42, 38)

k = 1.765 / 1.75
J = cloak.hinge(two.fingers(two.toes(upright.joints(tall=1.765, legs=1.02, arms=1.03), .105 * k, .022 * k), (.027, -.062)), k)
J = cloak.columns(J, wide=.185, top=1.440, mid=1.060, back=-.090, deep=-.140); LOW = .70
R = Rig(J, tip=.181 * k, heel=.070 * k, palm=1.); at = R.at; m = Model(41); b = cloak.Body(m, R, k)
wave = lambda c, a, e, f=0.: math.sin(c[0] * a + f) + math.sin(c[1] * e + c[2] * a * .8)


def skin(c, n, i): return (DEEP if n[1] < -.6 or i == 5 and n[1] < .1 else PALE if n[1] > .35 or i == 4 else SKIN), 1


def coat(c, n, i=0): t = wave(c, 23, 17, 1.); return (SHADE if t < -1.25 else WORN if n[1] > .45 or t > 1.1 else COAT), 0


def linen(c, n, i=0): return (SOILED if n[1] < -.2 or wave(c, 60, 50) > .9 else LINEN), 0


# --- trunk: a long coat, open over a waistcoat
TRUNK = [((-.098, .860), (.082, .850), .130), ((-.104, .940), (.082, .930), .134), ((-.088, 1.050), (.078, 1.040), .116), ((-.102, 1.170), (.090, 1.155), .128), ((-.116, 1.300), (.106, 1.280), .150), ((-.108, 1.400), (.090, 1.385), .162), ((-.080, 1.462), (.058, 1.445), .128), ((-.054, 1.500), (.036, 1.485), .062)]
W = [{'Hips': 1}, {'Hips': 1}, {'Hips': .35, 'Spine': .65}, {'Spine': .6, 'Chest': .4}, {'Chest': 1}, {'Chest': 1}, {'Chest': 1}, {'Chest': .8, 'Neck': .2}]


def trunk(c, n, i):
    if c[2] > .03 and abs(c[0]) < .075: return (linen(c, n) if i > 4 else ((RUST if n[1] < -.1 or wave(c, 40, 30) > 1 else VEST), 0))
    return coat(c, n, i)


m.shell('Coat', [ring((z0 * k, y0 * k), (z1 * k, y1 * k), w * k) for (z0, y0), (z1, y1), w in TRUNK], W, trunk, rough=.003, caps=(.004, 0))
for s, sg in cloak.SIDES:  # edges of the coat, turned back
    path = [(.052, 1.468, .066), (.086, 1.395, .096), (.076, 1.290, .114), (.056, 1.160, .104), (.050, 1.040, .092), (.054, .930, .098)]
    m.shell('Edges', upright.rod([b.p(sg * x, y, z) for x, y, z in path], [(.016, .008), (.030, .009), (.028, .009), (.018, .008), (.014, .008), (.014, .008)], 4, up=(1, 0, 0)), [{'Chest': 1}, {'Chest': 1}, {'Chest': 1}, {'Spine': .6, 'Chest': .4}, {'Hips': .35, 'Spine': .65}, {'Hips': 1}], lambda c, n, i: (WORN if n[2] > .2 and i < 3 else COAT, 0), rough=.001)
for y, z in ((1.225, .104), (1.150, .096), (1.075, .088), (1.000, .088)):
    c = b.p(0, y, z); m.shell('Buttons', [c + np.array([[0, r, d], [r, 0, d], [0, -r, d], [-r, 0, d]]) for r, d in ((.011, -.004), (.010, .010))], {'Chest': 1} if y > 1.2 else {'Spine': .6, 'Chest': .4} if y > 1.1 else {'Hips': .35, 'Spine': .65} if y > 1.03 else {'Hips': 1}, lambda c, n, i: (HORN, 0), caps=(0, .001))
b.skirt('Skirts of the coat', [(.138, .970, .106, -.004, -.008), (.162, .840, .128, 0, -.006)], np.array([.585, .575, .565, .570, .560, .575, .570, .560, .575, .565, .580, .590]), coat, follow=(0, .40, .80), last=(.200, .165, -.004), open_=15, rough=.004)

# --- neck and head: long, hollow, the hair combed back from a high brow
m.shell('Neck', upright.rod([b.p(0, 1.450, -.018), b.p(0, 1.520, -.004), b.h(0, 1.580, .008), b.h(0, 1.640, .012)], [(.056 * k, .054 * k), (.046 * k, .043 * k), (.046 * k, .043 * k), (.052 * k, .046 * k)], 6), [{'Chest': .7, 'Neck': .3}, {'Neck': 1}, {'Head': 1}, {'Head': 1}], lambda c, n, i: (DEEP if n[2] < .1 else SKIN, 1), rough=.002)
m.shell('Neckcloth', upright.rod([b.p(x, y, z) for x, y, z in ((0, 1.494, -.060), (0, 1.520, -.012), (0, 1.538, .002))], [(.016, .050), (.064, .061), (.056, .053)], 7)[1:] , {'Chest': .5, 'Neck': .5}, linen, rough=.002)
m.shell('Fall', upright.rod([b.p(0, 1.508, .052), b.p(.004, 1.462, .076), b.p(-.004, 1.400, .104), b.p(.002, 1.345, .118)], [(.018, .010), (.027, .010), (.034, .009), (.042, .006)], 4, up=(1, 0, 0)), [{'Chest': .6, 'Neck': .4}] + [{'Chest': 1}] * 3, linen, rough=.002)


def gaunt(x, y, z):
    s = abs(x)
    if y < 1.640 and z > .02 and s > .03: x *= .86; z -= .004
    if 1.64 < y < 1.66 and s > .05: x *= 1.03
    if 1.70 < y < 1.75 and s > .05: x *= .96
    return x, y, z


def face(c, n, i):
    y = (c[1] - at['Head'][1]) / k + 1.54; z = (c[2] - at['Head'][2]) / k + .016; x = abs(c[0]) / k
    if z > .06 and i == 3 and .012 < x < .052: return PIT * 1.6, 0
    if z > .06 and i == 2 and .012 < x < .052: return HOLLOW, 1
    if i in (0, 1) and .036 < x and 0 < z < .11: return DEEP, 1
    return (PALE if n[1] > .3 or i in (4, 5) and z > .07 else SKIN), 1


b.face(face, lambda c, n, i: (DEEP if n[1] < -.4 or c[2] < .05 else SKIN, 1), MOUTH, gaunt, nose=lambda x, y, z: (x * .88, y - .003 * (y < 1.66), z + .005 * (1.66 < y < 1.68)), chin=lambda x, y, z: (x * .90, y - .008 * (y < 1.59), z + .004 * (z > .09)))
b.eyes(EYE, PIT, size=.90, z=.1075, iris=color(96, 60, 44))
b.hair('Hair', [[(0, 1.757, .123), (.023, 1.777, .098), (.048, 1.771, .070), (.065, 1.746, .052)], [(0, 1.796, .076), (.029, 1.796, .066), (.055, 1.777, .040), (.070, 1.722, .028)], [(0, 1.806, .008), (.034, 1.801, .002), (.061, 1.772, -.006), (.077, 1.700, -.004)], [(0, 1.793, -.062), (.036, 1.787, -.060), (.064, 1.750, -.050), (.079, 1.668, -.036)],
                [(0, 1.735, -.106), (.038, 1.728, -.101), (.064, 1.690, -.083), (.076, 1.620, -.050)], [(0, 1.655, -.118), (.038, 1.650, -.112), (.062, 1.620, -.094), (.071, 1.565, -.058)], [(0, 1.575, -.114), (.036, 1.570, -.108), (.058, 1.550, -.092), (.063, 1.520, -.064)], [(0, 1.512, -.112), (.026, 1.508, -.106), (.041, 1.505, -.096), (.045, 1.500, -.082)]],
       lambda c, n, i: (GREY if abs(abs(c[0]) - .058) < .012 and i < 4 else HAIR * (1.35 if n[1] > .5 or math.sin(c[0] * 90) > .7 else 1), 0), [{'Head': 1}] * 6 + [{'Head': .7, 'Neck': .3}, {'Head': .4, 'Neck': .6}])

# --- limbs
for s, sg in cloak.SIDES:
    b.limb('Sleeves', s, 1, [(-1, (-.046, .004, -.004), (.060, .056)), (.02, (.004, .010, 0), (.063, .058)), (.30, (.006, 0, 0), (.053, .048)), (.70, (.002, 0, .002), (.045, .041)), (1.0, (0, 0, -.006), (.045, .041)), (1.30, (.002, 0, 0), (.042, .038)), (1.66, (0, 0, 0), (.037, .036))], coat, rough=.0026)
    b.limb('Cuffs', s, 1, [(1.44, (0, 0, 0), (.046, .044)), (1.50, (0, 0, 0), (.054, .051)), (1.76, (0, 0, 0), (.059, .056))], lambda c, n, i: (WORN if i else COAT, 0), rough=.002, caps=(.002, -.012))
    b.limb('Linen', s, 1, [(1.60, (0, 0, 0), (.032, .032)), (1.84, (0, 0, 0), (.040, .040)), (1.93, (0, 0, 0), (.036, .038))], linen, rough=.004, caps=(0, -.010))
    b.limb('Wrists', s, 1, [(1.70, (0, 0, 0), (.022, .023)), (1.93, (0, 0, 0), (.021, .024)), (2, (0, -.014, 0), (.019, .026))], lambda c, n, i: (SKIN, 1), rough=.001)
    b.hand(s, skin, NAIL, size=1.06, curl=1.7, long=1.16, claw=.012, thick=.90)
    b.limb('Breeches', s, 0, [(-1, (-.018, .020, -.006), (.082, .076)), (.10, (-.006, 0, 0), (.086, .078)), (.50, (.004, 0, .004), (.070, .062)), (.86, (0, 0, .002), (.056, .051)), (1.06, (0, 0, .004), (.054, .050)), (1.30, (.002, 0, -.006), (.048, .044))], lambda c, n, i: (WOOL * (1.18 if n[2] > .5 and i > 2 else .82 if wave(c, 40, 30) > .9 else 1), 0), rough=.003, caps=(0, -.010))
    b.boot(s, lambda c, n, i: (BOOT * (1.35 if n[1] > .5 else .8 if n[2] < -.5 else 1), 0), lambda c, n, i: (SOLE, 0), top=1.18, wide=.90)

# --- the cloak: over the shoulders, then behind the arms
cape = lambda c, n, i: ((LINING if not cloak.outer(c, n) else FADED if i == 5 or n[1] > .5 or wave(c, 31, 9, .5) > 1.1 else CAPE), 0)
cloak.cape(m, 'Cloak', J, [(1.532, .078, .030, -.082), (1.498, .172, .036, -.112), (1.435, .247, -.030, -.140), (1.270, .238, -.088, -.156), (1.080, .242, -.104, -.176), (.880, .258, -.112, -.196), (0, .276, -.116, -.212)], np.array([.725, .690, .710, .680, .700, .685, .705, .680, .715, .690, .730]), cape)
m.shell('Collar', upright.rod([b.p(.078 * math.sin(t), 1.520 - .030 * max(0, math.cos(t)), -.016 + .072 * math.cos(t)) for t in np.linspace(.62, 2 * math.pi - .62, 9)], [(.020, .012)] * 9, 4, up=(0, 1, 0)), {'Chest': 1}, lambda c, n, i: (FADED if n[1] > .2 else CAPE, 0), rough=.002)
m.shell('Cord', upright.rod([b.p(.056, 1.494, .044), b.p(0, 1.472, .078), b.p(-.056, 1.494, .044)], [.007] * 3, 4), {'Chest': 1}, lambda c, n, i: (HORN, 0))

# --- how it moves: upright and too still, then very fast
s = Style(R, low=.022, back=0, lean=(0, 0, 0), stoop=(1, 0, 0), look=(7, 0, 0), hands=((.02, -.60, .44), (.12, -.955, .06)), elbows=((.9, -.1, -.8), (.4, 0, -1)), feet=((.00, .05), (.00, -.04)), knees=((.25, 0, 1), (.25, 0, 1)), more=dict(openL=(4,), openR=(8,)), slow=1., wind=.42, blow=.08, alert=.45, breath=.25, leap=.30,
          walk=Gait(stride=1.42, frames=29, lift=(.055, .055), heel=(40, 40), back=(50, 50), low=.058, bob=.008, sway=.022, twist=6, turn=3, tilt=1.5, lean=2, chest=1, look=0, swing=(.03, .10), rise=.02, narrow=.35),
          run=Gait(stride=2.70, frames=17, duty=(7 / 18, 7 / 18), lift=(.22, .22), heel=(50, 50), back=(82, 82), land=(-8, -8), low=.115, bob=-.022, sway=.02, twist=10, turn=5, tilt=2, lean=16, chest=26, look=-6, hands=((.30, -.70, -.42), (.30, -.70, -.42)), elbows=((.8, .3, -1), (.8, .3, -1)), swing=(.07, .07), rise=.04, narrow=.3, over=dict(openL=(26,), openR=(26,))),
          cast=dict(hips=(0, -.06, 0), lean=(0, 0, 0), chest=(-3, 0, 0), head=(4, 0, 0), handL=(.30, -.10, .72), handR=(.30, -.10, .72), elbowL=(1, -.5, -.4), elbowR=(1, -.5, -.4), openL=(34,), openR=(34,), jaw=(0,)))


def to_bat(s, rise=1.2):
    """Crouches, throws the arms up like wings, and is small and drawn together at the height of the bat."""
    u = rise / R.leg; far = dict(handL=(.80, .46, .02), handR=(.80, .46, .02), elbowL=(1, .2, -.5), elbowR=(1, .2, -.5), openL=(36,), openR=(36,))
    end = dict(hips=(0, u - .02, 0), lean=(50, 0, 0), chest=(78, 0, 0), head=(56, 0, 0), handL=(-.30, -.32, .34), handR=(-.30, -.40, .30), elbowL=(1, -.6, .3), elbowR=(1, -.6, .3), footL=(0, u + .62, .06), footR=(0, u + .62, .12), toeL=(50, 0), toeR=(50, 0), kneeL=(.05, .3, 1), kneeR=(.05, .3, 1), openL=(0,), openR=(0,))
    return two.aloft(act(s, [(.26, dict(hips=(0, -.36, -.10), lean=(20, 0, 0), chest=(36, 0, 0), head=(6, 0, 0), handL=(.50, -.60, -.44), handR=(.50, -.60, -.44), elbowL=(1, .3, -.8), elbowR=(1, .3, -.8), toeL=(12, 0), toeR=(16, 0))),
                             (.40, dict(hips=(0, .02, .04), lean=(4, 0, 0), chest=(-4, 0, 0), head=(-10, 0, 0), footL=(0, 0, 0), footR=(0, 0, 0), toeL=(48, 0), toeR=(48, 0), **far)),
                             (.58, dict(hips=(0, u * .72, .02), lean=(10, 0, 0), chest=(4, 0, 0), head=(0, 0, 0), footL=(0, u * .72 + .10, -.12), footR=(0, u * .72 + .16, -.04), **far)), (.84, end), (.90, end)], rise=rise), s)


table = two.clips(s, two.claw(s, high=.02)) | {'Drink': cloak.drink(s), 'Mist': cloak.mist(s), 'ToBat': to_bat(s)}
WRAP = {'Cloak': (-30, 0, 26), 'Hem': (-40, 0, -14), 'Cloak.': (6, 0, 0), 'Hem.': (-26, 0, 0)}
also = cloak.sweep({'Mist': [(.20, {'Cloak': (4, 0, 34), 'Hem': (0, 0, 10)}), (16 / 30, WRAP), (26 / 30, WRAP), (1.14, {'Cloak': (4, 0, 26), 'Hem': (0, 0, 8)})],
                    'ToBat': [(.26, {'Cloak': (6, 0, 14), 'Hem': (0, 0, 0)}), (.44, {'Cloak': (6, 0, 62), 'Hem': (0, 0, 16)}), (.60, {'Cloak': (6, 0, 66), 'Hem': (0, 0, 14)}), (.84, WRAP), (.90, WRAP)]})
pads = [('Hips', (0, .82, -.005), (0, 1.12, -.005), .172)] + [('Thigh' + s_, tuple(at['Thigh' + s_]), tuple(at['Shin' + s_]), .150) for s_, _ in cloak.SIDES] + [('Shin' + s_, tuple(at['Shin' + s_]), tuple(at['Foot' + s_]), .085) for s_, _ in cloak.SIDES]
palm = lambda t: ('Hand.' + t, at['Hand.' + t] + R.palm[t])
two.build(HERE, 'vampire', m, s, table, {'Cast.L': palm('L'), 'Cast.R': palm('R'), 'Mouth': ('Head', b.h(0, 1.600, .134)), 'Back': ('Chest', b.p(0, 1.36, -.150)), 'HeadTop': ('Head', b.h(0, 1.86, .02))},
          dict(height=1.80, shoulder=1.44, radius=.30, mass=70), bare=('Cloak',), held=('Cloak',), hangs=cloak.hang(R, J, LOW, stiff=75, drag=11, wind=.5, most=38, pads=pads), also=also)
