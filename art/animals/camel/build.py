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
from rig import Rig
from shape import Model, color, mix, oval, ring

SAND, WARM, SHADE, PALE, WOOL, PAD = color(165, 132, 94), color(181, 148, 106), color(136, 107, 76), color(188, 162, 124), color(127, 94, 64), color(120, 98, 78)
NOSE, NAIL, EYE, INNER, MOUTH, TEETH = color(110, 86, 70), color(56, 47, 42), color(22, 17, 15), color(150, 116, 90), color(80, 46, 42), color(196, 180, 146)

O, TILT = np.array([1.255, 2.225]), radians(13)  # poll (z, y) and how steep the head hangs


def on(s, h, x=None):
    """Point of the head, s along it from the poll, h above it: (z, y) or (x, y, z)."""
    z, y = O + s * np.array([cos(TILT), -sin(TILT)]) + h * np.array([sin(TILT), cos(TILT)])
    return (z, y) if x is None else (x, y, z)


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

HUMP = ((0, 0), (.022, .20), (.105, .42), (.225, .64), (.40, .87), (.61, 1), (.82, .78), (.96, .34), (1, 0))
CROUP = ((0, 0), (.03, .22), (.10, .48), (.20, .74), (.37, .95), (.56, 1), (.80, .74), (.95, .32), (1, 0))
NECK = ((0, 0), (.03, .30), (.10, .55), (.21, .79), (.39, .98), (.60, 1), (.82, .80), (.96, .42), (1, 0))
trunk = [((-.745, 1.560), (-.725, 1.360), .070, CROUP), ((-.690, 1.670), (-.680, 1.270), .150, CROUP), ((-.565, 1.780), (-.560, 1.240), .208, CROUP), ((-.415, 1.895), (-.405, 1.250), .226, CROUP), ((-.275, 2.045), (-.240, 1.230), .256, HUMP), ((-.150, 2.205), (-.085, 1.175), .286, HUMP),
         ((-.035, 2.290), (.030, 1.125), .299, HUMP), ((.075, 2.292), (.140, 1.090), .296, HUMP), ((.180, 2.200), (.245, 1.075), .278, HUMP), ((.300, 2.030), (.355, 1.080), .246, HUMP), ((.430, 1.880), (.550, 1.150), .212, CROUP), ((.585, 1.775), (.735, 1.285), .152, NECK),
         ((.760, 1.690), (.865, 1.350), .110, NECK), ((.930, 1.665), (.995, 1.375), .092, NECK), ((1.065, 1.725), (1.180, 1.465), .080, NECK), ((1.150, 1.845), (1.300, 1.630), .073, NECK), ((1.195, 1.995), (1.350, 1.830), .068, NECK), ((1.225, 2.135), (1.360, 2.010), .062, NECK)]
base = [{'Hips': 1}, {'Hips': 1}, {'Hips': 1}, mix('Hips', 'Spine', .30), mix('Hips', 'Spine', .75), mix('Spine', 'Chest', .08), mix('Spine', 'Chest', .33), mix('Spine', 'Chest', .58), mix('Spine', 'Chest', .82), {'Chest': 1}, mix('Chest', 'Neck', .2), mix('Chest', 'Neck', .65),
        mix('Neck', 'Neck2', .15), mix('Neck', 'Neck2', .55), {'Neck2': .85, 'Neck3': .15}, mix('Neck2', 'Neck3', .7), mix('Neck3', 'Head', .15), mix('Neck3', 'Head', .7)]
sag = [0, 0, 0, .25, .6, .78, .84, .72, .5, .15] + [0] * 8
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
m.shell('Beard', [[(w, y + .040, z), (w * 1.05, y - a * .45, z + .008), (0, y - a, z + .015), (-w * 1.05, y - a * .45, z + .008), (-w, y + .040, z)] for (z, y), a, w in throat], [base[10], base[11], base[11], base[12], base[13], base[13], base[14], mix('Neck2', 'Neck3', .5), mix('Neck2', 'Neck3', .75)], wool(.95))

SKULL = ((0, 0), (.0, .50), (.18, .96), (.50, 1), (.84, .74), (1, .34), (1, 0))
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
mount.pads(m, FRONT, HIND, .098, .118, flat(PAD), flat(NAIL))

rig = Rig(J, four.legs(FRONT, HIND))
style = mount.Style(size=1.95, rig=rig, walk=(1.06, 36, 23 / 36, .075), run=(2.0, 18, .36, .13), graze=(12, 55, 64, -56), dead=((0, 0, 0), (0, 2, 0), (14, 0, 12)), lift=.13, ear=.9, tall=True, calm=.8, nod=1., tugs=(.12, .40, .60, .78), tail=-.5, flop=(10, 0), reach=(.015, .01), sit=-.20, heave=30)
anchors = {'Cast.L': ('Head', on(.42, -.06, .062)), 'Cast.R': ('Head', on(.42, -.06, -.062)), 'Mouth': ('Head', on(.478, -.112, 0.)), 'Back': ('Spine', (0, 2.290, -.02)), 'Seat': ('Spine', (0, 2.300, .02)), 'HeadTop': ('Head', (0, 2.460, 1.30)),
           'Hoof.L': ('Foot.L', (.145, .02, -.690)), 'Hoof.R': ('Foot.R', (-.145, .02, -.690))}
if __name__ == '__main__': finish.build(HERE, 'camel', m, rig, mount.camels, style, anchors, dict(height=2.3, shoulder=1.95, radius=.52, mass=550), held=('Lids', 'Teeth', 'Beard', 'Nostrils', 'Tail'))
