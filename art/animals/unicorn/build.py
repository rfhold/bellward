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
import masses
import herd
import prowl
from motion import K, bump, smooth
from rig import Rig
from shape import Model, color, mix, oval, ring, tube

GREY, LIGHT, SHADE, BELLY, SILVER, LEG = color(139, 134, 125), color(156, 151, 141), color(112, 107, 100), color(124, 118, 109), color(190, 187, 178), color(84, 79, 75)
NOSE, HOOF, EYE, INNER, MOUTH, TEETH, BONE = color(82, 76, 74), color(64, 58, 52), color(20, 16, 15), color(134, 112, 102), color(76, 48, 46), color(188, 176, 148), color(178, 164, 134)

SIZE = 1.45 / 1.50  # drawn as large as the horse, scaled below
O, TILT = np.array([1.000, 2.000]), radians(52)  # poll (z, y) and how steep the head hangs


def there(s, h, x=None):
    """Point of the head, s along it from the poll, h above it: (z, y) or (x, y, z)."""
    z, y = O + s * np.array([cos(TILT), -sin(TILT)]) + h * np.array([sin(TILT), cos(TILT)])
    return (z, y) if x is None else (x, y, z)


BIG, LIPS = 1.06, np.array(there(.560, -.086))   # the head is larger than life; it grows about the mouth, so the bite stays where it was
def on(s, h, x=None):
    z, y = LIPS + BIG * (np.array(there(s, h)) - LIPS)
    return (z, y) if x is None else (x * BIG, y, z)


J = {'Hips': (None, (0, 1.245, -.470)), 'Spine': ('Hips', (0, 1.270, -.195)), 'Chest': ('Spine', (0, 1.270, .145)), 'Neck': ('Chest', (0, 1.310, .560)), 'Mane': ('Neck', (0, 1.7, 0.7)), 'Neck2': ('Neck', (0, 1.620, .785)),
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
sag = [0] * 14
WIDE, HIGH, LOW = (0.95, 0.92, 0.92, 0.9, 0.8, 0.84, 0.92, 1.0, 1.04, 1.02, 1.02, 1.0, 1.0, 1.0), (0, 0, 0, 0, 0, 0, 0, 0.012, 0.025, 0.035, 0.04, 0.04, 0.035, 0.02), (0, 0, 0, -0.03, -0.09, -0.08, -0.02, 0.02, 0.03, 0.02, 0, 0, 0, 0)   # where the mass sits: share of the width, and how far back and belly stand out
trunk = [((a[0], a[1] + u), (b[0], b[1] - d), w * k, out) for (a, b, w, out), k, u, d in zip(trunk, WIDE, HIGH, LOW)]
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

crest = [(.440, 1.535), (.515, 1.566), (.606, 1.642), (.724, 1.774), (.842, 1.902), (.940, 1.996), (.992, 2.040)]
hold = [{'Chest': 1}, mix('Chest', 'Neck', .4), {'Neck': .85, 'Neck2': .15}, mix('Neck', 'Neck2', .6), mix('Neck2', 'Head', .25), mix('Neck2', 'Head', .75), {'Head': 1}]
strand = lambda c, n, i: (SILVER * (1.10 if n[1] > .5 else (.78, 1.0, .88)[i % 3]), 1)
mount.fall(m, crest, hold, 10, ((0, .20), (.12, .48), (.30, .70), (.60, .66), (.85, .48), (1, .16)), strand, high=.080, thick=.052, slant=-.52, ragged=(.50, 1.16))
mount.fall(m, crest, hold, 7, ((0, .12), (.20, .36), (.60, .40), (1, .12)), strand, side=1, high=.050, thick=.044, slant=-.62, ragged=(.45, 1.10))   # some of it blown over to the other side
m.shell('Forelock', [[on(s, h, x), on(s + .004, g, x * .7), on(s + .004, g, -x * .6), on(s, h, -x)] for s, h, g, x in ((-.004, -.012, .024, .030), (.035, -.004, .032, .030), (.072, .002, .026, .020))] + [[on(.098, .014, .006)]], {'Head': 1}, flat(SILVER * .9, 1))

masses.muscle(m, 'Muscles', 'Body', 1.190, -.500, .260, .190, .046, [{'Hips': .5, 'Thigh.L': .5}] * 3, lambda c, n, i: (LIGHT if n[1] > .35 else GREY if n[1] > -.2 else SHADE, 1), tilt=-16)
masses.muscle(m, 'Muscles', 'Body', 1.225, .400, .290, .130, .046, [{'Chest': .5, 'Shoulder.L': .5}] * 3, lambda c, n, i: (LIGHT if n[1] > .35 else GREY if n[1] > -.2 else SHADE, 1), tilt=-22)
masses.locks(m, 'Mane', crest, hold, ((.10, -1, .60, .085, .045), (.30, -1, .80, .095, .060), (.52, -1, .74, .095, .060), (.74, -1, .60, .085, .050)), strand, loose='Mane', sweep=-.55, lift=.085)
masses.stream(m, 'Mane', crest, hold, ((.02, 1, .34, .060, .16, .10), (.10, -1, .66, .092), (.20, 1, .44, .062, .20, .12), (.28, -1, .46, .070, .70, .20), (.38, -1, .80, .096), (.46, 1, .52, .066, .14, .16), (.54, -1, .52, .070, .62, .36), (.64, 1, .36, .052, .24, .06), (.70, -1, .72, .078, .30, .40), (.80, -1, .44, .052, .66, .16), (.88, 1, .30, .040, .10, .20), (.95, -1, .28, .044, .40, .30)), strand, loose='Mane')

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
spike = [(-.06, .062, 0), (.05, .054, 0), (.19, .045, -.005), (.35, .035, -.009), (.51, .024, -.008), (.64, .012, -.002)]
TIP = root + way * LONG + lift * .004
m.shell('Horns', tube([root + way * a + lift * c + np.array([.003 * (i % 2), 0, 0]) for i, (a, _, c) in enumerate(spike)] + [TIP], [r for _, r, _ in spike], 6, up=(1, 0, 0)), {'Head': 1}, lambda c, n, i: (BONE * (.56, .80, .92, 1., 1.04, .92)[i], 0), rough=.0008, hold=(0, 5))

ear = [(0, .017, .015, .30, 0), (.044, .028, .025, .62, .005), (.100, .030, .025, .66, .009), (.150, .017, .015, .58, .008), (.188, 0, 0, 0, .008)]  # along, half width, depth, fold, bent forward
stem, up = np.array(on(.018, -.004, .046)), np.array([.34, .93, -.10]); up /= np.linalg.norm(up); f = np.array([.45, 0, .89]); f -= up * (f @ up); f /= np.linalg.norm(f); r = np.cross(up, f)
m.shell('Ears', [[stem + up * a + f * (b - d), stem + up * a + f * b + r * w, stem + up * a + f * (b - d * q), stem + up * a + f * b - r * w] if w else [stem + up * a + f * b] for a, w, d, q, b in ear],
        [{'Head': .5, 'Ear.L': .5}] + [{'Ear.L': 1}] * 4, lambda c, n, i: ((LEG * 1.2 if i > 2 else GREY) if n @ f < .1 else INNER * (.55, .75, .80, .5)[i], 1), mirror=True)

# a thin tail that carries its long hair low
swish = lambda c, n, i: ((GREY if i < 2 else SILVER * (1. if n[1] > .4 else .86)) * (1.05 if i % 2 else .92), 1)
hang = [(1.395, -.712, .040, .034), (1.375, -.800, .030, .028), (1.240, -.880, .024, .024), (1.010, -.905, .024, .024), (.840, -.905, .070, .064), (.660, -.900, .092, .084)]   # bare like a lion's, with a heavy tuft
down = [mix('Hips', 'Tail', .3), {'Tail': 1}, {'Tail': 1}, mix('Tail', 'Tail2', .5), {'Tail2': 1}, {'Tail2': 1}, {'Tail2': 1}]
m.shell('Tail', [oval(0, y, z, a, b, 6) for y, z, a, b in hang] + [np.array([[-.010, .400, -.900]])], down, swish, rough=.004)
for x, zs, end in ((.066, -.935, .520), (-.070, -.915, .450)):
    mount.lock(m, 'Locks', [(x * .4, .900, zs * .985), (x, .800, zs), (x * 1.15, .680, zs), (x * .9, end, zs + .012)], (.030, .050, .036), [mix('Tail', 'Tail2', .4), {'Tail2': 1}, {'Tail2': 1}, {'Tail2': 1}], swish, n=4, flat=.8)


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


# ---- movement

CURL = dict(LF=.90, LH=.60)     # drawn in a little where it lies: a stretched leg would dip into a slope
HOME = dict(neck=(-13,), neck2=(17,), head=(23,), tail=(10,), tail2=(-6,))   # the neck is bent like a bow and the chin drawn in, so the horn points at whoever comes
HORN, HOOF = at(TIP), at((.128, .025, -.625))
LANCE, LIGHT_UP, GROUND = (.0028, 1.0047, 2.1954), (0., 2.7418, .5567), (0., .0061, 1.5406)   # where the tip of the horn is at the thrust, at the flash and while it heals, from the rules
SOFT = dict(Mane=(-20, 18), Tail2=(16, -16))
LASHES = lambda t, m=1: [(t, dict(tail=(16, 16 * m), tail2=(10, 26 * m))), (t + .22, dict(tail=(20, -20 * m), tail2=(16, -34 * m))), (t + .50, dict(tail=(10, 4 * m), tail2=(-6, 10 * m)))]
merge = lambda *keys: sorted((k for q in keys for k in q), key=lambda k: k[0])


def staring():
    """It does not rest a leg like a horse. It stands gathered and stares, the tail beats like a lion's; it scrapes the ground twice with the horn already down, and tears the head up again."""
    keys = merge([(0, dict(ears=(0, 0))), (.60, dict(at=(0, -.010, .006), neck=(-16, 9), neck2=(18, 10), head=(23, 8), ears=(-6, -6))), (1.30, dict(at=(0, -.010, .006), neck=(-16, 10), neck2=(18, 11), head=(24, 9), ears=(-6, 34))), (1.55, dict(neck=(-12, -9), neck2=(17, -10), head=(23, -8), ears=(30, -4))), (2.05, dict(at=(0, -.012, -.004), neck=(-13, -10), neck2=(17, -11), head=(24, -9), RF=(0,) * 6, ears=(44, 44))),
                  (2.30, dict(at=(.012, -.034, -.030), hips=(-3, 0, 1), chest=(3, 0, 0), neck=(8, 0), neck2=(20, 0), head=(34, 0), RF=(0, .13, .13, 26, 40, -10)))], *[[(2.42 + d, dict(RF=(0, .004, .17, 0, 6, -12))), (2.62 + d, dict(RF=(0, .004, -.06, 30, 6, 8), at=(.012, -.040, -.012), neck=(12, 0), head=(36, 0))), (2.76 + d, dict(RF=(0, .10, .0, 44, 44, 0), at=(.012, -.034, -.030), neck=(8, 0)))] for d in (0, .46)],
                 [(3.42, dict(RF=(0,) * 6, at=(0, -.010, .0), hips=(0, 0, 0), chest=(-2, 0, 0), neck=(-30, 5), neck2=(8, 4), head=(10, 0, -9), ears=(10, 10))), (3.72, dict(neck=(-20, -3), neck2=(16, -3), head=(24, 0, 5), chest=(0, 0, 0))), (4.3, dict(at=(0, -.006, 0), ears=(-4, 8))), (5., {})], LASHES(.75), LASHES(1.6, -1), LASHES(3.5))
    return prowl.play(keys, 5., home=HOME, loop=True)


def cropping():
    """It takes a mouthful as if it stole it: the head goes down for a moment, comes up and chews while the horn swings from side to side."""
    up = dict(at=(0, -.012, 0), hips=(0, 0, 0), chest=(0, 0, 0), neck=(-6, 0), neck2=(16, 0), head=(20, 0), LF=(0, 0, .10, 0, 0, -5), RF=(0, 0, -.06, 0, 0, 3), LH=(0, 0, -.03), RH=(0, 0, .05), ears=(-6, -6), jaw=(2,)); low = dict(at=(0, -.030, .03), hips=(2, 0, 0), chest=(8, 0, 0), neck=(88, 0), neck2=(34, 0), head=(-77, 0, 0), ears=(20, 20))
    chew = lambda t, n: [(t + .13 * i, dict(jaw=((2, 9)[i % 2], 0, (3, -3)[i % 2]))) for i in range(n)]
    keys = merge([(0, up), (.34, up | low | dict(jaw=(12,))), (.46, up | low | dict(jaw=(2,), neck=(87, 4))), (.58, up | low | dict(neck=(80, -8), head=(-68, -4, -10))), (.92, up | dict(neck=(-9, 12), neck2=(16, 10), head=(20, 9))), (1.5, up | dict(neck=(-9, 12), neck2=(16, 11), head=(21, 10), ears=(-6, 26))), (1.85, up), (2.22, up | low | dict(jaw=(12,), neck=(88, -6))), (2.34, up | low | dict(jaw=(2,), neck=(87, -8))), (2.46, up | low | dict(neck=(80, 6), head=(-68, 4, 10))), (2.8, up | dict(neck=(-10, -10), neck2=(16, -9), head=(20, -9))), (3.45, up | dict(neck=(-10, -10), neck2=(16, -10), head=(21, -9), ears=(28, -6))), (4., up)], chew(1.0, 6), chew(2.9, 7), LASHES(1.1), LASHES(3.0, -1))
    return prowl.play(keys, 4., loop=True)


WALK, RUN = (1.142, 32), (3.0, 14)


def stepping():
    """It does not walk as a horse walks: foreleg and hind leg go across, two and two, the knees come up high and each pair hangs for a moment, so it seems to push the ground away. The horn stays level."""
    sp = herd.spans(32, 18 / 32, 0, .5, .53, .03); two = lambda a, x, y: [(a, x), (a + .25, y), (a + .5, x), (a + .75, y)]
    return prowl.gait(style, *WALK, sp, (.215, .130), dict(at=two(.13, (0, -.056, .004), (0, -.010, -.004)), hips=[(.13, (-1, -2, 1.6)), (.38, (.8, 0, 0)), (.63, (-1, 2, -1.6)), (.88, (.8, 0, 0))], chest=[(.13, (.5, 2, -1.2)), (.63, (.5, -2, 1.2))], neck=two(.18, (-9, 0), (-15, 0)), neck2=two(.22, (18, 0), (15, 0)), head=two(.22, (21, 0), (27, 0)),
        ears=[(.1, (8, 2)), (.6, (2, 8))], tail=[(.10, (18, -8)), (.60, (18, 8))], tail2=[(.25, (2, -18)), (.75, (2, 18))]), reach=dict(LF=.035, RF=.035, LH=.03, RH=.03), wide=dict(LF=-.03, RF=-.03, LH=-.03, RH=-.03), back=((24, 54), (22, 50)), blade=9., fold=84, peak=(.44, .5))


def bounding():
    """More deer than horse: both hind legs push almost at once, it hangs long and stretched, catches itself on the forelegs and gathers again; the neck lies out ahead and the horn hardly moves."""
    sp = herd.spans(14, 3 / 14, 0, .07, .50, .57)
    return prowl.gait(style, *RUN, sp, (.27, .25), dict(at=[(.08, (0, -.100, .01)), (.30, (0, .025, .0)), (.50, (0, -.110, -.004)), (.64, (0, -.105, -.01)), (.88, (0, -.010, .005))], hips=[(.08, (-9, 0, .8)), (.34, (-2, 0, 0)), (.62, (7.5, 0, -.8)), (.88, (1, 0, 0))], spine=[(.10, (2.5, 0)), (.42, (-2.5, 0)), (.90, (6.5, 0))], chest=[(.12, (1.5, 0)), (.45, (-1, 0)), (.92, (3, 0))],
        neck=[(.05, (20, 0)), (.55, (27, 0))], neck2=[(.05, (10, 0)), (.55, (8, 0))], head=[(.05, (4, 0)), (.55, (-1, 0))], jaw=[(.2, (3,)), (.7, (7,))], ears=[(.1, (46, 46))], tail=[(.15, (46, 4)), (.65, (62, -4))], tail2=[(.35, (4, 8)), (.85, (26, -8))]),
        reach=dict(LF=.01, RF=.03, LH=.08, RH=.09), wide=dict(LF=-.034, RF=-.034, LH=-.026, RH=-.026), back=((36, 88), (34, 80)), blade=12., brief=(3, 3), fold=70, peak=(.42, .42))


def springing():
    """Off all four at once, back hollow, straight up, the horn lifted; it comes down on all four."""
    leg = lambda y, z, p, f, b=0: (0, y, z, p, f, b)
    keys = [(.18, dict(at=(0, -.120, -.03), hips=(-2, 0, 0), spine=(4, 0), neck=(-4, 0), neck2=(18, 0), head=(26, 0), ears=(30, 30), LF=(0,) * 6, RF=(0,) * 6, LH=(0,) * 6, RH=(0,) * 6)), (.30, dict(at=(0, .010, .02), hips=(-12, 0, 0), spine=(-3, 0), LF=leg(.10, .06, 50, 50), RF=leg(.06, .04, 44, 44))), (.3667, dict(at=(0, .130, .04), hips=(-12, 0, 0), spine=(-5, 0), neck=(-18, 0), neck2=(10, 0), head=(14, 0), tail=(30, 0), LF=leg(.32, .08, 80, 88, -6), RF=leg(.30, .06, 80, 84, -6), LH=leg(0, 0, 40, 0), RH=leg(0, 0, 40, 0))),
            (.51, dict(at=(0, .300, .03), hips=(1, 0, 0), spine=(5, 0), chest=(3, 0, 0), neck=(-2, 0), neck2=(16, 0), head=(18, 0), tail=(52, 0), tail2=(16, 0), LF=leg(.52, .14, 84, 104, -8), RF=leg(.50, .10, 84, 104, -8), LH=leg(.36, -.02, 84, -14), RH=leg(.34, -.06, 84, -14))), (.6667, dict(at=(0, .040, .02), hips=(5, 0, 0), spine=(0, 0), chest=(0, 0, 0), neck=(-10, 0), LF=leg(.05, .05, 0, 0, -6), RF=leg(0, .02, 0, 0, -6), LH=leg(.10, .02, 20, -4), RH=leg(.08, .0, 20, -4))), (.76, dict(at=(0, -.120, .02), hips=(0, 0, 0), spine=(5, 0), chest=(4, 0, 0), neck=(8, 0), neck2=(20, 0), head=(24, 0), tail=(26, 0), tail2=(24, 0), LF=leg(0, .05, 0, 0), RF=leg(0, .02, 0, 0), LH=leg(0, .02, 0, 0), RH=leg(0, 0, 0, 0))),
            (.88, dict(at=(0, .004, 0), neck=(-20, 0), head=(20, 0), LF=leg(.03, .02, 14, 16), LH=leg(0, .02, 0, 0))), (1., dict(LF=(0,) * 6, RF=(0,) * 6, LH=(0,) * 6))]
    return prowl.play(keys, 1., home=HOME)


def lancing():
    """The neck is wound up until the chin touches the breast, all of it sinks back on the hocks; the horn goes in from below with both hind legs behind it, a foreleg stamps down, and then it tears the horn up and aside."""
    e = mount.THRUST; keys = [(.10, dict(ears=(60, 60))), (.32, dict(at=(0, -.085, -.165), hips=(-6, 0, 0), spine=(6, 0), chest=(4, 0, 0), neck=(-6, 5), neck2=(26, 4), head=(46, 2), tail=(30, 0), tail2=(20, 0), LF=(0, .16, .03, 44, 66, -2), LH=(0,) * 6, RH=(0,) * 6)), (.40, dict(at=(0, -.095, -.150), neck=(4, 3), head=(46, 0), LF=(0, .14, .10, 24, 46, -8))),
            (e, dict(at=(0, -.06, .19), hips=(5, 0, 0), spine=(-3, 0), chest=(3, 0, 0), neck=(38, 0), neck2=(8, 0), head=(6, 0, 0), jaw=(10,), tail=(50, 0), tail2=(0, 0), LF=(0, 0, .24, 0, 0, -9), LH=(0, 0, 0, 26), RH=(0, 0, 0, 26))), (.60, dict(at=(0, -.06, .165), neck=(34, 2))), (.74, dict(at=(-.012, -.075, .075), hips=(-4, -3, 2), chest=(-4, -6, -3), neck=(-14, -16), neck2=(-2, -10), head=(-6, -6, -16), jaw=(14,), tail=(40, 12), tail2=(30, 20), LF=(0, 0, .24, 0, 0, 2), LH=(0, 0, 0, 14), RH=(0, 0, 0, 14))),
            (.92, dict(at=(0, -.03, .01), hips=(0, 0, 0), chest=(0, 0, 0), neck=(-22, 6), neck2=(12, 4), head=(22, 0, 6), jaw=(3,), LF=(0, .07, .10, 24, 30), LH=(0,) * 6, RH=(0,) * 6)), (1.04, dict(LF=(0,) * 6, ears=(40, 40))), (1.2, dict(ears=(0, 0)))]
    return prowl.play(herd.sure(style, keys, e, 'Head', HORN, LANCE, HOME), 1.2, home=HOME)


def warning():
    """The horn is down and does not leave you; the shoulders tread, the hind feet dig in one after the other, the tail beats."""
    base = dict(at=(0, -.075, -.050), hips=(-5, 0, 0), spine=(4, 0), chest=(4, 0, 0), neck=(16, 0), neck2=(22, 0), head=(36, 0), ears=(62, 62), jaw=(7,), tail=(34, 0), tail2=(14, 0), LF=(.04, 0, .13, 0, 0, -8), RF=(.04, 0, .06, 0, 0, -5), LH=(.03, 0, .02), RH=(.03, 0, -.05))
    dig = lambda t, leg, x, z, m: [(t, dict({leg: (x, 0, z)})), (t + .14, dict({leg: (x, .08, z + .05, 34)}) | dict(hips=(-4, 2 * m, 3 * m), chest=(4, -3 * m, -3 * m), neck=(16, -5 * m), head=(36, 0, 4 * m))), (t + .24, dict({leg: (x, 0, z + .07)})), (t + .42, dict({leg: (x, 0, z)}) | dict(at=(0, -.085, -.035)))]
    keys = merge([(0, base)], dig(.12, 'LH', .03, .02, 1), dig(1.05, 'RH', .03, -.05, -1), [(.80, base), (1.75, base), (2., base)], [(.35, dict(tail=(36, 22), tail2=(16, 30))), (.75, dict(tail=(36, -22), tail2=(16, -34))), (1.2, dict(tail=(36, 22), tail2=(16, 30))), (1.6, dict(tail=(36, -16), tail2=(16, -24)))])
    return prowl.play(keys, 2., loop=True)


def slashing():
    """Hit, it goes up and not back: the forefeet leave the ground, the horn cuts across at whoever did it."""
    keys = [(.09, dict(at=(.03, .02, -.05), hips=(-13, -2, 0), spine=(-2, 0), chest=(-4, 6, -4), neck=(-26, 16), neck2=(4, 12), head=(6, 6, 14), jaw=(18,), ears=(64, 64), LF=(0, .20, .05, 40, 56), RF=(0, .16, .04, 36, 50), tail=(34, 0))), (.21, dict(at=(-.02, -.03, -.02), hips=(-6, 0, 0), chest=(4, -8, 4), neck=(4, -22), neck2=(16, -12), head=(26, -8, -8), jaw=(8,), LF=(0, .05, .06, 6, 10), RF=(0, .02, .04, 4, 6))), (.29, dict(at=(-.01, -.075, .0), hips=(2, 0, 0), chest=(5, -2, 0), neck=(4, -8), LF=(0, 0, .05), RF=(0, 0, .03), tail=(20, 0), tail2=(20, 0))), (.40, dict(at=(0, -.02, 0), neck=(-16, 3), LF=(0, .03, .03, 12, 14), ears=(50, 50))), (.5333, dict(LF=(0,) * 6, RF=(0,) * 6))]
    return prowl.play(keys, 16 / 30, home=HOME)


def kneeling():
    """It will not fall. It goes down on one knee, holds the horn at you, the other knee gives; the horn sinks to the ground and it leans on it for a breath; then the hind legs let go and it rolls over."""
    knee = herd.kneel
    keys = [(.12, dict(at=(-.01, -.03, -.03), hips=(-3, 0, 0), chest=(-3, -3, 3), neck=(-26, -6), neck2=(4, -4), head=(6, 0, 8), jaw=(16,), ears=(50, 50), LF=(0,) * 6, RF=(0,) * 6)), (.32, dict(at=(.0, -.16, .03), hips=(8, 0, -3), chest=(4, 0, -3), neck=(2, 0), neck2=(20, 0), head=(28, 0, 0), jaw=(6,), LF=knee(.5), RF=(0, 0, .04, 0, 0, -6))), (.50, dict(at=(.0, -.30, .07), hips=(14, 0, -5), chest=(5, 0, -3), neck=(24, 2), neck2=(20, 0), head=(16, 0, 0), LF=knee(1.), RF=knee(.6), LH=(0, 0, 0, 10), RH=(0, 0, 0, 10))), (.70, dict(at=(.03, -.42, .08), hips=(10, 0, -18), chest=(4, 0, -5), neck=(28, 4), neck2=(14, 0), head=(4, 0, 0), LF=knee(1.), RF=knee(1.), LH=(0, 0, 0, 22), RH=(0, 0, 0, 22), tail=(20, 0)))]
    return herd.dying(keys, curl=CURL, roll=(.68, 1.20), home=HOME, limp=2.2, after=lambda p, t: p.add(Neck=(-6 * bump(t, .9, 1.28), 0), Tail=(12 * bump(t, .85, 1.28), 14 * bump(t, .85, 1.28))))


def recovering():
    """In one go: it props itself on the forelegs, tears the head up and is on its feet at once, the horn down again before the tail is still."""
    def more(p, t, T): p.add(Neck=(-14 * bump(t, .60, 1.25) + 20 * bump(t, 1.45, 2.25), 0), Neck2=(8 * bump(t, 1.45, 2.25), 0), Head=(8 * bump(t, .60, 1.2) + 16 * bump(t, 1.45, 2.25), 0), Tail2=(0, 26 * sin(6.2832 * 2.4 * (t - 1.4)) * bump(t, 1.35, T)))
    return herd.getting(four.rising_front, ((0, 0), (.50, .33), (.85, .54), (1.30, .80), (1.75, .93), (2.3, 1)), more, curl=CURL)


def lashing():
    """One hoof after the other: it swings the croup round, the right hind leg goes out low, the left one high and straight behind it, and it looks along its flank."""
    e = four.KICK
    keys = [(.12, dict(ears=(62, 62))), (.26, dict(at=(-.015, -.070, .01), hips=(-3, 4, 3), spine=(6, 3), chest=(4, 3, 0), neck=(20, 12), neck2=(18, 8), head=(20, 6), tail=(-4, 0), RH=(0, 0, 0, 20), LH=(0,) * 6)), (.38, dict(at=(-.01, .040, .045), hips=(12, 2, 0), chest=(-2, 0, 0), RH=(.02, .40, -.40, 88, 0), LH=(0, 0, 0, 34), neck=(30, 6))), (.45, dict(at=(0, .180, .02), hips=(22, -2, -4), RH=(.02, .36, -.24, 84, -10), LH=(-.02, .42, .06, 84, -12))),
            (e, dict(at=(0, .250, -.03), hips=(29, -4, -5), spine=(-6, -3), chest=(-9, 0, 0), neck=(38, -8), neck2=(14, -8), head=(14, -4), jaw=(12,), tail=(50, 0), tail2=(6, 0), RH=(.0, .40, .02, 80, -14), LH=(-.02, .80, -.66, 112, 0))), (.60, dict(at=(0, .24, -.02), hips=(28, -4, -4), LH=(-.02, .77, -.60, 108, 0), RH=(0, .34, .04, 74, -14))), (.76, dict(at=(0, .040, .01), hips=(9, 0, 0), spine=(2, 0), chest=(-2, 0, 0), neck=(6, -14), neck2=(12, -12), RH=(0, 0, .02, 0, 0), LH=(-.01, .30, -.10, 64, -12), tail=(40, 0))), (.90, dict(at=(0, -.075, .0), hips=(-4, 0, 0), spine=(5, 0), chest=(2, -5, 0), neck=(-10, -20), neck2=(10, -16), head=(18, -12), jaw=(3,), LH=(0,) * 6, tail=(16, 10), tail2=(20, 20))), (1.12, dict(at=(0, -.008, 0), neck=(-16, -6), RH=(0,) * 6, ears=(40, 40))), (1.4, dict(ears=(0, 0)))]
    return prowl.play(keys, 1.4, home=HOME)


def flashing():
    """The horn sinks to the ground and comes up like a blade that is drawn; the forefeet leave the ground for it, and it stands there upright and hangs."""
    e = mount.FLASH; paw = lambda y, z: (0, y, z, 40, 60, -4)
    keys = [(.16, dict(ears=(30, 30))), (.42, dict(at=(0, -.085, .02), hips=(3, 0, 0), spine=(4, 0), chest=(6, 0, 0), neck=(36, 0), neck2=(20, 0), head=(20, 0), ears=(50, 50), tail=(-2, 0), LF=(0,) * 6, RF=(0,) * 6)), (.56, dict(at=(0, -.09, .0), neck=(34, 0), LF=(0,) * 6, RF=(0,) * 6)), (e, dict(at=(0, .0, -.07), hips=(-15, 0, 0), spine=(-2, 0), chest=(-4, 0, 0), neck=(-28, 0), neck2=(-2, 0), head=(-6, 0), jaw=(16,), ears=(-6, -6), tail=(40, 0), tail2=(24, 0), LF=paw(.24, .07), RF=paw(.15, .04))), (.98, dict(at=(0, -.01, -.06), hips=(-13, 0, 0), chest=(-4, 0, 0), neck=(-26, 0), neck2=(0, 0), head=(-4, 0), jaw=(8,), LF=paw(.20, .07), RF=paw(.12, .04))),
            (1.12, dict(at=(0, -.065, .0), hips=(1, 0, 0), spine=(3, 0), chest=(3, 0, 0), neck=(-4, 0), neck2=(16, 0), head=(20, 0), jaw=(3,), LF=(0,) * 6, RF=(0,) * 6)), (1.26, dict(at=(0, -.005, 0), neck=(-18, 0))), (1.4, dict(ears=(0, 0)))]
    return prowl.play(herd.sure(style, keys, e, 'Head', HORN, LIGHT_UP, HOME), 1.4, home=HOME)


def healing():
    """It gives up its height: one knee goes to the ground, the neck bows, and the tip of the horn rests on the earth while it breathes."""
    a, b = mount.HEAL; knee = (.01, .014, -.16, 88, 96, 0); down = dict(at=(0, -.24, -.02), hips=(10, 0, 0), spine=(3, 0), chest=(6, 0, 0), neck=(58, 0), neck2=(20, 0), head=(4, 0), ears=(16, 16), tail=(4, 0), tail2=(-4, 0), LF=(.03, 0, .20, 0, 0, -10), RF=knee)
    keys = [(.16, dict(at=(0, -.02, .0), LF=(0,) * 6, RF=(0,) * 6)), (.40, dict(at=(0, -.10, -.02), hips=(5, 0, 0), neck=(16, 0), neck2=(22, 0), head=(20, 0), LF=(.03, 0, .20, 0, 0, -10), RF=(0, .05, -.04, 40, 44, 0)))]
    steps = [('LF', .10, .32, .03, .20, .06), ('LF', 3.30, 3.52, 0, 0, .06)]
    hold = prowl.pinned(style, keys + [(a, down)], a, 'Head', HORN, GROUND, HOME, steps=steps)[-1][1]; still = dict(hold); breath = lambda t, m: (t, still | dict(spine=(3 - .5 * m, 0), tail=(6, 12 * m), tail2=(-2, 18 * m), ears=(16 + 12 * m, 16 - 12 * m)))
    keys += [(a, still), breath(1.3, 1), breath(1.8, -1), breath(2.3, 1), (b, still), (3.12, dict(at=(0, -.10, -.03), hips=(4, 0, 0), chest=(2, 0, 0), neck=(6, 0), neck2=(22, 0), head=(26, 0), RF=(0, .06, -.05, 46, 50, 0))), (3.30, dict(RF=(0,) * 6, at=(0, -.03, -.01), neck=(-18, 0))), (3.6, {})]
    return prowl.play(keys, 3.6, steps, home=HOME)


GOES, HITS = .70, 1.75
def charging():
    """Until GOES it draws the neck back, lowers the horn and digs in with the hind legs. Then it is a lance: three strides flat along the ground, the horn level and still. It drives the horn in and up, runs out in three short steps and lifts the head."""
    low = dict(neck=(31, 0), neck2=(14, 0), head=(-6, 0)); part = .95 / 3; sp = herd.spans(12, 2.5 / 12, 0, .10, .46, .56); run = prowl.gait(style, 3.2, 12, sp, (.20, .20), dict(at=[(.08, (0, -.115, .01)), (.36, (0, -.075, .0)), (.62, (0, -.110, -.01)), (.88, (0, -.080, .0))], hips=[(.08, (-6, 0, 0)), (.62, (6, 0, 0))], spine=[(.12, (2, 0)), (.40, (-3, 0)), (.90, (6, 0))], chest=[(.40, (-1, 0)), (.90, (3, 0))],
        neck=[(0, low['neck'])], neck2=[(0, low['neck2'])], head=[(0, low['head'])], jaw=[(0, (6,))], ears=[(0, (66, 66))], tail=[(.15, (56, 5)), (.65, (66, -5))], tail2=[(.3, (6, 8)), (.8, (18, -8))]), reach=dict(LF=.01, RF=.03, LH=.08, RH=.09), wide=dict(LF=-.034, RF=-.034, LH=-.026, RH=-.026), back=((36, 88), (34, 80)), blade=12., brief=(3, 3), fold=70, peak=(.42, .42))[0]
    dig = lambda leg, t, z: [(t, dict({leg: (0,) * 6})), (t + .10, dict({leg: (0, .10, .08, 40)})), (t + .18, dict({leg: (0, .004, .10, 0)})), (t + .30, dict({leg: (0, .004, z, 16)}))]
    keys = merge([(.14, dict(at=(0, -.02, -.03), neck=(-26, 0), neck2=(18, 0), head=(26, 0), ears=(50, 50))), (.42, dict(at=(0, -.105, -.130), hips=(-6, 0, 0), spine=(6, 0), chest=(4, 0, 0), neck=(-6, 0), neck2=(30, 0), head=(44, 0), ears=(66, 66), jaw=(4,), tail=(40, 8), tail2=(10, 0), LF=(0, 0, .0), RF=(0, 0, .0))), (.58, dict(at=(0, -.130, -.170), hips=(-8, 0, 0), spine=(7, 0), neck=(-2, 0), neck2=(30, 0), head=(46, 0), tail=(44, -8))), (GOES, dict(at=(0, -.12, .02), hips=(-6, 0, 0), spine=(-2, 0), chest=(0, 0, 0), neck=(26, 0), neck2=(17, 0), head=(6, 0), LF=(0, .06, .05, 30, 30), RF=(0, .06, .05, 30, 30), tail=(56, 0)))], dig('LH', .10, -.10), dig('RH', .28, -.10)) + [(3., {})]
    start = prowl.play(keys, 3., home=HOME)
    end = [(0., low | dict(at=(0, -.085, .06), hips=(-4, 0, 0), ears=(66, 66), tail=(60, 0))), (HITS, dict(at=(0, -.05, .17), hips=(-4, 0, 0), spine=(-3, 0), chest=(-1, 0, 0), neck=(34, 0), neck2=(6, 0), head=(0, 0, 0), jaw=(16,), ears=(66, 66), tail=(60, 0), tail2=(20, 0), LF=(0, .16, .30, 10, 30, -10), RF=(0, .10, .22, 10, 30, -10), LH=(0, .0, -.18, 40), RH=(0, .0, -.12, 40))), (1.86, dict(at=(0, -.02, .12), hips=(-10, 0, 0), chest=(-5, 0, 0), neck=(-6, 6), neck2=(0, 5), head=(-6, 4, 10), jaw=(18,), LF=(0, .07, .28, 0, 10, -8), RF=(0, 0, .16, 0, 0, -8), LH=(0, .10, -.02, 40), RH=(0, 0, -.06, 20))),
           (1.98, dict(at=(0, -.085, .05), hips=(1, 0, 0), spine=(4, 0), chest=(4, 0, 0), neck=(2, 0), neck2=(18, 0), head=(22, 0), LF=(0, 0, .20, 0, 0, -4), RF=(0, .10, .08, 34, 40), LH=(0, 0, .08), RH=(0, .06, .0, 24), jaw=(6,))), (2.12, dict(at=(0, -.030, .02), hips=(0, 0, 0), chest=(0, 0, 0), neck=(-14, 0), LF=(0, .05, .10, 24, 26), RF=(0, 0, .07), LH=(0, .0, .04, 10), RH=(0, 0, .03), tail=(30, 0), tail2=(24, 0))), (2.24, dict(LF=(0, 0, .02), RF=(0, .04, .03, 16, 18), LH=(0, .03, .0, 12), at=(0, -.02, 0), neck=(-24, 0), neck2=(12, 0), head=(16, 0), ears=(40, 40))), (2.34, dict(RF=(0,) * 6, LH=(0,) * 6, LF=(0,) * 6, RH=(0,) * 6)), (2.45, dict(ears=(0, 0)))]
    end = prowl.play(herd.sure(style, end, HITS, 'Head', HORN, LANCE, HOME), 2.45, home=HOME)

    def fn(s, t, T):
        going = lambda: run(s, (t - GOES + .0213) % part, part)
        if t < GOES - .06: return start(s, t, 3.)
        if t < GOES + .06: return prowl.between(start(s, t, 3.), going(), smooth((t - GOES + .06) / .12))
        if t < 1.62: return going()
        return prowl.between(going(), end(s, t, T), smooth((t - 1.62) / .11))
    return fn


from rig import between, turn, unquat
from math import asin, atan2, degrees
LAID = (-70., 38.8, 130.)   # turn of the mane when he lies: on the neck and the ground, group4/tools/lay.py finds it
F = lambda *keys: tuple((k / 30, *v) for k, *v in keys)
# pictures: share of the way to LAID, and degrees it is lifted off it. It swings while the neck still rolls above the ground; group4/tools/path.py shows where the way is free
SETTLES = F((0, 0), (22, 0), (24, .30), (27, .86), (29, 1), (99, 1)), F((0, 0), (29, 0), (31.5, 9), (35, 0), (99, 0)), (-1, .5, -.5)
LIFTS = F((0, 1), (8.5, 1), (24, .40), (38, 0), (99, 0)), F((0, 0), (1, 6), (4, 7), (5, 12), (6, 17), (7, 9), (9, 0), (99, 0)), (0, 1, 0)


def laid(clip, way, lift, axis):
    """The mane goes over to LAID with its own weight."""
    fn, *rest = clip; axis = np.array(axis, float) / np.linalg.norm(axis)

    def go(s, t, T):
        p = fn(s, t, T); h = radians(K(t, *lift)) / 2; goal = unquat(np.array([*(axis * sin(h)), cos(h)])) @ turn(*LAID)
        m = between(turn(*p.turns.get('Mane', (0, 0, 0))), goal, min(1., max(0., K(t, *way))))
        p.turns['Mane'] = (degrees(asin(max(-1., min(1., -m[1, 2])))), degrees(atan2(m[0, 2], m[2, 2])), degrees(atan2(m[1, 0], m[1, 1])))
        return p
    return (go, *rest)


def clips(s):
    more = {k: v[3] for k, v in mount.unicorns(s).items()}
    table = herd.sinking(herd.soften(dict(Standing=(staring(), 151, True, {}), Eating=(cropping(), 121, True, {}), Walking=stepping(), Running=bounding(), Leaping=(springing(), 31, False, dict(air=[.367, .667])), Striking=(lancing(), 37, False, more['Striking']), Casting=(warning(), 61, True, {}), Hurt=(slashing(), 17, False, {}), Falling=(kneeling(), 40, False, {}),
                            Rising=(herd.homing(recovering(), HOME, 0, .3), 70, False, {}), Kick=(lashing(), 43, False, more['Kick']), Flash=(flashing(), 43, False, more['Flash']), Heal=(healing(), 109, False, more['Heal']), Dash=(charging(), 75, False, dict(hits=[HITS], by='HornTip', air=[GOES, HITS]))), SOFT), .55, -13)
    table['Falling'], table['Rising'] = laid(table['Falling'], *SETTLES), laid(table['Rising'], *LIFTS)
    return table


rig = Rig(J, four.legs(FRONT, HIND))
style = mount.Style(size=1.45, rig=rig, walk=(1.142, 32, 20 / 32, .090), run=(3.0, 14, .25, .18), drop=(.05, .06), graze=(11, 82, 34, -76), dead=((0, 0, 0), (0, 2, 0), (10, 0, 6)), lift=.32, ear=.9, tall=True, calm=.8, nod=1.2, carry=(9, 4, -6), tugs=(.12, .40, .60, .78), tail=-.5, flop=(16, 3), reach=(.035, .02))
anchors = {'Cast.L': ('Head', at(there(.51, -.05, .058))), 'Cast.R': ('Head', at(there(.51, -.05, -.058))), 'Mouth': ('Head', at(there(.560, -.086, 0.))), 'HornTip': ('Head', at(TIP)), 'Back': ('Spine', at((0, 1.400, -.14))), 'HeadTop': ('Head', at((0, 2.330, 1.10))),
           'Hoof.L': ('Foot.L', at((.128, .025, -.625))), 'Hoof.R': ('Foot.R', at((-.128, .025, -.625)))}
if __name__ == '__main__': finish.build(HERE, 'unicorn', m, rig, clips, style, anchors, dict(height=1.98, shoulder=1.45, radius=.45, mass=400), held=('Lids', 'Teeth', 'Mane', 'Forelock', 'Nostrils', 'Tail', 'Locks', 'Beard'))
