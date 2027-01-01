"""Dromedary. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
One hump, a long neck that hangs in a bow, small level head with heavy lids and a loose lip, high thin legs with thick knees, broad soft feet, drawn-up flank, shaggy hump, throat and shoulders."""
import pathlib
import sys
from math import cos, radians, sin

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import finish
import four
import mount
import masses
import herd
import prowl
from motion import K, bump, smooth
from rig import Rig
from shape import Model, color, mix, oval, ring

SAND, WARM, SHADE, PALE, WOOL, PAD = color(136, 101, 68), color(151, 114, 78), color(108, 79, 55), color(170, 140, 104), color(88, 60, 42), color(120, 98, 78)
NOSE, NAIL, EYE, INNER, MOUTH, TEETH = color(110, 86, 70), color(56, 47, 42), color(22, 17, 15), color(150, 116, 90), color(80, 46, 42), color(196, 180, 146)

O, TILT = np.array([1.255, 2.225]), radians(13)  # poll (z, y) and how steep the head hangs


def there(s, h, x=None):
    """Point of the head, s along it from the poll, h above it: (z, y) or (x, y, z)."""
    z, y = O + s * np.array([cos(TILT), -sin(TILT)]) + h * np.array([sin(TILT), cos(TILT)])
    return (z, y) if x is None else (x, y, z)


BIG, LIPS = 1.22, np.array(there(.478, -.112))   # the head is larger than life; it grows about the mouth, so the bite stays where it was
def on(s, h, x=None):
    z, y = LIPS + BIG * (np.array(there(s, h)) - LIPS)
    return (z, y) if x is None else (x * BIG, y, z)


J = {'Hips': (None, (0, 1.620, -.470)), 'Spine': ('Hips', (0, 1.680, -.190)), 'Chest': ('Spine', (0, 1.640, .160)), 'Belly': ('Spine', (0, 1.30, .20)), 'Neck': ('Chest', (0, 1.550, .560)), 'Neck2': ('Neck', (0, 1.520, .930)), 'Neck3': ('Neck2', (0, 1.760, 1.215)),
     'Head': ('Neck3', on(.035, -.080, 0.)), 'Jaw': ('Head', on(.120, -.120, 0.)), 'Tail': ('Hips', (0, 1.610, -.720))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Ear' + s: ('Head', on(.020, .000, m * .060)),
          'Shoulder' + s: ('Chest', (m * .120, 1.780, .330)), 'Upper' + s: ('Shoulder' + s, (m * .180, 1.410, .545)), 'Fore' + s: ('Upper' + s, (m * .172, 1.170, .365)),
          'Cannon' + s: ('Fore' + s, (m * .155, .640, .405)), 'ForeFoot' + s: ('Cannon' + s, (m * .150, .165, .395)),
          'Thigh' + s: ('Hips', (m * .115, 1.590, -.505)), 'Shin' + s: ('Thigh' + s, (m * .170, 1.175, -.375)), 'Hock' + s: ('Shin' + s, (m * .145, .760, -.680)), 'Foot' + s: ('Hock' + s, (m * .145, .170, -.635))}
FRONT, HIND = (.150, .505), (.145, -.530)

m = Model(53)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)

HUMP = ((0, 0), (.022, .26), (.120, .46), (.260, .56), (.42, .84), (.61, 1), (.82, .80), (.96, .36), (1, 0))   # the hump stands on the back with a waist under it
CROUP = ((0, 0), (.03, .22), (.10, .48), (.20, .74), (.37, .95), (.56, 1), (.80, .74), (.95, .32), (1, 0))
NECK = ((0, 0), (.03, .30), (.10, .55), (.21, .79), (.39, .98), (.60, 1), (.82, .80), (.96, .42), (1, 0))
trunk = [((-.745, 1.560), (-.725, 1.360), .070, CROUP), ((-.690, 1.670), (-.680, 1.270), .150, CROUP), ((-.565, 1.780), (-.560, 1.240), .208, CROUP), ((-.415, 1.895), (-.405, 1.250), .226, CROUP), ((-.275, 2.045), (-.240, 1.230), .256, HUMP), ((-.150, 2.205), (-.085, 1.175), .286, HUMP),
         ((-.035, 2.290), (.030, 1.125), .299, HUMP), ((.075, 2.292), (.140, 1.090), .296, HUMP), ((.180, 2.200), (.245, 1.075), .278, HUMP), ((.300, 2.030), (.355, 1.080), .246, HUMP), ((.430, 1.880), (.550, 1.150), .212, CROUP), ((.585, 1.775), (.735, 1.285), .152, NECK),
         ((.760, 1.690), (.865, 1.350), .110, NECK), ((.930, 1.665), (.995, 1.375), .092, NECK), ((1.065, 1.725), (1.180, 1.465), .080, NECK), ((1.150, 1.845), (1.300, 1.630), .073, NECK), ((1.195, 1.995), (1.350, 1.830), .068, NECK), ((1.225, 2.135), (1.360, 2.010), .062, NECK)]
base = [{'Hips': 1}, {'Hips': 1}, {'Hips': 1}, mix('Hips', 'Spine', .30), mix('Hips', 'Spine', .75), mix('Spine', 'Chest', .08), mix('Spine', 'Chest', .33), mix('Spine', 'Chest', .58), mix('Spine', 'Chest', .82), {'Chest': 1}, mix('Chest', 'Neck', .2), mix('Chest', 'Neck', .65),
        mix('Neck', 'Neck2', .15), mix('Neck', 'Neck2', .55), {'Neck2': .85, 'Neck3': .15}, mix('Neck2', 'Neck3', .7), mix('Neck3', 'Head', .15), mix('Neck3', 'Head', .7)]
sag = [0, 0, 0, .25, .6, .78, .84, .72, .5, .15] + [0] * 8
WIDE, HIGH, LOW = (1.1, 1.1, 1.08, 1.02, 1.0, 1.08, 1.12, 1.12, 1.08, 1.04, 1.1, 1.22, 1.32, 1.36, 1.36, 1.32, 1.26, 1.2), (0, 0, -0.03, -0.09, -0.08, 0, 0, 0, 0, -0.06, -0.07, -0.03, 0, 0, 0, 0, 0, 0), (0, 0, 0, 0, 0.02, 0.04, 0.05, 0.05, 0.04, 0.03, 0.03, 0.04, 0.03, 0.03, 0, 0, 0, 0)   # where the mass sits: share of the width, and how far back and belly stand out
trunk = [((a[0], a[1] + u), (b[0], b[1] - d), w * k, out) for (a, b, w, out), k, u, d in zip(trunk, WIDE, HIGH, LOW)]
rows, weights = [], []
for i, (a, b, w, out) in enumerate(trunk):
    r = ring(a, b, w, out); n = len(r); q = []
    for k in range(n):
        j = min(k, n - k); share = sag[i] * max(0., (out[j][0] - .42) / .58) ** .8
        q.append({b_: x * (1 - share) for b_, x in base[i].items()} | ({'Belly': share} if share else {}))
        if i in (3, 4) and j in (4, 5): r[k, 0] *= .92   # hollow of the flank
        if i == 2 and j == 3: r[k, 0] *= 1.12   # point of the hip
        if 0 < j < n // 2: r[k] += m.rng.uniform(-.006, .006, 3)
    rows.append(r); weights.append(q)


def shaggy(rgb, c, much):
    """Runs the color of the wool into the coat. much: 0 to 1, the border wanders."""
    x, y, z = c; much += .13 * sin(11 * z + 7 * x + 1) + .10 * sin(23 * z - 17 * y + 9 * x); return rgb + (WOOL - rgb) * min(1, max(0, much)) * .92


def coat(c, n, i):
    y, z = c[1], c[2]
    if n[1] < -.45 and z < .60: return PALE * .72, 1
    if i >= 10: rgb = WARM * .94 if n[1] > .2 else SAND * .92 if n[2] > .5 and i < 14 else SAND
    else: rgb = WARM if n[1] > .30 else SHADE * 1.05 + (SAND - SHADE * 1.05) * min(1, max(0, (y - 1.22) / .42 + .10 * sin(13 * z + 2)))
    return shaggy(rgb, c, (y - 1.82) / .38 if z < .42 else 0 if n[1] < .5 else .60), 1


m.shell('Body', rows, weights, coat, caps=(.012, .006))


wool = lambda k: lambda c, n, i: (WOOL * k * (1.16 if n[1] > .55 else (.94, 1.05, 1.)[i % 3]), 1)


# wool along the bow of the throat
throat = [((.640, 1.215), .04, .040), ((.735, 1.280), .15, .058), ((.785, 1.312), .23, .056), ((.880, 1.348), .175, .052), ((1.005, 1.376), .165, .048), ((1.060, 1.398), .19, .042), ((1.180, 1.468), .115, .036), ((1.245, 1.545), .095, .028), ((1.310, 1.650), .03, .018)]
m.shell('Beard', [[(w, y + .040, z), (w * 1.05, y - a * .45, z + .008), (0, y - a, z + .015), (-w * 1.05, y - a * .45, z + .008), (-w, y + .040, z)] for (z, y), a, w in [(p, a * 1.25, w * 1.5) for p, a, w in throat]], [base[10], base[11], base[11], base[12], base[13], base[13], base[14], mix('Neck2', 'Neck3', .5), mix('Neck2', 'Neck3', .75)], wool(.95))

SKULL = ((0, 0), (.0, .50), (.18, .96), (.50, 1), (.84, .74), (1, .34), (1, 0))
hang = lambda k: lambda c, n, i: (WOOL * k * ((1.10 if n[1] > .45 else 1.), .94, .80)[i], 1)
masses.pelt(m, 'Wool', ((-.40, 1.80), (-.24, 1.90), (-.08, 1.92)), ((-.46, 1.60), (-.30, 1.52), (-.08, 1.56)), 2, .050, .085, hang(.92), seed=3)
masses.pelt(m, 'Wool', ((-.02, 1.94), (.22, 1.90), (.48, 1.74)), ((-.04, 1.50), (.20, 1.36), (.52, 1.44)), 3, .066, .130, hang(1.0), seed=8)
masses.pelt(m, 'Wool', ((-.14, 2.22), (.03, 2.30), (.17, 2.20)), ((-.33, 1.80), (.0, 1.66), (.34, 1.76)), 4, .072, .130, hang(1.14), seed=5)
masses.muscle(m, 'Muscles', 'Body', 1.545, -.470, .300, .200, .046, [{'Hips': .5, 'Thigh.L': .5}] * 3, lambda c, n, i: (WARM if n[1] > .35 else SAND if n[1] > -.2 else SHADE, 1), tilt=-10)
skull = [((-.040, -.040), (.030, -.145), .046), ((.020, .012), (.080, -.186), .076), ((.095, .034), (.140, -.186), .086), ((.175, .022), (.200, -.158), .074), ((.265, -.014), (.272, -.122), .050), ((.350, -.022), (.352, -.106), .044),
         ((.425, -.018), (.422, -.110), .050), ((.480, -.040), (.462, -.122), .042), ((.505, -.074), (.485, -.122), .024)]


def face(c, n, i):
    under = n @ [0, -cos(TILT), -sin(TILT)]
    if under > .85 and i > 3: return MOUTH, 0
    if i > 5: return NOSE * 1.15, 1
    if i == 5: return SAND * .5 + NOSE * .5, 1
    if under > .5: return SHADE, 1
    if i < 2 and n[1] > .4: return WOOL * 1.35, 1  # tuft on the crown
    return (WARM if n[1] > .5 else SAND * .96), 1


m.shell('Head', [ring(on(*a), on(*b), w, SKULL) for a, b, w in skull], {'Head': 1}, face, rough=.0015, caps=(0, .004))
JAW = ((0, 0), (0, .92), (.55, 1), (1, .55), (1, 0))
jaw = [((.165, -.120), (.170, -.196), .050), ((.260, -.112), (.262, -.168), .041), ((.345, -.098), (.345, -.146), .036), ((.410, -.100), (.408, -.160), .040), ((.452, -.108), (.446, -.172), .035), ((.474, -.116), (.464, -.156), .022)]
up = np.array([0, cos(TILT), sin(TILT)])
m.shell('Jaw', [ring(on(*a), on(*b), w, JAW) for a, b, w in jaw], {'Jaw': 1}, lambda c, n, i: (MOUTH, 0) if n @ up > .8 else (NOSE if i > 2 else SHADE, 1), rough=.001)
for bone, h, d, row in (('Head', -.106, -.014, ((.446, .022), (.464, .017))), ('Jaw', -.110, .012, ((.424, .023), (.442, .020)))):
    m.shell('Teeth', [[on(s, h - d * .5, w), on(s + .002, h + d, w * .9), on(s + .002, h + d, -w * .9), on(s, h - d * .5, -w)] for s, w in row], {bone: 1}, flat(TEETH))
four.patch(m, 'Head', on, [(.196, -.052), (.176, -.072), (.140, -.070), (.112, -.040), (.136, -.012), (.176, -.018)], (.004, .007), SHADE * .62, 1, 'Lids')
four.patch(m, 'Head', on, [(.183, -.052), (.168, -.062), (.144, -.060), (.128, -.044), (.144, -.034), (.168, -.036)], (.0075, .0105), EYE, 0, 'Eyes')
four.patch(m, 'Head', on, [(.462, -.052), (.440, -.050), (.418, -.032), (.442, -.036)], (.002, .0025), NOSE * .42, 0, 'Nostrils')

ear = [(0, .014, .014, .30, 0), (.030, .026, .024, .62, 0), (.066, .026, .022, .64, -.004), (.100, 0, 0, 0, -.010)]  # small and round
root, tip = np.array(on(.016, -.010, .060)), np.array([.62, .74, -.28]); tip /= np.linalg.norm(tip); f = np.array([.45, 0, .89]); f -= tip * (f @ tip); f /= np.linalg.norm(f); r = np.cross(tip, f)
m.shell('Ears', [[root + tip * a + f * (b - d), root + tip * a + f * b + r * w, root + tip * a + f * (b - d * q), root + tip * a + f * b - r * w] if w else [root + tip * a + f * b] for a, w, d, q, b in ear],
        [{'Head': .5, 'Ear.L': .5}] + [{'Ear.L': 1}] * 3, lambda c, n, i: (SHADE if n @ f < .1 else INNER * (.55, .75, .7)[i], 1), mirror=True)

hang = [(1.625, -.690, .036, .032), (1.560, -.752, .030, .026), (1.380, -.772, .020, .018), (1.250, -.770, .022, .018), (1.130, -.772, .038, .030), (1.000, -.776, .026, .022)]
m.shell('Tail', [oval(0, y, z, a, b, 5) for y, z, a, b in hang] + [np.array([[0, .880, -.768]])], [mix('Hips', 'Tail', .3)] + [{'Tail': 1}] * 6, lambda c, n, i: (WOOL * (1.1 if i % 2 else .92) if i > 2 else SAND * .92, 1), rough=.003)


def leg(c, n, i):
    x, y, z = c; low = .74 if z > 0 else .86
    if low - .22 < y < low: return SHADE * .86, 1  # callus and hair of the knee
    if z > 0 and y > 1.20: return shaggy(SAND, c, .80 - abs(y - 1.50) / .36), 1  # wool of the shoulder
    return (SAND if y > 1.30 else SAND * .92 if n[0] * x > -.02 else SHADE) if y > low else SHADE * (1.12 if y > .24 else .95), 1


fore = [oval(*q) for q in ((.090, 1.800, .335, .035, .070), (.140, 1.620, .375, .064, .130, 6, 12), (.186, 1.410, .430, .072, .132, 6, 6), (.176, 1.225, .395, .058, .104), (.164, 1.020, .385, .046, .070), (.157, .800, .402, .038, .050), (.155, .660, .414, .052, .062), (.153, .560, .410, .036, .042),
                          (.150, .340, .400, .028, .034), (.150, .185, .396, .034, .042), (.150, .060, .415, .032, .036))]
hold = [{'Shoulder.L': 1}, {'Shoulder.L': 1}, mix('Shoulder.L', 'Upper.L', .5), {'Upper.L': .55, 'Fore.L': .45}, {'Fore.L': 1}, {'Fore.L': 1}, mix('Fore.L', 'Cannon.L', .5), {'Cannon.L': 1}, {'Cannon.L': 1}, mix('Cannon.L', 'ForeFoot.L', .5), {'ForeFoot.L': 1}]
m.shell('Legs', fore, hold, leg, rough=.0025, mirror=True)
hind = [oval(*q) for q in ((.060, 1.720, -.505, .030, .065), (.120, 1.590, -.530, .058, .135, 6, 24), (.172, 1.400, -.515, .076, .180, 6, 20), (.168, 1.200, -.480, .062, .140, 6, 8), (.155, 1.030, -.545, .045, .092, 6, 14), (.148, .880, -.632, .034, .056, 6, 20), (.145, .765, -.684, .040, .054, 6, 8),
                          (.145, .640, -.674, .030, .038), (.145, .360, -.652, .026, .032), (.145, .185, -.636, .032, .040), (.145, .060, -.618, .030, .034))]
m.shell('Legs', hind, [mix('Hips', 'Thigh.L', .5), {'Thigh.L': 1}, {'Thigh.L': 1}, mix('Thigh.L', 'Shin.L', .5), {'Shin.L': 1}, {'Shin.L': 1}, mix('Shin.L', 'Hock.L', .5), {'Hock.L': 1}, {'Hock.L': 1}, mix('Hock.L', 'Foot.L', .5), {'Foot.L': 1}], leg, rough=.0025, mirror=True)
mount.pads(m, FRONT, HIND, .128, .140, flat(PAD), flat(NAIL))


# ---- movement

CURL = dict(LF=.55, LH=.40)     # drawn in a little where it lies: a stretched leg would dip into a slope
HOME = dict(neck=(-7,), neck2=(-9,), head=(0,), tail=(-3,), ears=(8, 8))     # the neck stands up like a swan's and he looks down over his nose at everybody
MOUTH, BITE, SPAT = there(.478, -.112, 0.), (0., 1.2058, 2.1378), (0., 1.1302, 2.0402)   # where the mouth is at the bite and when he spits, from the rules
SOFT = dict(Belly=(7, 8), Tail2=(12, -12))
chewing = lambda t, n, d=.16, w=9: [(t + d * i, dict(jaw=((1, 6, 3)[i % 3], 0, (-w, 0, w)[i % 3]))) for i in range(n)]   # the lower jaw goes round from side to side
merge = lambda *keys: sorted((k for q in keys for k in q), key=lambda k: k[0])


def looming():
    """He chews and looks over your head. Slowly the long neck swings round, the nose goes up, he considers you, and turns away."""
    keys = merge([(0, dict(at=(0, 0, 0), ears=(8, 8))), (.8, dict(at=(.010, -.004, 0), hips=(0, 0, 1.6), spine=(0, 0, -1), neck=(-6, 5), neck2=(-8, 9), head=(-2, 5))), (1.7, dict(at=(.012, -.004, 0), hips=(0, 0, 2), spine=(0, 0, -1.2), neck=(-4, 9), neck2=(-10, 18), head=(-6, 14), ears=(8, 30))), (2.15, dict(neck=(-11, 9), neck2=(-15, 18), head=(-4, 16, 5), ears=(-4, 4))), (2.9, dict(neck=(-11, 8), neck2=(-15, 16), head=(-5, 15, 6), ears=(-4, 4))), (3.5, dict(at=(-.010, -.004, 0), hips=(0, 0, -1.6), spine=(0, 0, 1), neck=(-3, -3), neck2=(-6, -8), head=(4, -6), ears=(26, 8))), (4.3, dict(neck=(-5, -5), neck2=(-9, -9), head=(0, -6))), (5., {})],
                 chewing(.15, 12), chewing(3.05, 11), [(2.1, dict(jaw=(1, 0, 0))), (3.0, dict(jaw=(1, 0, 0)))], [(1.2, dict(tail=(4, 12), tail2=(0, 20))), (1.5, dict(tail=(4, -12), tail2=(0, -20))), (1.8, dict(tail=(-3, 0), tail2=(0, 4))), (3.9, dict(tail=(4, -10), tail2=(0, -16))), (4.2, dict(tail=(-3, 4), tail2=(0, 4)))])
    return prowl.play(keys, 5., home=HOME, loop=True)


def browsing():
    """One mouthful from below with the whole length of the neck, then the head comes up again as high as it goes and he eats it up there."""
    up = dict(at=(0, 0, -.01), chest=(1, 0, 0), hips=(0, 0, 0), neck=(-3, 0), neck2=(-6, 0), head=(-4, 0, 0), ears=(8, 8), LF=(0, 0, .06, 0, 0, -3), RF=(0, 0, -.05, 0, 0, 3), LH=(0, 0, -.03), RH=(0, 0, .04)); low = dict(at=(0, -.020, .015), hips=(2, 0, 0), chest=(9, 0, 0), neck=(66, 0), neck2=(52, 0), head=(-52, 0, 0), ears=(20, 20))
    keys = merge([(0, up), (.62, up | low | dict(jaw=(12, 0, 0))), (.78, up | low | dict(neck=(66, 5), jaw=(2, 0, 0))), (.98, up | low | dict(neck=(58, -6), neck2=(48, -4), head=(-44, -4, -8), jaw=(3, 0, 0))), (1.65, up | dict(neck=(-4, 6), neck2=(-7, 9), head=(-6, 7, 0))), (2.5, up | dict(neck=(-4, 8), neck2=(-7, 12), head=(-7, 9, 2), ears=(8, 26))), (3.3, up | dict(neck=(-2, -4), neck2=(-6, -7), head=(-5, -5, 0), ears=(20, 8))), (4., up)], chewing(1.45, 14, .165, 11))
    return prowl.play(keys, 4., loop=True)


WALK, RUN = (1.06, 36), (2.0, 18)


def swaying():
    """Both legs of one side go together, so the whole hill of him leans over to the side that stands, and the long neck swims forward and back against it while the head stays level."""
    sp = herd.spans(36, 23 / 36, 0, .5, 3 / 36, 21 / 36); two = lambda a, x, y: [(a, x), (a + .25, y), (a + .5, x), (a + .75, y)]
    return prowl.gait(style, *WALK, sp, (.105, .090), dict(at=[(.10, (.010, -.062, .008)), (.34, (.034, -.036, -.004)), (.60, (-.010, -.062, .008)), (.84, (-.034, -.036, -.004))], hips=[(.05, (1, -4, 1.5)), (.32, (-1, 0, 4.4)), (.55, (1, 4, -1.5)), (.82, (-1, 0, -4.4))], spine=[(.05, (0, 3, 0)), (.32, (0, 0, -1.8)), (.55, (0, -3, 0)), (.82, (0, 0, 1.8))], chest=[(.10, (.6, 2.5, 0)), (.38, (-.6, 0, -1.4)), (.60, (.6, -2.5, 0)), (.88, (-.6, 0, 1.4))],
        neck=[(.03, (8, -2)), (.28, (-8, -3)), (.53, (8, 2)), (.78, (-8, 3))], neck2=[(.08, (-14, -2)), (.33, (0, -2)), (.58, (-14, 2)), (.83, (0, 2))], head=[(.10, (2, 0, 0)), (.35, (6, 0, -2)), (.60, (2, 0, 0)), (.85, (6, 0, 2))], jaw=[(0, (1,))], ears=[(.1, (12, 6)), (.6, (6, 12))], tail=[(.1, (2, -9)), (.6, (2, 9))], tail2=[(.25, (0, -12)), (.75, (0, 12))], belly=[(.40, (0, 0, 4)), (.90, (0, 0, -4))]),
        reach=dict(LF=.015, RF=.015, LH=.01, RH=.01), out=dict(LF=.02, RF=.02, LH=.03, RH=.03), back=((24, 44), (20, 36)), blade=7., fold=50)


def rolling():
    """The same at speed: he throws himself from one pair of legs on the other and floats between; the neck is let down in front of him like a bowsprit and pumps, the head looks straight on."""
    sp = herd.spans(18, 6 / 18, 0, .5, 1 / 18, 10 / 18); two = lambda a, x, y: [(a, x), (a + .25, y), (a + .5, x), (a + .75, y)]
    return prowl.gait(style, *RUN, sp, (.17, .15), dict(at=[(.18, (.028, -.082, .008)), (.43, (0, -.016, -.006)), (.68, (-.028, -.082, .008)), (.93, (0, -.016, -.006))], hips=[(.18, (-1, -2, 4.6)), (.43, (2, 3, 0)), (.68, (-1, 2, -4.6)), (.93, (2, -3, 0))], spine=[(.18, (0, 0, -1.8)), (.68, (0, 0, 1.8))], chest=[(.18, (1, 2, -2)), (.68, (1, -2, 2))], neck=two(.24, (28, 0), (13, 0)), neck2=two(.29, (-2, 0), (-16, 0)), head=two(.31, (-20, 0), (-6, 0)), jaw=two(.2, (8,), (3,)),
        ears=[(.0, (30, 38)), (.5, (38, 30))], tail=[(.2, (44, 9)), (.7, (44, -9))], tail2=two(.35, (14, 0), (-12, 0)), belly=[(.22, (-5, 0, 3)), (.47, (4, 0, 0)), (.72, (-5, 0, -3)), (.97, (4, 0, 0))]), reach=dict(LF=.015, RF=.015, LH=.02, RH=.02), out=dict(LF=.02, RF=.02, LH=.03, RH=.03), back=((30, 66), (26, 52)), blade=9., brief=(3, 3), fold=64, peak=(.42, .42))


def lurching():
    """A rocking horse: the front goes over first with the neck thrown up, then the croup is flung after it, and he comes down on the forefeet with the neck swinging low."""
    leg = lambda y, z, p, f: (0, y, z, p, f)
    keys = [(.20, dict(at=(0, -.085, -.03), hips=(2, 0, 0), spine=(3, 0), neck=(18, 0), neck2=(8, 0), head=(-18, 0), **herd.NONE)), (.3667, dict(at=(0, .050, .03), hips=(-14, 0, 0), spine=(-3, 0), neck=(-22, 0), neck2=(-16, 0), head=(12, 0), ears=(34, 34), jaw=(12,), tail=(20, 0), LF=leg(.24, .06, 60, 66), RF=leg(.22, .03, 60, 62), LH=leg(0, 0, 34, 0), RH=leg(0, 0, 34, 0))), (.52, dict(at=(0, .150, .03), hips=(3, 0, 0), spine=(3, 0), neck=(-2, 0), neck2=(-4, 0), head=(-6, 0), tail=(46, 0), LF=leg(.18, .13, 36, 40), RF=leg(.16, .10, 36, 40), LH=leg(.17, -.10, 62, -8), RH=leg(.15, -.14, 62, -8))),
            (.6667, dict(at=(0, .000, .02), hips=(12, 0, 0), spine=(2, 0), chest=(1, 0, 0), neck=(14, 0), neck2=(-10, 0), head=(-10, 0), LF=leg(.02, .07, 0, 0), RF=leg(0, .04, 0, 0), LH=leg(.24, .0, 50, -10), RH=leg(.22, -.03, 50, -10))), (.80, dict(at=(0, -.090, .01), hips=(2, 0, 0), spine=(4, 0), chest=(3, 0, 0), neck=(26, 0), neck2=(10, 0), head=(-22, 0), jaw=(3,), belly=(7, 0), LF=leg(0, .07, 0, 0), RF=leg(0, .04, 0, 0), LH=(0,) * 6, RH=(0,) * 6)), (.92, dict(at=(0, -.01, 0), hips=(0, 0, 0), neck=(-12, 0), neck2=(-12, 0), LF=leg(0, .03, 8, 10), belly=(0, 0))), (1., dict(**herd.NONE))]
    return prowl.play(keys, 1., home=HOME)


def swooping():
    """The neck goes up and back like a snake's, high above you, the lips open, and the long teeth come down out of the sky."""
    e = .44; keys = [(.10, dict(ears=(50, 50))), (.28, dict(at=(0, -.025, -.070), hips=(-3, 0, 0), chest=(-3, 0, 0), neck=(-30, -8), neck2=(-20, -10), head=(34, -4, -8), jaw=(14,), tail=(14, 0), **herd.NONE)), (.35, dict(neck=(-14, -6), neck2=(6, -6), head=(14, -2), jaw=(24,))), (e, dict(at=(0, -.03, .06), hips=(2, 0, 0), chest=(5, 0, 0), neck=(22, 0), neck2=(24, 0), head=(-20, 0), jaw=(16,))), (.51, dict(jaw=(1,), neck=(28, 2), neck2=(28, 2), head=(-24, 0, 6))), (.68, dict(at=(0, -.02, .02), chest=(1, 0, 0), neck=(8, 10), neck2=(4, 12), head=(-10, 4, 12), jaw=(4,), tail=(0, 0))), (.88, dict(at=(0, -.004, 0), hips=(0, 0, 0), neck=(-11, 4), neck2=(-13, 5), head=(2, 2), jaw=(1,))), (1.0667, dict(ears=(8, 8)))]
    return prowl.play(herd.sure(style, keys, e, 'Head', MOUTH, BITE, HOME), 1.0667, home=HOME)


def groaning():
    """He is insulted. The neck draws back in a deep bow, the mouth opens, and he roars about it with the head going from side to side."""
    base = dict(at=(0, -.030, -.040), hips=(-2, 0, 0), chest=(-2, 0, 0), neck=(-24, 0), neck2=(-14, 0), head=(16, 0), jaw=(16,), ears=(52, 52), tail=(20, 0), tail2=(8, 0), LF=(.03, 0, .05, 0, 0, -4), RF=(.03, 0, .02, 0, 0, -3)); go = lambda t, m, j: (t, dict(neck=(-24, 9 * m), neck2=(-12, 14 * m), head=(12, 9 * m, 5 * m), jaw=(j, 0, 4 * m), at=(.010 * m, -.034, -.04), belly=(5, 0)))
    keys = [(0, base), go(.38, 1, 27), (.72, dict(jaw=(9,), belly=(-3, 0))), go(1.05, -1, 28), (1.38, dict(jaw=(10,), belly=(-3, 0))), (1.6, dict(neck=(-20, 4), neck2=(-10, 5), head=(10, 3), jaw=(20,), belly=(4, 0))), (2., base)]
    return prowl.play(keys, 2., loop=True)


def recoiling():
    """The blow runs along the neck like a wave: the breast gives, the neck bends away, the head comes last and snaps round."""
    keys = [(.08, dict(at=(-.018, -.012, -.030), hips=(-2, 2, 2), chest=(-3, -5, 3), neck=(-18, -14), neck2=(2, -4), head=(8, 6), jaw=(12,), ears=(56, 56), **herd.NONE)), (.17, dict(at=(-.026, -.040, -.035), chest=(1, -4, 0), neck=(-16, -12), neck2=(-24, -22), head=(10, -10, 14), jaw=(24,), LF=(0, .05, .02, 18, 26), tail=(16, 0))), (.30, dict(at=(-.012, -.032, -.01), hips=(1, 0, 0), chest=(2, 0, 0), neck=(4, 3), neck2=(0, -8), head=(-6, -4, 4), jaw=(8,), LF=(0, 0, .03))), (.42, dict(at=(0, -.008, 0), neck=(-4, 3), neck2=(-10, 4), LF=(0, .02, .01, 8, 10), ears=(40, 40))), (.5333, dict(LF=(0,) * 6, ears=(8, 8)))]
    return prowl.play(keys, 16 / 30, home=HOME)


def subsiding():
    """He goes down as he would to rest, only that nobody told him to: the knees, a jerk, then the croup, and for a breath he lies there with the neck up; then the neck sinks and pulls him over on his side."""
    knee = lambda q: (.01 * q, .010 * q + .12 * q * (1 - q), -.17 * q, 92 * q, 120 * q, 0); hock = lambda q: (.02 * q, 0, .07 * q, 26 * q)
    keys = [(.14, dict(at=(0, -.02, -.02), hips=(-2, 0, 0), chest=(-2, 0, 0), neck=(-20, 4), neck2=(-18, 6), head=(4, 0, 8), jaw=(22,), ears=(50, 50), **herd.NONE)), (.42, dict(at=(0, -.17, .03), hips=(11, 0, -2), chest=(3, 0, 0), neck=(-4, 2), neck2=(-10, 2), head=(-10, 0, 0), jaw=(10,), LF=knee(.7), RF=knee(.55))), (.60, dict(at=(0, -.27, .045), hips=(16, 0, 2), spine=(2, 0), chest=(2, 0, 0), neck=(14, 0), neck2=(-2, 0), head=(-16, 0, 0), belly=(5, 0), LF=knee(1.), RF=knee(1.), LH=(0,) * 6, RH=(0,) * 6)),
            (.90, dict(at=(0, -.40, .02), hips=(3, 0, 0), spine=(1, 0), chest=(2, 0, 0), neck=(-10, 4), neck2=(-10, 6), head=(-4, 0, 4), jaw=(5,), LH=hock(1.), RH=hock(1.), belly=(-3, 0), tail=(10, 0))), (1.08, dict(at=(.006, -.415, .02), hips=(1, 0, -4), neck=(6, 10), neck2=(6, 10), head=(-4, 0, 10), jaw=(8,), belly=(0, 0)))]
    return herd.dying(keys, curl=CURL, roll=(1.04, 1.58), home=HOME, limp=2., after=lambda p, t: p.add(Neck=(-6 * bump(t, 1.3, 1.69), 0), Tail=(0, 10 * bump(t, 1.25, 1.69))))


def unfolding():
    """Behind first, so far that you would think he must fall on his nose; there he stops and complains; then the front comes up in two jerks."""
    def more(p, t, T): p.add(Neck=(-10 * bump(t, .95, 1.75) - 20 * bump(t, .72, 1.22), 6 * bump(t, 1.2, 1.7)), Jaw=(20 * bump(t, 1.18, 1.62), 0), Tail=(12 * bump(t, .7, 1.4), 12 * sin(9 * t) * bump(t, .8, 2.4)), Belly=(5 * bump(t, 1.0, 1.3) - 4 * bump(t, 2.0, 2.4), 0))
    return herd.getting(mount.rising_rear, ((0, 0), (.55, .27), (1.18, .52), (1.52, .56), (1.86, .72), (2.02, .75), (2.42, .92), (2.7, 1)), more, curl=CURL)


def sweeping():
    """A camel kicks in a circle: the left hind leg comes up forward under the belly, swings out wide and lashes to the back, while the neck swings round to the other side to keep him upright."""
    e = mount.LASH; keys = [(.12, dict(ears=(52, 52), neck=(-8, 6), neck2=(-8, 8))), (.24, dict(at=(-.050, -.050, -.01), hips=(-1, 2, -2), neck=(-10, 14), neck2=(-6, 20), head=(4, 12), LH=(0,) * 6, jaw=(4,))), (.38, dict(at=(-.062, -.072, -.012), hips=(-2, 5, -5), spine=(0, 0, 3), chest=(0, 2, 2), LH=(.03, .30, .24, 40, 0), neck=(-8, 10), neck2=(-4, 14))), (.48, dict(LH=(.17, .40, -.08, 62, 0))),
            (e, dict(at=(-.066, -.055, .035), hips=(8, -9, -5), spine=(-2, -2, 3), chest=(-4, 4, 3), neck=(16, -10), neck2=(-2, -8), head=(-10, -4), jaw=(18,), tail=(54, 14), LH=(.13, .42, -.44, 84, 0))), (.66, dict(LH=(.11, .39, -.38, 74, 0), hips=(7, -7, -5), jaw=(12,))), (.84, dict(at=(-.040, -.040, .01), hips=(1, 0, -2), chest=(0, 0, 1), neck=(4, 6), neck2=(-6, 10), head=(0, 8), LH=(.03, .13, -.04, 34, 0), tail=(20, -10))), (1.0, dict(at=(-.012, -.028, 0), hips=(0, 0, 0), spine=(0, 0, 0), LH=(0,) * 6, neck=(-10, 8), neck2=(-10, 14), jaw=(2,))), (1.3, dict(ears=(8, 8)))]
    return prowl.play(keys, 1.3, home=HOME)


def spitting():
    """The throat works, the cheeks fill, the head goes up and back as if he smelled something bad; then neck and lips are flung at you, and he looks to see where it went."""
    e = mount.SPIT; gulp = [(.14 + .09 * i, dict(jaw=((5, 1)[i % 2], 0, (5, -5)[i % 2]))) for i in range(4)]
    keys = merge([(.12, dict(ears=(50, 50))), (.30, dict(at=(0, -.020, -.055), hips=(-3, 0, 0), chest=(-3, 0, 0), neck=(-26, 0), neck2=(-16, 0), head=(18, 0), tail=(12, 0), belly=(5, 0), **herd.NONE)), (.52, dict(at=(0, -.032, -.070), hips=(-3, 0, 0), chest=(-4, 0, 0), neck=(-32, 0), neck2=(-22, 0), head=(12, 0), belly=(-5, 0), jaw=(2, 0, 0))), (e, dict(at=(0, -.045, .055), hips=(3, 0, 0), chest=(5, 0, 0), neck=(20, 0), neck2=(30, 0), head=(-38, 0, 0), jaw=(32, 0, 0), tail=(32, 0), belly=(6, 0))), (.74, dict(at=(0, -.040, .05), neck=(21, 0), neck2=(26, 0), head=(-32, 0, 0), jaw=(22, 0, 0))), (.90, dict(at=(0, -.02, .02), hips=(0, 0, 0), chest=(1, 0, 0), neck=(4, 3), neck2=(2, 4), head=(-16, 0, 8), jaw=(3, 0, 0), belly=(0, 0))), (1.1, dict(at=(0, -.004, 0), neck=(-9, 3), neck2=(-12, 5), head=(-4, 3, 6))), (1.3333, dict(ears=(8, 8)))], gulp)
    return prowl.play(herd.sure(style, keys, e, 'Head', MOUTH, SPAT, HOME), 40 / 30, home=HOME)


def clips(s):
    more = {k: v[3] for k, v in mount.camels(s).items()}
    return herd.soften(dict(Standing=(looming(), 151, True, {}), Eating=(browsing(), 121, True, {}), Walking=swaying(), Running=rolling(), Leaping=(lurching(), 31, False, more['Leaping']), Striking=(swooping(), 33, False, more['Striking']), Casting=(groaning(), 61, True, {}), Hurt=(recoiling(), 17, False, {}), Falling=(subsiding(), 52, False, {}),
                            Rising=(herd.homing(unfolding(), HOME, 0, .3), 82, False, {}), Kick=(sweeping(), 40, False, more['Kick']), Spit=(spitting(), 41, False, more['Spit'])), SOFT)


rig = Rig(J, four.legs(FRONT, HIND))
style = mount.Style(size=1.95, rig=rig, walk=(1.06, 36, 23 / 36, .075), run=(2.0, 18, .36, .13), graze=(12, 55, 64, -56), dead=((0, 0, 0), (0, 2, 0), (14, 0, 12)), lift=.13, ear=.9, tall=True, calm=.8, nod=1., tugs=(.12, .40, .60, .78), tail=-.5, flop=(10, 0), reach=(.015, .01), sit=-.20, heave=30)
anchors = {'Cast.L': ('Head', there(.42, -.06, .062)), 'Cast.R': ('Head', there(.42, -.06, -.062)), 'Mouth': ('Head', there(.478, -.112, 0.)), 'Back': ('Spine', (0, 2.290, -.02)), 'Seat': ('Spine', (0, 2.300, .02)), 'HeadTop': ('Head', (0, 2.460, 1.30)),
           'Hoof.L': ('Foot.L', (.145, .02, -.690)), 'Hoof.R': ('Foot.R', (-.145, .02, -.690))}
if __name__ == '__main__': finish.build(HERE, 'camel', m, rig, clips, style, anchors, dict(height=2.3, shoulder=1.95, radius=.52, mass=550), held=('Lids', 'Teeth', 'Beard', 'Nostrils', 'Tail'))
