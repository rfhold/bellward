"""Parrot in the manner of a macaw. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Sturdy and upright, broad head with a deep hooked grey bill and a bare pale cheek, red body, a yellow band on the wing, blue quills, long tail in steps, two toes ahead and two behind."""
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
from shape import color, mix, oval as oval_, ring as ring_, tube

SCARLET, WINE, FLAME, GOLD, AMBER, BLUE, STEEL = color(158, 58, 46), color(116, 42, 40), color(172, 76, 56), color(190, 152, 78), color(166, 124, 62), color(60, 98, 136), color(44, 68, 104)
FACE, BILL, HORN, LEG, CLAW, EYE, RIM, MOUTH = color(204, 196, 178), color(96, 94, 94), color(134, 130, 126), color(116, 110, 106), color(62, 58, 58), color(30, 22, 18), color(150, 142, 128), color(120, 78, 74)

LOW = .016  # short legs
ring = lambda a, b, w, o: ring_((a[0], a[1] - LOW), (b[0], b[1] - LOW), w, o)
oval = lambda x, y, z, *a: oval_(x, y - LOW * min(1, max(0, (y - .006) / .06)), z, *a)
AXIS, RUMP, q = 38, 24, .60
wing = bird.Wing((.037, .177 - LOW, -.001), (.128 * q, -.028 * q), (.150 * q, -.031 * q), AXIS, (25, 6, 9), (-24, 36, 92))
J = {'Hips': (None, (0, .125, -.020)), 'Chest': ('Hips', (0, .138, .006)), 'Neck': ('Chest', (0, .158, .022)), 'Neck2': ('Neck', (0, .186, .034)), 'Head': ('Neck2', (0, .212, .040)), 'Jaw': ('Head', (0, .204, .066)), 'Tail': ('Hips', (0, .112, -.070))}
J = {k: (b, (x, y - LOW, z)) for k, (b, (x, y, z)) in J.items()}
J |= wing.joints() | {'Fan.L': ('Tail', (.004, .112 - LOW, -.071)), 'Fan.R': ('Tail', (-.004, .112 - LOW, -.071))}
for s, k in (('.L', 1), ('.R', -1)):
    J |= {'Thigh' + s: ('Hips', (k * .020, .084, -.010)), 'Shin' + s: ('Thigh' + s, (k * .025, .056, .017)), 'Foot' + s: ('Shin' + s, (k * .025, .0285, -.010)), 'Toes' + s: ('Foot' + s, (k * .025, .007, .002))}

m = bird.Plumage(41); m.hidden = ('Plumes', 'Tail')
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)
EGG = ((0, 0), (.06, .50), (.28, .92), (.60, 1), (.90, .56), (1, 0))
trunk = [((-.094, .1080), (-.084, .0960), .013), ((-.072, .1290), (-.054, .0860), .025), ((-.047, .1510), (-.024, .0780), .036), ((-.021, .1730), (.012, .0770), .044), ((-.001, .1910), (.041, .0920), .0470), ((.009, .2050), (.057, .1220), .0425), ((.014, .2180), (.059, .1520), .0335), ((.018, .2300), (.057, .1760), .0280)]
base = [mix('Hips', 'Tail', .85), mix('Hips', 'Tail', .3), {'Hips': 1}, mix('Hips', 'Chest', .4), {'Chest': 1}, mix('Chest', 'Neck', .5), mix('Neck', 'Neck2', .5), mix('Neck2', 'Head', .35)]


def coat(c, n, i):
    if i <= 1 and n[1] > .3: return BLUE, 1
    if n[1] < -.35: return WINE, 1
    return (FLAME if n[1] > .45 else SCARLET), 1


m.shell('Body', [ring(*r, EGG) for r in trunk], base, coat, rough=.0014, caps=(.003, 0))

SKULL = ((0, 0), (.08, .62), (.42, 1), (.78, .86), (1, .34), (1, 0))
skull = [((.018, .2300), (.057, .1760), .0265), ((.025, .2420), (.066, .1850), .0270), ((.043, .2480), (.077, .1890), .0255), ((.063, .2440), (.080, .1940), .0205), ((.077, .2340), (.082, .2010), .0135)]


def face(c, n, i):
    if i >= 2 and abs(n[0]) > .5 and .194 < c[1] + LOW < .236: return FACE, 0
    return (FLAME if n[1] > .5 else SCARLET), 1


m.shell('Head', [ring(*r, SKULL) for r in skull], [mix('Neck2', 'Head', .7)] + [{'Head': 1}] * 4, face, rough=.0006)
KEEL = ((0, 0), (.42, 1), (1, .72), (1, 0))
hook = [((.070, .2360), (.073, .2050), .0130), ((.091, .2330), (.088, .2035), .0118), ((.107, .2200), (.098, .1990), .0082), ((.1135, .2040), (.1045, .1930), .0048)]
m.shell('Beak', [ring(*r, KEEL) for r in hook] + [np.array([[0, .1800 - LOW, .1080]])], {'Head': 1}, lambda c, n, i: (HORN if n[1] > .35 else BILL * (1 if i < 2 else .8), 0))
m.shell('Jaw', [ring(*r, ((0, 0), (0, .9), (.6, 1), (1, 0))) for r in (((.070, .2050), (.066, .1840), .0112), ((.087, .2030), (.081, .1830), .0088))] + [np.array([[0, .1950 - LOW, .0970]])], {'Jaw': 1}, lambda c, n, i: (MOUTH if n[1] > .8 else BILL * .85, 0))
for name, r, out, tone in (('Lids', .0052, .0007, RIM), ('Eyes', .0032, .0013, EYE)):
    a = np.arange(4) / 4 * 2 * np.pi + .3; row = lambda k, g: np.array([[.0244 - (z - .062) * .34 + k, .2215 - LOW + y, z] for y, z in zip(r * g * np.sin(a), .0620 + r * g * np.cos(a))])
    m.shell(name, [row(-.004, 1.), row(out, .8)], {'Head': 1}, flat(tone), mirror=True)

# wings, drawn spread: (out, back) from the shoulder
ARM, HAND, TIP = {'Wing.L': 1}, {'Wing2.L': 1}, {'Wing3.L': 1}
cover = [(-.016, -.012, .070, .006), (.030, -.032, .080, .012), (.080, -.042, .074, .011), (.124, -.046, .050, .009), (.146, -.036, .014, .005)]
upper = lambda c, n, i: (WINE if c[0] * n[0] < 0 else (SCARLET if i < 2 else FLAME), 1)
m.shell('Wings', [wing.rest([(o * q, a * q, .0010), (o * q, (a + (b - a) * .34) * q, h * q), (o * q, b * q, .0016), (o * q, (a + b) / 2 * q, .0005)], ARM) for o, a, b, h in cover], ARM, upper, mirror=True)
m.shell('Wings2', [wing.rest([(o * q, a * q, -.0006), ((o + .006) * q, (a + b) / 2 * q, .0028), (o * q, b * q, -.0006)], w) for o, a, b, w in ((.138, -.046, .030, HAND), (.190, -.046, .036, mix('Wing2.L', 'Wing3.L', .5)))] + [wing.rest([(.262 * q, -.030 * q, -.0006)], TIP)], [HAND, mix('Wing2.L', 'Wing3.L', .5), TIP], lambda c, n, i: (SCARLET, 1), mirror=True)
fold = lambda w: mix('Wing.L', 'Wing2.L', w)
m.shell('Coverts', [wing.rest([(o * q, a * q, .0024), (o * q, (a + b) / 2 * q, .0038), (o * q, b * q, .0024)], w) for o, a, b, w in ((-.012, .052, .098, fold(.03)), (.050, .050, .104, fold(.12)), (.108, .040, .092, fold(.24)))], [fold(.03), fold(.12), fold(.24)], lambda c, n, i: (GOLD if i else AMBER, 1), mirror=True)
arm = [((.004, .028), (-.008, .140), .078, ARM), ((.054, .020), (.054, .158), .082, fold(.26)), ((.106, .006), (.122, .148), .076, HAND)]
hand = [((.138, -.012), (.212, .154), .064, mix('Wing2.L', 'Wing3.L', .10)), ((.142, -.016), (.318, .146), .062, mix('Wing2.L', 'Wing3.L', .40)), ((.148, -.020), (.430, .112), .058, mix('Wing2.L', 'Wing3.L', .72)), ((.152, -.026), (.520, .034), .054, TIP)]
blades.wing(m, wing.rest, arm + hand, lambda k, i: (GOLD if i == 0 else BLUE * (1, .88)[k % 2]) if k < 3 else (BLUE if i < 2 else STEEL), q, layer=-.0008, thick=.0007, end=.66, slant=.18)

# tail in steps, the middle pair the longest
slope = np.radians(RUMP); back, up = np.array([0, -np.sin(slope), -np.cos(slope)]), np.array([0, np.cos(slope), -np.sin(slope)]); O = np.array([0, .112 - LOW, -.071])
for k, (long, a) in enumerate(((.214, 0), (.182, 2.4), (.142, 5.2), (.108, 8.6))):
    for side in (1, -1) if k else (1,):
        d = np.array([np.sin(np.radians(a)) * side, np.cos(np.radians(a))]); place = lambda g, w: np.array([O + x * np.array([1, 0, 0]) + y * back + z * up for x, y, z in g]); w = mix('Tail', 'Fan.L' if side > 0 else 'Fan.R', k / 3)
        blades.vane(m, 'Tail', place, d * .002 + [.0030 * k * side, 0], d * long + [.0040 * k * side, 0], .036, -.0010 * (2 * k - (side > 0)) if k else 0, w, lambda c, n, i, k=k: ((BLUE if i else (SCARLET, WINE * 1.1)[k % 2]), 1), thick=.0008, at=.68, narrow=.60, mirror=False)

drum = [oval(.020, .104, -.008, .013, .021), oval(.026, .074, .006, .015, .020), oval(.026, .050, -.003, .0096, .0116), oval(.025, .037, -.008, .0062, .0072)]
m.shell('Legs', drum, [mix('Hips', 'Thigh.L', .6), mix('Thigh.L', 'Shin.L', .6), {'Shin.L': 1}, mix('Shin.L', 'Foot.L', .25)], lambda c, n, i: (SCARLET if i % 2 else WINE * 1.1, 1), rough=.0008, mirror=True)
shank = [oval(.025, .042, -.0085, .0044, .0050, 5), oval(.025, .033, -.0090, .0056, .0064, 5), oval(.025, .0055, .002, .0054, .0060, 5)]
m.shell('Feet', shank, [{'Shin.L': .6, 'Foot.L': .4}, {'Foot.L': 1}, mix('Foot.L', 'Toes.L', .6)], lambda c, n, i: (LEG * (1.1 if n[2] > .4 else .95), 0), rough=.0002, mirror=True)
for name, a, long, near in (('Toes', 12, .032, .001), ('Toes2', -20, .028, .004), ('Toes3', 158, .024, .003), ('Toes4', -164, .021, .004)):
    d = np.array([np.sin(np.radians(a)), 0, np.cos(np.radians(a))]); o = np.array([.025, 0, .002])
    toe = tube([o + d * near + [0, .0028, 0], o + d * long * .66 + [0, .0022, 0], o + d * long], (.0056, .0045), 3, up=(0, 1, 0), flat=.85)
    for r in toe: r[r[:, 1] < .0018, 1] = 0.
    m.shell(name, toe, {'Toes.L': 1}, lambda c, n, i: (CLAW if i else LEG * (1.05 if n[1] > .3 else .85), 0), mirror=True)

rig = Rig(J, bird.legs(.025, .034))
style = perch.Percher(.232, rig, wing=wing, axis=AXIS, rump=RUMP, walk=(.62, 20, .62, .10), dash=(1.0, 14, .44, .18), bill=(-.0320, .0680), beat=(9, 4, 44, 8), speed=9., ahead=(-.32, .15), low=-.32)
end = tuple(wing.rest([(.572 * q, .0, -.012)], TIP)[0])
anchors = {'Cast.L': ('Wing3.L', end), 'Cast.R': ('Wing3.R', (-end[0], *end[1:])), 'Mouth': ('Head', (0, .186 - LOW, .104)), 'Back': ('Chest', (0, .186 - LOW, -.004)), 'HeadTop': ('Head', (0, .272, .048))}

# ---- movement

HOME = dict(hips=(-2,), head=(0, 0, 2))
FLY = flock.flying((.72, .8, .72, .8), bob=.03, sway=3., fan=.10, droop=2., looks=((0, 0), (.2, 0), (.35, 34), (.6, 34), (.8, 0)))


def musing():
    """It hangs its head on one side until it is almost upside down, then on the other; one foot goes to the bill, for thinking."""
    keys = [(2.05, dict(at=(0, 0, 0), hips=(-2, 0, 0), R=(0,) * 5, jaw=(0,))), (2.35, dict(at=(.09, -.01, 0), hips=(-8, 0, -8), R=(.02, .44, .34, -30, -30), jaw=(0,))), (2.55, dict(jaw=(16,))), (2.70, dict(jaw=(2,))), (2.85, dict(jaw=(16,))), (3.0, dict(jaw=(2,))), (3.15, dict(jaw=(14,))), (3.30, dict(at=(.09, -.01, 0), hips=(-8, 0, -8), R=(.02, .42, .34, -30, -30), jaw=(0,))), (3.62, dict(at=(0, 0, 0), hips=(-2, 0, 0), R=(0,) * 5))]
    eyes = ((.25, (-.04, .03, 6, 18, 74)), (1.00, (.03, 0, -6, 0, 0)), (1.25, (-.03, .03, 6, -20, -96)), (1.95, (0, 0, 0, 0, 0)), (2.20, (-.12, .03, 34, -10, 14)), (3.30, (.04, 0, -8, 0, 0)), (3.8, (.02, .02, 2, 44, 30)), (4.6, (0,) * 5))
    return flock.play(keys, 5., HOME, eyes, quick=.22, loop=True)


def cracking_():
    """It bows with the hook, breaks off a piece, takes it into the foot, and eats out of its hand."""
    hold = dict(at=(.09, -.02, 0), hips=(-6, 0, -8), R=(.02, .46, .36, -30, -30), head=(-.10, .06, 30, -8, 10), bite=(0, .02, .52, 70), tail=(0,) * 4); up = dict(at=(0, 0, 0), hips=(-2, 0, 0), R=(0,) * 5, head=(0, 0, 2), jaw=(0,), bite=(0, .02, .52, 70), tail=(0,) * 4)
    keys = [(0, up), (.15, up), (.45, dict(at=(0, -.14, .02), hips=(44, 0, 0), bite=(1, .02, .52, 78), jaw=(18,), tail=(-8, 0, 0, .2))), (.55, dict(jaw=(2,))), (.70, dict(at=(0, -.10, -.06), hips=(34, 0, 8), bite=(.8, .06, .48, 66), jaw=(5,))), (.80, dict(at=(0, -.13, .0), hips=(42, 0, -6), bite=(1, .03, .52, 78), jaw=(3,))), (1.05, dict(at=(0, 0, 0), hips=(-2, 0, 0), bite=(0, .02, .52, 70), head=(.0, .02, 8), R=(0,) * 5, tail=(0,) * 4)), (1.35, hold), (3.25, hold), (3.45, dict(jaw=(0,))), (3.60, dict(at=(0, 0, 0), hips=(-2, 0, 0), R=(0,) * 5, head=(.05, -.02, -26))), (3.75, dict(jaw=(12,))), (3.85, dict(jaw=(0,))), (4., up)]
    keys += [k for i in range(7) for k in ((1.45 + .25 * i, dict(jaw=(16,))), (1.57 + .25 * i, dict(jaw=(3,))))]
    return flock.play(keys, 4., None, ((1.9, (0, 0, -8, 30, -30)), (2.35, (0, 0, 0, 0, 0)), (2.8, (0, 0, -8, -30, 40)), (3.2, (0,) * 5)), quick=.14, loop=True)


def rolling(s):
    """Toes in, tail over the ground, it rolls from leg to leg and helps with the head: a sailor on land."""
    return flock.gait(s, (.62, 20, .62, .15), dict(at=[(0, (0, -.05, 0)), (.31, (.105, -.02, 0)), (.5, (0, -.05, 0)), (.81, (-.105, -.02, 0))], hips=[(0, (4, -15, 0)), (.31, (4, 0, 17)), (.5, (4, 15, 0)), (.81, (4, 0, -17))], chest=[(0, (0, 6, 0)), (.5, (0, -6, 0))], tail=[(.1, (0, 14, 0, 0)), (.6, (0, -14, 0, 0))], head=[(0, (-.02, .04, 4, 0, 0)), (.31, (-.06, .05, 8, 0, -16)), (.5, (-.02, .04, 4, 0, 0)), (.81, (-.06, .05, 8, 0, 16))]), heel=30, back=54, close=.05, reach=0., land=2)


def toddling(s):
    """The same in a hurry, wings out like the arms of a child."""
    return flock.gait(s, (1.0, 14, .44, .20), dict(at=[(.22, (.085, -.07, 0)), (.47, (0, -.01, 0)), (.72, (-.085, -.07, 0)), (.97, (0, -.01, 0))], hips=[(0, (14, -14, 0)), (.22, (18, 0, 16)), (.5, (14, 14, 0)), (.72, (18, 0, -16))], tail=[(0, (4, 10, 0, .3)), (.5, (4, -10, 0, .3))], head=[(.22, (-.06, .10, 2, 0, -14)), (.72, (-.06, .10, 2, 0, 14))], wing=[(0, (.60, 20, 0, 0, 0, 0, 0))], wingL=[(.22, (0, -22)), (.72, (0, 26))], wingR=[(.22, (0, 26)), (.72, (0, -22))]), back=66, close=.02, soft=.05)


def climbing_():
    """It pulls itself up on the bill, as on a branch, and the wings help."""
    keys = [(.17, dict(at=(0, -.13, -.02), hips=(8, 0, 0), head=(-.08, .08, -18), wing=(0,) * 7, jaw=(18,))), (.27, dict(at=(0, .10, .02), hips=(-28, 0, 0), head=(.20, .09, -34), wing=(1., 64), tail=(10, 0, 0, .6), jaw=(4,))), (.45, dict(at=(0, .66, .06), hips=(-6, 0, 0), head=(.64, .10, 14), wing=(1., -30, 6, 10), tail=(-10, 0, 0, .3), jaw=(0,))), (.62, dict(at=(0, .20, .02), hips=(-20, 0, 0), head=(.22, .04, 10), wing=(1., 44), tail=(16, 0, 0, .9))), (.76, dict(at=(0, -.13, .02), hips=(12, 0, 0), head=(-.12, .06, 6), wing=(.7, 14), tail=(0,) * 4)), (.92, dict(at=(0, 0, 0), hips=(-3, 0, 0), wing=(0,) * 7))]
    return flock.play(keys + flock.air(.25, .685), 1., HOME)


def biting(s):
    """It looks at the finger with its head on one side, quite friendly. Then it has it."""
    keys = [(.14, dict(head=(-.02, .03, 6, 20, 60))), (.28, dict(head=(-.02, .0, 6, 20, 64), at=(0, 0, -.03), hips=(-6, 0, 0))), (.37, dict(at=(0, .0, -.05), hips=(-10, 0, 0), jaw=(30,), head=(.02, -.04, -10, 0, 0), wing=(.30, 20), bite=(0, .256, .78, 0))), (.467, dict(at=(0, -.09, .08), hips=(30, 0, 0), jaw=(12,), wing=(.75, 50), tail=(-10, 0, 0, .8))), (.52, dict(jaw=(0,), at=(0, -.09, .08), hips=(30, 0, 0), bite=(1, .25, .78, 34))), (.60, dict(bite=(.85, .27, .74, 30), hips=(24, 8, 8))), (.68, dict(bite=(.85, .25, .74, 30), hips=(26, -8, -8), at=(0, -.07, .04))), (.84, dict(bite=(0, .256, .78, 0), at=(0, 0, 0), hips=(-4, 0, 0), wing=(.1, 4), tail=(0,) * 4, head=(.02, -.02, -8)))]
    return flock.play(flock.sure(s, keys, .467, .0595, .1809, 30, anchors['Mouth'][1], HOME), 1., HOME)


def showing_off():
    """The fan of the tail, both wings, all colors at once, turned to the left and to the right for everybody to see."""
    side = lambda t, m: (t, dict(at=(.05 * m, -.06, 0), hips=(20, 12 * m, 12 * m), head=(-.16, .10, 2, 10 * m, -26 * m), wing=(1., 26, 6, 6, 46, 6, 0), tail=(10, 0, 0, 1)))
    keys = [side(0, 1), side(1., -1), side(2., 1)] + [k for t in (.15, .45, 1.15, 1.45) for k in ((t, dict(jaw=(0,))), (t + .12, dict(jaw=(26,))), (t + .24, dict(jaw=(0,))))]
    return flock.play(keys, 2., None, loop=True)


def screaming():
    keys = [(.10, dict(at=(-.03, .02, -.09), hips=(-22, 0, 8), head=(.05, -.10, -26, 24, -24), jaw=(34,), wing=(.95, 62), tail=(14, 0, 0, 1))), (.22, dict(at=(0, -.08, -.03), hips=(10, 0, -6), head=(-.10, .06, 10, 0, 16), wing=(.8, 0), jaw=(20,))), (.34, dict(at=(0, 0, 0), hips=(-4, 0, 0), wing=(.3, 18), jaw=(8,), tail=(0, 0, 0, .3)))]
    return flock.play(keys, .5, HOME)


DEAD = dict(at=(-0.05, -0.32, 0), hips=(26, -12, -58), chest=(0, 0, 0), tail=(-41, -4, 0, 0.3), head=(-0.72, 0.21, 26, -30, -78), jaw=(14,), wing=(0.05, 0, 0, 0, 0, 0, 0), wingL=(0.78, 26, 0, 26, -7, -1, 10), wingR=(0, 0, 0, 0, 0, 0, 0))
LEGS = dict(L=((-22, -10, -30), -23, -5, 59), R=((-1.2, 20, 35), 12, 16, 98))


def toppling():
    """Like one who has fallen asleep on the perch: it leans, leans further, one wing flies out too late, and it lies on its side."""
    keys = [(.12, dict(at=(0, .02, -.06), hips=(-14, 0, 6), head=(.02, -.08, -20, 0, 20), jaw=(26,), wing=(.5, 34))), (.34, dict(at=(-.09, -.03, 0), hips=(4, -4, -20), head=(-.03, .03, 14, -10, -40), wing=(.1, 4), jaw=(6,))), (.52, dict(at=(-.12, -.14, 0), hips=(16, -8, -44), head=(-.26, .12, 14, -20, -50), wingL=(.95, 50)))]
    return flock.dying(keys, DEAD, (.46, .86), HOME, LEGS, kick=((1.0, 'L', 20),))


def hauling():
    """It takes hold with the bill first and pulls the rest after it."""
    keys = [(.36, dict(at=(0, -.24, .02), hips=(24, 0, -8), head=(-.44, .20, 50), jaw=(4,), wing=(.4, 24))), (.66, dict(at=(0, -.10, .04), hips=(30, 0, 0), head=(-.34, .20, 56), wing=(.45, 30))), (.88, dict(at=(0, .01, 0), hips=(-8, 0, 0), head=(.05, -.02, -10), wing=(.16, 6), jaw=(0,))), (1.10, dict(head=(.0, .02, 4, 0, 50))), (1.35, dict(head=(.0, .02, 4, 0, 50), at=(0, 0, 0), hips=(-2, 0, 0)))]
    return flock.getting(keys, DEAD, .44, HOME, LEGS, (.32, .72))


def talking_():
    """Two bows, good day, good day; then it tells you something, first into this ear and then into that one."""
    keys = [(0, dict(at=(0, 0, 0), hips=(-2, 0, 0), head=(0, 0, 2, 0, 0), wing=(0,) * 7, tail=(0,) * 4, jaw=(0,)))]
    for t in (.10, .72): keys += [(t, dict(at=(0, 0, 0), hips=(-2, 0, 0), head=(0, 0, 2, 0, 0))), (t + .28, dict(at=(0, -.13, .02), hips=(40, 0, 0), head=(-.38, .18, 44, 0, 0), wing=(.22, 6), tail=(-6, 0, 0, .4))), (t + .56, dict(at=(0, .02, 0), hips=(-10, 0, 0), head=(.04, -.02, -10, 0, 0), wing=(0,) * 7, tail=(0,) * 4))]
    for t, m in ((1.65, 1), (2.45, -1), (3.15, 1)): keys += [(t, dict(at=(.10 * m, -.03, .02), hips=(6, 0, 16 * m), head=(-.06, .07, 6, 16 * m, 34 * m), wing=(.20, 12)))]
    keys += [(3.65, dict(at=(0, 0, 0), hips=(-2, 0, 0), head=(0, 0, 2, 0, 0), wing=(0,) * 7))]
    for t, a in ((.22, 20), (.84, 18), (1.55, 24), (1.80, 12), (1.98, 28), (2.35, 20), (2.52, 10), (2.70, 26), (3.05, 14), (3.22, 26), (3.44, 18)): keys += [(t, dict(jaw=(0,))), (t + .07, dict(jaw=(a,))), (t + .15, dict(jaw=(0,)))]
    return flock.play(keys, 4., None, loop=True)


def clips(s):
    up = lambda go: [(.14, dict(at=(0, -.04, 0), head=(0, .05, -4, 0, 30))), (go - .10, dict(at=(0, -.15, -.02), hips=(16, 0, 0), wing=(.6, 30), head=(-.10, .10, 0))), (go, dict(at=(0, .05, .10), hips=(-20, 0, 0), wing=(1., 60, 0, 0, 0, 6, 0), head=(.10, .20, -12), jaw=(20,), tail=(12, 0, 0, .6)))]
    down = lambda d: [(d + .12, dict(at=(0, -.14, .05), hips=(26, 0, 0), head=(-.24, .16, 30), jaw=(10,), wing=(.95, 40), tail=(6, 0, 0, .8))), (d + .30, dict(at=(0, .01, 0), hips=(-6, 0, 0), head=(.03, 0, -6), jaw=(0,), wing=(.35, 14), tail=(0,) * 4)), (d + .46, dict(wing=(.03, 1)))]
    leap, hit = climbing_(), biting(s)
    return flock.table(s, {'Standing': (musing(), 151, True, {}), 'Eating': (cracking_(), 121, True, {}), 'Walking': rolling(s), 'Running': toddling(s), 'Leaping': (leap, 31, False, dict(air=bird.off_ground(leap, s, 31))), 'Striking': (hit, 31, False, dict(hits=[bird.PECK], by='Mouth')), 'Casting': (showing_off(), 61, True, {}), 'Hurt': (screaming(), 16, False, {}), 'Falling': (toppling(), 39, False, {}), 'Rising': (hauling(), 49, False, {}),
        'TakeOff': flock.leaving(FLY, up, HOME, amps=(1.4, 1.2, 1.)), 'Flying': FLY, 'Gliding': flock.gliding(lift=2, hand=-6, tip=-2, sway=11, fan=.45, look=30, sweep=6), 'Landing': flock.arriving(FLY, down, HOME, flaps=30, hz=5.5), 'Talk': (talking_(), 121, True, {})})


finish.build(HERE, 'parrot', m, rig, clips, style, anchors, dict(height=.232, shoulder=.165, radius=.08, mass=1.0), bare=('Wings', 'Wings2', 'Coverts', 'Plumes', 'Tail'), held=('Lids', 'Wings', 'Wings2', 'Coverts', 'Plumes', 'Tail'))
