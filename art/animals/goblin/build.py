"""Goblin: a small lean scavenger that hunts in packs and cuts from behind. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
A flat long head low between high shoulder blades, ears laid back, long arms, a notched blade kept behind the hip. Still, then suddenly fast.
GOBLIN=low|pelt|hood builds one of three outlines."""
import math
import os
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import heavy
import two
import upright
from shape import Model, color, mix, ring
from two import AXIS, Gait, Hang, Rig, Style, act
from upright import rod, sheet

KIND = os.environ.get('GOBLIN', 'low')
SKIN, PALE, DEEP, NIGHT, INNER = color(146, 147, 102), color(222, 214, 164), color(92, 95, 70), color(54, 56, 46), color(80, 74, 56)
LIP, PIT, EYE, TOOTH, CLAW = color(62, 54, 44), color(24, 22, 22), color(250, 226, 132), color(214, 204, 168), color(172, 160, 130)
HIDE, WORN, DARK, WRAP = color(96, 68, 50), color(116, 86, 62), color(48, 38, 34), color(184, 168, 132)
RAG, RAGGED = color(126, 48, 38), color(90, 36, 31)
IRON, EDGE, RUST = color(112, 116, 122), color(206, 210, 208), color(98, 68, 52)
FUR, TIP = color(46, 38, 36), color(84, 70, 58)

H, F = 1.36, 1.02                                            # size of hands and feet
J = upright.joints(tall=1.26, legs=.84, arms=1.16, wide=1.12, head=1.32)
for q, x in (('Neck', (0, .992, .050)), ('Head', (0, 1.030, .094)), ('Jaw', (0, 1.040, .120))): J[q] = J[q][0], np.array(x)   # the head hangs ahead of the shoulders
J = two.fingers(two.toes(J, .088 * F, .018 * F), (.022 * 1.5, -.046 * 1.5))
o = J['Head'][1] + [0, .004, .034]; Q = .84                   # the skull sits ahead of its joint, clear of the shoulders
for s, k in (('.L', 1), ('.R', -1)): J['Ear' + s] = 'Head', o + np.array([k * .076, .074, -.004]) * Q
J['Sack'] = 'Chest', np.array([.018, .940, -.104])
at = {k: np.array(x, float) for k, (_, x) in J.items()}
R = Rig(J, tip=.156 * F, heel=.047 * F, palm=1.36); R.lips = np.array([0, -.02, .20])
Model.tones = (.95, .98, 1., 1.03)                           # broad calm planes
m = Model(23); r = m.rng


mix_ = lambda a, b, f: a + (b - a) * f                       # between two colors


def height(c): return .72 + .34 * min(1, max(0, (c[1] - .10) / .85))   # dull feet, bright head


def skin(c, n, i): return (NIGHT if n[1] < -.55 else SKIN if n[2] > -.3 else DEEP) * height(c), 1
def dirty(c, n, i): return (NIGHT if n[1] < -.4 else DEEP) * .92, 1      # hands and feet


# --- trunk: high shoulders on a thin waist, in a sleeveless hide
TRUNK = [((-.052, .505), (.046, .500), .078), ((-.064, .575), (.056, .566), .086), ((-.048, .668), (.044, .652), .064), ((-.074, .765), (.070, .742), .100), ((-.108, .862), (.080, .835), .136), ((-.112, .940), (.068, .915), .138), ((-.066, .998), (.054, .972), .078)]
W = [{'Hips': 1}, {'Hips': .8, 'Spine': .2}, {'Spine': .75, 'Chest': .25}, {'Spine': .2, 'Chest': .8}, {'Chest': 1}, {'Chest': 1}, {'Chest': .9, 'Neck': .1}]


def hide(c, n, i):
    if i in (2, 3, 4) and c[2] > .02 and abs(c[0]) < .040: return SKIN * .90, 1        # bare breastbone between its edges
    if i >= 4 and n[2] < 0: return DEEP, 1                                                  # and a bare back over it
    return (DARK if i == 0 or n[1] < -.35 else HIDE), 0


m.shell('Jerkin', [ring(*q) for q in TRUNK], W, hide, rough=.003, caps=(.004, 0))
for k in (1, -1):                                            # shoulder blades: in the crouch the highest places of the back
    m.shell('Blades', [np.array([(k * x, y, z) for x, y, z in q]) for q in
                       ([(.018, .900, -.092), (.022, .990, -.050), (.118, .985, -.040), (.142, .930, -.050), (.110, .850, -.084)],
                        [(.030, .905, -.126), (.034, .985, -.104), (.098, .986, -.096), (.118, .935, -.098), (.092, .862, -.112)],
                        [(.052, .930, -.150), (.054, .975, -.146), (.082, .974, -.140), (.088, .944, -.136), (.074, .912, -.140)])], {'Chest': 1}, lambda c, n, i: (DEEP * (.86 if n[1] > .1 else .7), 1), rough=.002, caps=(0, .003))
for y, z in ((.905, -.118), (.850, -.110), (.795, -.090)):   # knobs of the spine
    m.shell('Blades', [np.array([(-.012, y, z + .02), (0, y + .026, z + .02), (.012, y, z + .02), (0, y - .026, z + .02)]), np.array([(0, y + .004, z - .016)])], {'Chest': 1}, lambda c, n, i: (DEEP, 1))

# a short ragged kilt of hide
n = 10; a = np.arange(n) / n * 2 * math.pi; low = np.array([.375, .445, .490, .480, .425, .365, .410, .500, .470, .455])
rows = [[(x * math.sin(t), y + dy * math.cos(t), z * math.cos(t) - .004) for t in a] for x, y, z, dy in ((.094, .625, .070, -.010), (.120, .540, .094, -.01))]
rows.append([(.138 * math.sin(t), y, .112 * math.cos(t) * (1 if math.cos(t) > 0 else .90) - .006) for t, y in zip(a, low)])
part = lambda t, q: {'Hips': 1 - q * abs(math.sin(t)) ** .5, 'Thigh.' + 'RL'[math.sin(t) > 0]: q * abs(math.sin(t)) ** .5} if abs(math.sin(t)) > .01 else {'Hips': 1.}
sheet(m, 'Tail of the jerkin', rows, [[{'Hips': 1.}] * n, [part(t, .35) for t in a], [part(t, .72) for t in a]], lambda c, n, i: (DARK if n[1] < -.6 else HIDE * .92 if i == 0 else HIDE * .70, 0), (.006, .005, .004), loop=True, rough=.003, alike=True)
belt = [[(x * math.sin(t), y - .010 * math.cos(t), z * math.cos(t) - .002) for t in np.arange(8) / 8 * 2 * math.pi] for x, y, z in ((.096, .648, .076), (.106, .604, .084))]
sheet(m, 'Belt', belt, {'Hips': .7, 'Spine': .3}, lambda c, n, i: (DARK, 0), .008, loop=True)
m.shell('Buckle', [np.array([(x * w, .624 + y * w, z) for x, y in ((0, -.026), (-.024, 0), (0, .026), (.024, 0))]) for w, z in ((1, .076), (1, .094), (.5, .100))], {'Hips': .7, 'Spine': .3}, lambda c, n, i: (IRON, 0), caps=(0, .002))
m.shell('Pouch', [np.array([(x, y, z), (x + w, y + .004, z - .024), (x + w * .8, y, z - .046), (x - .010, y, z - .034)]) for x, y, z, w in ((.086, .606, .080, .034), (.086, .566, .096, .044), (.090, .528, .090, .034))], {'Hips': .8, 'Thigh.L': .2}, lambda c, n, i: (DARK if i == 0 else WORN * .8, 0), rough=.002, caps=(0, .004))
# scraps of mail from the dead over the right hip
for j_, (x, y, z) in enumerate(((-.108, .590, .040), (-.120, .590, -.010), (-.108, .590, -.058))):
    m.shell('Scraps', [np.array([(x - .004, y + .02, z - .026), (x - .004, y + .02, z + .026), (x + .008, y + .02, z + .026), (x + .008, y + .02, z - .026)]), np.array([(x - .030, y - .075 - .016 * (j_ == 1), z - .024), (x - .030, y - .085, z + .024), (x - .018, y - .085, z + .024), (x - .018, y - .075, z - .024)])], {'Hips': .5, 'Thigh.R': .5}, lambda c, n, i: (IRON * .85 if j_ != 2 else RUST, 0), rough=.002)

# --- the one warm thing: a torn collar, stiff with old blood
n = 12; a = np.arange(n) / n * 2 * math.pi; low = np.array([.880, .925, .915, .940, .905, .930, .800, .925, .890, .935, .910, .930])
rows = [[(.062 * math.sin(t), 1.026 - .012 * math.cos(t), .062 * math.cos(t) + .050) for t in a], [(.096 * math.sin(t), 1.016 - .024 * math.cos(t), .084 * math.cos(t) + .030) for t in a], [(.128 * math.sin(t), .984 - .022 * math.cos(t), .104 * math.cos(t) + .010) for t in a],
        [((.152 + .008 * math.sin(3 * t)) * math.sin(t), y + .030 * abs(math.sin(t)), (.112 if math.cos(t) > 0 else .150) * math.cos(t) - .002) for t, y in zip(a, low)]]
sheet(m, 'Scarf', rows, [[{'Neck': .7, 'Chest': .3}] * n, [{'Neck': .3, 'Chest': .7}] * n, [{'Chest': 1.}] * n, [{'Chest': 1.} if abs(math.sin(t)) < .8 else {'Chest': .75, 'UpperArm.' + 'RL'[math.sin(t) > 0]: .25} for t in a]], lambda c, n, i: (RAGGED * .7 if n[1] < -.4 else RAG * 1.05 if i < 2 else RAGGED if i == 2 and n[1] < .3 else RAG, 0), (.007, .007, .006, .004), loop=True, rough=.004, alike=True)
m.shell('Neck', rod([(0, .945, -.020), (0, 1.000, .026), (0, 1.036, .072), (0, 1.062, .118)], [(.060, .064), (.050, .052), (.050, .052), (.052, .058)], 6), [{'Chest': .6, 'Neck': .4}, {'Neck': 1}, {'Head': 1}, {'Head': 1}], skin, rough=.002)

# --- head: flat and long, half rings from the face to the back of it, from the mouth to the crown
HEAD = [[(0, -.010, .178), (.026, -.010, .172), (.040, -.015, .145), (.056, -.029, .095), (.068, -.042, .040), (.066, -.030, -.020), (.045, -.025, -.070), (0, -.022, -.085)],
        [(0, .014, .180), (.028, .012, .171), (.044, .002, .140), (.056, -.006, .092), (.066, .000, .040), (.070, .006, -.025), (.050, .008, -.085), (0, .010, -.105)],
        [(0, .046, .166), (.024, .042, .158), (.062, .036, .128), (.092, .036, .082), (.086, .040, .035), (.080, .040, -.030), (.058, .042, -.100), (0, .044, -.122)],
        [(0, .068, .156), (.018, .066, .140), (.050, .060, .114), (.080, .062, .074), (.084, .066, .030), (.080, .068, -.034), (.060, .070, -.106), (0, .072, -.130)],
        [(0, .088, .152), (.018, .086, .130), (.050, .086, .102), (.078, .088, .066), (.084, .090, .026), (.080, .092, -.036), (.060, .094, -.106), (0, .096, -.130)],
        [(0, .094, .156), (.022, .097, .148), (.056, .108, .124), (.086, .116, .078), (.086, .112, .024), (.080, .110, -.036), (.058, .112, -.100), (0, .114, -.124)],
        [(0, .124, .108), (.018, .126, .104), (.042, .132, .080), (.062, .138, .044), (.068, .142, .000), (.064, .146, -.046), (.046, .142, -.096), (0, .140, -.116)],
        [(0, .160, .036), (.012, .161, .032), (.024, .164, .018), (.032, .168, .000), (.034, .172, -.024), (.031, .173, -.048), (.021, .170, -.070), (0, .169, -.078)]]
both = lambda q: np.array(q + [(-x, y, z) for x, y, z in q[-2:0:-1]]) * [Q * .90, Q, Q] + o


def face(c, n, i):
    x, y, z = abs(c[0]) / Q, (c[1] - o[1]) / Q, (c[2] - o[2]) / Q
    if i == 0 and z > .09: return LIP, 1                                                # a thin closed mouth, its corners down
    if z > .05 and i in (3, 4) and .012 < x < .084: return NIGHT * .55, 0               # pits of the eyes
    if i == 1 and .03 < z < .115: return mix_(SKIN, DEEP, .55), 1                            # sunken cheeks
    if i == 2 and z > .03 and x > .040: return PALE, 1                                  # cheekbones
    if i == 5 and z > .07: return SKIN * 1.10, 1                                        # brow
    if y > .115 or i > 5: return (mix_(SKIN, PALE, .45) if z > .055 else mix_(SKIN, DEEP, .8) if z > -.01 else DEEP * .72), 1   # pale in front, dark behind: from above it tells where he looks
    if z < -.02: return DEEP * .80, 1
    return (DEEP if z < -.03 or n[1] < -.3 else SKIN * 1.06 if n[1] > .4 else SKIN), 1


SHORT = lambda q, d, thin=0: [(x * (1 - thin * min(1, max(0, (z - .03) / .11))), y, z - d * min(1, max(0, (z - .06) / .10))) for x, y, z in q]
HEAD = [SHORT(q, d, t) for q, d, t in zip(HEAD, (.026, .024, .010, 0, 0, 0, 0, 0), (.34, .36, .22, .06, 0, 0, 0, 0))]
m.shell('Face', [both(q) for q in HEAD], {'Head': 1}, face, rough=.0014, hold=(0, 3, 4), caps=(-.004, .003))
m.shell('Nose', [np.array([(d, y1, z1), (d + w, y0, z0), (d + w * .8, y2, z2), (d - w * .8, y2, z2), (d - w, y0, z0)]) * Q + o for d, y1, z1, w, y0, z0, y2, z2 in ((0, .102, .146, .011, .090, .140, .080, .130), (.008, .088, .196, .016, .070, .170, .052, .144), (.003, .044, .212, .024, .034, .178, .014, .144), (-.004, -.012, .196, .010, .002, .172, .000, .148))], {'Head': 1},
        lambda c, n, i: ((DEEP * .8 if n[1] < -.3 else PALE if n[1] > .45 else SKIN * 1.05), 1), rough=.001, caps=(0, .001))   # short, broken once, hooked
for k in (1, -1):                                            # a cold slit under the ledge of the brow, sinking to the nose
    mid = o + np.array([k * .049, .076, .121]) * Q; w = two.unit((k * .36, .36, .86)); u = two.unit(np.cross((0, 1, 0), w)) * k; v = np.cross(w, u) * k; at_ = lambda a, b, d: mid + (u * a + v * b + w * d) * Q
    slit = [(-.022, -.012), (-.008, -.004), (.010, .003), (.024, .011), (.014, -.004), (-.005, -.012)]
    m.shell('Eyes', [np.array([at_(a * q, b * q, d) for a, b in slit]) for q, d in ((1.1, -.016), (1, .003), (.7, .006))], {'Head': 1}, lambda c, n, i: (EYE, 0), caps=(0, .001))
    m.shell('Pupils', [np.array([at_(.002 + a, .000 + b, d) for a, b in ((-.0030, -.002), (0, .008), (.0036, .001), (0, -.009))]) for d in (.000, .0085)], {'Head': 1}, lambda c, n, i: (PIT, 0))
    brow = [((-.034, -.008), .018, .016), ((-.012, .004), .022, .023), ((.014, .017), .022, .021), ((.038, .029), .016, .013), ((.054, .036), .004, .004)]
    m.shell('Brows', [np.array([at_(a, b, -.014), at_(a, b - .001, out), at_(a - .002, b + h * .55, out * .92), at_(a - .004, b + h, -.010)]) for (a, b), h, out in brow], {'Head': 1}, lambda c, n, i: ((NIGHT if n[1] < -.2 else PALE), 1), rough=.001)

JAW = [SHORT(q, .034, .26) for q in ([(0, -.058, .172), (.012, -.058, .164), (.030, -.056, .120), (.050, -.060, .066), (.056, -.060, .015), (0, -.050, 0)], [(0, -.036, .184), (.022, -.036, .176), (.042, -.038, .142), (.062, -.046, .085), (.070, -.050, .022), (0, -.040, -.004)], [(0, -.012, .184), (.026, -.012, .176), (.041, -.016, .146), (.058, -.031, .092), (.069, -.044, .030), (0, -.036, -.006)])]
m.shell('Jaw', [both(q) for q in JAW], {'Jaw': 1}, lambda c, n, i: (PIT * 1.3 if n[1] > .8 else DEEP * .9 if n[1] < -.4 else mix_(SKIN, DEEP, .55), 1), rough=.001)
for bone, y0, up, zz in (('Jaw', -.024, .022, .118), ('Head', -.002, -.030, .128)):   # narrow teeth, only to be seen when the mouth opens
    for x, z in ((.006, -.004), (.014, -.010), (.021, -.024)):
        for k in (1, -1): m.shell('Teeth', [np.array([(k * x + .0055 * math.cos(t), y0, zz + z + .005 * math.sin(t)) for t in (0, 2.1, 4.2)]) * Q + o, np.array([(k * x * .98, y0 + up * (1.05 if x > .02 else .80), zz + z + .004)]) * Q + o], {bone: 1}, lambda c, n, i: (TOOTH, 0))
for s, k in (('.L', 1), ('.R', -1)):                         # ears along the skull, torn, dark inside
    e = at['Ear' + s]; d = two.unit((.27 * k, .50, -.82)); hv = two.unit(np.array([0, 1, 0]) - d * d[1]); nv = np.cross(hv, d) * -k; rows = []
    for f, h, cup in (((-.030, .018, .006), (.030, .036, .013), (.095, .040, .015), (.115, .022, .010), (.135, .034, .012), (.200, .020, .008), (.262, .003, .002)) if k > 0 else ((-.030, .018, .006), (.030, .036, .013), (.080, .038, .015), (.150, .032, .012), (.168, .016, .008), (.182, .024, .008), (.248, .003, .002))):
        c = e + d * f * Q + np.array([0, -.10 * max(0, f) ** 1.5, 0]); c = c + d * max(0, f) * .16; h = h * .74; rows.append([c + hv * h, c - nv * cup * .45 + hv * h * .1, c - hv * h * .8, c - nv * (cup + min(.012, h * .5))])
    m.shell('Ears', rows, [{'Head': 1}] + [{'Ear' + s: 1}] * 6, lambda c, n, i: (INNER if n @ nv > .1 else SKIN if n[1] < -.3 else mix_(SKIN, PALE, .75), 1), rough=.0014)
if KIND == 'hood':                                           # a hood of dark hide: only face and ears look out
    k_ = lambda y, z, x: (0, y, z) if x == 0 else (x, y, z)
    HOOD = [[(0, .150, .118), (.050, .148, .100), (.092, .118, .070), (.104, .060, .050), (.098, .000, .036), (.080, -.050, .020)], [(0, .172, .030), (.056, .166, .022), (.102, .128, .004), (.112, .062, -.006), (.106, -.004, -.010), (.088, -.062, -.014)],
            [(0, .166, -.070), (.050, .158, -.068), (.090, .118, -.072), (.100, .056, -.074), (.096, -.010, -.074), (.078, -.070, -.070)], [(0, .130, -.170), (.028, .122, -.160), (.050, .092, -.146), (.056, .046, -.136), (.054, -.012, -.126), (.046, -.070, -.116)]]
    rows = [[np.array(p) * Q + o for p in [(-x, y, z) for x, y, z in q[:0:-1]] + q] for q in HOOD]
    sheet(m, 'Hood', rows, {'Head': 1}, lambda c, n, i: (RAGGED * .55 if n[1] < -.2 else RAGGED if i == 0 else RAGGED * .86, 0), .005, rough=.003, alike=True)

if KIND == 'hood':                                           # and a torn cloak from it, open in front
    a = np.linspace(.62, 2 * math.pi - .62, 11); low = np.array([.70, .60, .66, .50, .42, .47, .36, .50, .56, .64, .72])
    rows = [[((.108 + 0 * t) * math.sin(t), 1.020, .092 * math.cos(t) + .020) for t in a], [(.196 * math.sin(t), .950, .150 * math.cos(t) - .010) for t in a], [(.216 * math.sin(t), .780, .176 * math.cos(t) - .030) for t in a], [(.236 * math.sin(t), y, .190 * math.cos(t) - .050) for t, y in zip(a, low)]]
    sheet(m, 'Hood', rows, [[q] * 11 for q in ({'Chest': 1}, {'Chest': 1}, {'Chest': .8, 'Spine': .2}, {'Chest': .3, 'Spine': .4, 'Hips': .3})], lambda c, n, i: (RAGGED * (.62 if i == 2 else .8), 0), .006, rough=.006, alike=True)

# --- pelt over the shoulders


def lock(p, d, wide, long, tone, w, part='Pelt', lift=(0, 1, 0)):
    p, d = np.array(p, float), two.unit(d); q = two.unit(np.cross(d, lift)); u = np.cross(q, d)
    m.shell(part, [np.array([p + q * wide * f, p + u * wide * .42 * f, p - q * wide * f, p - u * wide * .3 * f]) + d * long * g for f, g in ((.7, -.12), (1, .30))] + [np.array([p + d * long])], w, lambda c, n, i: ((TIP if i == 1 and n[1] > .2 else FUR) * tone, 0), rough=.002)


if KIND == 'low':                                            # a crest of bristles from the crown down the neck, and a strip of pelt between the blades
    for x, y, z, long in ((0, .962, -.128, .110), (-.052, .940, -.124, .095), (.052, .940, -.124, .095)): lock((x, y, z), (x * 4, -.62, -.60), .044, long * 1.15, r.uniform(.9, 1.15), {'Chest': 1})
if KIND == 'pelt':
    for row, (y, z, out, back, long, xs) in enumerate(((.985, -.085, .9, -.65, .120, (-.150, -.095, -.035, .035, .095, .150)), (.930, -.125, .7, -.85, .130, (-.140, -.070, 0, .070, .140)), (.870, -.128, .5, -.9, .120, (-.105, -.036, .036, .105)))):
        for x in xs: lock((x, y - abs(x) * .16, z + abs(x) * .35), (x * 6 * out, .30 - .40 * row, back), .052, long * r.uniform(.9, 1.2), r.uniform(.85, 1.15), {'Chest': 1} if abs(x) < .12 else {'Chest': .7, 'UpperArm.' + 'RL'[x > 0]: .3})

# --- limbs: long sinews, hard forearms, claws
for s, k in (('.L', 1), ('.R', -1)):
    a, b, c = (at[q + s] for q in ('UpperArm', 'Forearm', 'Hand')); e = lambda p, x, y, z: p + np.array([k * x, y, z]); t = lambda p, q, f, x=0, z=0: p + (q - p) * f + np.array([k * x, 0, z])
    U, Fa, Ha = 'UpperArm' + s, 'Forearm' + s, 'Hand' + s
    m.shell('Arms', rod([e(a, -.058, .006, 0), e(a, .000, .014, 0), t(a, b, .22, .008), t(a, b, .58, .002, .003), t(a, b, 1.0, 0, -.004), t(b, c, .22, .003, 0), t(b, c, .50, .001), t(b, c, .92), e(c, 0, -.014, 0)],
        [(.050, .046), (.060, .054), (.047, .042), (.031, .027), (.029, .026), (.045, .040), (.044, .038), (.030, .028), (.024, .031)], 6),
        [{'Chest': 1}, {'Chest': .35, U: .65}, {U: 1}, {U: 1}, mix(U, Fa, .5), {Fa: 1}, {Fa: 1}, mix(Fa, Ha, .3), {Ha: 1}],
        lambda c, n, i: ((DARK if i == 6 and k < 0 else WRAP * .8 if i in (5, 6) else PALE * height(c) * .96 if i < 2 and n[1] > .2 else skin(c, n, i)[0]), 0 if i in (5, 6) else 1), rough=.0018)
    heavy.hand(m, R, s, k, H, dirty, CLAW, thick=1.0, fingers=((.022, (.038, .031, .034)), (-.002, (.040, .033, .036)), (-.026, (.034, .029, .031))))
    if k < 0:                                                # iron slats on the arm that strikes
        for x, z in ((.040, .010), (.030, -.030)): p, q = t(b, c, .16, x, z), t(b, c, .74, x * .86, z * .8); v = two.unit(q - p); w = two.unit(np.cross(v, (-k * x, 0, -z))) * .013; g = two.unit((k * x, 0, z)) * .006; m.shell('Scraps', [np.array([p + w, p + w + g, p - w + g, p - w]), np.array([q + w * .8, q + w * .8 + g, q - w * .8 + g, q - w * .8])], {Fa: 1}, lambda c, n, i: (IRON, 0))
    else:                                                    # half a dented shoulder plate, too large for him
        cap = [np.array([(a[0] + x + rx * math.cos(q), a[1] + y, rz * math.sin(q) + a[2]) for q in np.arange(7) / 7 * 2 * math.pi]) for x, y, rx, rz in ((.000, .072, .020, .024), (.012, .058, .052, .058), (.026, .018, .070, .076), (.034, -.030, .072, .078))]
        m.shell('Plate', cap, {'Chest': .45, U: .55}, lambda c, n, i: (RUST if i == 2 and n[2] < .1 else IRON * (1.14 if i == 0 else 1), 0), rough=.004, caps=(0, -.030))
    a, b, c = (at[q + s] for q in ('Thigh', 'Shin', 'Foot')); T, S, Fo = 'Thigh' + s, 'Shin' + s, 'Foot' + s
    m.shell('Legs', rod([e(a, -.016, .020, -.004), e(a, -.004, -.045, 0), t(a, b, .52, .004, .004), t(a, b, .98, 0, .004), t(b, c, .26, .002, -.008), t(b, c, .40, .002, -.006), t(b, c, .66, 0, -.004), t(b, c, .94), e(c, 0, -.020, .004)],
        [(.058, .052), (.066, .058), (.054, .046), (.038, .036), (.046, .038), (.036, .031), (.028, .025), (.028, .027), (.034, .029)], 6),
        [{'Hips': 1}, {'Hips': .4, T: .6}, {T: 1}, mix(T, S, .5), {S: 1}, {S: 1}, {S: 1}, mix(S, Fo, .3), {Fo: 1}], lambda c, n, i: ((HIDE * .72, 0) if i < 2 else (WRAP * (.62 if i == 5 else .74), 0) if i in (5, 6) else skin(c, n, i)), rough=.0022)
    heavy.foot(m, R, s, k, F, dirty, CLAW)

# --- the loot: flat, bound tight to the small of the back
top = at['Sack']; rings = []
for y, z, w, d in ((-.110, .004, .056, .014), (-.125, -.004, .078, .024), (-.180, .004, .088, .030), (-.238, .020, .080, .026), (-.260, .030, .054, .012)):
    rings.append([top + [x * w - .018, y + yy, z + zz * d] for x, yy, zz in ((-1, 0, .3), (-.8, 0, -.8), (0, .006, -1.1), (.8, 0, -.8), (1, 0, .3), (0, 0, .9))])
m.shell('Sack', rings, {'Sack': 1}, lambda c, n, i: (HIDE * .8 if n[1] < -.4 or i == 0 else HIDE * (1.15 if i != 2 else 1.), 0), rough=.004)
for x in (-.052, .044):
    m.shell('Strap', rod([top + [x - .018, -.104, .006], top + [x - .018, -.124, -.036], top + [x - .018, -.180, -.034], top + [x - .018, -.238, -.012], top + [x - .018, -.264, .026]], [(.004, .010)] * 5, 4), {'Sack': 1}, lambda c, n, i: (DARK, 0))
strap = np.array([(.034, .950, -.120), (-.040, 1.000, -.100), (-.092, 1.008, -.018), (-.088, .980, .052), (-.036, .892, .098), (.036, .806, .098), (.080, .738, .060), (.092, .712, .004), (.076, .724, -.054), (.044, .790, -.098)]); rows = [[], []]
for i, p in enumerate(strap):
    d = strap[min(i + 1, 9)] - strap[max(i - 1, 0)]; d /= np.linalg.norm(d); q = p - [0, min(p[1], .93), 0]; q -= d * (q @ d); q /= np.linalg.norm(q); w = np.cross(d, q) * .016
    for row, x in zip(rows, (1, -1)): row.append(p + w * x + q * .006)
wide = [{'Chest': 1.} if y > .80 else {'Chest': .4, 'Spine': .6} for y in strap[:, 1]]
sheet(m, 'Strap', rows, [wide, wide], lambda c, n, i: (DARK * 1.2, 0), .007)
for f in (.12, .42, .72):                                    # throwing knives on it
    p = np.array([-.060, .930, .092]) * (1 - f) + np.array([.066, .760, .092]) * f + [0, 0, .016]; d = two.unit((.75, .62, .10)); u = two.unit((.62, -.75, 0)); g = np.array([0, 0, .006])
    m.shell('Knives', [np.array([p + d * a + u * w, p + d * a + g, p + d * a - u * w, p + d * a - g]) for a, w in ((-.052, .001), (-.030, .010), (.010, .010), (.012, .005), (.046, .006))], {'Chest': 1}, lambda c, n, i: (EDGE * .85 if i < 2 else DARK, 0))

# --- the blade: bent towards its edge, notched, bound with hide
p = at['Hand.R'] + R.palm['R']; X = np.array([1., 0, 0]); up = np.cross(AXIS, X)
blade = lambda rows: [np.array([p + AXIS * a + up * h + X * w for h, w in q]) for a, q in rows]
grip = lambda h, w: ((h, 0), (0, w), (-h, 0), (0, -w)); iron = lambda t, l, w: ((t, 0), (t - .35 * (t + l), w), (-l, 0), (t - .35 * (t + l), -w))
m.shell('Knife', blade([(-.092, grip(.016, .013)), (-.070, grip(.020, .015)), (.046, grip(.017, .013)), (.056, grip(.030, .016)), (.064, iron(0.019, 0.024, 0.013)), (.120, iron(0.018, 0.034, 0.013)), (.168, iron(0.014, 0.038, 0.013)), (.176, iron(0.014, 0.022, 0.013)), (.190, iron(0.012, 0.043, 0.013)), (.250, iron(0.004, 0.062, 0.013)), (.262, iron(0.002, 0.048, 0.011)), (.276, iron(0.000, 0.072, 0.011)), (.340, iron(-0.016, 0.094, 0.010)), (.400, iron(-0.044, 0.101, 0.008)), (.448, ((-.092, 0),))]), {'Hand.R': 1},
        lambda c, n, i: ((WRAP * .7 if i == 1 else DARK) if i < 3 else RUST if i == 3 else IRON * .92 if n @ up > .1 else EDGE, 0), rough=.0006)

# --- how it moves
STANCE = dict(low=dict(low=.20, lean=(16, -8, 0), stoop=(40, -18, 0), look=(-22, 0, 0), hands=((.30, -.52, .60), (.46, -.50, -.22)), elbows=((1, .25, -.5), (1, .45, -.7)), feet=((.10, .32), (.12, -.30)), aim=(.42, -.10, -1, .95)),
              pelt=dict(low=.24, lean=(18, 0, 0), stoop=(60, 0, 0), look=(8, 0, 0), hands=((.44, -.88, .16), (.44, -.88, .12)), elbows=((1, .3, -.5), (1, .3, -.5)), feet=((.24, .06), (.24, -.06)), aim=(.55, -.30, .8, .95)),
              hood=dict(low=.08, lean=(8, -10, 0), stoop=(26, -14, 0), look=(8, 0, 0), hands=((.22, -.34, .66), (.40, -.62, .06)), elbows=((1, .1, -.5), (1, .1, -.8)), feet=((.08, .18), (.10, -.16)), aim=(.25, -.55, -.8, .95)))[KIND]
POINT = STANCE['aim']; BACK = STANCE['low'] * .20
s = Style(R, low=STANCE['low'], back=.05, lean=STANCE['lean'], stoop=STANCE['stoop'], look=STANCE['look'], hands=STANCE['hands'], elbows=STANCE['elbows'], feet=STANCE['feet'], toe=(8, 14), knees=((.60, 0, 1), (.60, 0, 1)),
          more=dict(aimR=POINT, openL=(18,)), wind=.36, blow=.08, alert=.8, breath=1., leap=.36,
          walk=Gait(stride=1.18, frames=20, duty=(.6, .6), lift=(.12, .12), heel=(52, 52), back=(60, 60), land=(6, 6), low=.34, bob=.008, sway=.030, twist=10, turn=8, tilt=3, lean=12, chest=18, nod=1, hands=((.36, -.60, .46), (.48, -.46, -.40)), swing=(.12, .04), rise=.04, elbows=STANCE['elbows'], look=-2),
          run=Gait(stride=2.40, frames=12, duty=(5 / 12, 5 / 12), lift=(.26, .26), land=(4, 4), drop=.08, heel=(52, 52), back=(80, 80), low=.24, bob=-.034, sway=.026, twist=16, turn=12, tilt=5, lean=26, chest=24, nod=2, look=-2, hands=((.38, -.56, .16), (.46, -.34, -.52)), swing=(.34, .08), rise=.06, elbows=((1, .3, -.7), (1, .5, -.6)), hips=-.01),
          cast=dict(openL=(48,), openR=(0,), aimR=(0, .5, 1, 1)))


def loaded(g):
    """The run with something under the left arm: shorter steps, and it leans away from the load."""
    from dataclasses import replace
    return replace(g, stride=2.34, frames=14, duty=(3 / 7, 3 / 7), bob=-.03, low=.20, lurch=(3, 0, -3), swing=(0, .34), over=dict(handL=(-.30, -.36, .42), elbowL=(1, -.35, -.55), openL=(10,)))


def watching(s):
    """Never at ease: it sways low behind the blade and creeps a little to the side, eyes on the prey. A hand goes to the ground and it sniffs; the head snaps to a sound and all of it shrinks; then it whets the blade on the ground, twice, and grins."""
    eye = dict(hips=(0, 0, 0), lean=(0, 0, 0), chest=(0, 0, 0), head=(0, 0, 0)); a = tuple(s.base['aimR']); hl, hr = (tuple(s.base['hand' + q]) for q in 'LR'); by = lambda h, *d: tuple(np.array(h) + d)
    sniff = dict(hips=(.03, -.20, .08), lean=(8, 6, 0), chest=(14, 8, 0), head=(-8, 6, 10), handL=(.16, -.86, .46), handR=by(hr, 0, .06, -.06))
    whet = lambda z, y, q: dict(hips=(-.05, -.15, .02), lean=(7, 8, 0), chest=(12, 12, 4), head=(-4, -10, 9), handR=(.22, y, z), elbowR=(1, .1, -.8), aimR=(.15, -.62, .8, 1), handL=(.36, -.48, .50), jaw=(q,))
    return act(s, [(0, eye | dict(handL=hl, handR=hr, aimR=a, jaw=(0,), elbowR=tuple(s.base['elbowR']))), (.55, dict(hips=(.07, -.03, .02), lean=(1, 4, 4), chest=(2, 5, 3), head=(0, -8, -5), handL=by(hl, .03, .03, .04))), (1.10, dict(hips=(-.06, -.05, .02), lean=(2, -4, -4), chest=(3, -5, -3), head=(0, 9, 5), handL=by(hl, -.02, -.03, 0), handR=by(hr, 0, .03, .03), aimR=a)),
                   (1.55, sniff), (1.68, dict(head=(-15, 6, 12))), (1.80, dict(head=(-7, 6, 9))), (1.92, dict(head=(-15, 4, 12))), (2.12, sniff),
                   (2.22, dict(hips=(-.04, -.23, -.13), lean=(-4, -14, -4), chest=(-6, -20, -4), head=(-4, -34, -8), handL=(.30, -.40, .46), handR=(.40, -.40, -.34), aimR=a, jaw=(10,))), (2.95, dict(hips=(-.04, -.22, -.12), lean=(-4, -13, -4), chest=(-5, -18, -4), head=(-4, -30, -7), handL=(.30, -.42, .46), handR=(.40, -.40, -.34), aimR=a, jaw=(3,))),
                   (3.30, whet(.26, -.62, 2)), (3.52, whet(.66, -.72, 6)), (3.72, whet(.28, -.62, 2)), (3.92, whet(.68, -.72, 16)), (4.35, dict(hips=(0, -.02, 0), lean=(1, 2, 0), chest=(1, 3, 0), head=(-5, 4, -9), jaw=(18,), handR=by(hr, -.02, .06, .10), aimR=a, handL=by(hl, .02, .04, 0))), (5.0, {})],
               [('L', .30, .55, .05, .05, .05), ('R', .75, 1.0, -.04, .02, .05), ('L', 2.13, 2.24, .02, -.10, .06), ('R', 2.15, 2.27, .02, -.12, .06), ('R', 3.02, 3.22, .05, -.04, .05), ('L', 4.05, 4.25, 0, 0, .05), ('R', 4.30, 4.52, 0, 0, .05)],
               loop=True, waves=[('chest', (1.8, 0, 0), 3, 0), ('hips', (0, .007, 0), 3, .1)])


def muttering(s):
    """It hangs behind the outstretched hands, and what it holds is stronger than itself: it is shaken, sinks, leans against it with a shuffle and drags it back."""
    b = {k: tuple(v) for k, v in s.cast.items()}; hl, hr = b.get('handL', (.14, -.14, .76)), b.get('handR', (.14, -.14, .76)); by = lambda h, *d: tuple(np.array(h) + d); feet = dict(elbowL=(1, -.8, -.4), elbowR=(1, -.8, -.4))
    q = b | feet | dict(hips=(0, -.10, -.02), lean=(5, 0, 0), chest=(8, 0, 0), head=(4, 0, 0), handL=hl, handR=hr, jaw=(6,))
    return act(s, [(0, q), (.45, dict(hips=(.05, -.20, -.10), lean=(-3, 6, 3), chest=(12, 9, 5), head=(6, -10, 8), handL=by(hl, .05, .07, -.05), handR=by(hr, -.02, -.05, .02), jaw=(16,))), (.80, dict(hips=(.03, -.24, -.12), lean=(-4, 4, 2), chest=(16, 5, 4), head=(-6, -6, 10), handL=by(hl, .07, .10, -.08), handR=by(hr, .02, -.03, 0), jaw=(8,))),
                   (.98, dict(hips=(-.03, -.08, .09), lean=(12, -5, -2), chest=(6, -8, -4), head=(2, 8, -8), handL=by(hl, 0, -.02, .05), handR=by(hr, .05, .09, -.02), jaw=(24,))), (1.50, dict(hips=(-.05, -.13, .06), lean=(10, -7, -3), chest=(10, -10, -5), head=(5, 10, -7), handL=by(hl, -.02, -.05, .03), handR=by(hr, .07, .11, -.06), jaw=(10,))), (1.90, dict(hips=(-.01, -.16, -.05), jaw=(3,))), (2.4, q)],
               [('L', 0, .001, .03, .16, 0), ('R', 0, .001, .03, -.14, 0), ('R', .30, .46, .05, -.24, .06), ('L', .86, 1.0, .03, .24, .08), ('R', 1.62, 1.80, .03, -.14, .06), ('L', 2.0, 2.2, .03, .16, .05)],
               loop=True, shake=[('handL', (.014, .018, 0), 9, .2, .95), ('handR', (.018, .014, 0), 8, .9, 1.8), ('head', (0, 0, 4), 7, .3, 1.0)])


def hip(p, y=0, r_=0): return dict(lean=np.array([p, y, r_]) - s.base['lean'])
def flat(p, y=0, r_=0): return dict(chest=np.array([p, y, r_]) - s.base['chest'])
def low(x, y, z): return dict(hips=(x, y + s.low, z))


def cutting(s):
    """Sinks and coils with the blade out of sight behind the hip, face still on the prey; then hips, shoulder and arm go one after the other behind the point."""
    w, h, k = two.times(s, None, None); a = (-.05, .10, 1, 1)
    return act(s, [(.16, low(-.02, -.34, -.10) | hip(26, -16) | flat(56, -26) | dict(handR=(.44, -.46, -.42), elbowR=(1, .5, -.8), handL=(.20, -.34, .70), elbowL=(1, 0, -.4), openL=(30,), aimR=(.30, .05, -1, 1))),
                   (w, low(-.05, -.44, -.18) | hip(30, -30) | flat(62, -58, -8) | dict(head=(-4, 0, 0), handR=(.40, -.40, -.56), elbowR=(1, .7, -.6), handL=(.40, -.44, .66), elbowL=(1, .1, -.4), openL=(40,), aimR=(.25, .25, -1, 1), jaw=(4,), toeL=(10, 0), toeR=(20, 0))),
                   (h, low(.03, -.26, .30) | hip(28, 24) | flat(38, 44, 8) | dict(head=(-4, 4, 0), handR=(-.24, -.02, .96), elbowR=(1, -.3, -.3), handL=(.40, -.66, -.40), elbowL=(1, .3, -.6), aimR=a, toeR=(44, 0), jaw=(26,))),
                   (h + .08, low(.03, -.34, .33) | hip(32, 26) | flat(46, 48, 8) | dict(handR=(-.28, -.08, .96), aimR=a, toeR=(46, 0), jaw=(20,))),
                   (h + .26, low(0, -.22, .02) | hip(20, 4) | flat(44, 4) | dict(head=(0, 0, 0), handR=(.30, -.40, .40), elbowR=(1, .1, -.8), aimR=(.6, .1, .8, 1), toeR=(0, 0), jaw=(6,))),
                   (h + .44, low(0, -.30, -.06) | flat(56, -8) | dict(aimR=(.8, -.05, -.4, 1))), (h + .62, {})],
               [('L', w - .02, h - .005, .02, .34, .10), ('L', h + .14, h + .36, 0, 0, .10), ('R', h + .18, h + .40, 0, 0, .07)], hits=[h], by='Cast.R')


LEAVES, STAB = .50, .74


def leaping(s):
    """Coils with the blade far behind it, flies flat behind its point, lands on the front foot and catches itself on the free hand."""
    a = (-.05, -.02, 1, 1); e = STAB; back = (.25, .20, -1, 1)
    return act(s, [(.16, low(-.02, -.38, -.10) | hip(28, -16) | flat(56, -28) | dict(handR=(.44, -.46, -.42), elbowR=(1, .5, -.8), aimR=back, handL=(.30, -.46, .62), elbowL=(1, .1, -.4), jaw=(4,))),
                   (.34, low(-.04, -.52, -.22) | hip(36, -28) | flat(66, -56, -8) | dict(head=(-4, 0, 0), handR=(.42, -.34, -.58), elbowR=(1, .7, -.6), aimR=back, handL=(.38, -.50, .62), jaw=(8,), toeL=(10, 0), toeR=(18, 0))),
                   (.44, low(-.04, -.54, -.19) | hip(37, -28) | flat(67, -58, -8) | dict(handR=(.42, -.32, -.60), aimR=back)),
                   (LEAVES, low(0, -.14, .14) | hip(42, -12) | flat(56, -34) | dict(handR=(.42, -.34, -.44), aimR=(.6, .1, -.5, 1), toeL=(46, 0), toeR=(52, 0))),
                   (.62, low(.02, .04, .34) | hip(64, 12) | flat(68, 20, 4) | dict(head=(-6, 4, 0), handR=(-.04, -.06, .74), elbowR=(1, -.1, -.5), aimR=a, handL=(.42, -.50, -.50), elbowL=(1, .3, -.6), jaw=(26,), toeL=(30, 0), toeR=(66, 0))),
                   (e, low(.03, -.30, .46) | hip(38, 26) | flat(44, 46, 8) | dict(head=(-4, 2, 0), handR=(-.26, .00, .96), elbowR=(1, -.3, -.3), handL=(.42, -.62, -.42), aimR=a, jaw=(30,), toeL=(0, 0), toeR=(52, 0))),
                   (e + .10, low(.03, -.46, .47) | hip(40, 24) | flat(54, 44, 8) | dict(handR=(-.28, -.10, .94), aimR=a, toeR=(52, 0), jaw=(16,))),
                   (e + .28, low(.04, -.44, .36) | hip(32, 10) | flat(60, 14, 6) | dict(head=(-2, 4, 4), handR=(.36, -.34, .30), elbowR=(1, .3, -.6), handL=(.30, -.74, .52), elbowL=(1, .2, -.4), aimR=(.8, .1, .5, 1), jaw=(6,), toeR=(40, 0))),
                   (e + .42, low(0, -.36, .16) | hip(28, 0) | flat(56, -6) | dict(head=(0, 0, 0), handR=(.46, -.44, -.04), handL=(.32, -.60, .56), aimR=(.8, -.05, -.4, 1), toeR=(10, 0))),
                   (e + .58, low(0, -.28, .00) | flat(50, -14) | dict(jaw=(0,))), (1.45, {})],
               [('L', LEAVES - .01, e, .03, .62, .20), ('R', LEAVES, e + .02, 0, .02, .22), ('R', e + .20, e + .38, .02, .22, .08), ('L', e + .34, e + .54, 0, 0, .10), ('R', e + .48, e + .66, 0, 0, .06)], hits=[e], by='Cast.R', air=[LEAVES, e])


def fleeing(s):
    """One quick hop backwards, no higher than it must: eyes and blade stay on whoever it gets away from."""
    up, down = .10, .36; a = (-.10, .10, 1, 1); at_foe = dict(handR=(.02, -.26, .80), elbowR=(1, 0, -.5), aimR=a)
    return act(s, [(.07, low(0, -.44, .04) | hip(24, 0) | flat(50, 8) | at_foe | dict(handL=(.40, -.56, .30), elbowL=(1, .2, -.6), jaw=(10,), toeL=(10, 0), toeR=(10, 0))),
                   (up, low(0, -.28, -.08) | hip(26, 0) | flat(50, 8) | dict(toeL=(36, 0), toeR=(36, 0))),
                   (.22, low(0, .00, -.14) | hip(38, 4) | flat(58, 10) | at_foe | dict(head=(-2, 0, 0), handL=(.50, -.44, .10), elbowL=(1, .3, -.5), jaw=(24,), toeL=(20, 0), toeR=(24, 0))),
                   (down, low(0, -.30, -.10) | hip(28, 0) | flat(54, 6) | dict(handR=(.06, -.30, .76), handL=(.42, -.54, .30), toeL=(16, 0), toeR=(12, 0))),
                   (.44, low(0, -.50, -.12) | hip(32, 0) | flat(62, 0) | dict(head=(0, 0, 0), handL=(.34, -.62, .46), aimR=a, jaw=(8,), toeL=(0, 0), toeR=(0, 0))), (.60, {})],
               [('L', up - .01, down, .04, .10, .26), ('R', up, down, .04, -.12, .24), ('L', .44, .59, 0, 0, .03), ('R', .42, .57, 0, 0, .03)], air=[up, down])


def hissing(s):
    """Jerks aside under the blow and hisses; it stays low, and the blade comes up between them."""
    up = (.05, .62, .80, 1)
    return act(s, [(.08, low(-.12, -.30, -.14) | hip(10, -16, -8) | flat(24, -40, -18) | dict(head=(2, -26, -16), handL=(.44, -.42, .30), elbowL=(1, .1, -.6), handR=(.40, -.24, .30), elbowR=(1, .3, -.6), aimR=(.3, .3, .8, 1), jaw=(32,))),
                   (.24, low(-.08, -.46, -.16) | hip(28, -10, -4) | flat(58, -18, -6) | dict(head=(-2, 4, 4), handL=(.34, -.58, .42), handR=(.10, -.16, .64), elbowR=(1, 0, -.5), aimR=up, jaw=(22,))),
                   (.40, low(-.02, -.34, -.08) | hip(22, -8) | flat(50, -18) | dict(head=(0, 0, 0), handR=(.24, -.34, .40), aimR=(.6, .2, .4, 1), jaw=(8,))), (.56, {})],
               [('R', .02, .15, .05, -.18, .06), ('L', .08, .22, -.02, -.08, .05), ('R', .30, .48, 0, 0, .05), ('L', .36, .54, 0, 0, .05)])


def dying(s):
    """Folds over the wound with both hands on it, drops on its knees and hits the ground at once. It ends as two.falling does."""
    q = two.lying(s); d = s.down
    return act(s, [(.09, low(0, -.34, -.16) | hip(26, -8) | flat(66, -12, -6) | dict(head=(26, -8, -6), jaw=(28,), handL=(-.06, -.42, .34), elbowL=(1, .2, -.4), handR=(.06, -.48, .30), elbowR=(1, .2, -.5), aimR=(.9, -.4, .2, 1), toeL=(10, 0), toeR=(16, 0), footL=(0, 0, 0), footR=(0, 0, 0), kneeL=s.base['kneeL'], kneeR=s.base['kneeR'])),
                   (.26, dict(hips=(.02, d(.66), -.04)) | hip(20, 2, 4) | flat(74, 4, 6) | dict(head=(40, 4, 8), handL=(-.10, -.40, .34), handR=(.10, -.50, .28), toeL=(30, 0), toeR=(36, 0))),
                   (.42, dict(hips=(.03, d(.50), .14)) | hip(24, 2, 4) | flat(72, 6, 6) | dict(head=(44, 14, 16), jaw=(16,), handL=(.10, -.56, .30), elbowL=(1, .2, -.5), handR=(.34, -.60, .16), toeL=(62, 0), toeR=(66, 0), footL=(0, 0, 0), footR=(0, 0, 0), kneeL=(.4, -.3, 1), kneeR=(.5, -.3, 1))),
                   (.50, dict(footL=(.02, 0, -.08), footR=(.02, 0, -.06), hips=(.03, d(.46), .22))), (.66, q | flat(95, 8, 6) | dict(handL=(.50, .02, .60), toeL=(100, 8), toeR=(108, 12))), (.76, flat(86, 8, 6) | dict(handR=(.56, .00, -.44))), (.90, q), (1.30, q)], floor=lambda t: two.smooth((t - .14) / .24))


def snatching(s):
    """One reach with the left hand, eyes on whoever it robs, and the thing is under its breast."""
    w, h, k = two.times(s, None, .11); up, ahead = .16, .82; away = dict(aimR=(.4, .1, -1, 1))
    return act(s, [(w, low(.02, -.40, -.12) | hip(28, 14) | flat(56, 26) | away | dict(handL=(.42, -.50, -.10), elbowL=(1, .3, -.8), handR=(.46, -.48, -.36), elbowR=(1, .5, -.7))),
                   (h, low(0, -.56, .10) | hip(40, -14) | flat(76, -36) | away | dict(head=(-2, 0, 0), handL=(.02, -.5, .85), elbowL=(1, .1, -.3), spotL=(-.10, up, ahead, 1), handR=(.46, -.40, -.50), toeL=(26, 0))),
                   (h + .09 * k, low(0, -.57, .10) | hip(40, -15) | flat(77, -38) | dict(spotL=(-.10, up, ahead, 1), toeL=(28, 0))),
                   (h + .30 * k, low(0, -.42, -.06) | hip(26, 6) | flat(58, 10) | dict(head=(0, 0, 0), handL=(-.22, -.52, .34), elbowL=(1, -.3, -.4), spotL=(-.10, up + .5, ahead * .5, 0))),
                   (h + .52 * k, low(0, -.30, -.04) | flat(50, -4) | away | dict(handL=(-.20, -.58, .32))), (h + .84 * k, {})],
               [('R', w - .04, h - .01, .02, .30, .07), ('R', h + .20 * k, h + .46 * k, 0, 0, .07)], hits=[h], by='Cast.L')


def flinging(s):
    """Out of the crouch, flat and hard from the side; the free hand shows the mark."""
    b = .12; w, h, k = two.times(s, s.wind + .08, b)
    return act(s, [(w * .5, low(-.04, -.34, -.08) | hip(24, -16) | flat(50, -36) | dict(handR=(.50, -.42, -.36), elbowR=(1, .3, -.6), handL=(.26, -.40, .64), elbowL=(1, 0, -.4))),
                   (w, low(-.07, -.40, -.18) | hip(22, -30) | flat(44, -66, -10) | dict(handR=(.56, .06, -.52), elbowR=(1, .1, -.3), wristR=(-25, 0, 0), handL=(.16, -.22, .82), elbowL=(1, -.2, -.2), jaw=(4,), toeL=(20, 0))),
                   (h - b * .45, flat(42, -16) | dict(handR=(.62, .26, .24), elbowR=(1, .1, .1))),
                   (h, low(.03, -.36, .20) | hip(28, 14) | flat(44, 30, 6) | dict(head=(-2, 4, 0), handR=(.06, .14, .94), elbowR=(1, 0, 0), wristR=(20, 0, 0), handL=(.40, -.62, -.24), elbowL=(1, .3, -.6), toeR=(30, 0), jaw=(16,))),
                   (h + .15 * k, low(.03, -.42, .23) | hip(32, 20) | flat(56, 46, 8) | dict(handR=(-.42, -.46, .60), elbowR=(1, 0, -.3), wristR=(10, 0, 0), handL=(.44, -.60, -.36), toeR=(38, 0))),
                   (h + .38 * k, low(0, -.32, .08) | hip(22, 2) | flat(50, 0) | dict(head=(0, 0, 0), handR=(.20, -.60, .30), toeR=(8, 0))), (h + .72 * k, {})],
               [('L', w - .02, h - .02, .02, .36, .10), ('L', h + .28 * k, h + .54 * k, 0, 0, .06)], hits=[h], by='Cast.R')


from dataclasses import replace
bowed = replace(s, low=.10, lean=(8, 0, 0), stoop=(22, 0, 0), look=(0, 0, 0))   # what it squats from to eat
table = two.clips(s, cutting(s)) | {'Standing': watching(s), 'Casting': muttering(s), 'Hurt': hissing(s), 'Falling': dying(s), 'Throw': flinging(s), 'Eating': two.eating(bowed), 'Pounce': leaping(s), 'Hop': fleeing(s), 'Grab': snatching(s), 'RunLoaded': two.going(s, loaded(s.run))}


def ears(p, name, t, T):
    """They lie back, twitch to a sound while it watches, and press against the skull in a blow, a run and pain."""
    lie = 7. if name in ('Running', 'RunLoaded') else 0.
    if name in ('Falling', 'Rising'): lie = 8 * two.smooth((t if name == 'Falling' else T - t) / .4)
    if name in ('Striking', 'Hurt', 'Throw', 'Grab', 'Leaping', 'Pounce', 'Hop'): lie = 10 * two.bump(t, 0, T if name == 'Pounce' else min(T, .9))
    tw = lambda *a: sum(two.bump(t, x, x + .20) for x in a) if name in ('Standing', 'Eating') else 0.
    for side, k, a in (('.L', 1, (.45, 2.24)), ('.R', -1, (1.30, 2.26))): q = tw(*a); p.turns['Ear' + side] = (0, k * (lie - 16 * q), k * (8 * q - lie * .4))


hangs = [Hang('Sack', tuple(top + [.01, -.32, -.10]), stiff=900, weight=.5, drag=24, wind=.1, most=7, push=two.ball(R, 'Chest', (0, .80, .02), .200))]
L, Rr = (at['Hand' + q] + R.palm[q[1]] for q in ('.L', '.R'))
two.build(HERE, 'goblin', m, s, table, {'Cast.L': ('Hand.L', L), 'Cast.R': ('Hand.R', Rr), 'Mouth': ('Head', (0, 1.108, .124)), 'Back': ('Chest', (0, .87, -.10)), 'HeadTop': ('Head', (0, 1.33, .02))},
          dict(height=1.2, shoulder=.90, radius=.24, mass=32), bare=('Knife',), hangs=hangs, also=ears)
