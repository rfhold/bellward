"""Troll: a back like a ledge of rock, arms down to the ground, a tree for a club. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py"""
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import heavy
import two
import upright
from heavy import Rig, rock
from shape import Model, color, mix, ring
from two import AXIS, Gait, Style, act
from upright import rod, sheet

STONE, PALE, DEEP, WARM = color(136, 141, 138), color(163, 169, 166), color(92, 97, 97), color(139, 131, 115)
ICE, FROST, MOSS, LICHEN = color(168, 189, 196), color(204, 214, 216), color(98, 107, 55), color(134, 134, 78)
FUR, RUB, ROPE = color(82, 69, 55), color(103, 87, 68), color(134, 116, 82)
WOOD, BARK, CUT = color(116, 101, 82), color(82, 71, 60), color(164, 142, 106)
NAIL, TUSK, EYE, PIT = color(70, 72, 70), color(178, 168, 138), color(186, 196, 176), color(36, 36, 36)

Q = 3.3; HQ = 4.1; HALF = .44                                        # size of hands and feet; from a palm to the middle of the block of ice
J = upright.joints(tall=4.05, legs=.74, arms=1.72, wide=1.90, head=.86); H, S = J['Hips'][1][1], J['UpperArm.L'][1][1]; D = S - H
for n, x in (('Neck', (0, S + .00, .12)), ('Head', (0, S + .03, .42)), ('Jaw', (0, S - .01, .52))): J[n] = J[n][0], np.array(x)   # the head hangs ahead of the breast
J = heavy.between_palms(two.fingers(two.toes(J, .088 * Q, .018 * Q), (.022 * HQ, -.046 * HQ)))
R = Rig(J, tip=.156 * Q, heel=.047 * Q, palm=1.43, flat=.10); at = R.at; also = heavy.follow(R, HALF, (2.02, .20)); R.lips = np.array([0, -.10, .42])
m = Model(77); r = m.rng; o = at['Head']


def hide(c, n, i):
    t = math.sin(c[0] * 7 + c[1] * 5 + 1.1) + math.sin(c[1] * 9 - c[2] * 8)
    return (DEEP if n[1] < -.62 else PALE if n[1] > .55 or t > 1.35 else WARM if t < -1.35 else DEEP * 1.25 if -.12 < t < .10 else STONE), 1


def crag(up=lambda n: n[1] * .77 - n[2] * .64, moss=0.):
    """Stone that carries frost and moss on what lies uppermost while it stands."""
    def paint(c, n, i):
        t = math.sin(c[0] * 5.3 + 1) + math.sin(c[1] * 6.1 + c[2] * 4.3)
        if up(n) > .80: return (MOSS if t + moss > .55 else LICHEN if t + moss > .20 else FROST if t < -.45 else PALE), 0
        return (DEEP if up(n) < -.1 else ICE if up(n) > .45 and t < -.2 else STONE * 1.06 if t > 0 else STONE * .90), 0
    return paint


# --- trunk: narrow hips under a breast like a barrel
OUT = ((0, 0), (.05, .40), (.18, .78), (.38, .98), (.60, 1), (.82, .78), (.95, .40), (1, 0))
y = lambda f: H + f * D
TRUNK = [((-.29, H - .16), (.27, H - .20), .40), ((-.36, H + .04), (.36, H - .02), .50), ((-.38, y(.24)), (.46, y(.18)), .535), ((-.41, y(.45)), (.50, y(.37)), .60), ((-.45, y(.66)), (.47, y(.58)), .66), ((-.55, y(.86)), (.42, y(.78)), .77), ((-.55, S + .10), (.31, S - .08), .75), ((-.36, S + .27), (.17, S + .10), .48)]
m.shell('Trunk', [ring(*q, OUT) for q in TRUNK], [{'Hips': 1}, {'Hips': .9, 'Spine': .1}, {'Hips': .4, 'Spine': .6}, {'Spine': .8, 'Chest': .2}, {'Spine': .3, 'Chest': .7}, {'Chest': 1}, {'Chest': 1}, {'Chest': 1}], hide, rough=.016, caps=(.01, .03))
m.shell('Neck', rod([(0, S - .06, -.06), (0, S + .02, .12), (0, S + .05, .30), (0, S + .08, .46)], [(.34, .42), (.29, .35), (.23, .27), (.15, .18)], 8), [{'Chest': 1}, {'Chest': .5, 'Neck': .5}, {'Neck': .5, 'Head': .5}, {'Head': 1}], hide, rough=.010)

# --- the ledge: slabs that lie over each other from the shoulders down the back
C = {'Chest': 1}; X = (1, 0, 0)
rock(m, 'Ledge', (.03, S + .22, -.40), (.05, .74, -.67), X, .84, .36, .19, C, crag(), n=8, rough=.16, tip=.84)
for x, dy, w, name in ((.52, .00, .40, 'Slabs'), (-.50, -.03, .42, 'Slabs')): rock(m, name, (x, S - .06 + dy, -.56), (.34 * np.sign(x), .42, -.84), X, w * 1.12, .36, .17, C, crag(moss=.35 * np.sign(x)), n=7, rough=.17, tip=.83)
rock(m, 'Shelf', (-.04, S - .42, -.55), (0, .22, -.97), X, .62, .27, .16, C, crag(moss=.3), n=7, rough=.18, tip=.84)
for x, q in ((.40, 1.), (-.44, 1.15)): rock(m, 'Ribs', (x, S - .72, -.42), (.45 * np.sign(x), .16, -.86), X, .34 * q, .19, .085, C, crag(), n=6, rough=.18, tip=.86)
for x, dy, z, w, h, o_ in ((-.74, .22, -.30, .15, .11, (-.3, .9, -.3)), (.16, .42, -.40, .17, .12, (.1, .8, -.6)), (.70, .28, -.40, .13, .10, (.3, .9, -.3)), (-.12, .06, -.71, .15, .09, (0, .4, -.9)), (.62, -.36, -.50, .14, .12, (.5, .3, -.8)), (-.70, -.40, -.46, .13, .10, (-.6, .3, -.7))):   # loose stones
    rock(m, 'Rubble', (x, S + dy, z), o_, X, w, h, .10, C, crag(moss=-.2), n=5, rough=.20, tip=.74)
rock(m, 'Tail', (.05, S - .96, -.40), (0, .10, -1), X, .33, .15, .075, {'Chest': .5, 'Spine': .5}, crag(), n=6, rough=.18, tip=.86)
for x, dy, z, w, q in ((-.34, .385, -.34, .24, .11), (.40, .365, -.36, .20, .10), (.10, -.215, -.70, .20, .09)):   # cushions of moss
    rock(m, 'Moss', (x, S + dy, z), (.1 * np.sign(x), .74, -.67) if dy > 0 else (0, .4, -.9), X, w, q * 1.5, .055, C, lambda c, n, i: (LICHEN if n[1] > .85 or i == 2 else MOSS if n[1] - n[2] > .4 else MOSS * .75, 0), n=8, rough=.18)
for x, dy, z, w, h in ((-.33, -.26, .40, .30, .13), (.16, -.56, .44, .33, .12), (-.22, -.84, .44, .22, .09)): rock(m, 'Breast', (x, S + dy, z), (.35 * np.sign(x), .12, .93), X, w, h, .045, C, crag(lambda n: n[1] * .77 + n[2] * .2), n=6, rough=.18, tip=.86)

# --- head: low and broad, a brow like a lintel, a long nose
G = 1.62
HEAD = [[(0, -.075, .205), (.045, -.077, .200), (.090, -.078, .175), (.128, -.076, .120), (.140, -.070, .050), (.132, -.060, -.020), (.090, -.050, -.085), (0, -.045, -.105)],
        [(0, -.020, .208), (.040, -.020, .204), (.094, -.022, .184), (.142, -.026, .122), (.152, -.022, .050), (.144, -.012, -.025), (.098, -.004, -.100), (0, .000, -.122)],
        [(0, .018, .194), (.034, .014, .186), (.080, .008, .174), (.130, .014, .124), (.146, .020, .050), (.138, .026, -.026), (.096, .032, -.100), (0, .038, -.124)],
        [(0, .036, .184), (.032, .032, .160), (.074, .030, .144), (.120, .036, .114), (.138, .042, .050), (.132, .048, -.026), (.092, .054, -.098), (0, .060, -.120)],
        [(0, .050, .190), (.032, .052, .162), (.074, .054, .146), (.120, .058, .116), (.136, .064, .050), (.130, .070, -.026), (.090, .076, -.094), (0, .080, -.114)],
        [(0, .066, .222), (.036, .070, .228), (.086, .074, .216), (.132, .078, .154), (.140, .084, .054), (.128, .090, -.024), (.086, .096, -.084), (0, .100, -.102)],
        [(0, .112, .170), (.034, .112, .168), (.072, .112, .148), (.100, .112, .104), (.106, .116, .040), (.096, .120, -.022), (.066, .122, -.066), (0, .124, -.080)]]
full = lambda q: np.array(q + [(-x, y, z) for x, y, z in q[-2:0:-1]]) * G + o


def face(c, n, i):
    x, z = abs(c[0]) / G, (c[2] - o[2]) / G
    if z > .10 and i == 3 and .02 < x < .115: return DEEP * .42, 0
    if z > .10 and (i == 2 and .02 < x < .10 or i == 4 and x < .11): return DEEP * .8, 1
    return (PALE if n[1] > .55 or i == 1 and z > .08 and x > .06 else DEEP if n[1] < -.4 else STONE), 1


m.shell('Face', [full(q) for q in HEAD], {'Head': 1}, face, rough=.005, hold=(0, 3, 4), caps=(-.01, .008))
m.shell('Nose', [np.array([(x0, y1, z1), (x0 + w, y0, z0), (x0 + w * .8, y2, z2), (x0 - w * .8, y2, z2), (x0 - w, y0, z0)]) * G + o for x0, y1, z1, w, y0, z0, y2, z2 in ((0, .066, .212, .024, .052, .190, .036, .170), (.004, .026, .262, .032, .010, .222, -.004, .184), (.002, -.026, .296, .046, -.044, .246, -.056, .196), (.000, -.064, .288, .030, -.074, .250, -.072, .205))], {'Head': 1},
        lambda c, n, i: (DEEP * .85 if n[1] < -.4 else PALE if n[1] > .35 else STONE * [1.06, .98, .95], 1), rough=.003, caps=(0, .006))
for k in (1, -1):
    mid = o + np.array([k * .078, .0425, .1345]) * G; u = two.unit([k * .80, .04, -.42]); v = np.array([0, 1, 0.]); w = np.cross(u, v) * k
    m.shell('Eyes', [np.array([mid + (u * a * q + v * b * q + w * d) * G for a, b in ((-.018, -.001), (-.005, .0070), (.011, .0072), (.019, .002), (.008, -.0066), (-.008, -.0064))]) for q, d in ((1, -.006), (.92, .006), (.40, .0095))], {'Head': 1}, lambda c, n, i: (PIT if i > 1 or n[2] > .75 else EYE, 0), caps=(0, .0005))
    e = lambda x, y, z: o + np.array([k * x, y, z]) * G     # long ears that hang
    m.shell('Ears', [np.array([e(.128, .060, .010), e(.134, .034, .022), e(.130, -.004, .006), e(.122, .026, -.022)]), np.array([e(.190, .052, -.020), e(.196, .014, -.006), e(.184, -.034, -.020), e(.182, .010, -.042)]), np.array([e(.226, .012, -.052), e(.230, -.012, -.046), e(.222, -.036, -.050), e(.218, -.012, -.062)])], {'Head': 1}, lambda c, n, i: (DEEP if n[2] > .5 else STONE, 1), rough=.003)
rock(m, 'Lintel', o + np.array([.004, .098, .180]) * G, (0, .62, .76), X, .215, .060, .036, {'Head': 1}, crag(lambda n: n[1]), n=8, rough=.14, tip=.84)
JAW = [[(0, -.196, .176), (.056, -.190, .166), (.108, -.172, .122), (.130, -.146, .066), (.128, -.120, .008), (0, -.118, -.020)], [(0, -.140, .240), (.070, -.136, .222), (.126, -.124, .162), (.152, -.110, .090), (.150, -.098, .006), (0, -.094, -.034)], [(0, -.080, .232), (.060, -.080, .218), (.112, -.084, .168), (.138, -.086, .096), (.138, -.084, .010), (0, -.080, -.034)]]
m.shell('Jaw', [full(q) for q in JAW], {'Jaw': 1}, lambda c, n, i: (PIT * 1.4 if n[1] > .8 else DEEP if n[1] < -.4 else STONE if i else STONE * .92, 1), rough=.005)
for x, h in ((.078, .070), (-.084, .052)):
    m.shell('Teeth', [(np.array([(x - .018, -.100, .206), (x + .018, -.100, .202), (x, -.100, .176)])) * G + o, np.array([(x - .013, -.090 + h * .6, .216), (x + .013, -.090 + h * .6, .213), (x, -.090 + h * .6, .194)]) * G + o, np.array([(x * 1.03, -.090 + h, .210)]) * G + o], {'Jaw': 1}, lambda c, n, i: (TUSK * (.85 if i == 0 else 1), 0))
for x, y0, z, long, w in ((-.094, -.152, .156, .08, .020), (-.038, -.168, .192, .24, .026), (.020, -.170, .198, .13, .022), (.078, -.155, .170, .17, .022)):   # old ice in the beard
    p = np.array([x, y0, z]); m.shell('Beard', [np.array([p + [w * f * math.sin(t), -long * d, w * .8 * f * math.cos(t) - .02 * d] for t in np.arange(5) / 5 * 2 * math.pi]) * G + o for f, d in ((1.05, -.12), (1, .15), (.62, .62))] + [np.array([p + [.004, -long, -.03]]) * G + o], {'Jaw': 1}, lambda c, n, i: ((ICE if n[2] > .2 else ICE * .82) * [.94, .97, .95], 0), rough=.004)

# --- limbs
for s, k in (('.L', 1), ('.R', -1)):
    a, b, c = (at[q + s] for q in ('UpperArm', 'Forearm', 'Hand')); e = lambda p, x, y, z: p + np.array([k * x, y, z]); t = lambda p, q, f, x=0, z=0: p + (q - p) * f + np.array([k * x, 0, z])
    U, F, Ha = 'UpperArm' + s, 'Forearm' + s, 'Hand' + s
    m.shell('Arms', rod([e(a, -.40, .05, -.04), e(a, -.14, .06, -.02), e(a, .06, -.05, 0), t(a, b, .34, .02), t(a, b, .70, .005, .004), t(a, b, 1.0, 0, -.010), t(b, c, .24, .015), t(b, c, .55, .012), t(b, c, .90), e(c, 0, -.050, 0)],
        [(.24, .20), (.30, .25), (.29, .25), (.24, .21), (.185, .165), (.170, .155), (.225, .200), (.215, .190), (.135, .125), (.088, .105)], 8),
        [{'Chest': 1}, {'Chest': .75, U: .25}, {'Chest': .25, U: .75}, {U: 1}, mix(U, F, .15), mix(U, F, .5), mix(U, F, .95), {F: 1}, mix(F, Ha, .25), {Ha: 1}], hide, rough=.012)
    low = lambda n: n[1] * .9 + .45 * abs(n[0]) - n[2] * .2
    rock(m, 'Boulders', e(a, .13, .17, -.06), (k * .52, .80, -.28), (0, 0, 1), .34, .28, .17, {U: 1}, crag(low, .5 * k), n=7, rough=.17, tip=.82)
    rock(m, 'Boulders', t(b, c, .40, .20, -.03), (k * .95, .10, -.30), (0, 1, 0), .34, .15, .10, {F: 1}, crag(low), n=6, rough=.18, tip=.82)
    rock(m, 'Boulders', e(b, .06, .02, -.155), (k * .3, .1, -.95), (0, 1, 0), .13, .11, .08, {F: 1}, crag(low), n=6)
    heavy.hand(m, R, s, k, HQ, hide, NAIL, thick=.92)
    a, b, c = (at[q + s] for q in ('Thigh', 'Shin', 'Foot')); Th, Sh, Fo = 'Thigh' + s, 'Shin' + s, 'Foot' + s
    m.shell('Legs', rod([e(a, -.05, .08, -.01), e(a, -.01, -.14, 0), t(a, b, .52, .01, .010), t(a, b, .88, 0, .016), t(a, b, 1.06, 0, .018), t(b, c, .34, .006, -.018), t(b, c, .70, 0, -.010), t(b, c, .96), e(c, 0, -.060, .008)],
        [(.22, .20), (.290, .27), (.265, .24), (.215, .200), (.208, .192), (.235, .210), (.195, .175), (.168, .155), (.165, .142)], 8),
        [{'Hips': 1}, {'Hips': .4, Th: .6}, {Th: 1}, mix(Th, Sh, .25), mix(Th, Sh, .6), {Sh: 1}, {Sh: 1}, mix(Sh, Fo, .4), {Fo: 1}], hide, rough=.012)
    rock(m, 'Knees', t(b, c, .10, .02, .185), (k * .25, .15, .95), X, .13, .15, .06, {Sh: 1}, crag(lambda n: n[1]), n=6)
    heavy.foot(m, R, s, k, Q, hide, NAIL, wide=1.35)

# --- a torn hide round the hips, tied with rope
n = 14; a = np.arange(n) / n * 2 * math.pi; low = H + np.array([-.62, -.48, -.58, -.44, -.60, -.42, -.48, -.40, -.46, -.42, -.58, -.46, -.60, -.50])
rows = [[(x * math.sin(t), y0 - .04 * math.cos(t), (z if math.cos(t) > 0 else zb) * math.cos(t)) for t in a] for x, y0, z, zb in ((.530, H + .10, .415, .395), (.600, H - .16, .430, .420))]
rows.append([(.660 * math.sin(t), y0, (.455 if math.cos(t) > 0 else .430) * math.cos(t)) for t, y0 in zip(a, low)])
part = lambda t, q: {'Hips': 1 - q * abs(math.sin(t)) ** .5, 'Thigh.' + 'RL'[math.sin(t) > 0]: q * abs(math.sin(t)) ** .5} if abs(math.sin(t)) > .01 else {'Hips': 1.}
sheet(m, 'Hide', rows, [[{'Hips': 1.}] * n, [part(t, .40) for t in a], [part(t, .74) for t in a]], lambda c, n, i: (FUR * .7 if n[1] < -.6 else RUB if math.sin(c[0] * 15 + c[2] * 12) > .3 else FUR, 0), (.018, .016, .010), loop=True, rough=.014)
belt = [[(.555 * math.sin(t), y0 - .04 * math.cos(t), (.445 if math.cos(t) > 0 else .425) * math.cos(t)) for t in np.arange(12) / 12 * 2 * math.pi] for y0 in (H + .10, H + .02)]
sheet(m, 'Rope', belt, {'Hips': 1}, lambda c, n, i: (ROPE if (int(math.atan2(c[0], c[2]) * 2.2 + 9)) % 2 else ROPE * .78, 0), .020, loop=True)

# --- club: a young tree, torn out, with the stumps of its roots
p = at['Hand.R'] + R.palm['R']; ux = np.array([1., 0, 0]); up = np.cross(AXIS, ux); GAP = -.205; n = 8; a = np.arange(n) / n * 2 * math.pi
seg = [(-.62, .060, .0, .004), (-.54, .062, 0, 0), (.20, .054, 0, 0), (.46, .076, .010, .010), (.78, .098, .022, .020), (1.08, .122, .012, .034), (1.36, .138, -.012, .024), (1.60, .160, -.018, .010), (1.78, .192, .0, .0), (1.92, .182, .012, -.006), (2.02, .110, .010, .004)]
KNOT = {(4, 5): 1.5, (5, 2): 1.55, (7, 6): 1.35, (8, 0): 1.42, (8, 3): 1.5, (8, 5): 1.38, (9, 1): 1.35, (9, 6): 1.45}
m.shell('Club', [np.array([p + AXIS * z + ux * (math.sin(t) * (q := rad * (KNOT.get((i, j)) or (r.uniform(.90, 1.08) if i > 2 else 1))) + x) + up * (math.cos(t) * q + y0) for j, t in enumerate(a)]) for i, (z, rad, x, y0) in enumerate(seg)], {'Hand.R': 1},
        lambda c, n, i: (CUT if i == 0 or i > 9 else WOOD * 1.12 if i == 1 else ICE if i > 6 and n[2] < -.75 else BARK if math.sin(c[0] * 31 + c[1] * 23 + c[2] * 17) > .1 else WOOD, 0), rough=.002)
for z, t, long in ((.92, 2.2, .24), (1.30, 5.2, .20), (1.16, .6, .13)):   # stumps of branches
    d = ux * math.sin(t) + up * math.cos(t); q = p + AXIS * z + up * .025; m.shell('Stumps', rod([q + d * .04, q + d * .15, q + d * (.12 + long * .6) + AXIS * long * .45], [.046, .036, .024], 5), {'Hand.R': 1}, lambda c, n, i: (CUT if i > 1 else BARK, 0), rough=.002)

R.guard(m, .27, ('Club', 'Stumps'))

# --- how it moves
TRAIL = (.66, .03, -.74)                                   # the club drags behind
s = Style(R, low=.17, back=.10, lean=(12, 0, 0), stoop=(43, 0, 0), look=(8, 0, 0), hands=((.17, -.95, .20), (.20, -.92, .10)), elbows=((.9, .05, -.6), (1, .05, -.6)), feet=((.12, .10), (.12, -.10)), toe=(8, 10), knees=((.45, 0, 1), (.45, 0, 1)),
          more=dict(aimR=(*TRAIL, 1), openL=(14,)), slow=1.85, wind=.84, blow=.12, alert=.50, breath=1.5, leap=.13,
          walk=Gait(stride=1.18, frames=44, duty=(.66, .66), lift=(.10, .10), heel=(30, 30), back=(38, 38), land=(-12, -12), low=.11, bob=.024, sway=.10, twist=10, turn=9, tilt=6, lean=3, chest=2, nod=2.4, narrow=.75, swing=(.26, .08), rise=.06),
          run=Gait(stride=2.05, frames=27, duty=(13 / 27, 13 / 27), off=14 / 27, lift=(.18, .18), heel=(38, 38), back=(56, 56), land=(-6, -6), drop=.06, low=.17, bob=-.030, sway=.07, twist=14, turn=13, tilt=6, lean=7, chest=6, nod=3, look=-3, narrow=.7, hands=((.22, -.80, .28), (.28, -.82, .10)), swing=(.46, .16), rise=.18),
          cast=dict(aimR=(.30, .55, 1, 1), openL=(40,), handR=(.16, -.42, .74), handL=(.10, -.30, .80)))
charge = Gait(stride=3.10, frames=18, duty=(6 / 18, 6 / 18), lift=(.26, .26), heel=(46, 46), back=(74, 74), land=(-4, -4), drop=.07, low=.21, bob=-.05, sway=.04, twist=16, turn=10, tilt=6, lean=16, chest=18, nod=4, look=4, narrow=.6, hands=((.12, -.42, .62), (.34, -.74, -.10)), swing=(.30, .16), rise=.14, elbows=((1, .1, -.4), (1, .1, -.7)))
ASIDE = (.95, .10, .30)


def roar(s, hold=1.3):
    """Draws breath with the whole trunk, then throws head and both arms out and holds it."""
    k = s.slow ** .7; a = .6; b = a + .2; e = b + hold; held = dict(hips=(0, -.09, .10), lean=(-2, 0, 0), chest=(-22, 0, 0), head=(-26, 0, 0), jaw=(36,), handL=(.72, -.46, .34), elbowL=(1, .3, -.5), openL=(50,), handR=(.74, -.44, .26), elbowR=(1, .3, -.5), aimR=(1, .25, .25, 1), toeR=(0, 0))
    return act(s, [(a * .8, dict(hips=(0, -.13, -.10), lean=(6, 0, 0), chest=(16, 0, 0), head=(20, 0, 0), handL=(.10, -.70, .44), handR=(.16, -.74, .34), aimR=(.95, .10, -.10, 1))), (b, held), (e, held), (e + .34 * k, dict(hips=(0, -.05, 0), chest=(4, 0, 0), head=(4, 0, 0), jaw=(6,))), (e + .72 * k, {})],
               [('L', a, b, .10, .10, .06), ('R', b, b + .14, .08, -.04, .05), ('L', e + .20 * k, e + .42 * k, 0, 0, .05), ('R', e + .44 * k, e + .64 * k, 0, 0, .05)], hold=[round(b + .2, 4), e], waves=[('hips', (0, .006, .008), 2, 0), ('chest', (1.6, 0, 1.2), 2, .1), ('head', (2.2, 5, 2.0), 2, .2), ('jaw', (3,), 4, 0), ('handL', (.012, .020, .012), 3, .1), ('handR', (.012, .018, .012), 3, .3)])


def stone(s, hold=2.0):
    """Goes down on its shins behind both arms and draws in the head: a boulder with moss on it."""
    k = s.slow ** .7; b = .8; e = b + hold; held = dict(hips=(0, -.44, -.10), lean=(54, 0, 0), chest=(42, 0, 0), head=(24, 0, 0), handL=(-.10, -.5, .4), elbowL=(1, .25, -.5), spotL=(.06, .12, 1.02, 1), openL=(0,), handR=(-.1, -.5, .4), elbowR=(1, .25, -.5), spotR=(.26, .15, 1.06, 1), aimR=(-1, .03, .22, 1), toeR=(34, 0), toeL=(28, 0), kneeL=(1, 0, .8), kneeR=(1, 0, .8))
    return act(s, [(.34, dict(hips=(0, .02, -.02), lean=(-3, 0, 0), chest=(-10, 0, 0), head=(-6, 0, 0), handL=(.44, -.62, .40), handR=(.46, -.64, .34), aimR=(.7, .10, .7, 1))), (.58, dict(aimR=(.05, .25, 1, 1))), (b, held), (e, held), (e + .22 * k, dict(aimR=(0, .25, 1, 1))), (e + .50 * k, dict(hips=(0, -.16, -.05), lean=(10, 0, 0), chest=(14, 0, 0), head=(6, 0, 0), handL=(.22, -.86, .34), handR=(.36, -.84, .30), aimR=(.8, .10, .5, 1), toeR=(4, 0))), (e + 1.05 * k, {})],
               hold=[b, e], waves=[('chest', (.5, 0, 0), 1, 0)])


strike = heavy.maul(s, gap=GAP, ahead=.98, up=.60, aim=(0, -.32, 1), stay=.26)
table = two.clips(s, strike) | {'ThrowIce': heavy.boulder(s, HALF, .46, ahead=1.0, aim=ASIDE), 'Slam': heavy.fists(s, HALF, aim=ASIDE, ahead=1.98, deep=.62, stay=.28), 'Roar': roar(s), 'StoneSkin': stone(s)}
table['Eating'] = heavy.higher(table['Eating'], .14); table['ThrowIce'] = heavy.higher(table['ThrowIce'], lambda t: .11 * two.smooth(t / .5) * (1 - two.smooth((t - 1.2) / .6)))
fn, n, loop, more = two.going(s, charge); table['Charge'] = fn, n, loop, more | dict(by='Brow')
table['ChargeStart'] = heavy.start(s, charge, [(.42, dict(hips=(0, -.12, -.16), lean=(8, 0, 0), chest=(6, 0, 0), head=(4, -10, 0), handL=(.24, -.50, .62), openL=(0,), aimR=(.8, .1, -.6, 1), jaw=(14,))), (.62, dict(hips=(.02, -.20, -.10), lean=(16, 6, 0), chest=(18, 14, 0), head=(6, 0, 0), handL=(.10, -.92, .52), jaw=(4,))), (.80, dict(hips=(.02, -.20, -.12), chest=(17, 12, 0), handL=(.10, -.92, .50))),
                                                (1.10, dict(hips=(0, -.24, -.22), lean=(14, -8, 0), chest=(14, -12, 0), head=(2, 4, 0), handL=(.30, -.80, -.10), jaw=(16,))), (1.75, dict(hips=(0, -.18, .10)))], last=.55)
gaps = heavy.grip_gap(s, strike, GAP); print('GRIP', [q for q in gaps if q[1] > 4], gaps[0][0], 'to', gaps[-1][0], 's, most', max(q for _, q in gaps), 'mm')
print('GRIP twirls', heavy.twirls(s, table))
W, P = R.world(*R.solve(table['Standing'][0](s, 0., 1.))); tops = {n: max((P[j] + W[j] @ (v - at[j]))[1] for q in x for v, w in zip(q['v'], q['w']) for j in [max(w, key=w.get)]) for n, x in m.parts.items()}; print('GRIP heights', {k: round(float(tops[k]), 2) for k in ('Ledge', 'Slabs', 'Moss', 'Face', 'Boulders')})
L, Rr = (at['Hand' + q] + R.palm[q[1]] for q in ('.L', '.R')); MID = tuple(at['Palms'] + [HALF, 0, 0])
heavy.build(HERE, 'troll', m, s, table, {'Cast.L': ('Hand.L', L), 'Cast.R': ('Hand.R', Rr), 'Mouth': ('Head', tuple(o + np.array([0, -.08, .23]) * G)), 'Back': ('Chest', (0, S + .10, -.62)), 'HeadTop': ('Head', tuple(o + np.array([0, .30, .05]) * G)), 'Brow': ('Head', tuple(o + np.array([0, .09, .23]) * G)), 'Hands': ('Palms', MID), 'Crash': ('Palms', MID)},
            dict(height=3.4, shoulder=2.6, radius=.85, mass=900), bare=('Club', 'Stumps'), held=('Club', 'Stumps'), also=also)
