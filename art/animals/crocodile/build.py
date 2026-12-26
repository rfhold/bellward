"""Crocodile that waits like a log. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Four metres flat on the ground, broad low head with eyes and nostrils on top, teeth along a wavy jaw, rows of keeled plates, double crest on the tail, legs spread to the sides."""
import pathlib
import sys
from math import cos, sin

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import finish
import four
import long
from shape import Model, color, mix, oval, ring, tube

OLIVE, BROWN, GREY, DARK, SAND, PALE = color(101, 97, 70), color(112, 94, 69), color(126, 119, 100), color(62, 58, 46), color(150, 133, 98), color(196, 182, 143)
MOUTH, TEETH, CLAW, RIM, IRIS = color(186, 146, 110), color(212, 200, 168), color(66, 58, 48), color(26, 23, 20), color(150, 126, 58)

J = {'Hips': (None, (0, .22, -.66)), 'Spine': ('Hips', (0, .22, -.32)), 'Chest': ('Spine', (0, .22, .06)), 'Neck': ('Chest', (0, .21, .44)), 'Neck2': ('Neck', (0, .20, .62)), 'Head': ('Neck2', (0, .20, .80)), 'Jaw': ('Head', (0, .150, .835)),
     'Tail': ('Hips', (0, .20, -.88)), 'Tail2': ('Tail', (0, .18, -1.18)), 'Tail3': ('Tail2', (0, .16, -1.48)), 'Tail4': ('Tail3', (0, .14, -1.78)), 'Tail5': ('Tail4', (0, .12, -2.08)), 'Tail6': ('Tail5', (0, .10, -2.36))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Upper' + s: ('Chest', (m * .185, .175, .380)), 'Fore' + s: ('Upper' + s, (m * .355, .150, .245)), 'ForeFoot' + s: ('Fore' + s, (m * .415, .052, .440)),
          'Thigh' + s: ('Hips', (m * .165, .205, -.655)), 'Shin' + s: ('Thigh' + s, (m * .385, .205, -.505)), 'Foot' + s: ('Shin' + s, (m * .455, .058, -.717))}
ENDS, FRONT, HIND = (-2.62, 1.385), (.419, .555), (.5075, -.555)
rig = long.Low(J, long.legs(FRONT, HIND)); skin = long.along(rig, ENDS)

m = Model(41)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)

TRUNK = ((0, 0), (.02, .34), (.13, .72), (.42, 1), (.77, .95), (.965, .71), (1, 0))
TAIL = ((0, 0), (.02, .50), (.22, .84), (.50, 1), (.78, .84), (.96, .42), (1, 0))
body = [(-2.46, .125, .044, .014, TAIL), (-2.28, .165, .040, .022, TAIL), (-2.08, .202, .032, .033, TAIL), (-1.88, .238, .024, .046, TAIL), (-1.68, .268, .018, .063, TAIL), (-1.48, .293, .014, .083, TAIL), (-1.28, .317, .011, .108, TAIL), (-1.08, .340, .009, .138, TAIL), (-.90, .362, .007, .170, TAIL),
        (-.74, .385, .006, .208, TRUNK), (-.56, .405, .005, .245, TRUNK), (-.34, .420, .005, .268, TRUNK), (-.10, .426, .005, .280, TRUNK), (.12, .424, .005, .278, TRUNK), (.32, .408, .007, .255, TRUNK), (.48, .380, .016, .218, TRUNK), (.62, .348, .029, .182, TRUNK), (.74, .318, .041, .160, TRUNK), (.86, .285, .055, .135, TRUNK)]


def hide(c, n, i):
    """Olive and brown in close shades, darker crossbands that run slanting and fade on the trunk, sandy lower sides, pale below. The skin between the plates is dark."""
    z = c[2]; row = lambda k: np.interp(z, [q[0] for q in body], [q[k] for q in body]); t = (c[1] - row(2)) / (row(1) - row(2))  # share of the height
    if n[1] < -.40: return PALE * (.92 if int((z + 9) / .22) % 2 else .84), 1
    if z < -.80:
        if (z / .40 + (.0 if .34 < t < .70 else .13)) % 1 < .40: return DARK * (1.25 if t < .88 else 1.05), 1
        return (OLIVE * .66 if t > .88 else OLIVE * .88 if t > .62 else BROWN * .88 if t > .34 else SAND * .80), 1
    if t > .88: return OLIVE * .60, 1
    base = OLIVE * .76 if t > .62 else (OLIVE + BROWN) * .43 if t > .36 else SAND * .72 if t > .16 else PALE * .85
    return (base * .62 + DARK * .18 if t > .30 and (z / .46 + .55 * t) % 1 < .30 else base), 1


m.shell('Body', [np.array([[0, .078, -2.62]])] + [ring((z, a), (z, b), w, out) for z, a, b, w, out in body], [skin(-2.62)] + [skin(q[0]) for q in body], hide, rough=.003, caps=(0, 0))
top = long.roof(m, 'Body')

# keeled plates in rows over the back, a shield on the neck, a crest of two rows on the tail that runs into one
plate = lambda c, n, i: ((OLIVE * .82 + GREY * .16) * (.80 if n[2] < -.6 else 1.08 if n[0] * c[0] < 0 else .94) * (.88 if int((c[2] + 9) / .189) % 3 == 0 else 1.), 1)
for i, z in enumerate(np.arange(-.72, .36, .0945)):
    w = 1 - .24 * abs((z + .1) / .7) ** 2
    for x, wide, high in ((.049 * w, .092 * w, .015), (.145 * w, .092 * w, .018)): long.scute(m, 'Plates', top, x, z, wide, .0925, high * m.rng.uniform(.8, 1.25), skin, plate)
for x, z, wide, deep in ((.048, .565, .088, .100), (.046, .462, .088, .100), (.136, .505, .080, .110), (.040, .690, .068, .070)): long.scute(m, 'Plates', top, x, z, wide, deep, .026 if deep > .08 else .016, skin, plate)
for i, z in enumerate(np.arange(-.814, -1.30, -.0945)): long.scute(m, 'Plates', top, .034 - .0022 * i, z, .058 - .004 * i, .0925, .014, skin, plate)
crest = lambda c, n, i: ((DARK * 1.25 if (c[2] / .40) % 1 < .42 else GREY * .82), 1)
for i, z in enumerate(np.linspace(-.84, -1.74, 10)): long.fin(m, 'Crest', top, float(np.interp(z, [-1.74, -.84], [.022, .078])), z, .090, .030 + .003 * i, .030, .010, skin, crest)
for i, z in enumerate(np.linspace(-1.85, -2.53, 8)): long.fin(m, 'Crest', top, 0., z, .088, .062 - .0045 * i, .024 - .0015 * i, 0., skin, crest)

SKULL = ((0, 0), (0, .60), (.22, .90), (.70, 1), (1, .93), (1, 0))
skull = [(.780, .284, .150, .118), (.835, .290, .142, .160), (.930, .283, .134, .152), (1.010, .246, .130, .114), (1.100, .210, .126, .090), (1.200, .190, .116, .083), (1.290, .176, .128, .058), (1.340, .180, .120, .066), (1.385, .156, .124, .040)]


def face(c, n, i):
    if n[1] < -.8: return MOUTH, 0
    if n[1] > .55: return (OLIVE * .86 if i < 3 else (OLIVE + BROWN) * .43 if i < 6 else GREY * .66), 1
    return (DARK * 1.4 if i in (1, 4) and c[1] > .15 else (OLIVE + BROWN) * .47 if c[1] > .165 else SAND * .92), 1


m.shell('Head', [ring((z, a), (z, b), w, SKULL) for z, a, b, w in skull], {'Head': 1}, face, rough=.0015)
JAW = ((0, 0), (0, .93), (.45, 1), (.92, .62), (1, 0))
jaw = [(.815, .145, .064, .116), (.900, .137, .050, .138), (1.000, .130, .043, .107), (1.100, .125, .044, .079), (1.200, .115, .048, .069), (1.285, .126, .053, .060), (1.340, .119, .058, .050), (1.372, .121, .072, .030)]
m.shell('Jaw', [ring((z, a), (z, b), w, JAW) for z, a, b, w in jaw], {'Jaw': 1}, lambda c, n, i: ((MOUTH * 1.05, 0) if n[1] > .8 else (PALE * 1.15 if n[1] < -.3 else SAND * (1.05 if i % 2 else .9), 1)), rough=.001)


def tooth(z, x, y, long_, r, bone):
    """long_ < 0 hangs down."""
    v = [np.array([x + r * .9 * sin(a), y - np.sign(long_) * .006, z + r * cos(a)]) for a in (0, 2.094, 4.189)] + [np.array([x + .002, y + long_, z - .003])]
    for k in (1, -1): m.add('Teeth', [q * [k, 1, 1] for q in v], [(0, 1, 2), (0, 1, 3), (1, 2, 3), (2, 0, 3)], [{bone: 1}] * 4, [(0, i) for i in range(4)], flat(TEETH))


edge = lambda rows, z, k: float(np.interp(z, [q[0] for q in rows], [q[k] for q in rows]))
for z, size, r in ((1.366, .020, .0075), (1.338, .028, .0085), (1.247, .026, .0085), (1.205, .036, .0100), (1.158, .026, .0085), (1.110, .024, .0085), (1.062, .026, .0085), (1.012, .022, .0080), (.964, .019, .0075)): tooth(z, edge(skull, z, 3) * .95, edge(skull, z, 2), -size, r, 'Head')
for z, x, size, r in ((1.290, .0675, .046, .0090), (1.336, .036, .020, .0075), (1.228, .056, .020, .0075), (1.150, .062, .020, .0075), (1.070, .072, .020, .0075)): tooth(z, x, edge(jaw, z, 1), size, r, 'Jaw')

on = lambda s, h, x: (x, h, s)
m.shell('Humps', [oval(.080, .262, .945, .044, .064, 6), oval(.077, .303, .938, .027, .042, 6)], {'Head': 1}, lambda c, n, i: (OLIVE * (1.05 if n[1] > .6 else .80), 1), mirror=True, caps=(0, .004))
m.shell('Humps', [oval(0, .166, 1.343, .044, .036, 6), oval(0, .197, 1.338, .030, .026, 6)], {'Head': 1}, lambda c, n, i: (GREY * (.85 if n[1] > .6 else .70), 1), caps=(0, .002))
four.patch(m, 'Humps', on, [(.972, .281), (.960, .293), (.934, .294), (.918, .283), (.930, .274), (.958, .273)], (.0015, .003), RIM, 0, 'Lids')
four.patch(m, 'Lids', on, [(.960, .2815), (.945, .2895), (.931, .283), (.944, .2765)], (.0010, .0042), IRIS, 0, 'Eyes')
m.shell('Nostrils', [[(.017 + a * .0065, y, 1.344 + b * .009) for a, b in ((-1, 0), (0, 1), (1, 0), (0, -1))] for y in (.192, .2005)], {'Head': 1}, flat(RIM), mirror=True)


def leg(c, n, i):
    if n[1] < -.45: return SAND * .40 + OLIVE * .34, 1
    return (OLIVE * .92 if n[1] > .5 else DARK * 1.2 if i == 2 else (OLIVE + BROWN) * .46), 1


for path, radii, bones in (([(.130, .190, .385), (.270, .172, .315), (.355, .150, .245), (.385, .103, .335), (.413, .060, .430), (.418, .024, .462)], (.050, .076, .058, .048, .034, .036), ('Chest', 'Upper.L', 'Fore.L', 'ForeFoot.L')),
                           ([(.110, .215, -.640), (.270, .208, -.585), (.385, .200, -.505), (.420, .135, -.605), (.453, .068, -.705), (.472, .026, -.672)], (.060, .094, .066, .055, .037, .038), ('Hips', 'Thigh.L', 'Shin.L', 'Foot.L'))):
    a, b, c, d = bones; m.shell('Legs', tube(path, radii, 6, tip=False, up=(0, 1, 0)), [mix(a, b, .4), {b: 1}, mix(b, c, .5), {c: 1}, mix(c, d, .5), {d: 1}], leg, rough=.002, mirror=True)
foot = lambda c, n, i: ((OLIVE * .80 if n[1] > .3 else BROWN * .30 + GREY * .30), 1)
long.splay(m, (.415, .440), 30, [(-58, .092), (-28, .118), (0, .128), (28, .118), (57, .092)], .046, .050, .62, 'ForeFoot.L', foot, 3, CLAW)
long.splay(m, (.455, -.717), 28, [(-34, .138), (-10, .170), (14, .170), (41, .138)], .050, .054, .78, 'Foot.L', foot, 3, CLAW)

style = long.Style(1.0, rig, ENDS)
anchors = {'Cast.L': ('Head', (.085, .135, 1.25)), 'Cast.R': ('Head', (-.085, .135, 1.25)), 'Mouth': ('Head', (0, .118, 1.33)), 'Back': ('Spine', (0, .45, -.10)), 'HeadTop': ('Head', (0, .56, .93)), 'TailTip': ('Tail6', (0, .078, -2.60))}
finish.build(HERE, 'crocodile', m, rig, long.crocodiles, style, anchors, dict(height=.50, shoulder=.45, radius=.55, mass=350), held=('Humps', 'Teeth', 'Lids', 'Nostrils'), bare=('Plates', 'Crest', 'Teeth'))
