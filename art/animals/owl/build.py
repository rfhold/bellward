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
import blades
import flock
from motion import K, bump, smooth
from rig import Rig
from shape import color, mix, oval, ring, tube

TAWNY, UMBER, SAND, CREAM, DARK, RUFOUS = color(158, 116, 78), color(112, 80, 58), color(196, 164, 120), color(228, 212, 184), color(70, 54, 46), color(140, 98, 66)
BILL, CLAW, EYE, LID, MOUTH, DISK = color(176, 158, 118), color(62, 54, 50), color(26, 18, 16), color(150, 118, 88), color(140, 84, 78), color(230, 214, 188)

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
WIDE = (1.05, 1.12, 1.18, 1.22, 1.26, 1.28, 1.24)   # no neck: the shoulders go into the head
trunk = [((-.100, .1260), (-.086, .1080), .018), ((-.092, .1620), (-.052, .0980), .040), ((-.080, .2020), (-.010, .1020), .057), ((-.068, .2420), (.034, .1320), .066), ((-.056, .2760), (.055, .1900), .068), ((-.046, .3040), (.056, .2500), .060), ((-.036, .3220), (.046, .2940), .046)]
base = [mix('Hips', 'Tail', .85), mix('Hips', 'Tail', .3), {'Hips': 1}, mix('Hips', 'Chest', .5), {'Chest': 1}, mix('Chest', 'Neck', .6), mix('Neck', 'Neck2', .6)]
m.shell('Body', [ring(a, b, w * k, EGG) for (a, b, w), k in zip(trunk, WIDE)], base, lambda c, n, i: ((CREAM if i % 2 else SAND if n[2] > .15 and c[2] > -.02 + .1 * (c[1] - .2) or n[1] < -.4 else UMBER if n[1] > .35 else TAWNY), 1), rough=.002, caps=(.003, 0))

# level rings, so that the head can turn far round
skull = [(.286, .042, .044, .003), (.303, .057, .053, .004), (.330, .0635, .057, .005), (.360, .0610, .055, .004), (.384, .0460, .042, .001), (.398, .0230, .022, -.002)]
m.shell('Head', [oval(0, y, z, rx, rz, 9) for y, rx, rz, z in skull], {'Head': 1}, lambda c, n, i: (TAWNY if n[1] < .45 else UMBER, 1), rough=.0012, caps=(0, .002))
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
m.shell('Wings', [wing.rest([(o * q, a * q, .0014), (o * q, (a + (b - a) * .34) * q, h * q), (o * q, b * q, .0022), (o * q, (a + b) / 2 * q, .0007)], ARM) for o, a, b, h in cover], ARM, lambda c, n, i: (SAND * .9 if c[0] * n[0] < 0 else UMBER if i < 2 else TAWNY, 1), mirror=True)
m.shell('Wings2', [wing.rest([(o * q, a * q, -.0008), ((o + .006) * q, (a + b) / 2 * q, .0036), (o * q, b * q, -.0008)], w) for o, a, b, w in ((.138, -.046, .034, HAND), (.190, -.046, .040, mix('Wing2.L', 'Wing3.L', .5)))] + [wing.rest([(.262 * q, -.030 * q, -.0008)], TIP)], [HAND, mix('Wing2.L', 'Wing3.L', .5), TIP], lambda c, n, i: (UMBER, 1), mirror=True)
fold = lambda w: mix('Wing.L', 'Wing2.L', w)
m.shell('Coverts', [wing.rest([(o * q, a * q, .0028), (o * q, (a + b) / 2 * q, .0046), (o * q, b * q, .0028)], w) for o, a, b, w in ((-.012, .062, .100, fold(.03)), (.050, .066, .112, fold(.12)), (.108, .050, .100, fold(.24)))], [fold(.03), fold(.12), fold(.24)], lambda c, n, i: (CREAM * .95 if i else SAND, 1), mirror=True)
arm = [((.004, .028), (-.010, .218), .098, ARM), ((.062, .020), (.070, .240), .102, fold(.30)), ((.118, .006), (.150, .234), .100, HAND)]
hand = [((.140, -.012), (.244, .232), .098, mix('Wing2.L', 'Wing3.L', .25)), ((.146, -.018), (.352, .206), .096, mix('Wing2.L', 'Wing3.L', .55)), ((.150, -.022), (.452, .140), .092, mix('Wing2.L', 'Wing3.L', .82)), ((.152, -.026), (.500, .040), .080, TIP)]
blades.wing(m, wing.rest, arm + hand, lambda k, i: (SAND, TAWNY, UMBER)[i] * (1, .93, 1.05)[k % 3], q, end=.86, slant=.10)

slope = np.radians(RUMP); back, up = np.array([0, -np.sin(slope), -np.cos(slope)]), np.array([0, np.cos(slope), -np.sin(slope)]); O = np.array([0, .127, -.085])
for k, (long, a) in enumerate(((.122, 0), (.118, 5), (.110, 10.5))):
    for side in (1, -1) if k else (1,):
        d = np.array([np.sin(np.radians(a)) * side, np.cos(np.radians(a))]); place = lambda g, w: np.array([O + x * np.array([1, 0, 0]) + y * back + z * up for x, y, z in g])
        blades.vane(m, 'Tail', place, d * .002 + [.0050 * k * side, 0], d * long + [.0050 * k * side, 0], .050, -.0013 * (2 * k - (side > 0)) if k else 0, mix('Tail', 'Fan.L' if side > 0 else 'Fan.R', k / 2), lambda c, n, i: ((SAND, TAWNY, UMBER)[i], 1), mirror=False, end=.86)

BROAD, MID = np.array([1.46, 1.16, 1.24]), np.array([0, .318, .000])   # a great flat face on a broad head
for part in ('Head', 'Face', 'Eyes', 'Lids', 'Beak', 'Jaw'):
    for p in m.parts[part]: p['v'] = MID + (p['v'] - MID) * BROAD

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

# ---- movement

HOME = dict(at=(0, .01, 0), head=(0, 0, 2))
FLY = flock.flying((1., 1., .82), bob=.07, sway=2., fan=.55, soft=.30, droop=-2., looks=((0, 0), (.3, 0), (.45, -26), (.75, -26), (.92, 0)))


def waiting():
    """A post with a face. Nothing of the body moves for five seconds; only the face goes round, and once it is laid on its side, to hear better."""
    eyes = ((.70, (0, 0, 2, 84, 0)), (1.95, (0, .02, 6, 84, 24)), (2.60, (0, 0, 2, -30, 0)), (3.05, (.02, .03, 10, -30, -46)), (4.05, (0, 0, 0, 0, 0)))
    return flock.play([(1.3, dict(chest=(0, 0))), (3.0, dict(chest=(1.5, 0))), (4., dict(chest=(0, 0)))], 5., HOME, eyes, quick=.34, loop=True)


def tearing_():
    """It treads on the thing, bends slowly far down, pulls with the whole body, and swallows with the face to the sky."""
    a = dict(at=(0, -.02, 0), hips=(0, 0, 0), head=(0, 0, 0), jaw=(0,), wing=(0,) * 7, tail=(0,) * 4); down = dict(at=(0, -.13, .02), hips=(38, 0, 0), bite=(1, .05, .42, 62), jaw=(20,), wing=(.16, 6, 0, 0, 0, 0, 0), tail=(-10, 0, 0, .2)); keys = [(0, a | dict(bite=(0, .05, .42, 62)))]
    for t, m in ((.45, 1), (1.45, -1)): keys += [(t, dict(bite=(0, .05, .42, 62), at=(0, -.02, 0), hips=(0, 0, 0))), (t + .28, down), (t + .36, down | dict(jaw=(2,))), (t + .50, dict(at=(-.03 * m, -.07, -.12), hips=(22, 0, 8 * m), bite=(.45, .05, .42, 40), jaw=(4,), wing=(.34, 18))), (t + .58, dict(at=(-.03 * m, -.08, -.08), hips=(26, 0, 8 * m), bite=(.55, .05, .42, 44)))]
    keys += [(2.35, dict(bite=(0, .05, .42, 62), at=(0, .02, -.02), hips=(-8, 0, 0), head=(.05, -.05, -38), jaw=(20,), wing=(0,) * 7, tail=(4, 0, 0, 0))), (2.50, dict(head=(.09, -.02, -46), jaw=(4,))), (2.64, dict(head=(.04, -.03, -30), jaw=(12,))), (2.80, dict(head=(.06, 0, -10), jaw=(0,), at=(0, 0, 0), hips=(0, 0, 0))), (3.0, dict(head=(0, 0, 2, 0, 0))), (3.25, dict(head=(0, 0, 2, 150, 0))), (3.62, dict(head=(0, 0, 2, 150, 0))), (4., a)]
    return flock.play(keys, 4., HOME, loop=True)


def waddling(s):
    """On its short legs it rolls like a sailor; the face stays level."""
    return flock.gait(s, (.52, 22, 14 / 22, .13), dict(at=[(.0, (0, -.045, 0)), (.32, (.075, -.02, 0)), (.5, (0, -.045, 0)), (.82, (-.075, -.02, 0))], hips=[(0, (5, -10, 0)), (.32, (5, 0, 13)), (.5, (5, 10, 0)), (.82, (5, 0, -13))], head=[(0, (-.02, .01, 2, 0, 0))]), heel=30, back=50, fold=20, reach=.0, close=.03, land=2)


def bounding_(s):
    return flock.gait(s, (1.5, 18, 1 / 3, .13), dict(at=[(.10, (0, -.09, 0)), (.33, (0, .12, 0)), (.60, (0, -.09, 0)), (.83, (0, .12, 0))], hips=[(.05, (24,)), (.30, (8,)), (.55, (24,)), (.80, (8,))], wing=[(.08, (.62, -4, 0, 0, 0, 0, 0)), (.30, (.80, 48, 6, 0, 10, 0, 0)), (.58, (.62, -4, 0, 0, 0, 0, 0)), (.80, (.80, 48, 6, 0, 10, 0, 0))], head=[(.1, (-.10, .10, 6)), (.33, (-.02, .10, 0)), (.6, (-.10, .10, 6)), (.83, (-.02, .10, 0))]), lag=1 / 9, heel=36, back=56, reach=.0, close=-.02)


def hopping_up():
    keys = [(.18, dict(at=(0, -.06, -.03), hips=(14, 0, 0), head=(-.06, .05, 0), wing=(0,) * 7)), (.27, dict(at=(0, .10, 0), hips=(-6, 0, 0), wing=(1., 62, 0, 0, 6, 8, 0), tail=(10, 0, 0, .6), head=(.08, .02, 0))), (.44, dict(at=(0, .55, .04), hips=(6, 0, 0), wing=(1., -26, 6, 14, 0, 14, 0), head=(.52, .06, 4))), (.62, dict(at=(0, .16, .02), hips=(-10, 0, 0), wing=(1., 34, 8, 0, -10, 6, 0), tail=(16, 0, 0, 1), head=(.18, .03, 8))), (.76, dict(at=(0, -.06, .02), hips=(10, 0, 0), wing=(.8, 30, 0, 0, 0, 0, 0), head=(-.04, .04, 2)))]
    return flock.play(keys + flock.air(.25, .685, ((-30, 0, 4), 40, 4, 10)), 1., HOME)


def snapping(s):
    """It grows to twice its width before it strikes, and the face comes out of the feathers."""
    keys = [(.24, dict(at=(0, .0, -.07), hips=(-8, 0, 0), head=(0, -.10, 6), wing=(.80, 26, -8, 0, 40, 0, 0), jaw=(16,), tail=(8, 0, 0, .5))), (.36, dict(at=(0, .0, -.09), hips=(-10, 0, 0), wing=(.86, 32, -8, 0, 44, 0, 0))), (.467, dict(at=(0, -.09, .06), hips=(28, 0, 0), wing=(.9, 48, -14, 0, 20, 0, 0), jaw=(12,), tail=(-12, 0, 0, .8))), (.54, dict(at=(0, -.09, .05), hips=(26, 0, 0), jaw=(0,), bite=(.9, .335, .62, 34))), (.74, dict(at=(0, 0, -.02), hips=(-3, 0, 0), wing=(.45, 14, 0, 0, 20, 0, 0), bite=(0, .335, .62, 20))), (.92, dict(wing=(.06, 3), at=(0, .01, 0)))]
    return flock.play(flock.sure(s, sorted(keys + [(.361, dict(bite=(0, .335, .62, 0)))], key=lambda k: k[0]), .467, .1342, .2638, 40, anchors['Mouth'][1], HOME), 1., HOME)


def looming():
    """Both wings stand like a shield behind the face, and it sways."""
    keys = [(0, dict(at=(.05, -.07, 0), hips=(14, 0, 8), head=(-.14, .10, 8, 0, -16), wing=(.96, 30, -10, 8, 62, 6, 0), tail=(6, 0, 0, 1), jaw=(0,))), (.45, dict(jaw=(0,))), (.55, dict(jaw=(20,))), (.62, dict(jaw=(0,))), (1., dict(at=(-.05, -.07, 0), hips=(14, 0, -8), head=(-.14, .10, 8, 0, 16), wing=(.96, 38, -10, 12, 62, 8, 0))), (1.45, dict(jaw=(0,))), (1.55, dict(jaw=(20,))), (1.62, dict(jaw=(0,)))]
    return flock.play(keys, 2., None, loop=True)


def thinning():
    """It makes itself narrow with fright, then all feathers come up again."""
    keys = [(.10, dict(at=(-.02, .03, -.07), hips=(-12, 0, 8), head=(.10, -.06, -14, -20, 20), jaw=(18,), wing=(.70, 50, 0, 0, 0, 0, 0), tail=(12, 0, 0, .6))), (.24, dict(at=(0, -.05, -.02), hips=(8, 0, -3), head=(-.05, .03, 8, 10, -8), wing=(.55, 0), jaw=(0,))), (.36, dict(at=(0, .0, 0), hips=(-2, 0, 0), wing=(.18, 6)))]
    return flock.play(keys, .5, HOME)


DEAD = dict(at=(-0.04, -0.25, -0.03), hips=(68, -8, 3), chest=(5, 0, 0), tail=(-77, 0, 0, 0.75), head=(-0.59, 0.41, 62, 44, -111), wing=(0.12, -8, 0, 0, 0, 0, 0), wingL=(0.84, -10, 4, 5, -42, 6, 14), wingR=(0.46, -28, -10, 65, -16, -20, 30))
LEGS = dict(L=((19, 56, -8), 32, -39, 67), R=((35, 45, -10), 6, -30, 84))


def folding():
    """It sways, the wings open once without a sound, and it lies down on its own face like a cloth."""
    keys = [(.12, dict(at=(0, .02, -.05), hips=(-12, 0, -4), head=(.03, -.08, -22, 14, 0), jaw=(14,), wing=(.5, 40, 0, 0, 0, 0, 0))), (.36, dict(at=(.05, -.02, -.02), hips=(-2, 0, 14), head=(-.01, .0, 8, 20, 30), wing=(1., 40, 0, 6, 0, 8, 0), tail=(6, 0, 0, .9), jaw=(4,))), (.60, dict(at=(-.02, -.18, .04), hips=(34, -6, 6), head=(-.24, .20, 30, 36, 10), wing=(1., 26, 0, 10, 0, 14, 0), jaw=(0,)))]
    return flock.dying(keys, DEAD, (.50, .94), HOME, LEGS)


def gathering_():
    keys = [(.34, dict(at=(0, -.22, 0), hips=(26, 0, 0), head=(-.20, .10, 0), wing=(.80, 34, 0, 0, 0, 0, 0))), (.58, dict(wing=(.80, -10, 0, 0, 0, 0, 0))), (.82, dict(at=(0, -.05, 0), hips=(10, 0, 0), head=(-.04, .04, 0), wing=(.5, 30, 0, 0, 0, 0, 0))), (1.0, dict(at=(0, .02, 0), hips=(-4, 0, 0), wing=(.24, 10))), (1.30, dict(at=(0, .01, 0), hips=(0, 0, 0), wing=(.1, 4)))]
    return flock.getting(keys, DEAD, .48, HOME, LEGS, (.36, .80), shake=[('hips', (0, 6, 5), 8, .98, 1.36), ('head', (0, 0, 0, 0, 30), 8, .98, 1.34)])


def turning_():
    """The body is asleep; the face goes the whole way round to the back, stays there, and comes home over the other shoulder."""
    keys = [(.55, dict(head=(0, 0, 2, 0, 0))), (1.05, dict(head=(.02, 0, 2, 100, 0))), (1.35, dict(head=(.02, 0, 2, 100, 0))), (1.80, dict(head=(.03, 0, 0, 172, 0), chest=(0, 4))), (3.05, dict(head=(.03, 0, 0, 172, 0), chest=(0, 4))), (3.75, dict(head=(.0, 0, 2, -64, 0), chest=(0, 0))), (4.55, dict(head=(.0, 0, 6, -64, -20))), (5.3, dict(head=(0, 0, 2, 0, 0)))]
    return flock.play(keys, 6., HOME)


STOOP = .80


def dropping_on(s, t, T):
    """No beat, no sound: it lays the wings up, sinks like a stone behind its own face, and the feet are there first. Then it stands over the thing with the wings let down around it and looks behind itself."""
    h = s.size; k = lambda *a: K(t, *a); d = STOOP; e = FLY(s, 0, 1.); e.move[1] += s.rise; q = flock.Pose()
    after = [(d, {}), (d + .10, dict(at=(0, -.13, .02), hips=(24, 0, 0), chest=(0, 0), head=(-.18, .12, 24, 0, 0), wing=(1., 14, 10, -6, 34, -8, 0), tail=(-8, 0, 0, 1), jaw=(14,))), (d + .28, dict(at=(0, -.10, 0), hips=(20, 0, 0), head=(-.12, .10, 6, 0, 0), wing=(1., 8, 6, -10, 36, -8, 0), jaw=(0,))), (d + .40, dict(head=(-.10, .08, 2, 96, 0))), (d + .58, dict(head=(-.06, .05, 2, 96, 0), wing=(.8, 8, 0, 0, 30, 0, 0), at=(0, -.06, 0), hips=(10, 0, 0))), (d + .76, dict(head=(0, 0, 2, 20, 0), wing=(.18, 4), tail=(0, 0, 0, .1)))]
    x = min(1, t / d); q.move += [0, s.rise * (1 - x ** 2.1), h * k((0, 0), (.4, .10), (d, -.04))]; q.add(Hips=(k((0, s.axis), (.30, s.axis - 6), (d - .22, 10), (d, -14)), 0))
    bird.neck(s, q, k((0, s.ahead[0]), (.4, -.16), (d, .0)), k((0, s.ahead[1]), (.4, .16), (d, .06)), k((0, 2), (.4, 22), (d, 30))); s.wing.open(q, 1., k((0, sum(s.beat[2:])), (.24, 44), (d - .14, 62), (d, 40)), k((0, -5), (.3, -8), (d, 12)), hand=k((0, 0), (.3, 8), (d, 0)), tip=k((0, 0), (.3, 10), (d, 8)), twist=k((0, 0), (d, -16)))
    flock.tail(s, q, k((0, -4), (.4, 10), (d, 18)), 0, 0, k((0, .55), (.4, 1), (d, 1)))
    p = flock.play(after, T, HOME)(s, max(t, d), T); p = flock.toward(q, p, smooth((t - d + .03) / .12)) if t < d + .1 else p; on = 1 - smooth((t - d + .05) / .06)
    if on > 0:
        for leg in 'LR': p.limp[leg] = (on, flock.limbs(s.legs, [(-62, 0, 0), 14, 12, -34], k((.24, 0), (d - .14, 1))))
    return flock.toward(p, e, 1 - smooth(t / .20))


def clips(s):
    up = lambda go: [(.14, dict(at=(0, -.10, -.02), hips=(16, 0, 0), head=(-.06, .10, -6))), (go - .10, dict(at=(0, -.14, 0), hips=(20, 0, 0), wing=(.9, 40, 0, 0, 0, 0, 0))), (go, dict(at=(0, .05, .10), hips=(-14, 0, 0), wing=(1., 64, 0, 0, 0, 6, 0), head=(.08, .16, -10), tail=(14, 0, 0, .8)))]
    down = lambda d: [(d + .12, dict(at=(0, -.09, .02), hips=(12, 0, 0), head=(-.05, .06, 4), wing=(1., 42, 0, 6, 0, 8, 0), tail=(6, 0, 0, .8))), (d + .32, dict(at=(0, .02, 0), hips=(-2, 0, 0), head=(0, 0, 2), wing=(.4, 14), tail=(0,) * 4)), (d + .46, dict(wing=(.05, 2)))]
    leap, hit = hopping_up(), snapping(s)
    return flock.table(s, {'Standing': (waiting(), 151, True, {}), 'Eating': (tearing_(), 121, True, {}), 'Walking': waddling(s), 'Running': bounding_(s), 'Leaping': (leap, 31, False, dict(air=bird.off_ground(leap, s, 31))), 'Striking': (hit, 31, False, dict(hits=[bird.PECK], by='Mouth')), 'Casting': (looming(), 61, True, {}), 'Hurt': (thinning(), 16, False, {}), 'Falling': (folding(), 39, False, {}), 'Rising': (gathering_(), 49, False, {}),
        'TakeOff': flock.leaving(FLY, up, HOME, amps=(1.3, 1.2, 1.05), steep=-14, soft=.30), 'Flying': FLY, 'Gliding': flock.gliding(lift=3, hand=2, tip=5, sway=8, fan=1., look=40, sweep=9), 'Landing': flock.arriving(FLY, down, HOME, brake=-18, flaps=14, hz=2.6, soft=.4, legs=((-58, 0, 0), 14, 12, -30)), 'Turn': (turning_(), 181, False, {}), 'Dive': (dropping_on, 52, False, dict(rise=s.rise, air=bird.off_ground(dropping_on, s, 52), hits=[STOOP], by='Claws'))})


finish.build(HERE, 'owl', m, rig, clips, style, anchors, dict(height=.40, shoulder=.28, radius=.12, mass=.6), bare=('Wings', 'Wings2', 'Coverts', 'Plumes', 'Tail', 'Face'), held=('Lids', 'Face', 'Wings', 'Wings2', 'Coverts', 'Plumes', 'Tail'))
