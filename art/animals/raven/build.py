"""Raven, a thief. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Heavy bill on a flat forehead, shaggy throat, long wings folded to the end of a wedge tail, feathered thighs, black with cold blue, violet and brown planes."""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import bird
import finish
import blades
from four import angles
from rig import rx, ry, turn
import flock
from motion import K, bump, smooth
from rig import Rig
from shape import color, mix, oval, ring, tube

INK, DEEP, COLD, VIOLET, BROWN = color(26, 27, 32), color(18, 19, 23), color(84, 96, 118), color(29, 28, 35), color(24, 24, 27)
BILL, HORN, LEG, SCALE, CLAW, EYE, GLINT, MOUTH = color(38, 37, 39), color(74, 75, 80), color(30, 30, 33), color(36, 36, 40), color(24, 24, 27), color(24, 18, 16), color(170, 160, 148), color(112, 62, 62)

AXIS, RUMP = 26, 22
wing = bird.Wing((.038, .253, -.010), (.124, -.028), (.146, -.030), AXIS, (7, 5, 12), (-24, 36, 92))
J = {'Hips': (None, (0, .195, -.030)), 'Chest': ('Hips', (0, .208, .010)), 'Neck': ('Chest', (0, .218, .034)), 'Neck2': ('Neck', (0, .256, .090)), 'Head': ('Neck2', (0, .318, .100)), 'Jaw': ('Head', (0, .311, .136)), 'Tail': ('Hips', (0, .200, -.112))}
# the tail slides: Slide is a lever under the rump, Vane stays level on its end, so a turn of SWING draws the feathers .09 m into the body
SWING, LEVER = 2 * np.degrees(np.arcsin(.045 / .16)), .16; lean = np.radians(RUMP + SWING / 2)
J |= wing.joints() | {'Slide': ('Tail', (0, .200 - LEVER * np.cos(lean), -.112 + LEVER * np.sin(lean))), 'Vane': ('Slide', (0, .200, -.112)), 'Fan.L': ('Vane', (.006, .200, -.114)), 'Fan.R': ('Vane', (-.006, .200, -.114))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Thigh' + s: ('Hips', (m * .030, .180, -.016)), 'Shin' + s: ('Thigh' + s, (m * .040, .136, .028)), 'Foot' + s: ('Shin' + s, (m * .040, .077, -.018)), 'Toes' + s: ('Foot' + s, (m * .040, .010, .004))}

m = bird.Plumage(31); m.hidden = ('Plumes', 'Tail')
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)
EGG = ((0, 0), (.06, .50), (.28, .92), (.60, 1), (.90, .56), (1, 0))


def pick(*tones):
    """One of the shades per facet, the same every time."""
    return lambda c, n, i: (tones[m.rng.integers(len(tones))], 1)


trunk = [((-.176, .1815), (-.160, .1660), .017), ((-.122, .2130), (-.106, .1640), .031), ((-.078, .239), (-.060, .141), .046), ((-.026, .264), (-.006, .121), .056), ((.026, .287), (.054, .128), .060), ((.052, .303), (.100, .168), .053), ((.068, .320), (.122, .226), .041), ((.080, .334), (.124, .258), .034)]
base = [mix('Hips', 'Tail', .85), mix('Hips', 'Tail', .3), {'Hips': 1}, mix('Hips', 'Chest', .4), {'Chest': 1}, mix('Chest', 'Neck', .5), mix('Neck', 'Neck2', .5), mix('Neck2', 'Head', .35)]


def coat(c, n, i):
    if n[1] > .45: return (INK * 1.4 if i == 6 else INK * 1.1), 1   # a narrow gleam on the nape
    if n[1] < -.35: return (DEEP if i % 2 else BROWN * .85), 1
    return (VIOLET if n[1] > .1 else INK), 1


m.shell('Body', [ring(*r, EGG) for r in trunk], base, coat, rough=.002, caps=(.004, 0))

SKULL = ((0, 0), (.06, .62), (.42, 1), (.80, .82), (1, .30), (1, 0))
skull = [((.066, .330), (.100, .270), .031), ((.086, .3430), (.112, .280), .0305), ((.116, .3480), (.128, .288), .0285), ((.146, .3440), (.147, .294), .0190), ((.177, .3350), (.174, .306), .0098)]
m.shell('Head', [ring(*r, SKULL) for r in skull], [mix('Neck2', 'Head', .7)] + [{'Head': 1}] * 4, lambda c, n, i: (INK * 1.1 if n[1] > .55 else INK if i < 3 else DEEP * 1.15, 1), rough=.0008)
KEEL = ((0, 0), (.42, 1), (1, .72), (1, 0))
bill = [((.126, .3450), (.132, .3060), .0205), ((.160, .3460), (.161, .3050), .0190), ((.190, .3390), (.190, .3050), .0140), ((.209, .3260), (.209, .3040), .0075)]
m.shell('Beak', [ring(*r, KEEL) for r in bill] + [np.array([[0, .3030, .2230]])], {'Head': 1}, lambda c, n, i: (HORN if n[1] > .4 else BILL, 0))
jaw = [((.126, .3090), (.126, .2880), .0175), ((.160, .3060), (.159, .2890), .0145), ((.190, .3055), (.188, .2940), .0085)]
m.shell('Jaw', [ring(*r, ((0, 0), (0, .9), (.6, 1), (1, 0))) for r in jaw] + [np.array([[0, .3035, .2100]])], {'Jaw': 1}, lambda c, n, i: (MOUTH if n[1] > .8 else BILL * .9, 0))
for name, r, out, tone in (('Lids', .0074, .0008, DEEP), ('Eyes', .0046, .0016, EYE)):
    a = np.arange(4) / 4 * 2 * np.pi + .3; row = lambda k, q: np.array([[.0262 - (z - .128) * .28 + k, .3265 + y, z] for y, z in zip(r * .85 * q * np.sin(a), .129 + r * q * np.cos(a))])
    m.shell(name, [row(-.004, 1.), row(out, .8)], {'Head': 1}, flat(tone), mirror=True)

# lancets of the throat, tips free
beard = [((.096, .316), (.146, .296), .032), ((.080, .292), (.150, .250), .050), ((.064, .266), (.132, .206), .056)]
rings = [ring(*r, EGG) for r in beard]
for r, long in ((rings[1], .012), (rings[2], .016)):
    for k in range(len(r)): r[k] += (np.array([0, -.45, .10]) * long + (r[k] - r.mean(0)) * [.10, 0, .10] if k % 2 else np.array([0, .10, -.05]) * long) + m.rng.uniform(-.0015, .0015, 3)
m.shell('Hackle', rings, [mix('Neck2', 'Head', .75), mix('Neck', 'Neck2', .85), mix('Chest', 'Neck', .75)], pick(INK, INK * 1.3, VIOLET, DEEP * 1.2), caps=(0, -.02))

# the throat: small feathers in three rows, none longer than the bill is high
for x, y, z, long, bone in ((0, .288, .150, .024, mix('Neck2', 'Head', .6)), (.021, .284, .141, .022, mix('Neck2', 'Head', .6)), (-.020, .280, .142, .025, mix('Neck2', 'Head', .6)), (.010, .260, .150, .028, mix('Neck', 'Neck2', .8)), (-.013, .256, .149, .024, mix('Neck', 'Neck2', .8)), (.034, .256, .134, .025, mix('Neck', 'Neck2', .8)), (-.035, .260, .133, .028, mix('Neck', 'Neck2', .8)), (0, .229, .141, .026, mix('Chest', 'Neck', .6)), (.026, .226, .130, .029, mix('Chest', 'Neck', .6)), (-.027, .230, .130, .024, mix('Chest', 'Neck', .6))):
    a = np.array([x, y, z]); m.shell('Hackle', [a + [[-.010, .006, -.006], [.010, .006, -.006], [0, .002, .005], ][::1], np.array([a + [x * .15, -long, .006]])], bone, lambda c, n, i: (INK * (1.25 if n[1] > .1 else 1.), 1))

# wings, drawn spread: (out, back) from the shoulder
ARM, HAND, TIP = {'Wing.L': 1}, {'Wing2.L': 1}, {'Wing3.L': 1}
cover = [(-.015, -.014, .070, .005), (.030, -.032, .078, .011), (.080, -.040, .072, .011), (.124, -.046, .050, .010), (.146, -.036, .014, .005)]
m.shell('Wings', [wing.rest([(o, a, .0015), (o, a + (b - a) * .34, h), (o, b, .0025), (o, (a + b) / 2, .0008)], ARM) for o, a, b, h in cover], ARM, lambda c, n, i: (INK if c[0] * n[0] < 0 else (INK if i < 1 else INK * 1.15), 1), mirror=True)
m.shell('Wings2', [wing.rest([(o, a, -.0010), (o + .006, (a + b) / 2, .0045), (o, b, -.0010)], w) for o, a, b, w in ((.138, -.046, .030, HAND), (.190, -.046, .036, mix('Wing2.L', 'Wing3.L', .5)))] + [wing.rest([(.262, -.030, -.0010)], TIP)], [HAND, mix('Wing2.L', 'Wing3.L', .5), TIP], lambda c, n, i: (INK, 1), mirror=True)
fold = lambda w: mix('Wing.L', 'Wing2.L', w)
arm = [((.004, .028), (-.010, .166), .072, ARM), ((.050, .022), (.048, .184), .076, fold(.22)), ((.098, .010), (.108, .172), .072, fold(.48)), ((.126, -.002), (.176, .170), .066, HAND)]
hand = [((.140, -.016), (.256, .166), .060, mix('Wing2.L', 'Wing3.L', .10)), ((.144, -.018), (.350, .158), .054, mix('Wing2.L', 'Wing3.L', .36)), ((.150, -.022), (.448, .128), .050, mix('Wing2.L', 'Wing3.L', .64)), ((.154, -.025), (.536, .066), .048, mix('Wing2.L', 'Wing3.L', .87)), ((.158, -.028), (.584, -.014), .044, TIP)]
blades.wing(m, wing.rest, arm + hand, lambda k, i: (DEEP * 1.15 if k % 2 else INK) if k < 4 else (DEEP * 1.1 if k > 5 else INK * .84 if i == 2 else INK * (1.12 if k % 2 else 1.)), end=.52, slant=.22, layer=-.00125)

# wedge tail: the middle feather is the longest, the others close under it
slope = np.radians(RUMP); back, up = np.array([0, -np.sin(slope), -np.cos(slope)]), np.array([0, np.cos(slope), -np.sin(slope)]); T = np.array([0, .200, -.114])
for k, (long, a) in enumerate(((.306, 0), (.280, 2.6), (.244, 5.4), (.200, 8.6))):
    for side in (1, -1) if k else (1,):
        d = np.array([np.sin(np.radians(a)) * side, np.cos(np.radians(a))]); place = lambda q, w: np.array([T + x * np.array([1, 0, 0]) + y * back + z * up for x, y, z in q]); w = mix('Vane', 'Fan.L' if side > 0 else 'Fan.R', k / 3)
        blades.vane(m, 'Tail', place, d * .004 + [.004 * k * side, 0], d * long + [.004 * k * side, 0], .050, -.0016 * (2 * k - (side > 0)) if k else 0, w, lambda c, n, i, k=k: ((INK if k % 2 else DEEP * 1.25), 1), at=.78, narrow=.45, mirror=False)

drum = [oval(.032, .186, -.012, .018, .034), oval(.043, .142, .012, .024, .034), oval(.042, .108, .000, .016, .021), oval(.040, .082, -.015, .0088, .0110)]
m.shell('Legs', drum, [mix('Hips', 'Thigh.L', .6), mix('Thigh.L', 'Shin.L', .6), {'Shin.L': 1}, mix('Shin.L', 'Foot.L', .25)], pick(INK, BROWN * .85, DEEP * 1.15), rough=.0012, mirror=True)
shank = [oval(.040, .092, -.017, .0052, .0062, 5), oval(.040, .076, -.018, .0066, .0078, 5), oval(.040, .0062, .004, .0060, .0070, 5)]
m.shell('Feet', shank, [{'Shin.L': .6, 'Foot.L': .4}, {'Foot.L': 1}, mix('Foot.L', 'Toes.L', .6)], lambda c, n, i: (SCALE if n[2] > .4 else LEG, 0), rough=.0003, mirror=True)
for name, a, long, near in (('Toes', 2, .050, .002), ('Toes2', 34, .038, .008), ('Toes3', -30, .040, .008), ('Toes', 180, .032, .002)):
    d = np.array([np.sin(np.radians(a)), 0, np.cos(np.radians(a))]); o = np.array([.040, 0, .004])
    toe = tube([o + d * near + [0, .0033, 0], o + d * long * .66 + [0, .0025, 0], o + d * long], (.0066, .0050), 3, up=(0, 1, 0), flat=.85)
    for r in toe: r[r[:, 1] < .002, 1] = 0.  # soles flat on the ground
    m.shell(name, toe, {'Toes.L': 1}, lambda c, n, i: (CLAW if i else SCALE if n[1] > .3 else LEG, 0), mirror=True)

rig = Rig(J, bird.legs(.040, .054))
style = bird.Flyer(.35, rig, wing=wing, axis=AXIS, rump=RUMP)
end = tuple(wing.rest([(.575, .0, -.02)], TIP)[0])
anchors = {'Cast.L': ('Wing3.L', end), 'Cast.R': ('Wing3.R', (-end[0], *end[1:])), 'Mouth': ('Head', (0, .305, .204)), 'Back': ('Chest', (0, .292, .0)), 'HeadTop': ('Head', (0, .405, .112))}

# ---- movement

SHUT = (0, 0, 0, 0, -9, 0, 0)      # wings closed, the tips laid on the tail
HOME = dict(hips=(22, 0, 0), tail=(-4, 0, 0, 0), head=(-.05, .07, 0), wing=SHUT)


def level(keys, hips=24, tail=-4):
    """Keys drawn for an upright bird, for one with a level back and the tail low behind it."""
    more = dict(hips=hips, tail=tail); shut = lambda v: SHUT if not any(v) else v; return [(t, {c: (v[0] + more[c], *tuple(v)[1:]) if c in more else shut(v) if c == 'wing' else v for c, v in k.items()}) for t, k in keys]


FLY = flock.flying((1.12, 1.12, .95, .12), bob=.05, sway=5., fan=.55, droop=-3., looks=((0, 0), (.1, 0), (.3, 26), (.5, 26), (.6, -18), (.8, -18), (.9, 0)))


def scheming():
    """It has seen something and does not want it known: one eye down, the other eye down, a look over the shoulder, one hop to the side and back as if by chance."""
    hop = lambda t, a, b, x0, x1: [(t, dict(at=(x0, 0, 0), L=(x0, 0, 0, 0, 0), R=(-x0, 0, 0, 0, 0), wing=(0,) * 7)), (t + .07, dict(at=(x0 + .04 * (x1 - x0), -.07, 0), L=(x0, 0, 0, 0, 0), R=(-x0, 0, 0, 0, 0))), (t + .17, dict(at=((x0 + x1) / 2, .10, 0), L=((x0 + x1) / 2, .12, 0, 30, -10), R=(-(x0 + x1) / 2, .12, 0, 30, -10), wing=(.30, 20))), (t + .27, dict(at=(x1, -.07, 0), L=(x1, 0, 0, 0, 0), R=(-x1, 0, 0, 0, 0))), (t + .38, dict(at=(x1, 0, 0), wing=(0,) * 7))]
    keys = [(0, dict(hips=(-2, 0, 0), at=(0, 0, 0)))] + hop(1.45, 0, 0, 0, .22) + hop(3.95, 0, 0, .22, 0) + [(2.55, dict(hips=(-2, 0, 0), jaw=(0,), chest=(0, 0))), (2.70, dict(hips=(14, 0, 0), chest=(6, 0), jaw=(26,), tail=(-8, 0, 0, 0))), (2.86, dict(hips=(-4, 0, 0), chest=(0, 0), jaw=(0,), tail=(4, 0, 0, 0))), (3.0, dict(hips=(16, 0, 0), chest=(6, 0), jaw=(28,), tail=(-8, 0, 0, 0))), (3.22, dict(hips=(-2, 0, 0), chest=(0, 0), jaw=(0,), tail=(0,) * 4))]
    eyes = ((.18, (-.04, .04, 14, 46, 40)), (.62, (-.02, .05, 14, -44, -40)), (1.08, (.04, -.02, -6, 130, 0)), (1.42, (0, 0, 0, 0, 0)), (1.95, (-.12, .10, 24, 40, 44)), (2.45, (0, .05, 0, 0, 0)), (2.95, (0, .06, -4, 0, 0)), (3.30, (.03, 0, -8, -60, 10)), (3.75, (0, 0, 0, 0, 0)), (4.5, (-.03, .02, 8, 30, 34)), (4.8, (0,) * 5))
    return flock.play(level(keys), 5., HOME, eyes, quick=.09, loop=True)


def robbing():
    """A quick stab, back out of reach at once, a look, and again. Then the thing is held under one foot and torn."""
    k0 = dict(at=(0, -.02, -.04), hips=(8, 0, 0), head=(-.05, .05, 8), jaw=(0,), wing=(0,) * 7, tail=(0,) * 4, L=(0,) * 5, bite=(0, .02, .58, 50)); keys = [(0, k0)]
    for t in (.22, .72): keys += [(t, dict(bite=(0, .02, .58, 50), at=(0, -.02, -.04), hips=(8, 0, 0), jaw=(0,))), (t + .10, dict(bite=(1, .02, .60, 54), at=(0, -.10, .06), hips=(40, 0, 0), jaw=(16,), tail=(-10, 0, 0, 0), wing=(.08, 4))), (t + .15, dict(jaw=(0,))), (t + .24, dict(bite=(0, .02, .58, 10), at=(0, .02, -.14), hips=(-8, 0, 0), wing=(.36, 26), tail=(10, 0, 0, 0))), (t + .40, dict(at=(0, 0, -.08), hips=(0, 0, 0), wing=(0,) * 7))]
    keys += [(1.35, dict(L=(0,) * 5)), (1.48, dict(L=(0, .14, .16, 30, -10))), (1.60, dict(L=(0, 0, .20, 0, 0)))]
    for t in (1.72, 2.12, 2.52): keys += [(t, dict(bite=(1, .03, .46, 66), at=(0, -.13, .05), hips=(42, 0, 0), jaw=(12,))), (t + .06, dict(bite=(1, .03, .46, 66), jaw=(2,))), (t + .20, dict(bite=(.35, .03, .46, 30), at=(0, -.06, -.06), hips=(24, 0, 6), jaw=(3,), wing=(.16, 10)))]
    keys += [(2.95, dict(bite=(0, .02, .58, 50), at=(0, .02, -.03), hips=(-8, 0, 0), head=(.08, -.02, -26), jaw=(18,), wing=(0,) * 7)), (3.12, dict(jaw=(0,), head=(.04, 0, -14))), (3.30, dict(L=(0, 0, .20, 0, 0))), (3.42, dict(L=(0, .10, .08, 24, -8))), (3.54, dict(L=(0,) * 5)), (4., k0)]
    return flock.play(keys, 4., None, ((.52, (0, 0, 0, 40, 30)), (.70, (0,) * 5), (1.04, (0, 0, 0, -40, -30)), (1.32, (0,) * 5), (3.3, (0, 0, 0, 70, 0)), (3.8, (0,) * 5)), quick=.08, loop=True)


def swaggering(s):
    """It walks as if the field were its own: breast out, the shoulders roll from side to side, the bill swings with them."""
    return flock.gait(s, (.77, 20, .60, .12), dict(at=[(0, (0, -.05, 0)), (.30, (.075, -.025, .01)), (.5, (0, -.05, 0)), (.80, (-.075, -.025, .01))], hips=[(0, (9, -13, 0)), (.30, (7, 0, 10)), (.5, (9, 13, 0)), (.80, (7, 0, -10))], chest=[(0, (0, 5)), (.5, (0, -5))], tail=[(0, (-6, 8, 0, 0)), (.5, (-6, -8, 0, 0))], wing=[(0, SHUT)], head=[(0, (-.06, .07, 0, -8, 0)), (.5, (-.06, .07, 0, 8, 0))]), still=.35, heel=40, back=66)


def bouncing(s):
    """Two feet, one spring, the body half sideways: nothing else runs like a raven."""
    return flock.gait(s, (2.40, 18, 1 / 3, .17), dict(at=[(.09, (.02, -.13, -.02)), (.33, (0, .15, .02)), (.59, (.02, -.13, -.02)), (.83, (0, .15, .02))], hips=[(.05, (16, -20, 6)), (.30, (-8, -20, 0)), (.55, (16, -20, 6)), (.80, (-8, -20, 0))], chest=[(0, (0, 8))], head=[(.1, (-.10, .08, 4, 0, 10)), (.33, (.05, .06, -4, 0, 10)), (.6, (-.10, .08, 4, 0, 10)), (.83, (.05, .06, -4, 0, 10))], wing=[(.08, (.10, 0, 0, 0, 0, 0, 0)), (.26, (.55, 40, 0, 0, 0, 0, 0)), (.42, (.40, 4, 0, 0, 0, 0, 0)), (.58, (.10, 0, 0, 0, 0, 0, 0)), (.76, (.55, 40, 0, 0, 0, 0, 0)), (.92, (.40, 4, 0, 0, 0, 0, 0))], tail=[(.08, (6, 0, 0, 0)), (.33, (-6, 0, 0, 0)), (.58, (6, 0, 0, 0)), (.83, (-6, 0, 0, 0))]), lag=1 / 9, heel=44, back=66, close=-.01)


def springing_():
    keys = [(.18, dict(at=(0, -.15, -.05), hips=(18, 0, 0), head=(-.14, .06, 0), wing=(0,) * 7)), (.27, dict(at=(0, .10, .02), hips=(-22, 0, 0), head=(.12, .06, -10), wing=(.95, 58, 0, 0, 0, 0, 0), tail=(16, 0, 0, .7))), (.44, dict(at=(0, .66, .06), hips=(-4, 0, 8), head=(.62, .08, 0), wing=(.9, -28, 6, 20, 0, 10, 0), tail=(-6, 0, 0, .3))), (.60, dict(at=(0, .30, .04), hips=(-12, 0, 0), head=(.30, .06, 10), wing=(1., 40, 10, 0, -10, 6, 0), tail=(18, 0, 0, 1))), (.76, dict(at=(0, -.13, .02), hips=(14, 0, 0), head=(-.12, .06, 4), wing=(.55, 18))), (.9, dict(at=(0, 0, 0), hips=(9, 0, 0), wing=(0,) * 7))]
    return flock.play(keys + flock.air(.25, .685), 1., HOME)


def stabbing(s):
    """Both feet come off the ground, wings up, and the whole bird is the handle of the bill."""
    keys = [(.20, dict(at=(0, -.06, -.10), hips=(-10, 0, 0), head=(.0, -.14, -8), wing=(.35, 20), jaw=(0,))), (.34, dict(at=(0, .05, -.06), hips=(-26, 0, 0), head=(.12, -.14, -18), wing=(.95, 60, -6, 0, 0, 0, 0), jaw=(24,), tail=(16, 0, 0, .8), bite=(0, .33, .92, 0))), (.467, dict(at=(0, -.07, .12), hips=(32, 0, 0), wing=(.95, 66, -16, 0, 0, 0, 0), jaw=(8,), tail=(-16, 0, 0, 1))), (.53, dict(at=(0, -.07, .11), hips=(32, 0, 0), bite=(.95, .31, .90, 36), jaw=(0,))), (.66, dict(at=(0, .03, -.12), hips=(-10, 0, 0), bite=(0, .33, .92, 0), head=(.05, -.05, -8), wing=(.60, 30), tail=(6, 0, 0, .3))), (.86, dict(at=(0, 0, -.02), hips=(10, 0, 0), wing=(.05, 3), head=(0, .01, 0, 30, 20)))]
    return flock.play(flock.sure(s, keys, .467, .1144, .3234, 32, anchors['Mouth'][1], HOME), 1., HOME)


def croaking():
    """Bowing, with every feather of the beard on end, it says the same word three times."""
    keys = [(0, dict(at=(0, -.05, 0), hips=(-12, 0, 0), chest=(0, 0), head=(.06, 0, -16), jaw=(0,), wing=(.5, 22, -6, 0, 20, 0, 0), tail=(6, 0, 0, .7)))]
    for t in (.12, .72, 1.32): keys += [(t + .16, dict(at=(0, -.12, .03), hips=(22, 0, 0), chest=(8, 0), head=(-.18, .16, 10), jaw=(30,), wing=(.92, 44, -10, 0, 20, 0, 0), tail=(-14, 0, 0, 1))), (t + .30, dict(jaw=(26,), hips=(20, 0, 0))), (t + .46, dict(at=(0, -.05, 0), hips=(-12, 0, 0), chest=(0, 0), head=(.06, 0, -16), jaw=(0,), wing=(.5, 22, -6, 0, 20, 0, 0), tail=(6, 0, 0, .7)))]
    return flock.play(keys, 2., None, loop=True)


def ducking():
    keys = [(.09, dict(at=(-.05, -.12, -.08), hips=(8, 16, 14), head=(-.16, -.10, -20, 40, 20), jaw=(26,), wing=(.75, 60, 0, 0, 0, 0, 0), tail=(12, 0, 0, .8))), (.22, dict(at=(-.02, .04, -.06), hips=(-12, 4, -4), head=(.05, -.04, 4, 10, -10), wing=(.65, -6), jaw=(8,), R=(0, .08, 0, 30, -8))), (.32, dict(R=(0,) * 5, wing=(.3, 16), at=(0, 0, 0)))]
    return flock.play(keys, .5, HOME)


DEAD = dict(at=(0.06, -0.31, 0.02), hips=(6, 10, 51), chest=(0, 0, 0), tail=(26, 6, 0, 0.7), head=(-0.7, 0.22, 30, 30, 43), jaw=(9,), wing=(0.06, 0, 0, 0, 0, 0, 0), wingR=(0.8, 27, -6, 18, 9, 6, 8))
LEGS = dict(L=((-51, 0, -8), -31, 4, 82), R=((-91, 0, 10), -5, 46, 51))


def crumpling():
    """One wing still wants to fly. It turns the bird over it, and there it lies on its side, black, the other wing in the air for a moment and then down."""
    keys = [(.10, dict(at=(0, .05, -.08), hips=(-22, 0, 0), head=(.04, -.12, -30, 0, 0), jaw=(28,), wing=(.9, 62, 0, 0, 0, 0, 0), tail=(20, 0, 0, 1))), (.26, dict(at=(.04, -.08, 0), hips=(6, 20, 14), head=(-.10, .04, 6, 20, 30), wingL=(-.6, 0), wingR=(0, -70), jaw=(8,))), (.42, dict(at=(.07, -.16, .04), hips=(14, 36, 34), head=(-.24, .12, 14, 26, 44), wingL=(-.85, 0), wingR=(0, 0)))]
    return flock.dying(keys, DEAD, (.40, .80), HOME, LEGS, kick=((.92, 'R', 24), (1.06, 'R', -12)))


def reviving():
    keys = [(.32, dict(at=(.02, -.26, 0), hips=(10, 0, 14), head=(-.28, .10, 0), wing=(.8, 40))), (.50, dict(wing=(.8, -14), at=(0, -.22, .02), hips=(12, 0, 0))), (.70, dict(wing=(.6, 36), at=(0, -.06, .02), hips=(10, 0, 0), head=(-.06, .06, 0))), (.88, dict(at=(0, .02, 0), hips=(-8, 0, 0), wing=(.2, 8), jaw=(0,))), (1.04, dict(jaw=(26,), hips=(8, 0, 0))), (1.20, dict(jaw=(0,), hips=(9, 0, 0), wing=(.05, 3)))]
    return flock.getting(keys, DEAD, .42, HOME, LEGS, (.30, .68), shake=[('head', (0, 0, 0, 0, 20), 9, 1.18, 1.5), ('hips', (0, 5, 5), 9, 1.18, 1.5)])


def thieving(s):
    """It looks away while it goes to the thing; then one grab, and off to the side with the head high."""
    keys = [(.12, dict(head=(.02, 0, -4, 70, 0))), (.30, dict(head=(.0, .03, 4, 70, 10), at=(0, -.03, 0))), (.44, dict(at=(0, -.06, -.02), hips=(16, 0, 0), head=(-.05, .06, 20, 10, 20), bite=(0, .0615, .5397, 40), jaw=(4,), wing=(0,) * 7)), (.55, dict(jaw=(26,))), (.62, dict(at=(0, -.12, .05), hips=(44, 0, 0), jaw=(9,), wing=(.22, 14), tail=(-12, 0, 0, .3))), (.70, dict(bite=(1, .055, .54, 52), jaw=(5,), at=(0, -.12, .04), hips=(42, 0, 0))), (.92, dict(bite=(0, .06, .54, 0), at=(0, .03, -.10), hips=(-14, 0, 0), head=(.10, -.03, -18, 0, 0), jaw=(5,), wing=(.45, 34), tail=(8, 0, 0, .3))), (1.10, dict(head=(.06, .02, -12, -60, 0), wing=(.05, 4), hips=(4, 0, 0), at=(0, 0, -.03))), (1.24, dict(head=(.06, 0, -8, -60, 0), jaw=(4,)))]
    return flock.play(flock.sure(s, keys, .62, .0215, .1889, 52, anchors['Mouth'][1], HOME), 1.4, HOME)


def wedge(fn):
    """The closed tail is a narrow wedge a third shorter than the open one: its feathers lie one under the other and are drawn into the body. It grows as the fan opens, so it never jumps."""
    def go(s, t, T):
        p = fn(s, t, T); b = rx(s.rump); w = {q: b.T @ turn(*p.turns.get('Fan.' + q, (0, 0, 0))) @ b for q in 'LR'}; fan = np.degrees(np.arccos(np.clip((np.trace(w['L']) - 1) / 2, -1, 1))) / s.fan; shut = 1 - smooth(min(1, fan / .45))
        p.turns['Slide'] = (SWING * shut, 0, 0); p.turns['Vane'] = (-SWING * shut, 0, 0)
        for q, m in (('L', 1), ('R', -1)): p.turns['Fan.' + q] = angles(b @ w[q] @ ry(m * CLOSE * shut) @ b.T)
        return p
    return go


CLOSE = 10


def clips(s):
    up = lambda go: [(.10, dict(head=(.03, 0, -8, 40, 0))), (.18, dict(at=(0, -.05, 0), head=(0, .04, -4, 0, 0), hips=(6, 0, 0))), (go - .10, dict(at=(0, -.17, -.05), hips=(22, 0, 0), wing=(.6, 30), head=(-.10, .10, -4))), (go, dict(at=(0, .06, .10), hips=(-20, 0, 0), wing=(1., 58, 0, 0, 0, 6, 0), head=(.10, .20, -12), tail=(16, 0, 0, .8)))]
    down = lambda d: [(d + .10, dict(at=(0, -.16, .04), hips=(16, 0, 0), head=(-.12, .08, 4), wing=(.9, 40), tail=(8, 0, 0, .7))), (d + .20, dict(at=(0, .07, .06), hips=(-4, 0, 0), wing=(.6, 26))), (d + .30, dict(at=(0, -.05, .02), hips=(6, 0, 0), wing=(.25, 8), tail=(0,) * 4)), (d + .42, dict(at=(0, 0, 0), wing=(.02, 1), hips=(11, 0, 0)))]
    leap, hit, take = springing_(), stabbing(s), thieving(s)
    return {k: (wedge(v[0]), *v[1:]) for k, v in flock.table(s, {'Standing': (scheming(), 151, True, {}), 'Eating': (robbing(), 121, True, {}), 'Walking': swaggering(s), 'Running': bouncing(s), 'Leaping': (leap, 31, False, dict(air=bird.off_ground(leap, s, 31))), 'Striking': (hit, 31, False, dict(hits=[bird.PECK], by='Mouth')), 'Casting': (croaking(), 61, True, {}), 'Hurt': (ducking(), 16, False, {}), 'Falling': (crumpling(), 39, False, {}), 'Rising': (reviving(), 49, False, {}),
        'TakeOff': flock.leaving(FLY, up, HOME, amps=(1.35, 1.2, 1.1)), 'Flying': FLY, 'Gliding': flock.gliding(lift=1, hand=3, tip=12, sway=14, fan=.8, look=34, sweep=3), 'Landing': flock.arriving(FLY, down, HOME), 'Snatch': (take, 43, False, dict(hits=[bird.SNATCH], by='Mouth'))}).items()}


finish.build(HERE, 'raven', m, rig, clips, style, anchors, dict(height=.35, shoulder=.26, radius=.10, mass=1.2), bare=('Wings', 'Wings2', 'Plumes', 'Tail', 'Hackle'), held=('Lids', 'Hackle', 'Wings', 'Wings2', 'Plumes', 'Tail'))
