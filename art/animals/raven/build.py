"""Raven, a thief. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Heavy bill on a flat forehead, shaggy throat, long wings folded to the end of a wedge tail, feathered thighs, black with cold blue, violet and brown planes."""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import bird
import finish
from rig import Rig
from shape import color, mix, oval, ring, tube

INK, DEEP, COLD, VIOLET, BROWN = color(70, 70, 80), color(50, 49, 56), color(98, 113, 138), color(88, 79, 104), color(92, 82, 76)
BILL, HORN, LEG, SCALE, CLAW, EYE, GLINT, MOUTH = color(92, 90, 94), color(122, 118, 118), color(88, 83, 84), color(108, 102, 100), color(54, 51, 52), color(24, 18, 16), color(170, 160, 148), color(112, 62, 62)

AXIS, RUMP = 26, 22
wing = bird.Wing((.038, .253, -.010), (.124, -.028), (.146, -.030), AXIS, (7, 5, 12), (-24, 36, 92))
J = {'Hips': (None, (0, .195, -.030)), 'Chest': ('Hips', (0, .208, .010)), 'Neck': ('Chest', (0, .218, .034)), 'Neck2': ('Neck', (0, .256, .090)), 'Head': ('Neck2', (0, .318, .100)), 'Jaw': ('Head', (0, .311, .136)), 'Tail': ('Hips', (0, .200, -.112))}
J |= wing.joints() | {'Fan.L': ('Tail', (.006, .200, -.114)), 'Fan.R': ('Tail', (-.006, .200, -.114))}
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
    if n[1] > .45: return (COLD if m.rng.random() < .22 else INK), 1
    if n[1] < -.35: return (DEEP if i % 2 else BROWN * .85), 1
    return (INK, VIOLET, INK, BROWN, INK)[int(m.rng.integers(5))], 1


m.shell('Body', [ring(*r, EGG) for r in trunk], base, coat, rough=.002, caps=(.004, 0))

SKULL = ((0, 0), (.06, .62), (.42, 1), (.80, .82), (1, .30), (1, 0))
skull = [((.080, .334), (.104, .270), .031), ((.098, .3485), (.116, .280), .0305), ((.122, .3520), (.129, .288), .0275), ((.146, .3445), (.147, .294), .0180), ((.177, .3350), (.174, .306), .0098)]
m.shell('Head', [ring(*r, SKULL) for r in skull], [mix('Neck2', 'Head', .7)] + [{'Head': 1}] * 4, lambda c, n, i: ((COLD if m.rng.random() < .3 else INK * 1.12) if n[1] > .55 else INK if i < 3 else DEEP * 1.15, 1), rough=.0008)
KEEL = ((0, 0), (.42, 1), (1, .72), (1, 0))
bill = [((.140, .337), (.140, .3135), .0118), ((.176, .3365), (.176, .3125), .0112), ((.198, .3295), (.199, .3095), .0086), ((.213, .3195), (.2135, .3050), .0052)]
m.shell('Beak', [ring(*r, KEEL) for r in bill] + [np.array([[0, .3015, .2205]])], {'Head': 1}, lambda c, n, i: (HORN if n[1] > .4 else BILL, 0))
jaw = [((.134, .3135), (.134, .2985), .0112), ((.176, .3125), (.174, .3000), .0092), ((.198, .3090), (.196, .3005), .0058)]
m.shell('Jaw', [ring(*r, ((0, 0), (0, .9), (.6, 1), (1, 0))) for r in jaw] + [np.array([[0, .3045, .2100]])], {'Jaw': 1}, lambda c, n, i: (MOUTH if n[1] > .8 else BILL * .9, 0))
for name, r, out, tone in (('Lids', .0074, .0008, DEEP), ('Eyes', .0046, .0016, EYE)):
    a = np.arange(4) / 4 * 2 * np.pi + .3; row = lambda k, q: np.array([[.0262 - (z - .128) * .28 + k, .3265 + y, z] for y, z in zip(r * .85 * q * np.sin(a), .129 + r * q * np.cos(a))])
    m.shell(name, [row(-.004, 1.), row(out, .8)], {'Head': 1}, flat(tone), mirror=True)

# lancets of the throat, tips free
beard = [((.098, .312), (.140, .299), .024), ((.084, .286), (.136, .262), .036), ((.070, .262), (.127, .216), .045)]
rings = [ring(*r, EGG) for r in beard]
for r, long in ((rings[1], .012), (rings[2], .026)):
    for k in range(len(r)): r[k] += (np.array([0, -.45, .10]) * long + (r[k] - r.mean(0)) * [.10, 0, .10] if k % 2 else np.array([0, .10, -.05]) * long) + m.rng.uniform(-.0015, .0015, 3)
m.shell('Hackle', rings, [mix('Neck2', 'Head', .75), mix('Neck', 'Neck2', .85), mix('Chest', 'Neck', .75)], pick(INK, COLD * .9, VIOLET * .9, DEEP * 1.2), caps=(0, -.02))

# wings, drawn spread: (out, back) from the shoulder
ARM, HAND, TIP = {'Wing.L': 1}, {'Wing2.L': 1}, {'Wing3.L': 1}
cover = [(-.015, -.014, .070, .005), (.030, -.032, .078, .011), (.080, -.040, .072, .011), (.124, -.046, .050, .010), (.146, -.036, .014, .005)]
m.shell('Wings', [wing.rest([(o, a, .0015), (o, a + (b - a) * .34, h), (o, b, .0025), (o, (a + b) / 2, .0008)], ARM) for o, a, b, h in cover], ARM, lambda c, n, i: (INK if c[0] * n[0] < 0 else (COLD, INK, VIOLET, INK, INK)[int(m.rng.integers(5))], 1), mirror=True)
m.shell('Wings2', [wing.rest([(o, a, -.0010), (o + .006, (a + b) / 2, .0045), (o, b, -.0010)], w) for o, a, b, w in ((.138, -.046, .030, HAND), (.190, -.046, .036, mix('Wing2.L', 'Wing3.L', .5)))] + [wing.rest([(.262, -.030, -.0010)], TIP)], [HAND, mix('Wing2.L', 'Wing3.L', .5), TIP], lambda c, n, i: (COLD if m.rng.random() < .3 else INK, 1), mirror=True)
fold = lambda w: mix('Wing.L', 'Wing2.L', w)
plumes = [((.000, .030), (-.014, .172), .040, ARM), ((.028, .026), (.020, .178), .040, fold(.10)), ((.056, .022), (.052, .178), .040, fold(.21)), ((.084, .016), (.084, .174), .040, fold(.33)), ((.110, .008), (.116, .168), .040, fold(.46)),
          ((.120, .004), (.148, .166), .040, HAND), ((.128, -.004), (.184, .166), .040, HAND), ((.134, -.010), (.222, .162), .039, HAND)]
plumes += [((.140 + .004 * k, -.016 - .002 * k), tip, .037, mix('Wing2.L', 'Wing3.L', w)) for k, (tip, w) in enumerate((((.262, .158), .10), ((.314, .150), .28), ((.368, .137), .45), ((.424, .118), .61), ((.480, .092), .75), ((.532, .058), .87), ((.570, .018), .97), ((.576, -.020), 1.)))]
tones = (INK, COLD, INK, VIOLET, INK, BROWN * .9, INK, DEEP * 1.2)
for k, (root, tip, wide, w) in enumerate(plumes):
    bird.quill(m, 'Plumes', wing.rest, root, tip, wide, -.00125 * k, w, lambda c, n, i, k=k: (tones[(k * 3 + int(m.rng.integers(2))) % len(tones)], 1))

# wedge tail: the middle feather is the longest, the others close under it
slope = np.radians(RUMP); back, up = np.array([0, -np.sin(slope), -np.cos(slope)]), np.array([0, np.cos(slope), -np.sin(slope)]); T = np.array([0, .200, -.114])
for k, (long, a) in enumerate(((.286, 0), (.274, 2.8), (.250, 6), (.216, 9.8))):
    for side in (1, -1) if k else (1,):
        d = np.array([np.sin(np.radians(a)) * side, np.cos(np.radians(a))]); place = lambda q, w: np.array([T + x * np.array([1, 0, 0]) + y * back + z * up for x, y, z in q]); w = mix('Tail', 'Fan.L' if side > 0 else 'Fan.R', k / 3)
        bird.quill(m, 'Tail', place, d * .004 + [.004 * k * side, 0], d * long + [.004 * k * side, 0], .042, -.0016 * (2 * k - (side > 0)) if k else 0, w, lambda c, n, i, k=k: ((COLD * .95 if (k + i) % 4 == 0 and c[0] * side > 0 else INK if k % 2 else DEEP * 1.25), 1), at=.78, narrow=.45, mirror=False)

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
finish.build(HERE, 'raven', m, rig, bird.flyers, style, anchors, dict(height=.35, shoulder=.26, radius=.10, mass=1.2), bare=('Wings', 'Wings2', 'Plumes', 'Tail', 'Hackle'), held=('Lids', 'Hackle', 'Wings', 'Wings2', 'Plumes', 'Tail'))
