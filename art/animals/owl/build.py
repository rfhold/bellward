"""Tawny owl, brings letters. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Upright and thick, a round head without a neck, dished face with a dark rim, dark eyes half under their lids, streaked pale breast, broad barred wings, feathered legs."""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import bird
import finish
import perch
from rig import Rig
from shape import color, mix, oval, ring, tube

TAWNY, UMBER, SAND, CREAM, DARK, RUFOUS = color(178, 142, 104), color(138, 106, 80), color(204, 174, 134), color(214, 194, 162), color(84, 66, 54), color(168, 122, 86)
BILL, CLAW, EYE, LID, MOUTH, DISK = color(176, 158, 118), color(62, 54, 50), color(26, 18, 16), color(150, 118, 88), color(140, 84, 78), color(202, 180, 148)

AXIS, RUMP, q = 48, 39, .72
GROW, LOW = 1.11, .040  # the body is drawn smaller and higher than it stands on its short legs
stand = lambda v: (np.array(v, float) - [0, LOW, 0]) * GROW
wing = bird.Wing((.053, .272, -.024), (.124 * q, -.028 * q), (.146 * q, -.030 * q), AXIS, (43, 5, 9), (-24, 36, 92))
J = {'Hips': (None, (0, .165, -.034)), 'Chest': ('Hips', (0, .205, -.016)), 'Neck': ('Chest', (0, .238, -.008)), 'Neck2': ('Neck', (0, .272, .008)), 'Head': ('Neck2', (0, .310, .004)), 'Jaw': ('Head', (0, .328, .050)), 'Tail': ('Hips', (0, .128, -.084))}
J |= wing.joints() | {'Fan.L': ('Tail', (.005, .127, -.085)), 'Fan.R': ('Tail', (-.005, .127, -.085))}
J = {k: (b, tuple(stand(p))) for k, (b, p) in J.items()}
for s, k in (('.L', 1), ('.R', -1)):
    J |= {'Thigh' + s: ('Hips', (k * .034, .106, -.014)), 'Shin' + s: ('Thigh' + s, (k * .039, .073, .019)), 'Foot' + s: ('Shin' + s, (k * .039, .036, -.013)), 'Toes' + s: ('Foot' + s, (k * .039, .009, .002))}

m = bird.Plumage(53); m.hidden = ('Plumes', 'Tail')
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)
EGG = ((0, 0), (.06, .50), (.28, .92), (.60, 1), (.90, .56), (1, 0))
some = lambda *tones: tones[int(m.rng.integers(len(tones)))]
trunk = [((-.100, .1260), (-.086, .1080), .018), ((-.092, .1620), (-.052, .0980), .040), ((-.080, .2020), (-.010, .1020), .057), ((-.068, .2420), (.034, .1320), .066), ((-.056, .2760), (.055, .1900), .068), ((-.046, .3040), (.056, .2500), .060), ((-.036, .3220), (.046, .2940), .046)]
base = [mix('Hips', 'Tail', .85), mix('Hips', 'Tail', .3), {'Hips': 1}, mix('Hips', 'Chest', .5), {'Chest': 1}, mix('Chest', 'Neck', .6), mix('Neck', 'Neck2', .6)]
m.shell('Body', [ring(*r, EGG) for r in trunk], base, lambda c, n, i: ((some(CREAM, SAND, CREAM, SAND, UMBER * 1.2) if n[2] > .15 or n[1] < -.4 else some(TAWNY, UMBER, RUFOUS, TAWNY)), 1), rough=.002, caps=(.003, 0))

# level rings, so that the head can turn far round
skull = [(.286, .042, .044, .003), (.303, .057, .053, .004), (.330, .0635, .057, .005), (.360, .0610, .055, .004), (.384, .0460, .042, .001), (.398, .0230, .022, -.002)]
m.shell('Head', [oval(0, y, z, rx, rz, 9) for y, rx, rz, z in skull], {'Head': 1}, lambda c, n, i: (some(TAWNY, UMBER, TAWNY, RUFOUS) if n[1] < .75 else UMBER, 1), rough=.0012, caps=(0, .002))
A12 = np.arange(12) / 12 * 2 * np.pi
disk = lambda r, z, y=.342: np.array([[r * 1.10 * np.sin(a), y + r * (.94 if np.cos(a) > 0 else 1.) * np.cos(a) - .10 * r * max(0, np.cos(6 * a)) * (abs(a) < .1), z - 7.5 * r * r * (1 if r > .03 else .4) * (.55 + .45 * abs(np.sin(a)))] for a in A12])
m.shell('Face', [disk(.044, .038), disk(.0475, .0600), disk(.0385, .0655), disk(.016, .0600)], {'Head': 1}, lambda c, n, i: ((UMBER if i == 0 else UMBER * .8 if i == 1 else CREAM if abs(c[0]) < .010 else DISK), 0 if i > 1 else 1), caps=(0, .0005))
eye = lambda r, z, a, dy=0: np.array([[.0195 + r * np.cos(t), .346 + dy + r * np.sin(t), z - .006] for t in a])
six = np.arange(5) / 5 * 2 * np.pi
m.shell('Eyes', [eye(.0088, .050, six), eye(.0088, .0640, six), eye(.0050, .0668, six)], {'Head': 1}, flat(EYE), mirror=True)
half = np.radians([-6, 45, 95, 145, 190])
m.shell('Lids', [eye(.0122, .050, half, .0012), eye(.0118, .0670, half, .0012), eye(.0070, .0692, half, .0014)], {'Head': 1}, flat(LID, 1), mirror=True)
nose = lambda y, z, w, d: np.array([[0, 0, -.006]]) + np.array([[0, y, z + d], [w, y - .001, z + d * .3], [w * .8, y, z - d], [-w * .8, y, z - d], [-w, y - .001, z + d * .3]])
m.shell('Beak', [nose(.346, .0610, .0040, .0045), nose(.336, .0650, .0056, .0068), nose(.326, .0675, .0040, .0052)] + [np.array([[0, .3135, .0635]])], {'Head': 1}, lambda c, n, i: (BILL * (1 if i < 2 else .75), 0))
m.shell('Jaw', [nose(.330, .0590, .0042, .0036), nose(.322, .0620, .0034, .0034)] + [np.array([[0, .3165, .0580]])], {'Jaw': 1}, flat(MOUTH * .9))

# wings, drawn spread: (out, back) from the shoulder
ARM, HAND, TIP = {'Wing.L': 1}, {'Wing2.L': 1}, {'Wing3.L': 1}
cover = [(-.016, -.012, .078, .006), (.030, -.032, .092, .012), (.080, -.042, .086, .012), (.124, -.046, .058, .010), (.146, -.036, .014, .005)]
m.shell('Wings', [wing.rest([(o * q, a * q, .0014), (o * q, (a + (b - a) * .34) * q, h * q), (o * q, b * q, .0022), (o * q, (a + b) / 2 * q, .0007)], ARM) for o, a, b, h in cover], ARM, lambda c, n, i: (SAND * .9 if c[0] * n[0] < 0 else some(TAWNY, UMBER, RUFOUS, UMBER * 1.15, SAND), 1), mirror=True)
m.shell('Wings2', [wing.rest([(o * q, a * q, -.0008), ((o + .006) * q, (a + b) / 2 * q, .0036), (o * q, b * q, -.0008)], w) for o, a, b, w in ((.138, -.046, .034, HAND), (.190, -.046, .040, mix('Wing2.L', 'Wing3.L', .5)))] + [wing.rest([(.262 * q, -.030 * q, -.0008)], TIP)], [HAND, mix('Wing2.L', 'Wing3.L', .5), TIP], lambda c, n, i: (UMBER, 1), mirror=True)
fold = lambda w: mix('Wing.L', 'Wing2.L', w)
m.shell('Coverts', [wing.rest([(o * q, a * q, .0028), (o * q, (a + b) / 2 * q, .0046), (o * q, b * q, .0028)], w) for o, a, b, w in ((-.012, .062, .100, fold(.03)), (.050, .066, .112, fold(.12)), (.108, .050, .100, fold(.24)))], [fold(.03), fold(.12), fold(.24)], lambda c, n, i: (CREAM * .95 if i else SAND, 1), mirror=True)
plumes = [((.000, .030), (-.014, .184), .058, ARM), ((.036, .026), (.026, .194), .058, fold(.12)), ((.070, .020), (.068, .194), .058, fold(.27)), ((.104, .012), (.110, .190), .058, fold(.44)), ((.122, .002), (.152, .186), .056, HAND), ((.132, -.008), (.200, .184), .054, HAND)]
plumes += [((.140 + .004 * k, -.016 - .002 * k), tip, .050, mix('Wing2.L', 'Wing3.L', w)) for k, (tip, w) in enumerate((((.258, .188), .10), ((.318, .184), .30), ((.380, .170), .50), ((.440, .144), .68), ((.504, .098), .85), ((.556, .030), 1.)))]


def barred(place, root, tip, wide, layer, w, k, mirror, part, narrow=.55):
    """A feather in three bands."""
    a, b = np.array(root, float), np.array(tip, float); d = (b - a) / np.linalg.norm(b - a); n = np.array([-d[1], d[0]]) * wide / 2; row = lambda t, g: place([(*(a + (b - a) * t - n * g), layer), (*(a + (b - a) * t), layer + .0009), (*(a + (b - a) * t + n * g), layer)], w)
    m.shell(part, [row(0, narrow), row(.50, .92), row(.74, 1.), place([(*b, layer)], w)], w, lambda c, n, i: ((SAND, UMBER, TAWNY)[i] * (1 if k % 2 else .92), 1), mirror=mirror)


for k, (root, tip, wide, w) in enumerate(plumes): barred(wing.rest, np.array(root) * q, np.array(tip) * q, wide * q, -.0011 * k, w, k, True, 'Plumes')

slope = np.radians(RUMP); back, up = np.array([0, -np.sin(slope), -np.cos(slope)]), np.array([0, np.cos(slope), -np.sin(slope)]); O = np.array([0, .127, -.085])
for k, (long, a) in enumerate(((.122, 0), (.118, 5), (.110, 10.5))):
    for side in (1, -1) if k else (1,):
        d = np.array([np.sin(np.radians(a)) * side, np.cos(np.radians(a))]); place = lambda g, w: np.array([O + x * np.array([1, 0, 0]) + y * back + z * up for x, y, z in g])
        barred(place, d * .002 + [.0050 * k * side, 0], d * long + [.0050 * k * side, 0], .038, -.0013 * (2 * k - (side > 0)) if k else 0, mix('Tail', 'Fan.L' if side > 0 else 'Fan.R', k / 2), k, False, 'Tail')

for shells in m.parts.values():
    for p in shells: p['v'] = stand(p['v'])

drum = [oval(.034, .112, -.012, .019, .032), oval(.039, .080, .008, .024, .031), oval(.039, .054, .001, .0180, .0205), oval(.039, .036, -.009, .0125, .0145), oval(.039, .012, .000, .0105, .0120)]
m.shell('Legs', drum, [mix('Hips', 'Thigh.L', .6), mix('Thigh.L', 'Shin.L', .6), {'Shin.L': 1}, mix('Shin.L', 'Foot.L', .5), mix('Foot.L', 'Toes.L', .5)], lambda c, n, i: (some(CREAM, SAND) if i else SAND, 1), rough=.0010, mirror=True)
for name, a, long, near in (('Toes', 10, .044, .001), ('Toes2', -26, .038, .004), ('Toes3', 62, .034, .005), ('Toes4', 176, .028, .003)):
    d = np.array([np.sin(np.radians(a)), 0, np.cos(np.radians(a))]); o = np.array([.039, 0, .002])
    toe = tube([o + d * near + [0, .0046, 0], o + d * long * .60 + [0, .0040, 0], o + d * long + [0, .0004, 0]], (.0088, .0070), 3, up=(0, 1, 0), flat=.85)
    for r in toe: r[r[:, 1] < .0026, 1] = 0.
    m.shell(name, toe, {'Toes.L': 1}, lambda c, n, i: (CLAW if i else SAND * (1 if n[1] > .3 else .8), 0), mirror=True)

rig = Rig(J, bird.legs(.039, .046))
style = perch.Percher(.40, rig, wing=wing, axis=AXIS, rump=RUMP, walk=(.52, 22, 14 / 22, .09), hop=(1.5, 18, 1 / 3, .12), bill=(.004, .130), beat=(14, 3, 44, 10), speed=7., ahead=(-.28, .16), legs=((8, 0, 0), 40, 20, 62), low=-.25, stoop=62, down=(-.46, .28, 58))
end = tuple(stand(wing.rest([(.550 * q, .0, -.014)], TIP)[0]))
anchors = {'Cast.L': ('Wing3.L', end), 'Cast.R': ('Wing3.R', (-end[0], *end[1:])), 'Mouth': ('Head', tuple(stand((0, .316, .070)))), 'Back': ('Chest', tuple(stand((0, .262, -.060)))), 'HeadTop': ('Head', (0, .445, .004)), 'Letter': ('Foot.L', (.040, .026, .004)), 'Claws': ('Toes.L', (0, .006, .030))}
finish.build(HERE, 'owl', m, rig, perch.owls, style, anchors, dict(height=.40, shoulder=.28, radius=.12, mass=.6), bare=('Wings', 'Wings2', 'Coverts', 'Plumes', 'Tail', 'Face'), held=('Lids', 'Face', 'Wings', 'Wings2', 'Coverts', 'Plumes', 'Tail'))
