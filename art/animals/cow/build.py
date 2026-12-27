"""Cow of an old country breed. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Level bony back, hook bones and hollow flank, broad low belly, thin neck, long pale face with a wide muzzle, short upturned horns, udder, tail with a tassel; red brown coat."""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import four
import horned
from rig import Rig
from shape import Model, color, mix, oval, ring

RED, WARM, SHADE, DEEP, PALE, CREAM = color(112, 67, 48), color(127, 80, 57), color(90, 55, 42), color(68, 44, 36), color(190, 172, 146), color(160, 140, 116)
PINK, TEAT, NOSE, HOOF, EYE, HORN, TIP, INNER = color(176, 132, 114), color(150, 104, 90), color(128, 96, 86), color(54, 46, 41), color(22, 16, 14), color(170, 154, 126), color(74, 63, 54), color(150, 112, 94)

on = horned.Skull(.930, 1.405, 54, 1.04)
J = {'Hips': (None, (0, 1.12, -.45)), 'Spine': ('Hips', (0, 1.12, -.18)), 'Belly': ('Spine', (0, .84, -.05)), 'Chest': ('Spine', (0, 1.10, .14)), 'Neck': ('Chest', (0, 1.10, .53)), 'Neck2': ('Neck', (0, 1.205, .74)),
     'Head': ('Neck2', on(.030, -.090, 0.)), 'Jaw': ('Head', on(.110, -.130, 0.)), 'Tail': ('Hips', (0, 1.265, -.775)), 'Tail2': ('Tail', (0, .930, -.850))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Ear' + s: ('Head', on(.050, -.045, m * .085)),
          'Shoulder' + s: ('Chest', (m * .15, 1.18, .36)), 'Upper' + s: ('Shoulder' + s, (m * .19, .87, .585)), 'Fore' + s: ('Upper' + s, (m * .185, .72, .40)),
          'Cannon' + s: ('Fore' + s, (m * .165, .40, .435)), 'ForeFoot' + s: ('Cannon' + s, (m * .160, .135, .425)),
          'Thigh' + s: ('Hips', (m * .14, 1.06, -.50)), 'Shin' + s: ('Thigh' + s, (m * .20, .78, -.33)), 'Hock' + s: ('Shin' + s, (m * .155, .52, -.665)), 'Foot' + s: ('Hock' + s, (m * .150, .14, -.615))}
FRONT, HIND = (.160, .520), (.150, -.520)

m = Model(43)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)

CROUP = ((0, 0), (.002, .20), (.09, .74), (.27, 1), (.52, .92), (.78, .66), (.96, .32), (1, 0))
BARREL = ((0, 0), (.004, .15), (.09, .56), (.32, .88), (.60, 1), (.84, .84), (.97, .44), (1, 0))
GIRTH = ((0, 0), (.004, .16), (.08, .56), (.30, .92), (.54, 1), (.78, .74), (.95, .34), (1, 0))
NECK = ((0, 0), (.02, .30), (.12, .70), (.32, .96), (.54, 1), (.78, .70), (.94, .30), (1, 0))
trunk = [((-.800, 1.220), (-.765, .930), .075, CROUP), ((-.745, 1.312), (-.735, .800), .180, CROUP), ((-.600, 1.325), (-.600, .720), .235, CROUP), ((-.440, 1.345), (-.440, .660), .255, CROUP), ((-.240, 1.315), (-.240, .575), .290, BARREL), ((-.020, 1.300), (-.020, .525), .325, BARREL), ((.180, 1.312), (.190, .545), .295, BARREL),
         ((.340, 1.345), (.360, .590), .238, GIRTH), ((.460, 1.340), (.520, .620), .200, GIRTH), ((.560, 1.325), (.700, .710), .160, NECK), ((.670, 1.335), (.795, .880), .124, NECK), ((.780, 1.370), (.856, 1.030), .100, NECK), ((.870, 1.395), (.900, 1.130), .086, NECK)]
rows = []
for i, (a, b, w, out) in enumerate(trunk):
    r = ring(a, b, w, out); n = len(r)
    for k in range(n):
        j = min(k, n - k)
        if i == 3 and j == 2: r[k] += [0, .022, 0]; r[k, 0] *= 1.22  # hook bones
        if i == 1 and j == 2: r[k, 0] *= 1.12  # pin bones
        if i == 4 and j in (2, 3): r[k, 0] *= .84  # hollow flank
        if 0 < j < n // 2: r[k] += m.rng.uniform(-.009, .009, 3)
    rows.append(r)


def coat(c, n, i):
    x, y, z = c
    if n[1] < -.62 and z < .34: return CREAM * .92, 1
    if y < .70 and -.36 < z < .20: return CREAM, 1  # pale belly
    if i >= 9 and (n[1] < -.25 or y < .84): return SHADE, 1
    if i == 0: return SHADE * 1.05, 1
    return (WARM if n[1] > .55 else RED if y > .88 else SHADE), 1


m.shell('Body', rows, [{'Hips': 1}, {'Hips': 1}, {'Hips': 1}, {'Hips': 1}, mix('Hips', 'Spine', .5), mix('Spine', 'Chest', .25), mix('Spine', 'Chest', .8), {'Chest': 1}, mix('Chest', 'Neck', .3), {'Neck': .85, 'Neck2': .15}, mix('Neck', 'Neck2', .6), mix('Neck2', 'Head', .25), mix('Neck2', 'Head', .75)], coat, caps=(.014, .006))

SKULL = ((0, 0), (0, .62), (.20, 1), (.52, .92), (.84, .62), (1, .30), (1, 0))
MUZZLE = ((0, 0), (0, .66), (.24, 1), (.66, .94), (1, .56), (1, 0))
skull = [((-.026, -.030), (.030, -.150), .072), ((.030, .022), (.080, -.190), .098), ((.110, .024), (.140, -.186), .108), ((.190, .012), (.205, -.160), .088), ((.290, -.006), (.292, -.126), .070), ((.370, -.010), (.368, -.112), .070), ((.420, -.014), (.414, -.108), .072), ((.456, -.040), (.446, -.096), .050)]


def face(c, n, i):
    if i >= 6 or i == 5 and n[2] > .6: return NOSE, 0
    if on.up(n) > .5 or i >= 3: return PALE * (1 if i < 5 else .94), 1
    return (RED if i < 2 else WARM * .6 + PALE * .4 if n[1] > -.2 else SHADE), 1


m.shell('Head', on.rings(skull, SKULL), {'Head': 1}, face, rough=.002, caps=(0, .006))
JAW = ((0, 0), (0, .9), (.55, 1), (1, .5), (1, 0))
m.shell('Jaw', on.rings([((.140, -.120), (.156, -.206), .066), ((.250, -.108), (.258, -.172), .056), ((.345, -.098), (.346, -.150), .050), ((.410, -.096), (.406, -.138), .046), ((.436, -.096), (.430, -.124), .030)], JAW), {'Jaw': 1}, lambda c, n, i: (SHADE if i < 1 else PALE * .86, 1), rough=.0015)
four.patch(m, 'Head', on, [(.172, -.044), (.152, -.060), (.124, -.056), (.108, -.034), (.126, -.016), (.156, -.022)], (.003, .007), EYE, 0, 'Eyes')
four.patch(m, 'Head', on, [(.440, -.040), (.424, -.050), (.408, -.038), (.422, -.026)], (.002, .003), NOSE * .4, 0, 'Nostrils')
horned.ear(m, on(.046, -.050, .078), (.92, -.12, -.24), .060, .235, .030, RED, INNER)
m.shell('Poll', [ring(on(-.050, .004), on(-.030, -.070), .050), ring(on(-.006, .046), on(.006, -.060), .074), ring(on(.060, .046), on(.070, -.030), .056), ring(on(.120, .034), on(.116, .000), .026)], {'Head': 1}, flat(RED * .95, 1), rough=.004)

line = [(.050, 1.385, .955), (.130, 1.415, .955), (.205, 1.440, .985), (.242, 1.500, 1.025), (.236, 1.570, 1.035)]
horned.horn(m, line, (.036, .034, .030, .022, .011), 8, lambda c, n, i: (TIP if i >= 5 else HORN, 0), front=(0, 1, 0), flat=.95)

# udder between the thighs
SKIN = {'Hips': .75, 'Belly': .25}
m.shell('Udder', [oval(0, .690, -.365, .100, .130, 8), oval(0, .610, -.385, .128, .150, 8), oval(0, .535, -.395, .112, .125, 8), oval(0, .505, -.395, .060, .070, 8)], SKIN, flat(PINK, 1), rough=.004)
for z in (-.335, -.450): m.shell('Teats', [oval(.058, .540, z, .017, .017, 4), oval(.062, .492, z, .015, .015, 4), oval(.064, .455, z, .009, .009, 4)], SKIN, flat(TEAT), mirror=True)

m.shell('Tail', [oval(0, 1.285, -.760, .036, .030, 5), oval(0, 1.180, -.822, .028, .022, 5), oval(0, .930, -.850, .018, .017, 5), oval(0, .700, -.850, .016, .015, 5), oval(0, .600, -.850, .038, .032, 5), oval(0, .500, -.850, .030, .026, 5), np.array([[0, .410, -.848]])],
        [mix('Hips', 'Tail', .5), {'Tail': 1}, mix('Tail', 'Tail2', .5)] + [{'Tail2': 1}] * 4, lambda c, n, i: (DEEP if i >= 3 else RED, 1), rough=.002)


def leg(c, n, i):
    y = c[1]
    if y > .74: return (RED if y > .90 else RED * .55 + SHADE * .45), 1
    if y > .40: return SHADE, 1
    return (SHADE * .5 + DEEP * .5 if y > .22 else CREAM * .9), 1


fore = [(.110, 1.200, .350, .035, .070), (.157, 1.050, .395, .062, .130, 6, 8), (.198, .890, .475, .074, .140, 6, 4), (.190, .750, .435, .066, .106), (.177, .600, .415, .050, .066), (.168, .460, .432, .040, .046), (.165, .400, .440, .045, .050),
        (.163, .340, .432, .033, .036), (.161, .210, .426, .031, .035), (.160, .135, .427, .040, .046), (.160, .050, .465, .030, .033)]
hind = [(.080, 1.200, -.500, .040, .080), (.160, 1.060, -.520, .076, .180, 6, 10), (.198, .905, -.490, .088, .200, 6, 8), (.190, .770, -.470, .072, .155, 6, 6), (.172, .650, -.545, .052, .095, 6, 14), (.158, .575, -.625, .040, .060, 6, 22), (.155, .515, -.660, .044, .056, 6, 10),
        (.153, .430, -.648, .034, .040), (.151, .230, -.622, .032, .037), (.150, .140, -.615, .041, .047), (.150, .050, -.575, .030, .033)]
horned.limbs(m, fore, hind, leg, rough=.004)
four.hooves(m, FRONT, HIND, .052, .128, .092, flat(HOOF))

rig = Rig(J, four.legs(FRONT, HIND))
style = horned.Style(size=1.35, rig=rig, walk=(1.00, 40, 26 / 40, .09), run=(1.70, 20, 8 / 20, .13), calm=.6, drop=(.035, .045), graze=(26, 74, 30, -92), dead=((0, 2, 0), (0, 3, 0), (0, 0, 24)), lift=.22, sag=-.36, sit=-.44, heave=-14, back=-.18, ear=.7, rear=0, hit=.80, bulk=.6, slow=1.25, still=horned.chewing)
anchors = {'Cast.L': ('Head', (.236, 1.570, 1.035)), 'Cast.R': ('Head', (-.236, 1.570, 1.035)), 'Mouth': ('Head', on(.440, -.110, 0.)), 'Back': ('Spine', (0, 1.31, -.12)), 'HeadTop': ('Head', (0, 1.50, .98)), 'Brow': ('Head', on(.090, .040, 0.)), 'Udder': ('Hips', (0, .46, -.392))}
horned.build(HERE, 'cow', m, rig, horned.clips, style, anchors, dict(height=1.57, shoulder=1.35, radius=.45, mass=550), held=('Teats', 'Poll', 'Nostrils', 'Tail'))
