"""Unicorn, an old wild one. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Lean: high withers, hollow back, sharp hips, drawn-up flank. Pale grey with darker legs, unkempt silver mane, beard of a goat, cloven hoofs with long hair above them, plain horn of bone."""
import pathlib
import sys
from math import cos, radians, sin

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import finish
import four
import horned
import mount
from rig import Rig
from shape import Model, color, mix, oval, ring, tube

GREY, LIGHT, SHADE, BELLY, SILVER, LEG = color(139, 134, 125), color(156, 151, 141), color(112, 107, 100), color(124, 118, 109), color(190, 187, 178), color(84, 79, 75)
NOSE, HOOF, EYE, INNER, MOUTH, TEETH, BONE = color(82, 76, 74), color(64, 58, 52), color(20, 16, 15), color(134, 112, 102), color(76, 48, 46), color(188, 176, 148), color(178, 164, 134)

SIZE = 1.45 / 1.50  # drawn as large as the horse, scaled below
O, TILT = np.array([1.000, 2.000]), radians(52)  # poll (z, y) and how steep the head hangs


def on(s, h, x=None):
    """Point of the head, s along it from the poll, h above it: (z, y) or (x, y, z)."""
    z, y = O + s * np.array([cos(TILT), -sin(TILT)]) + h * np.array([sin(TILT), cos(TILT)])
    return (z, y) if x is None else (x, y, z)


J = {'Hips': (None, (0, 1.245, -.470)), 'Spine': ('Hips', (0, 1.270, -.195)), 'Chest': ('Spine', (0, 1.270, .145)), 'Belly': ('Spine', (0, .97, .24)), 'Neck': ('Chest', (0, 1.310, .560)), 'Neck2': ('Neck', (0, 1.620, .785)),
     'Head': ('Neck2', on(.030, -.085, 0.)), 'Jaw': ('Head', on(.135, -.120, 0.)), 'Tail': ('Hips', (0, 1.385, -.735)), 'Tail2': ('Tail', (0, 1.010, -.840))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Ear' + s: ('Head', on(.025, .008, m * .048)),
          'Shoulder' + s: ('Chest', (m * .105, 1.380, .345)), 'Upper' + s: ('Shoulder' + s, (m * .148, 1.063, .580)), 'Fore' + s: ('Upper' + s, (m * .142, .874, .398)),
          'Cannon' + s: ('Fore' + s, (m * .130, .489, .437)), 'ForeFoot' + s: ('Cannon' + s, (m * .128, .163, .430)),
          'Thigh' + s: ('Hips', (m * .110, 1.220, -.515)), 'Shin' + s: ('Thigh' + s, (m * .160, .945, -.360)), 'Hock' + s: ('Shin' + s, (m * .128, .593, -.711)), 'Foot' + s: ('Hock' + s, (m * .128, .170, -.658))}
FRONT, HIND = (.128, .541), (.128, -.554)

m = Model(67)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)

BARREL = ((0, 0), (.02, .17), (.12, .56), (.32, .92), (.54, 1), (.79, .74), (.96, .28), (1, 0))
GIRTH = ((0, 0), (.02, .13), (.13, .48), (.32, .86), (.54, 1), (.78, .62), (.95, .25), (1, 0))
CROUP = ((0, 0), (.02, .20), (.12, .66), (.27, 1.02), (.52, .94), (.78, .68), (.95, .28), (1, 0))
NECK = ((0, 0), (.02, .22), (.14, .54), (.36, .86), (.60, 1), (.82, .80), (.95, .42), (1, 0))
trunk = [((-.755, 1.300), (-.735, 1.060), .068, CROUP), ((-.705, 1.395), (-.705, .950), .164, CROUP), ((-.575, 1.462), (-.570, .900), .222, CROUP), ((-.405, 1.488), (-.390, .905), .232, CROUP), ((-.205, 1.422), (-.190, .912), .204, BARREL), ((.010, 1.376), (.010, .842), .244, BARREL),
         ((.200, 1.410), (.205, .776), .236, GIRTH), ((.330, 1.496), (.355, .766), .206, GIRTH), ((.420, 1.532), (.455, .800), .194, GIRTH), ((.520, 1.536), (.670, .925), .164, GIRTH), ((.610, 1.606), (.775, 1.150), .118, NECK),
         ((.730, 1.738), (.848, 1.360), .092, NECK), ((.850, 1.868), (.920, 1.535), .077, NECK), ((.956, 1.966), (1.000, 1.700), .068, NECK)]
base = [{'Hips': 1}, {'Hips': 1}, {'Hips': 1}, mix('Hips', 'Spine', .25), mix('Hips', 'Spine', .8), mix('Spine', 'Chest', .35), mix('Spine', 'Chest', .8), {'Chest': 1}, {'Chest': 1}, mix('Chest', 'Neck', .4), {'Neck': .85, 'Neck2': .15}, mix('Neck', 'Neck2', .6), mix('Neck2', 'Head', .25), mix('Neck2', 'Head', .75)]
sag = [0, 0, 0, .25, .65, .8, .6, .25, 0, 0, 0, 0, 0, 0]
rows, weights = [], []
for i, (a, b, w, out) in enumerate(trunk):
    r = ring(a, b, w, out); n = len(r); q = []
    for k in range(n):
        j = min(k, n - k); share = sag[i] * max(0., (out[j][0] - .42) / .58) ** .8
        q.append({b_: x * (1 - share) for b_, x in base[i].items()} | ({'Belly': share} if share else {}))
        if i == 4 and j in (3, 4): r[k, 0] *= .88   # hollow of the flank
        if i == 3 and j == 2: r[k] *= (1.16, 1, 1)  # point of the hip
        if i in (7, 8) and 1 < j < 5: r[k, 2] += .045 * (j - 1) / 3
        if i == 9 and j in (4, 5): r[k, 0] *= 1.10  # point of the shoulder
        if 0 < j < n // 2: r[k] += m.rng.uniform(-.006, .006, 3)
    rows.append(r); weights.append(q)


def coat(c, n, i):
    y, z = c[1], c[2]
    if n[1] < -.45 and z < .50: return BELLY * .9, 1
    if i >= 9: return (LIGHT * .96 if n[1] > .15 else SHADE * 1.08 if n[2] > .5 else GREY), 1
    if n[1] > .80: return SHADE, 1  # dark line along the back
    return (LIGHT if n[1] > .30 else GREY if y > 1.12 else SHADE * 1.12), 1


m.shell('Body', rows, weights, coat, caps=(.012, .006))

crest = [(.475, 1.518), (.525, 1.534), (.610, 1.602), (.730, 1.734), (.850, 1.864), (.952, 1.960), (1.012, 2.008)]
hold = [{'Chest': 1}, mix('Chest', 'Neck', .4), {'Neck': .85, 'Neck2': .15}, mix('Neck', 'Neck2', .6), mix('Neck2', 'Head', .25), mix('Neck2', 'Head', .75), {'Head': 1}]
strand = lambda c, n, i: (SILVER * (1.10 if n[1] > .5 else (.78, 1.0, .88)[i % 3]), 1)
mount.fall(m, crest, hold, 13, ((0, .05), (.09, .17), (.20, .33), (.45, .40), (.80, .30), (.92, .20), (1, .06)), strand, high=.034, ragged=(.62, 1.10))
m.shell('Forelock', [[on(s, h, x), on(s + .004, g, x * .7), on(s + .004, g, -x * .6), on(s, h, -x)] for s, h, g, x in ((-.004, -.012, .024, .030), (.035, -.004, .032, .030), (.072, .002, .026, .020))] + [[on(.098, .014, .006)]], {'Head': 1}, flat(SILVER * .9, 1))

SKULL = ((0, 0), (.0, .44), (.18, .92), (.50, 1), (.84, .74), (1, .34), (1, 0))
skull = [((-.020, -.048), (.055, -.170), .046), ((.036, .008), (.105, -.218), .072), ((.118, .019), (.178, -.230), .092), ((.215, .010), (.258, -.196), .080), ((.330, -.010), (.346, -.122), .054), ((.430, -.016), (.436, -.088), .043),
         ((.510, -.008), (.512, -.084), .050), ((.568, -.020), (.560, -.084), .046), ((.594, -.048), (.580, -.084), .030)]


def face(c, n, i):
    under = n @ [0, -cos(TILT), -sin(TILT)]
    if under > .85 and i > 3: return MOUTH, 0
    if i > 5: return NOSE, 1
    if i == 5: return GREY * .45 + NOSE * .5, 1
    if under > .5: return SHADE, 1
    return (LIGHT if n[1] > .5 else GREY if i < 3 else SHADE * 1.12), 1


m.shell('Head', [ring(on(*a), on(*b), w, SKULL) for a, b, w in skull], {'Head': 1}, face, rough=.0015, caps=(0, .004))
JAW = ((0, 0), (0, .92), (.55, 1), (1, .55), (1, 0))
jaw = [((.205, -.100), (.215, -.204), .051), ((.315, -.092), (.320, -.166), .043), ((.410, -.076), (.413, -.134), .037), ((.487, -.070), (.487, -.126), .040), ((.540, -.070), (.536, -.124), .038), ((.570, -.072), (.563, -.110), .026)]
m.shell('Jaw', [ring(on(*a), on(*b), w, JAW) for a, b, w in jaw], {'Jaw': 1}, lambda c, n, i: (MOUTH, 0) if n @ [0, cos(TILT), sin(TILT)] > .8 else (NOSE if i > 2 else SHADE * .85, 1), rough=.001)
for bone, h, d, row in (('Head', -.084, -.014, ((.536, .023), (.556, .017))), ('Jaw', -.086, .013, ((.513, .024), (.533, .021)))):
    m.shell('Teeth', [[on(s, h - d * .5, w), on(s + .002, h + d, w * .9), on(s + .002, h + d, -w * .9), on(s, h - d * .5, -w)] for s, w in row], {bone: 1}, flat(TEETH))
four.patch(m, 'Head', on, [(.214, -.068), (.190, -.082), (.156, -.077), (.132, -.052), (.155, -.034), (.190, -.038)], (.0015, .002), SHADE * .55, 1, 'Lids')
four.patch(m, 'Head', on, [(.201, -.064), (.184, -.071), (.162, -.068), (.147, -.052), (.162, -.043), (.186, -.047)], (.0035, .005), EYE, 0, 'Eyes')
four.patch(m, 'Head', on, [(.548, -.046), (.532, -.054), (.518, -.040), (.532, -.026)], (.002, .0025), NOSE * .4, 0, 'Nostrils')

# beard of a goat, from the chin and the edge of the jaw
hair = lambda c, n, i: (SILVER * (.62, .78, .86)[i % 3], 1)
tuft = [(.345, .012, .012, 0), (.375, .075, .017, .004), (.405, .055, .021, .008), (.435, .135, .024, .004), (.462, .110, .025, -.004), (.490, .205, .024, -.004), (.515, .120, .020, .004), (.535, .030, .012, 0)]
m.shell('Beard', [[(w, y + .014, z), (w * 1.05 + x, y - a * .45, z - a * .10), (x * 1.5, y - a, z - a * .30), (-w * 1.05 + x, y - a * .45, z - a * .10), (-w, y + .014, z)] for (z, y), a, w, x in [(on(s, -.112), a, w, x) for s, a, w, x in tuft]], {'Jaw': 1}, hair, rough=.001)

# horn: plain bone, a little bent, out of the brow
root, way = np.array(on(.128, -.012, 0.)), np.array([0, sin(radians(47)), cos(radians(47))]); lift = np.array([0, cos(radians(47)), -sin(radians(47))]); LONG = .70
spike = [(0, .040, 0), (.05, .034, 0), (.19, .029, -.005), (.35, .0235, -.009), (.51, .0170, -.008), (.64, .0095, -.002)]
TIP = root + way * LONG + lift * .004
m.shell('Horns', tube([root + way * a + lift * c + np.array([.003 * (i % 2), 0, 0]) for i, (a, _, c) in enumerate(spike)] + [TIP], [r for _, r, _ in spike], 6, up=(1, 0, 0)), {'Head': 1}, lambda c, n, i: (BONE * (.56, .80, .92, 1., 1.04, .92)[i], 0), rough=.0008, hold=(0, 5))

ear = [(0, .017, .015, .30, 0), (.044, .028, .025, .62, .005), (.100, .030, .025, .66, .009), (.150, .017, .015, .58, .008), (.188, 0, 0, 0, .008)]  # along, half width, depth, fold, bent forward
stem, up = np.array(on(.018, -.004, .046)), np.array([.34, .93, -.10]); up /= np.linalg.norm(up); f = np.array([.45, 0, .89]); f -= up * (f @ up); f /= np.linalg.norm(f); r = np.cross(up, f)
m.shell('Ears', [[stem + up * a + f * (b - d), stem + up * a + f * b + r * w, stem + up * a + f * (b - d * q), stem + up * a + f * b - r * w] if w else [stem + up * a + f * b] for a, w, d, q, b in ear],
        [{'Head': .5, 'Ear.L': .5}] + [{'Ear.L': 1}] * 4, lambda c, n, i: ((LEG * 1.2 if i > 2 else GREY) if n @ f < .1 else INNER * (.55, .75, .80, .5)[i], 1), mirror=True)

# a thin tail that carries its long hair low
swish = lambda c, n, i: ((GREY if i < 2 else SILVER * (1. if n[1] > .4 else .86)) * (1.05 if i % 2 else .92), 1)
hang = [(1.395, -.712, .034, .030), (1.365, -.785, .029, .027), (1.230, -.845, .026, .025), (1.010, -.858, .040, .034), (.800, -.856, .050, .040), (.620, -.862, .034, .028)]
down = [mix('Hips', 'Tail', .3), {'Tail': 1}, {'Tail': 1}, mix('Tail', 'Tail2', .5), {'Tail2': 1}, {'Tail2': 1}, {'Tail2': 1}]
m.shell('Tail', [oval(0, y, z, a, b, 6) for y, z, a, b in hang] + [np.array([[-.010, .440, -.872]])], down, swish, rough=.004)
for x, zs, end in ((.034, -.888, .600), (-.036, -.872, .530)):
    mount.lock(m, 'Locks', [(x * .5, 1.060, zs * .985), (x, .920, zs), (x * 1.15, .760, zs), (x * .9, end, zs + .012)], (.018, .028, .020), [mix('Tail', 'Tail2', .4), {'Tail2': 1}, {'Tail2': 1}, {'Tail2': 1}], swish, n=4, flat=.8)


def leg(c, n, i):
    x, y, z = c; knee = .62 if z > 0 else .74
    if y > knee: return (GREY if y > .98 else GREY * .92 if n[0] * x > -.02 else SHADE), 1
    return (SHADE * .84 if y > knee - .12 else LEG * (1.1 if y > .2 else .9)), 1


thin = lambda rows: [oval(x * .91, y, z, a * q, b * q, *more) for x, y, z, a, b, *more in rows for q in (.90 if y > .55 else .94,)]
fore = [(.085, 1.390, .350, .035, .060), (.132, 1.245, .395, .062, .118, 6, 12), (.172, 1.065, .458, .072, .126, 6, 6), (.162, .920, .428, .060, .108), (.150, .770, .420, .046, .068), (.144, .605, .436, .034, .045), (.142, .500, .447, .043, .052),
        (.140, .410, .437, .026, .034), (.140, .250, .432, .024, .031), (.140, .167, .430, .034, .042), (.140, .052, .479, .026, .032)]
hind = [(.065, 1.360, -.515, .030, .065), (.130, 1.235, -.545, .060, .145, 6, 24), (.184, 1.080, -.525, .082, .200, 6, 22), (.176, .930, -.500, .064, .164, 6, 10), (.156, .790, -.590, .047, .106, 6, 14), (.146, .680, -.664, .034, .058, 6, 22), (.141, .590, -.711, .041, .057, 6, 10),
        (.140, .495, -.694, .029, .038), (.140, .260, -.668, .026, .034), (.140, .175, -.658, .035, .043), (.140, .052, -.614, .026, .032)]

m.shell('Legs', thin(fore), horned.FORE, leg, rough=.002, mirror=True); m.shell('Legs', thin(hind), horned.REAR, leg, rough=.002, mirror=True)
for y, z, up_, foot in ((.215, .400, 'Cannon.L', 'ForeFoot.L'), (.225, -.690, 'Hock.L', 'Foot.L')):  # long hair behind the fetlock
    m.shell('Fetlocks', tube([(.128, y + .060, z + .020), (.128, y - .030, z - .008), (.129, y - .130, z - .008)], (.016, .033), 4, up=(1, 0, 0), flat=.8), [{up_: 1}, mix(up_, foot, .6), {foot: 1}], lambda c, n, i: (LEG * (1.25, 1.55)[i], 1), rough=.002, mirror=True)
four.hooves(m, FRONT, HIND, .050, .130, .088, flat(HOOF))

for ss in m.parts.values():
    for s in ss: s['v'] = s['v'] * SIZE
J = {k: (p, tuple(SIZE * x for x in at)) for k, (p, at) in J.items()}; FRONT, HIND = (tuple(SIZE * x for x in a) for a in (FRONT, HIND)); at = lambda p: tuple(float(SIZE * x) for x in p)

rig = Rig(J, four.legs(FRONT, HIND))
style = mount.Style(size=1.45, rig=rig, walk=(1.142, 32, 20 / 32, .090), run=(3.0, 14, .25, .18), drop=(.05, .06), graze=(11, 82, 34, -76), dead=((0, 0, 0), (0, 2, 0), (10, 0, 6)), lift=.32, ear=.9, tall=True, calm=.8, nod=1.2, carry=(9, 4, -6), tugs=(.12, .40, .60, .78), tail=-.5, flop=(16, 3), reach=(.035, .02))
anchors = {'Cast.L': ('Head', at(on(.51, -.05, .058))), 'Cast.R': ('Head', at(on(.51, -.05, -.058))), 'Mouth': ('Head', at(on(.560, -.086, 0.))), 'HornTip': ('Head', at(TIP)), 'Back': ('Spine', at((0, 1.400, -.14))), 'HeadTop': ('Head', at((0, 2.330, 1.10))),
           'Hoof.L': ('Foot.L', at((.128, .025, -.625))), 'Hoof.R': ('Foot.R', at((-.128, .025, -.625)))}
if __name__ == '__main__': finish.build(HERE, 'unicorn', m, rig, mount.unicorns, style, anchors, dict(height=1.98, shoulder=1.45, radius=.45, mass=400), held=('Lids', 'Teeth', 'Mane', 'Forelock', 'Nostrils', 'Tail', 'Locks', 'Beard'))
