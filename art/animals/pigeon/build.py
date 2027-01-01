"""Rock dove, brings letters. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Small round head on a full breast, short thin bill, blue grey with two dark bars on pale wings, white rump, dark band at the end of the tail, red feet."""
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
from shape import color, mix, oval, ring as ring_, tube

BLUE, SLATE, PALE, WING, BAR, RUMP_ = color(126, 136, 156), color(74, 82, 102), color(150, 158, 172), color(112, 120, 138), color(46, 46, 54), color(214, 212, 206)
GREEN, PLUM, BILL, CERE, LEG, CLAW, EYE, RIM, MOUTH = color(92, 112, 104), color(120, 102, 118), color(70, 66, 70), color(196, 188, 178), color(158, 88, 78), color(70, 56, 54), color(30, 20, 18), color(150, 96, 62), color(140, 84, 80)
LIGHT = color(236, 232, 220)   # the band across the wing

LOW = .008  # short legs
ring = lambda a, b, w, o: ring_((a[0], a[1] - LOW), (b[0], b[1] - LOW), w, o)
AXIS, RUMP = 27, 20
wing = bird.Wing((.036, .146 - LOW, .008), (.072, -.016), (.085, -.018), AXIS, (15, 7, 9), (-24, 36, 92))
J = {'Hips': (None, (0, .108, -.018)), 'Chest': ('Hips', (0, .112, .008)), 'Neck': ('Chest', (0, .124, .030)), 'Neck2': ('Neck', (0, .152, .046)), 'Head': ('Neck2', (0, .182, .050)), 'Jaw': ('Head', (0, .1860, .068)), 'Tail': ('Hips', (0, .104, -.070))}
J = {k: (b, (x, y - LOW, z)) for k, (b, (x, y, z)) in J.items()}
J |= wing.joints() | {'Fan.L': ('Tail', (.004, .096, -.071)), 'Fan.R': ('Tail', (-.004, .096, -.071))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Thigh' + s: ('Hips', (m * .017, .090, -.010)), 'Shin' + s: ('Thigh' + s, (m * .021, .066, .016)), 'Foot' + s: ('Shin' + s, (m * .021, .035, -.009)), 'Toes' + s: ('Foot' + s, (m * .021, .006, .003))}

m = bird.Plumage(37); m.hidden = ('Plumes', 'Tail')
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)
EGG = ((0, 0), (.06, .50), (.28, .92), (.60, 1), (.90, .56), (1, 0))

PLUMP = (1.1, 1.25, 1.36, 1.42, 1.42, 1.34, 1.14, 1.0)
trunk = [((-.100, .0935), (-.090, .0830), .012), ((-.072, .1130), (-.060, .0760), .023), ((-.044, .1330), (-.030, .0660), .034), ((-.010, .1510), (.006, .0600), .041), ((.018, .1630), (.044, .0700), .0465), ((.034, .1730), (.069, .0980), .0410), ((.038, .1850), (.067, .1300), .0275), ((.040, .1960), (.063, .1540), .0205)]
base = [mix('Hips', 'Tail', .85), mix('Hips', 'Tail', .3), {'Hips': 1}, mix('Hips', 'Chest', .4), {'Chest': 1}, mix('Chest', 'Neck', .5), mix('Neck', 'Neck2', .5), mix('Neck2', 'Head', .35)]


def coat(c, n, i):
    if i >= 5: return (SLATE if n[1] > .5 or i > 6 else GREEN if (c[1] + .3 * c[2]) > .160 else PLUM), 1
    if i == 4: return (PLUM * .95 if n[2] > .2 and c[1] > .125 else SLATE * 1.12 if n[1] > .4 else BLUE * .92), 1
    if i <= 1 and n[1] > .3: return RUMP_, 1
    return (PALE * .82 if n[1] < -.35 else BLUE if n[1] < .45 else PALE * .95), 1


m.shell('Body', [ring((a[0], a[1] + .010 * (k > 1.3)), (b[0] + .010 * (k > 1.3), b[1] - .008 * (k > 1.3)), w * k, EGG) for (a, b, w), k in zip(trunk, PLUMP)], base, coat, rough=.0012, caps=(.003, 0))

SKULL = ((0, 0), (.06, .62), (.42, 1), (.80, .82), (1, .30), (1, 0))
skull = [((.040, .1960), (.060, .1580), .0195), ((.0445, .2070), (.0645, .1690), .0168), ((.0580, .2125), (.0680, .1745), .0160), ((.0720, .2070), (.0735, .1790), .0118), ((.0810, .1965), (.0790, .1840), .0062)]
m.shell('Head', [ring(*r, SKULL) for r in skull], [mix('Neck2', 'Head', .7)] + [{'Head': 1}] * 4, lambda c, n, i: (SLATE * (1.12 if n[1] > .55 else .96 if i < 3 else 1.04), 1), rough=.0005)
KEEL = ((0, 0), (.42, 1), (1, .72), (1, 0))
m.shell('Beak', [ring(*r, KEEL) for r in (((.0770, .1955), (.0770, .1868), .0050), ((.0890, .1925), (.0885, .1862), .0036))] + [np.array([[0, .1836 - LOW, .1010]])], {'Head': 1}, flat(BILL))
m.shell('Cere', [ring(*r, KEEL) for r in (((.0765, .1985), (.0790, .1925), .0050), ((.0850, .1962), (.0855, .1920), .0038))], {'Head': 1}, flat(CERE), caps=(0, .0015))
m.shell('Jaw', [ring(*r, ((0, 0), (0, .9), (.6, 1), (1, 0))) for r in (((.0740, .1866), (.0740, .1808), .0046), ((.0880, .1860), (.0870, .1822), .0028))] + [np.array([[0, .1838 - LOW, .0985]])], {'Jaw': 1}, lambda c, n, i: (MOUTH if n[1] > .8 else BILL * .9, 0))
for name, r, out, tone in (('Lids', .0040, .0006, RIM), ('Eyes', .0026, .0011, EYE)):
    a = np.arange(4) / 4 * 2 * np.pi + .3; row = lambda k, q: np.array([[.0146 - (z - .066) * .30 + k, .1950 - LOW + y, z] for y, z in zip(r * q * np.sin(a), .0655 + r * q * np.cos(a))])
    m.shell(name, [row(-.003, 1.), row(out, .8)], {'Head': 1}, flat(tone), mirror=True)

# wings, drawn spread: (out, back) from the shoulder
ARM, HAND, TIP = {'Wing.L': 1}, {'Wing2.L': 1}, {'Wing3.L': 1}
q = .58
cover = [(-.016, -.012, .074, .006), (.030, -.032, .086, .013), (.080, -.042, .080, .012), (.124, -.046, .054, .010), (.146, -.036, .014, .005)]
m.shell('Wings', [wing.rest([(o * q, a * q, .0010), (o * q, (a + (b - a) * .34) * q, h * q), (o * q, b * q, .0016), (o * q, (a + b) / 2 * q, .0005)], ARM) for o, a, b, h in cover], ARM, lambda c, n, i: ((PALE * .85 if c[0] * n[0] < 0 else WING), 1), mirror=True)
m.shell('Wings2', [wing.rest([(o * q, a * q, -.0006), ((o + .006) * q, (a + b) / 2 * q, .0026), (o * q, b * q, -.0006)], w) for o, a, b, w in ((.138, -.046, .030, HAND), (.190, -.046, .036, mix('Wing2.L', 'Wing3.L', .5)))] + [wing.rest([(.262 * q, -.030 * q, -.0006)], TIP)], [HAND, mix('Wing2.L', 'Wing3.L', .5), TIP], lambda c, n, i: (WING * .96, 1), mirror=True)
fold = lambda w: mix('Wing.L', 'Wing2.L', w)
bar = lambda part, rows, w: m.shell(part, [wing.rest([(o * q, a * q, u), (o * q, (a + b) / 2 * q, u + .0010), (o * q, b * q, u)], v) for (o, a, b, u), v in zip(rows, w if isinstance(w, list) else [w] * 3)], w, lambda c, n, i: (LIGHT, 0), mirror=True)
bar('Bars', [(-.004, .070, .124, .0040), (.054, .074, .136, .0046), (.112, .068, .128, .0040)], [fold(.03), fold(.14), fold(.27)])
arm = [((.004, .028), (-.008, .150), .082, ARM), ((.056, .020), (.056, .166), .084, fold(.26)), ((.108, .006), (.124, .156), .078, HAND)]
hand = [((.138, -.012), (.226, .160), .084, mix('Wing2.L', 'Wing3.L', .10)), ((.142, -.016), (.332, .144), .084, mix('Wing2.L', 'Wing3.L', .40)), ((.148, -.020), (.456, .096), .078, mix('Wing2.L', 'Wing3.L', .75)), ((.152, -.026), (.584, -.012), .056, TIP)]
blades.wing(m, wing.rest, arm + hand, lambda k, i: WING * (1.06, .94, 1.)[k % 3] if k < 3 else SLATE * (1.15, 1., .74)[i], q, layer=-.0008, thick=.0007, end=.34, slant=.30)

slope = np.radians(RUMP); back, up = np.array([0, -np.sin(slope), -np.cos(slope)]), np.array([0, np.cos(slope), -np.sin(slope)]); O = np.array([0, .096, -.071])
for k, (long, a) in enumerate(((.134, 0), (.131, 4.6), (.125, 9.6))):
    for side in (1, -1) if k else (1,):
        d = np.array([np.sin(np.radians(a)) * side, np.cos(np.radians(a))]); place = lambda q, w: np.array([O + x * np.array([1, 0, 0]) + y * back + z * up for x, y, z in q]); w = mix('Tail', 'Fan.L' if side > 0 else 'Fan.R', k / 2)
        blades.vane(m, 'Tail', place, d * .002 + [.0034 * k * side, 0], d * long + [.0034 * k * side, 0], .030, -.0010 * (2 * k - (side > 0)) if k else 0, w, lambda c, n, i, k=k: (BAR * 1.15 if i else (BLUE, PALE * .92)[k % 2], 1), thick=.0007, at=.74, narrow=.55, mirror=False)

drum = [oval(.018, .092, -.008, .011, .019), oval(.022, .068, .006, .013, .018), oval(.022, .046, -.003, .0076, .0094), oval(.021, .037, -.008, .0047, .0056)]
m.shell('Legs', drum, [mix('Hips', 'Thigh.L', .6), mix('Thigh.L', 'Shin.L', .6), {'Shin.L': 1}, mix('Shin.L', 'Foot.L', .25)], lambda c, n, i: (BLUE * .92 if i % 2 else PALE * .85, 1), rough=.0006, mirror=True)
shank = [oval(.021, .041, -.0085, .0032, .0036, 5), oval(.021, .033, -.0090, .0042, .0050, 5), oval(.021, .0045, .003, .0040, .0046, 5)]
m.shell('Feet', shank, [{'Shin.L': .6, 'Foot.L': .4}, {'Foot.L': 1}, mix('Foot.L', 'Toes.L', .6)], lambda c, n, i: (LEG * (1.1 if n[2] > .4 else .95), 0), rough=.0002, mirror=True)
for name, a, long, near in (('Toes', 2, .029, .001), ('Toes2', 36, .022, .005), ('Toes3', -32, .023, .005), ('Toes', 180, .016, .001)):
    d = np.array([np.sin(np.radians(a)), 0, np.cos(np.radians(a))]); o = np.array([.021, 0, .003])
    toe = tube([o + d * near + [0, .0021, 0], o + d * long * .68 + [0, .0017, 0], o + d * long], (.0042, .0034), 3, up=(0, 1, 0), flat=.85)
    for r in toe: r[r[:, 1] < .0014, 1] = 0.
    m.shell(name, toe, {'Toes.L': 1}, lambda c, n, i: (CLAW if i else LEG * (1.05 if n[1] > .3 else .85), 0), mirror=True)

rig = Rig(J, bird.legs(.021, .032))
style = perch.Percher(.205, rig, wing=wing, axis=AXIS, rump=RUMP, walk=(.90, 16, .60, .12), dash=(1.3, 12, .42, .13), still=.55, bill=(.0016, .0880), beat=(6, 5, 50, 9), speed=12., ahead=(-.24, .15), low=-.27)
end = tuple(wing.rest([(.330, .0, -.012)], TIP)[0])
anchors = {'Cast.L': ('Wing3.L', end), 'Cast.R': ('Wing3.R', (-end[0], *end[1:])), 'Mouth': ('Head', (0, .184 - LOW, .0985)), 'Back': ('Chest', (0, .156, .010)), 'HeadTop': ('Head', (0, .242, .056)), 'Letter': ('Foot.L', (.027, .022, -.003))}

# ---- movement

HOME = dict(hips=(-3,), chest=(-3,), head=(0, -.02, 0))
def rowing(s, t, T):
    """Five hard beats: down fast through the whole half circle, up slower with the hand folded and dragged behind, the wings nearly touching above the back. The body is thrown up by each and rocks from side to side."""
    cos, tau = np.cos, 2 * np.pi; p = flock.flying((1.15, 1.05, 1., 1.1, 1.), bob=.075, sway=9., fan=.25, droop=-2., looks=((0, 0), (.2, 10), (.5, -10), (.8, 4), (.95, 0)))(s, t, T)
    x = t / T * 5; v = x % 1; a = (1.10, 1., 1.14, 1.02, 1.08)[int(x) % 5]; b = (1.10, 1., 1.14, 1.02, 1.08)[(int(x) + 1) % 5]; a += (b - a) * smooth(v)
    v = v / .40 * .5 if v < .40 else .5 + (v - .40) / .60 * .5; w = tau * v; down, up = bump(v, -.04, .54), bump(v, .46, 1.)
    s.wing.open(p, 1 - .12 * up, 19 + 57 * a * cos(w), 4 - 14 * cos(w) + 10 * up, hand=16 * down - 44 * up, back=40 * up, twist=10 * down - 20 * up, tip=20 * down - 16 * up, close=30 * up, roll=10 * down - 18 * up)
    return p


FLY = rowing
BLOWN = dict(at=(0, .02, .0), hips=(-14, 0, 0), chest=(-10, 0), head=(.03, -.09, 16))      # breast blown up, bill on it


def loafing():
    """It sits in its own feathers, blinks at one side and the other, puffs itself up once and lets it go."""
    keys = [(1.7, dict(at=(0, 0, 0), hips=(-3, 0, 0), chest=(-3, 0), head=(0, -.02, 0))), (2.1, BLOWN), (2.7, BLOWN), (3.0, dict(at=(0, 0, 0), hips=(-3, 0, 0), chest=(-3, 0), head=(0, -.02, 0), wing=(0,) * 7, tail=(0,) * 4)), (3.12, dict(wing=(.24, 12), tail=(6, 0, 0, .7))), (3.35, dict(wing=(0,) * 7, tail=(0,) * 4))]
    eyes = ((.20, (.01, 0, -3, 38, 0)), (.55, (.01, .02, 0, 20, 0)), (.80, (.02, 0, -4, -44, 0)), (1.30, (0, .03, 4, -12, 0)), (1.62, (0, 0, 0, 0, 0)), (3.5, (0, .03, 0, 30, 0)), (3.8, (0, .0, 0, -30, 0)), (4.3, (.02, .02, 0, 10, 0)), (4.75, (0,) * 5))
    return flock.play(keys, 5., HOME, eyes, quick=.08, shake=[('hips', (0, 5, 4), 10, 2.95, 3.4)], loop=True)


def crumbs():
    """Peck, peck, peck, a step, peck; it never looks up for longer than it must."""
    low = dict(at=(0, -.09, 0), hips=(26, 0, 0), chest=(4, 0), head=(-.24, .14, 30), jaw=(0,), tail=(-6, 0, 0, .1), bite=(0, .02, .50, 60)); keys = [(0, low)]
    for i, (t, far) in enumerate(((.18, .50), (.42, .50), (.66, .56), (1.30, .44), (1.54, .52), (2.35, .54), (2.59, .54), (2.83, .46), (3.07, .50))): keys += [(t, dict(bite=(0, .02, far, 50), hips=(26, 0, 0), jaw=(10,), tail=(-6, 0, 0, .1))), (t + .07, dict(bite=(1, .015, far, 64), hips=(38, 0, 0), jaw=(3,), tail=(2, 0, 0, .1))), (t + .17, dict(bite=(0, .02, far, 50), hips=(26, 0, 0), jaw=(0,)))]
    keys += [(1.76, dict(head=(-.24, .14, 30))), (1.88, dict(head=(.0, .02, -4), at=(0, -.02, 0), hips=(4, 0, 0))), (2.16, dict(head=(.0, .02, -4), at=(0, -.02, 0))), (2.28, dict(head=(-.24, .14, 30), at=(0, -.09, 0)))]
    step = [('L', .95, 1.08, 0, .16, .08), ('R', 1.10, 1.23, 0, .10, .08), ('L', 1.90, 2.02, 0, 0, .08), ('R', 2.04, 2.16, 0, 0, .08)]
    return flock.play(keys, 4., None, ((1.92, (0, 0, 0, 40, 0)), (2.14, (0,) * 5), (3.4, (.05, 0, -8, -26, 0)), (3.85, (0,) * 5)), quick=.07, steps=step, loop=True)


def nodding(s):
    """Breast first. At every step the head shoots ahead and waits there for the rest of the bird."""
    return flock.gait(s, (.90, 16, .60, .13), dict(at=[(0, (0, -.045, 0)), (.30, (.055, -.02, 0)), (.5, (0, -.045, 0)), (.80, (-.055, -.02, 0))], hips=[(0, (-5, -10, 0)), (.30, (-8, 0, 7)), (.5, (-5, 10, 0)), (.80, (-8, 0, -7))], chest=[(0, (-5, 5, 0)), (.5, (-5, -5, 0))], tail=[(0, (0, 7, 0, .1)), (.5, (0, -7, 0, .1))], head=[(.06, (.0, -.01, 4)), (.25, (.03, -.01, -4)), (.56, (.0, -.01, 4)), (.75, (.03, -.01, -4))]), still=.62, back=66)


def hurrying(s):
    """Too late to fly, too lazy to: short quick legs under a body that does not move, and the wings half out of the pockets."""
    return flock.gait(s, (1.3, 12, .42, .14), dict(at=[(.21, (.03, -.075, 0)), (.46, (0, -.035, 0)), (.71, (-.03, -.075, 0)), (.96, (0, -.035, 0))], hips=[(0, (9, -10, 0)), (.21, (12, 0, 6)), (.5, (9, 10, 0)), (.71, (12, 0, -6))], head=[(0, (-.03, .09, 0)), (.12, (-.03, .14, 4)), (.5, (-.03, .09, 0)), (.62, (-.03, .14, 4))], wing=[(.0, (.30, 14, 0, 0, 0, 0, 0)), (.25, (.36, 26, 0, 0, 0, 0, 0)), (.5, (.30, 14, 0, 0, 0, 0, 0)), (.75, (.36, 26, 0, 0, 0, 0, 0))], tail=[(0, (0, 0, 0, .3))]), back=76, heel=48, land=2, soft=.045)


def bursting():
    """Up on three claps of the wings."""
    beat = lambda t, f, o=1.: (t, dict(wing=(o, f, 4, 0, 0, 0, 0)))
    keys = [(.18, dict(at=(0, -.15, -.03), hips=(16, 0, 0), head=(-.13, .06, 0), wing=(0,) * 7)), (.27, dict(at=(0, .10, 0), hips=(-20, 0, 0), head=(.12, .03, -8), tail=(12, 0, 0, .8))), (.45, dict(at=(0, .72, .04), hips=(0, 0, 0), head=(.70, .05, 0), tail=(0, 0, 0, .5))), (.62, dict(at=(0, .22, .02), hips=(-18, 0, 0), head=(.24, .02, 8), tail=(14, 0, 0, 1))), (.76, dict(at=(0, -.14, .01), hips=(12, 0, 0), head=(-.12, .05, 2), tail=(0,) * 4)), (.9, dict(at=(0, 0, 0), hips=(-4, 0, 0), wing=(0,) * 7)), beat(.25, 82), beat(.32, -40), beat(.39, 80), beat(.46, -36), beat(.53, 76), beat(.60, -10), beat(.66, 60), beat(.76, 10, .7)]
    return flock.play(keys + flock.air(.25, .685), 1., HOME)


def slapping(s):
    """A pigeon does not peck a foe, it slaps him: one wing goes up and comes down while the bill goes in."""
    keys = [(.18, dict(at=(0, -.03, -.06), hips=(-8, 0, 0), head=(.02, -.10, 0))), (.34, dict(at=(0, .02, -.08), hips=(-18, 10, 0), head=(.05, -.12, 0), wingL=(1., 78, -10), tail=(10, 0, 0, .8), jaw=(12,), bite=(0, .38, .79, 0))), (.467, dict(at=(0, -.07, .08), hips=(24, 0, 0), wingL=(1., -24, 26), tail=(-6, 0, 0, .8), jaw=(6,))), (.54, dict(at=(0, -.07, .07), hips=(22, -10, 0), bite=(.9, .37, .78, 24), wingL=(.9, -30, 14), jaw=(0,))), (.70, dict(at=(0, 0, -.03), hips=(-6, 0, 0), bite=(0, .38, .79, 0), wingL=(.35, 20), tail=(0,) * 4)), (.86, dict(wingL=(0, 0), hips=(-3, 0, 0), at=(0, 0, 0)))]
    return flock.play(flock.sure(s, keys, .467, .0779, .1629, 22, anchors['Mouth'][1], HOME), 1., HOME)


def cooing():
    """Blown up like a ball, tail on the ground, it turns on the spot and bows, and turns back and bows."""
    keys = []
    for t, m in ((0, 1), (1., -1)): keys += [(t, BLOWN | dict(hips=(-14, 24 * m, 0), tail=(-22, 0, 0, .9), wing=(.16, 0, 0, 0, 0, 0, 0))), (t + .30, BLOWN | dict(at=(0, -.10, .03), hips=(20, 14 * m, 5 * m), head=(-.24, .06, 34), tail=(4, 0, 0, 1))), (t + .52, BLOWN | dict(at=(0, -.10, .03), hips=(20, 0, 0), head=(-.24, .06, 34), tail=(4, 0, 0, 1)))]
    keys += [(2., keys[0][1])]; return flock.play(keys, 2., None, shake=[('head', (.02, 0, 5), 12, .15, .65), ('head', (.02, 0, 5), 12, 1.15, 1.65)], loop=True)


def startled():
    keys = [(.09, dict(at=(-.03, -.10, -.08), hips=(-6, -14, 10), head=(-.10, -.12, -16, -30, 14), wing=(1., 72), tail=(10, 0, 0, 1), jaw=(16,))), (.18, dict(at=(0, .05, -.05), hips=(-10, -4, -4), head=(.05, -.04, 4, 10, 0), wing=(.95, -20), jaw=(0,))), (.27, dict(at=(0, -.03, -.02), hips=(2, 0, 0), wing=(.6, 40), tail=(4, 0, 0, .4))), (.38, dict(at=(0, 0, 0), wing=(.12, 5)))]
    return flock.play(keys, .5, HOME)


DEAD = dict(at=(0, -0.27, 0.02), hips=(14, 14, 8), chest=(0, 0, 0), tail=(-24, 6, -6, 0.8), head=(-0.83, 0.19, 34, 40, 83), jaw=(6,), wing=(0.05, 0, 0, 0, 0, 0, 0), wingL=(0.8, -28, 0, 5, 4, 2, 14), wingR=(0.1, 0, 0, 0, 0, 0, 0))
LEGS = dict(L=((-13, 39, -24), 15, -78, 66), R=((30, 73, -9), 40, 8, 90))


def plopping():
    """Two claps that do not lift it, and it drops where it was, plump."""
    keys = [(.09, dict(at=(0, .12, -.04), hips=(-16, 0, 0), head=(.14, -.10, -20), wing=(1., 80), tail=(14, 0, 0, 1), jaw=(18,))), (.19, dict(at=(.02, .16, 0), hips=(-4, 8, 8), wing=(1., -36), head=(.12, .02, 0, 10, 20))), (.29, dict(at=(.02, .02, .02), hips=(6, 12, 16), wing=(1., 62), head=(-.06, .06, 10, 20, 34), jaw=(6,))), (.42, dict(at=(0, -.24, .03), hips=(22, 14, 26), wing=(.7, 10), head=(-.44, .18, 24, 34, 54)))]
    feet = [(0, dict(L=(0,) * 5, R=(0,) * 5)), (.05, dict(L=(0, 0, 0, 20, 0), R=(0, 0, 0, 20, 0))), (.17, dict(L=(0, .16, .02, 50, 0), R=(0, .14, 0, 50, 0))), (.32, dict(L=(0, .02, .04, 10, 0), R=(0, .02, .0, 10, 0)))]
    return flock.dying(keys + feet, DEAD, (.36, .72), HOME, LEGS, kick=((.86, 'L', 22), (1.0, 'L', -10)))


def ruffled():
    keys = [(.34, dict(at=(0, -.24, 0), hips=(8, 0, 4), head=(-.26, .06, 0), wing=(.7, 44))), (.46, dict(wing=(.8, -16))), (.58, dict(wing=(.7, 40), at=(0, -.16, .02))), (.70, dict(wing=(.6, -6), at=(0, -.05, .02), hips=(8, 0, 0), head=(-.05, .06, 0))), (.90, dict(at=(0, .01, 0), hips=(-6, 0, 0), wing=(.2, 8))), (1.05, BLOWN), (1.32, BLOWN)]
    return flock.getting(keys, DEAD, .40, HOME, LEGS, (.30, .68), shake=[('hips', (0, 7, 6), 10, .98, 1.4), ('head', (0, 0, 0, 0, 18), 10, .98, 1.38)])


def clips(s):
    up = lambda go: [(.16, dict(at=(0, -.05, 0), head=(.03, .05, -6), hips=(4, 0, 0))), (go - .10, dict(at=(0, -.17, -.02), hips=(18, 0, 0), wing=(.5, 30), head=(-.12, .08, 0))), (go, dict(at=(0, .05, .06), hips=(-26, 0, 0), wing=(1., 86, 0, 0, 0, 0, 0), head=(.10, .16, -10), tail=(16, 0, 0, 1)))]
    down = lambda d: [(d + .08, dict(at=(0, -.14, .03), hips=(12, 0, 0), head=(-.10, .06, 0), wing=(1., 50), tail=(6, 0, 0, .8))), (d + .17, dict(wing=(.95, -6))), (d + .26, dict(at=(0, .02, 0), hips=(-6, 0, 0), wing=(.7, 40), head=(.02, .0, 0), tail=(0,) * 4)), (d + .40, dict(at=(0, 0, 0), wing=(.06, 3), hips=(-3, 0, 0)))]
    leap, hit = bursting(), slapping(s)
    return flock.table(s, {'Standing': (loafing(), 151, True, {}), 'Eating': (crumbs(), 121, True, {}), 'Walking': nodding(s), 'Running': hurrying(s), 'Leaping': (leap, 31, False, dict(air=bird.off_ground(leap, s, 31))), 'Striking': (hit, 31, False, dict(hits=[bird.PECK], by='Mouth')), 'Casting': (cooing(), 61, True, {}), 'Hurt': (startled(), 16, False, {}), 'Falling': (plopping(), 39, False, {}), 'Rising': (ruffled(), 49, False, {}),
        'TakeOff': flock.leaving(FLY, up, HOME, amps=(1.5, 1.45, 1.2), steep=-34, clap=22), 'Flying': FLY, 'Gliding': flock.gliding(lift=20, hand=-4, tip=2, sway=9, fan=.8, look=16, back=6, sweep=8), 'Landing': flock.arriving(FLY, down, HOME, brake=-34, flaps=40, hz=7.5)})


finish.build(HERE, 'pigeon', m, rig, clips, style, anchors, dict(height=.205, shoulder=.15, radius=.07, mass=.35), bare=('Wings', 'Wings2', 'Bars', 'Plumes', 'Tail'), held=('Lids', 'Wings', 'Wings2', 'Bars', 'Plumes', 'Tail'))
