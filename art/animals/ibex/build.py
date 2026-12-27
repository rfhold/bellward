"""Alpine ibex, an old male and a mount. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Huge knobbed horns in one long curve over the back, short broad head with a beard, thick neck, deep chest on short strong legs, grey brown coat over dark legs."""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import four
import horned
from rig import Rig
from shape import Model, color, mix, oval, ring

COAT, WARM, SHADE, DARK, LEG, PALE = color(126, 101, 77), color(143, 117, 89), color(98, 78, 62), color(68, 53, 45), color(58, 46, 41), color(178, 158, 128)
NOSE, HOOF, EYE, HORN, GROOVE, TIP, INNER = color(48, 40, 38), color(44, 38, 36), color(22, 16, 14), color(124, 106, 82), color(86, 72, 57), color(70, 59, 49), color(150, 122, 98)

on = horned.Skull(.530, 1.170, 42, 1.16)
J = {'Hips': (None, (0, .72, -.315)), 'Spine': ('Hips', (0, .735, -.125)), 'Chest': ('Spine', (0, .735, .085)), 'Neck': ('Chest', (0, .755, .315)), 'Neck2': ('Neck', (0, .915, .425)),
     'Head': ('Neck2', on(.020, -.055, 0.)), 'Jaw': ('Head', on(.075, -.075, 0.)), 'Tail': ('Hips', (0, .835, -.500))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Ear' + s: ('Head', on(.020, -.012, m * .048)),
          'Shoulder' + s: ('Chest', (m * .09, .790, .235)), 'Upper' + s: ('Shoulder' + s, (m * .122, .610, .375)), 'Fore' + s: ('Upper' + s, (m * .118, .490, .255)),
          'Cannon' + s: ('Fore' + s, (m * .108, .285, .282)), 'ForeFoot' + s: ('Cannon' + s, (m * .106, .092, .274)),
          'Thigh' + s: ('Hips', (m * .085, .700, -.345)), 'Shin' + s: ('Thigh' + s, (m * .130, .520, -.235)), 'Hock' + s: ('Shin' + s, (m * .106, .330, -.445)), 'Foot' + s: ('Hock' + s, (m * .106, .096, -.408))}
FRONT, HIND = (.106, .338), (.106, -.342)

m = Model(41)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)

CROUP = ((0, 0), (.006, .17), (.10, .62), (.32, .94), (.56, 1), (.80, .76), (.96, .34), (1, 0))
BARREL = ((0, 0), (.006, .15), (.09, .60), (.32, .92), (.56, 1), (.79, .82), (.95, .42), (1, 0))
GIRTH = ((0, 0), (.006, .16), (.09, .56), (.32, .92), (.54, 1), (.76, .72), (.94, .34), (1, 0))
NECK = ((0, 0), (.03, .40), (.14, .72), (.34, .95), (.56, 1), (.78, .84), (.94, .48), (1, 0))
trunk = [((-.512, .790), (-.495, .640), .052, CROUP), ((-.462, .866), (-.462, .550), .124, CROUP), ((-.350, .905), (-.350, .505), .158, CROUP), ((-.215, .898), (-.215, .478), .163, CROUP), ((-.050, .884), (-.050, .432), .184, BARREL), ((.090, .893), (.100, .408), .188, BARREL),
         ((.200, .922), (.240, .412), .172, GIRTH), ((.280, .950), (.380, .470), .156, GIRTH), ((.325, 1.000), (.488, .600), .136, NECK), ((.380, 1.075), (.540, .775), .116, NECK), ((.440, 1.140), (.572, .910), .096, NECK), ((.495, 1.172), (.590, 1.005), .076, NECK)]
rows = []
for i, (a, b, w, out) in enumerate(trunk):
    r = ring(a, (b[0], b[1] - .012), w * 1.07, out); n = len(r)
    for k in range(n):
        j = min(k, n - k)
        if i == 3 and j in (3, 4, 5): r[k, 0] *= .93  # hollow flank
        if i == 7 and j in (2, 3, 4): r[k, 2] += .015
        if 0 < j < n // 2: r[k] += m.rng.uniform(-.006, .006, 3)
    rows.append(r)


def coat(c, n, i):
    x, y, z = abs(c[0]), c[1], c[2]
    if x < .024 and n[1] > .6 and i < 7: return DARK * .6 + SHADE * .45, 1  # line along the back
    if i == 0: return PALE * .9, 1
    if n[1] < -.55 and z < .30: return PALE * .80, 1
    if y < .545 and z < .36: return DARK * 1.1, 1  # dark band above the pale belly
    if i >= 7 and n[2] > .55: return SHADE * .92, 1
    if i >= 7: return (COAT if n[1] > -.1 else SHADE), 1
    return (WARM if n[1] > .42 else COAT if y > .66 else SHADE), 1


m.shell('Body', rows, [{'Hips': 1}, {'Hips': 1}, {'Hips': 1}, mix('Hips', 'Spine', .25), mix('Spine', 'Chest', .25), mix('Spine', 'Chest', .8), {'Chest': 1}, mix('Chest', 'Neck', .35), {'Neck': .85, 'Neck2': .15}, mix('Neck', 'Neck2', .6), mix('Neck2', 'Head', .25), mix('Neck2', 'Head', .75)], coat, caps=(.010, .004))

SKULL = ((0, 0), (0, .55), (.22, 1), (.55, .92), (.86, .62), (1, .28), (1, 0))
skull = [((-.022, -.030), (.028, -.118), .042), ((.022, .010), (.062, -.142), .064), ((.070, .022), (.098, -.140), .071), ((.125, .012), (.145, -.112), .058), ((.185, -.006), (.190, -.080), .042), ((.240, -.014), (.240, -.064), .036), ((.280, -.020), (.277, -.062), .034), ((.303, -.038), (.296, -.060), .021)]


def face(c, n, i):
    if i == 6 or i == 5 and n[2] > .55: return NOSE, 0
    if on.up(n) < -.6: return SHADE, 1
    if i == 5: return SHADE * .9, 1
    return (SHADE if on.up(n) > .62 else COAT if i < 4 else COAT * 1.08), 1


m.shell('Head', on.rings(skull, SKULL), {'Head': 1}, face, rough=.0015, caps=(0, .004))
JAW = ((0, 0), (0, .9), (.55, 1), (1, .5), (1, 0))
m.shell('Jaw', on.rings([((.100, -.075), (.108, -.140), .042), ((.165, -.062), (.172, -.112), .036), ((.225, -.052), (.227, -.092), .029), ((.268, -.050), (.266, -.084), .026), ((.290, -.052), (.285, -.074), .017)], JAW), {'Jaw': 1}, flat(SHADE * 1.1, 1), rough=.001)
beard = [((.135, -.098), (.215, -.080), .020), ((.146, -.142), (.228, -.120), .028), ((.170, -.200), (.236, -.176), .022)]
m.shell('Beard', [[on(*a, w * .5), on((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, w), on(*b, w * .5), on(*b, -w * .5), on((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, -w), on(*a, -w * .5)] for a, b, w in beard] + [[on(.232, -.258, 0)]], {'Jaw': 1}, flat(DARK * .9, 1), rough=.002)
four.patch(m, 'Head', on, [(.122, -.034), (.108, -.045), (.088, -.042), (.076, -.026), (.090, -.013), (.110, -.018)], (.002, .005), EYE, 0, 'Eyes')
four.patch(m, 'Head', on, [(.284, -.036), (.272, -.042), (.262, -.034), (.272, -.026)], (.002, .002), NOSE * .5, 0, 'Nostrils')
horned.ear(m, on(.012, -.018, .044), (.86, .16, -.30), .030, .135, .014, SHADE, INNER)

m.shell('Crest', [ring(on(-.040, .000), on(-.030, -.050), .030), ring(on(-.004, .034), on(.004, -.040), .046), ring(on(.044, .046), on(.050, -.020), .038), ring(on(.080, .032), on(.078, .000), .018)], {'Head': 1}, flat(SHADE * .8, 1), rough=.003)

# base above the eyes, up, back and down again; the broad front carries the knobs
line = [(.040, 1.115, .545), (.050, 1.265, .565), (.074, 1.420, .520), (.110, 1.540, .420), (.152, 1.602, .285), (.190, 1.590, .140), (.220, 1.505, .020), (.232, 1.430, -.040)]
horned.horn(m, line, (.053, .052, .050, .046, .040, .030, .015), 19, lambda c, n, i: ((TIP if i >= 16 else HORN * (1.06 - .012 * i) if i % 2 == 0 else GROOVE), 0), flat=.74, knobs=.42, smooth_tip=.18)

m.shell('Tail', [oval(0, y, z, a, b, 5) for y, z, a, b in ((.850, -.492, .030, .024), (.800, -.545, .036, .024), (.735, -.560, .028, .018))] + [np.array([[0, .680, -.556]])], [mix('Hips', 'Tail', .5)] + [{'Tail': 1}] * 3, lambda c, n, i: (DARK if n[2] < 0 else PALE, 1), rough=.003)


def leg(c, n, i):
    y = c[1]
    if y > .56: return (COAT if y > .66 else SHADE * 1.05), 1
    if n[2] < -.75 and y < .30: return PALE * .7, 1  # pale line down the rear of the cannon
    return (LEG * 1.12 if y > .40 else LEG), 1


fore = [(.070, .800, .228, .025, .045), (.112, .715, .262, .046, .092, 6, 8), (.132, .610, .305, .054, .096, 6, 4), (.124, .515, .280, .046, .074), (.113, .415, .268, .035, .046), (.108, .325, .280, .026, .031), (.107, .285, .286, .030, .034),
        (.106, .240, .279, .022, .025), (.106, .145, .275, .021, .024), (.106, .092, .275, .027, .031), (.106, .034, .302, .019, .021)]
hind = [(.050, .800, -.345, .025, .048), (.100, .710, -.355, .050, .118, 6, 10), (.128, .605, -.335, .062, .136, 6, 8), (.124, .515, -.325, .050, .104, 6, 6), (.114, .435, -.372, .037, .064, 6, 14), (.108, .372, -.422, .027, .039, 6, 22), (.106, .326, -.445, .029, .036, 6, 10),
        (.106, .275, -.436, .022, .026), (.106, .150, -.414, .021, .024), (.106, .096, -.408, .027, .031), (.106, .034, -.380, .019, .021)]
thick = lambda rows: [(x, y, z, a * 1.13, b * 1.10, *more) for x, y, z, a, b, *more in rows]
horned.limbs(m, thick(fore), thick(hind), leg)
four.hooves(m, FRONT, HIND, .031, .086, .066, flat(HOOF))

rig = Rig(J, four.legs(FRONT, HIND))
style = horned.Style(size=.90, rig=rig, walk=(1.04, 28, 17 / 28, .10), run=(2.45, 14, 4 / 14, .20), calm=.8, drop=(.045, .055), graze=(20, 70, 42, -72), dead=((0, 2, 0), (0, 3, 0), (0, 0, 24)), lift=.28, ear=.8, rear=32, hit=.56, rise=1.5)
anchors = {'Cast.L': ('Head', (.228, 1.445, -.030)), 'Cast.R': ('Head', (-.228, 1.445, -.030)), 'Mouth': ('Head', on(.290, -.062, 0.)), 'Back': ('Spine', (0, .890, -.10)), 'Seat': ('Spine', (0, .890, .03)), 'HeadTop': ('Head', (0, 1.64, .40)),
           'Brow': ('Head', (0, 1.270, .620))}
horned.build(HERE, 'ibex', m, rig, lambda s: horned.clips(s) | {'Bound': horned.bound(s)}, style, anchors, dict(height=1.45, shoulder=.90, radius=.32, mass=90), held=('Beard', 'Crest', 'Nostrils', 'Tail'))
