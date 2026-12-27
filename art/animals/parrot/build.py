"""Parrot in the manner of a macaw. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Sturdy and upright, broad head with a deep hooked grey bill and a bare pale cheek, muted green, dull red shoulder, slate blue quills, long tail in steps, two toes ahead and two behind."""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import bird
import finish
import perch
from rig import Rig
from shape import color, mix, oval as oval_, ring as ring_, tube

GREEN, MOSS, LEAF, RED, RUST, BLUE, STEEL = color(136, 150, 98), color(110, 126, 84), color(160, 168, 114), color(154, 78, 64), color(130, 66, 56), color(98, 118, 128), color(76, 92, 102)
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
    if n[1] < -.35: return MOSS, 1
    return (GREEN, LEAF, GREEN, MOSS * 1.1)[int(m.rng.integers(4))], 1


m.shell('Body', [ring(*r, EGG) for r in trunk], base, coat, rough=.0014, caps=(.003, 0))

SKULL = ((0, 0), (.08, .62), (.42, 1), (.78, .86), (1, .34), (1, 0))
skull = [((.018, .2300), (.057, .1760), .0265), ((.025, .2420), (.066, .1850), .0270), ((.043, .2480), (.077, .1890), .0255), ((.063, .2440), (.080, .1940), .0205), ((.077, .2340), (.082, .2010), .0135)]


def face(c, n, i):
    if i >= 2 and abs(n[0]) > .5 and .194 < c[1] + LOW < .236: return FACE, 0
    return (RED * .95 if i >= 3 and n[1] > .3 else LEAF if n[1] > .5 else GREEN), 1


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
upper = lambda c, n, i: (MOSS if c[0] * n[0] < 0 else (RED, RED, RUST * 1.1, RED * 1.05)[int(m.rng.integers(4))], 1)
m.shell('Wings', [wing.rest([(o * q, a * q, .0010), (o * q, (a + (b - a) * .34) * q, h * q), (o * q, b * q, .0016), (o * q, (a + b) / 2 * q, .0005)], ARM) for o, a, b, h in cover], ARM, upper, mirror=True)
m.shell('Wings2', [wing.rest([(o * q, a * q, -.0006), ((o + .006) * q, (a + b) / 2 * q, .0028), (o * q, b * q, -.0006)], w) for o, a, b, w in ((.138, -.046, .030, HAND), (.190, -.046, .036, mix('Wing2.L', 'Wing3.L', .5)))] + [wing.rest([(.262 * q, -.030 * q, -.0006)], TIP)], [HAND, mix('Wing2.L', 'Wing3.L', .5), TIP], lambda c, n, i: (GREEN, 1), mirror=True)
fold = lambda w: mix('Wing.L', 'Wing2.L', w)
m.shell('Coverts', [wing.rest([(o * q, a * q, .0024), (o * q, (a + b) / 2 * q, .0038), (o * q, b * q, .0024)], w) for o, a, b, w in ((-.012, .052, .098, fold(.03)), (.050, .050, .104, fold(.12)), (.108, .040, .092, fold(.24)))], [fold(.03), fold(.12), fold(.24)], lambda c, n, i: (LEAF if i else GREEN, 1), mirror=True)
plumes = [((.000, .030), (-.012, .158), .050, ARM), ((.034, .026), (.026, .164), .050, fold(.12)), ((.068, .020), (.066, .164), .050, fold(.26)), ((.100, .012), (.106, .160), .050, fold(.42)), ((.122, .002), (.146, .156), .048, HAND), ((.132, -.008), (.190, .152), .046, HAND)]
plumes += [((.140 + .004 * k, -.016 - .002 * k), tip, .042, mix('Wing2.L', 'Wing3.L', w)) for k, (tip, w) in enumerate((((.246, .154), .10), ((.304, .148), .30), ((.364, .136), .50), ((.426, .114), .68), ((.486, .082), .83), ((.540, .038), .95), ((.572, -.014), 1.)))]
for k, (root, tip, wide, w) in enumerate(plumes):
    tone = (GREEN, MOSS * 1.1)[k % 2] if k < 3 else (BLUE, BLUE * .86, STEEL * 1.2)[k % 3]
    bird.quill(m, 'Plumes', wing.rest, np.array(root) * q, np.array(tip) * q, wide * q, -.0008 * k, w, lambda c, n, i, tone=tone, k=k: (STEEL if i == 1 and k > 4 else tone, 1), thick=.0007, at=.66)

# tail in steps, the middle pair the longest
slope = np.radians(RUMP); back, up = np.array([0, -np.sin(slope), -np.cos(slope)]), np.array([0, np.cos(slope), -np.sin(slope)]); O = np.array([0, .112 - LOW, -.071])
for k, (long, a) in enumerate(((.214, 0), (.182, 2.4), (.142, 5.2), (.108, 8.6))):
    for side in (1, -1) if k else (1,):
        d = np.array([np.sin(np.radians(a)) * side, np.cos(np.radians(a))]); place = lambda g, w: np.array([O + x * np.array([1, 0, 0]) + y * back + z * up for x, y, z in g]); w = mix('Tail', 'Fan.L' if side > 0 else 'Fan.R', k / 3)
        bird.quill(m, 'Tail', place, d * .002 + [.0030 * k * side, 0], d * long + [.0030 * k * side, 0], .025, -.0010 * (2 * k - (side > 0)) if k else 0, w, lambda c, n, i, k=k: ((BLUE if i else (GREEN, MOSS * 1.1)[k % 2]), 1), thick=.0008, at=.68, narrow=.60, mirror=False)

drum = [oval(.020, .104, -.008, .013, .021), oval(.026, .074, .006, .015, .020), oval(.026, .050, -.003, .0096, .0116), oval(.025, .037, -.008, .0062, .0072)]
m.shell('Legs', drum, [mix('Hips', 'Thigh.L', .6), mix('Thigh.L', 'Shin.L', .6), {'Shin.L': 1}, mix('Shin.L', 'Foot.L', .25)], lambda c, n, i: (GREEN if i % 2 else MOSS * 1.1, 1), rough=.0008, mirror=True)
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
finish.build(HERE, 'parrot', m, rig, perch.parrots, style, anchors, dict(height=.232, shoulder=.165, radius=.08, mass=1.0), bare=('Wings', 'Wings2', 'Coverts', 'Plumes', 'Tail'), held=('Lids', 'Wings', 'Wings2', 'Coverts', 'Plumes', 'Tail'))
