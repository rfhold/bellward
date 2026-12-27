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
from rig import Rig
from shape import color, mix, oval, ring as ring_, tube

BLUE, SLATE, PALE, WING, BAR, RUMP_ = color(134, 142, 156), color(98, 106, 122), color(160, 166, 176), color(170, 174, 180), color(50, 48, 54), color(210, 208, 202)
GREEN, PLUM, BILL, CERE, LEG, CLAW, EYE, RIM, MOUTH = color(92, 112, 104), color(120, 102, 118), color(70, 66, 70), color(196, 188, 178), color(158, 88, 78), color(70, 56, 54), color(30, 20, 18), color(150, 96, 62), color(140, 84, 80)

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

trunk = [((-.100, .0935), (-.090, .0830), .012), ((-.072, .1130), (-.060, .0760), .023), ((-.044, .1330), (-.030, .0660), .034), ((-.010, .1510), (.006, .0600), .041), ((.018, .1630), (.044, .0700), .0465), ((.034, .1730), (.069, .0980), .0410), ((.038, .1850), (.067, .1300), .0275), ((.040, .1960), (.063, .1540), .0205)]
base = [mix('Hips', 'Tail', .85), mix('Hips', 'Tail', .3), {'Hips': 1}, mix('Hips', 'Chest', .4), {'Chest': 1}, mix('Chest', 'Neck', .5), mix('Neck', 'Neck2', .5), mix('Neck2', 'Head', .35)]


def coat(c, n, i):
    if i >= 5: return (SLATE if n[1] > .5 or i > 6 else GREEN if (c[1] + .3 * c[2]) > .160 else PLUM), 1
    if i == 4: return (PLUM * .95 if n[2] > .2 and c[1] > .125 else SLATE * 1.12 if n[1] > .4 else BLUE * .92), 1
    if i <= 1 and n[1] > .3: return RUMP_, 1
    return (PALE * .82 if n[1] < -.35 else BLUE if n[1] < .45 else PALE * .95), 1


m.shell('Body', [ring(*r, EGG) for r in trunk], base, coat, rough=.0012, caps=(.003, 0))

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
m.shell('Wings', [wing.rest([(o * q, a * q, .0010), (o * q, (a + (b - a) * .34) * q, h * q), (o * q, b * q, .0016), (o * q, (a + b) / 2 * q, .0005)], ARM) for o, a, b, h in cover], ARM, lambda c, n, i: ((PALE * .85 if c[0] * n[0] < 0 else (WING, PALE, WING * 1.06)[int(m.rng.integers(3))]), 1), mirror=True)
m.shell('Wings2', [wing.rest([(o * q, a * q, -.0006), ((o + .006) * q, (a + b) / 2 * q, .0026), (o * q, b * q, -.0006)], w) for o, a, b, w in ((.138, -.046, .030, HAND), (.190, -.046, .036, mix('Wing2.L', 'Wing3.L', .5)))] + [wing.rest([(.262 * q, -.030 * q, -.0006)], TIP)], [HAND, mix('Wing2.L', 'Wing3.L', .5), TIP], lambda c, n, i: (WING * .96, 1), mirror=True)
fold = lambda w: mix('Wing.L', 'Wing2.L', w)
bar = lambda part, rows, w: m.shell(part, [wing.rest([(o * q, a * q, u), (o * q, (a + b) / 2 * q, u + .0010), (o * q, b * q, u)], v) for (o, a, b, u), v in zip(rows, w if isinstance(w, list) else [w] * 3)], w, lambda c, n, i: (BAR * (1.1 if i % 2 else 1), 1), mirror=True)
bar('Bars', [(-.010, .040, .066, .0034), (.040, .044, .076, .0040), (.100, .038, .066, .0034)], ARM)
bar('Bars', [(.006, .102, .130, .0018), (.054, .106, .140, .0022), (.108, .100, .132, .0018)], [fold(.03), fold(.14), fold(.27)])
plumes = [((.000, .030), (-.012, .158), .050, ARM), ((.034, .026), (.026, .164), .050, fold(.12)), ((.068, .020), (.066, .164), .050, fold(.26)), ((.100, .012), (.106, .160), .050, fold(.42)), ((.122, .002), (.146, .156), .048, HAND), ((.132, -.008), (.190, .152), .046, HAND)]
plumes += [((.140 + .004 * k, -.016 - .002 * k), tip, .040, mix('Wing2.L', 'Wing3.L', w)) for k, (tip, w) in enumerate((((.246, .152), .10), ((.304, .144), .30), ((.364, .130), .50), ((.426, .108), .68), ((.486, .078), .83), ((.540, .036), .95), ((.574, -.016), 1.)))]
for k, (root, tip, wide, w) in enumerate(plumes):
    inner = k < 5; tone = (WING, PALE)[k % 2] if inner else (BLUE, SLATE * 1.15)[k % 2]
    bird.quill(m, 'Plumes', wing.rest, np.array(root) * q, np.array(tip) * q, wide * q, -.0008 * k, w, lambda c, n, i, tone=tone, inner=inner, k=k: (SLATE * .72 if i == 1 and not inner else tone, 1), thick=.0007, at=.70 if inner else .62)

slope = np.radians(RUMP); back, up = np.array([0, -np.sin(slope), -np.cos(slope)]), np.array([0, np.cos(slope), -np.sin(slope)]); O = np.array([0, .096, -.071])
for k, (long, a) in enumerate(((.134, 0), (.131, 4.6), (.125, 9.6))):
    for side in (1, -1) if k else (1,):
        d = np.array([np.sin(np.radians(a)) * side, np.cos(np.radians(a))]); place = lambda q, w: np.array([O + x * np.array([1, 0, 0]) + y * back + z * up for x, y, z in q]); w = mix('Tail', 'Fan.L' if side > 0 else 'Fan.R', k / 2)
        bird.quill(m, 'Tail', place, d * .002 + [.0034 * k * side, 0], d * long + [.0034 * k * side, 0], .030, -.0010 * (2 * k - (side > 0)) if k else 0, w, lambda c, n, i, k=k: (BAR * 1.15 if i else (BLUE, PALE * .92)[k % 2], 1), thick=.0007, at=.74, narrow=.55, mirror=False)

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
finish.build(HERE, 'pigeon', m, rig, perch.pigeons, style, anchors, dict(height=.205, shoulder=.15, radius=.07, mass=.35), bare=('Wings', 'Wings2', 'Bars', 'Plumes', 'Tail'), held=('Lids', 'Wings', 'Wings2', 'Bars', 'Plumes', 'Tail'))
