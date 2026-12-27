"""Bull. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
All weight in front: hump over the shoulders, short thick neck with a dewlap, low broad head with curls on the forehead, thick horns to the side and forward; the hindquarters are light. Dark brown to black, brown along the back, pale ring round the muzzle."""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import four
import horned
from rig import Rig
from shape import Model, color, mix, oval, ring

COAT, BACK, SHADE, BLACK, CURL, PALE = color(72, 52, 42), color(96, 68, 51), color(57, 43, 37), color(45, 36, 33), color(54, 40, 34), color(158, 140, 116)
NOSE, HOOF, EYE, HORN, TIP, INNER = color(46, 39, 38), color(42, 37, 35), color(20, 15, 14), color(166, 150, 122), color(62, 53, 47), color(98, 74, 62)

on = horned.Skull(.985, 1.370, 57, 1.12)
J = {'Hips': (None, (0, 1.08, -.45)), 'Spine': ('Hips', (0, 1.08, -.18)), 'Belly': ('Spine', (0, .86, -.05)), 'Chest': ('Spine', (0, 1.10, .14)), 'Neck': ('Chest', (0, 1.13, .55)), 'Neck2': ('Neck', (0, 1.18, .80)),
     'Head': ('Neck2', on(.020, -.100, 0.)), 'Jaw': ('Head', on(.110, -.140, 0.)), 'Tail': ('Hips', (0, 1.190, -.775)), 'Tail2': ('Tail', (0, .880, -.850))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Ear' + s: ('Head', on(.050, -.060, m * .100)),
          'Shoulder' + s: ('Chest', (m * .17, 1.20, .34)), 'Upper' + s: ('Shoulder' + s, (m * .235, .88, .575)), 'Fore' + s: ('Upper' + s, (m * .225, .72, .39)),
          'Cannon' + s: ('Fore' + s, (m * .198, .40, .425)), 'ForeFoot' + s: ('Cannon' + s, (m * .192, .135, .415)),
          'Thigh' + s: ('Hips', (m * .13, 1.03, -.50)), 'Shin' + s: ('Thigh' + s, (m * .185, .77, -.34)), 'Hock' + s: ('Shin' + s, (m * .150, .52, -.665)), 'Foot' + s: ('Hock' + s, (m * .145, .14, -.615))}
FRONT, HIND = (.192, .515), (.145, -.515)

m = Model(44)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)

CROUP = ((0, 0), (.004, .18), (.10, .66), (.30, .98), (.54, .94), (.80, .66), (.96, .32), (1, 0))
BARREL = ((0, 0), (.004, .16), (.09, .58), (.32, .92), (.58, 1), (.82, .80), (.96, .40), (1, 0))
HUMP = ((0, 0), (.008, .18), (.09, .52), (.30, .92), (.54, 1), (.78, .76), (.95, .36), (1, 0))
NECK = ((0, 0), (.012, .30), (.10, .66), (.30, .98), (.50, 1), (.72, .66), (.88, .24), (1, 0))  # ends below in the dewlap
trunk = [((-.800, 1.140), (-.765, .900), .068, CROUP), ((-.745, 1.232), (-.735, .790), .162, CROUP), ((-.600, 1.275), (-.600, .735), .216, CROUP), ((-.420, 1.285), (-.420, .700), .230, CROUP), ((-.200, 1.290), (-.200, .635), .258, BARREL), ((.020, 1.325), (.020, .570), .305, BARREL),
         ((.200, 1.405), (.210, .525), .332, HUMP), ((.360, 1.480), (.380, .505), .326, HUMP), ((.500, 1.505), (.560, .510), .296, HUMP), ((.630, 1.492), (.735, .560), .262, NECK), ((.760, 1.455), (.875, .690), .226, NECK), ((.880, 1.415), (.970, .860), .186, NECK), ((.960, 1.375), (.995, .990), .142, NECK)]
rows = []
for i, (a, b, w, out) in enumerate(trunk):
    r = ring(a, b, w, out); n = len(r)
    for k in range(n):
        j = min(k, n - k)
        if i == 4 and j in (3, 4): r[k, 0] *= .92  # flank drawn in
        if 0 < j < n // 2: r[k] += m.rng.uniform(-.011, .011, 3)
    rows.append(r)


def coat(c, n, i):
    x, y, z = abs(c[0]), c[1], c[2]
    if i >= 9: return (SHADE if n[1] > .35 else BLACK), 1
    if n[1] > .62 and i < 9:  # brown along the back, lost in the black of the neck
        w = (1, 1, 1, .95, .85, .65, .42, .22, .08)[i]; return BACK * w + SHADE * (1 - w), 1
    if y < .78 or n[1] < -.4: return BLACK * 1.06, 1
    return (COAT if i < 6 else SHADE * 1.08), 1


m.shell('Body', rows, [{'Hips': 1}, {'Hips': 1}, {'Hips': 1}, {'Hips': 1}, mix('Hips', 'Spine', .5), mix('Spine', 'Chest', .25), mix('Spine', 'Chest', .8), {'Chest': 1}, mix('Chest', 'Neck', .3), {'Neck': .85, 'Neck2': .15}, mix('Neck', 'Neck2', .6), mix('Neck2', 'Head', .25), mix('Neck2', 'Head', .75)], coat, caps=(.014, .006))

SKULL = ((0, 0), (0, .66), (.20, 1), (.52, .94), (.84, .66), (1, .32), (1, 0))
skull = [((-.026, -.030), (.030, -.170), .092), ((.030, .026), (.080, -.206), .122), ((.110, .030), (.140, -.200), .130), ((.185, .016), (.200, -.174), .104), ((.275, -.004), (.278, -.140), .084), ((.345, -.008), (.345, -.126), .084), ((.392, -.012), (.388, -.120), .086), ((.428, -.040), (.418, -.106), .060)]


def face(c, n, i):
    if i >= 6 or i == 5 and n[2] > .6: return NOSE, 0
    if i == 5: return PALE, 1
    if i == 4: return COAT * .8 + PALE * .2, 1
    return (COAT if on.up(n) > .5 else BLACK * 1.1), 1


m.shell('Head', on.rings(skull, SKULL), {'Head': 1}, face, rough=.002, caps=(0, .006))
JAW = ((0, 0), (0, .9), (.55, 1), (1, .5), (1, 0))
m.shell('Jaw', on.rings([((.140, -.130), (.156, -.224), .078), ((.240, -.120), (.248, -.190), .066), ((.325, -.112), (.326, -.166), .060), ((.385, -.108), (.381, -.152), .054), ((.410, -.108), (.404, -.138), .036)], JAW), {'Jaw': 1}, lambda c, n, i: (BLACK * 1.1 if i < 2 else PALE * .8, 1), rough=.0015)
four.patch(m, 'Head', on, [(.172, -.050), (.152, -.066), (.124, -.062), (.108, -.040), (.126, -.022), (.156, -.028)], (.003, .007), EYE, 0, 'Eyes')
four.patch(m, 'Head', on, [(.414, -.040), (.398, -.052), (.380, -.038), (.396, -.026)], (.002, .003), NOSE * .5, 0, 'Nostrils')
horned.ear(m, on(.050, -.066, .096), (.92, -.14, -.26), .058, .215, .028, SHADE, INNER)
m.shell('Curls', [ring(on(-.070, .008), on(-.040, -.080), .070, SKULL), ring(on(-.014, .066), on(.006, -.070), .108, SKULL), ring(on(.060, .074), on(.070, -.040), .096, SKULL), ring(on(.130, .056), on(.126, .000), .062, SKULL)] + [np.array([on(.176, .030, 0.)])], {'Head': 1}, flat(CURL, 1), rough=.010)

line = [(.070, 1.345, 1.000), (.200, 1.365, .985), (.310, 1.385, 1.030), (.372, 1.440, 1.135), (.362, 1.515, 1.235)]
horned.horn(m, line, (.058, .056, .049, .036, .017), 10, lambda c, n, i: (TIP if i >= 7 else HORN * (.86 if i < 2 else 1), 0), front=(0, 1, 0), flat=.95)

m.shell('Tail', [oval(0, 1.215, -.755, .036, .030, 5), oval(0, 1.110, -.822, .028, .022, 5), oval(0, .880, -.850, .018, .017, 5), oval(0, .680, -.850, .016, .015, 5), oval(0, .585, -.850, .042, .034, 5), oval(0, .480, -.850, .032, .028, 5), np.array([[0, .385, -.848]])],
        [mix('Hips', 'Tail', .5), {'Tail': 1}, mix('Tail', 'Tail2', .5)] + [{'Tail2': 1}] * 4, lambda c, n, i: (BLACK if i >= 3 else COAT, 1), rough=.002)


def leg(c, n, i):
    y = c[1]
    if y > .80: return (COAT if y > .92 and c[2] < 0 else SHADE), 1
    return (SHADE * .5 + BLACK * .5 if y > .42 else BLACK), 1


fore = [(.140, 1.230, .330, .040, .080), (.205, 1.060, .385, .082, .160, 6, 8), (.246, .890, .465, .092, .160, 6, 4), (.232, .750, .425, .082, .122), (.214, .600, .405, .062, .078), (.202, .460, .422, .050, .055), (.198, .400, .430, .054, .058),
        (.196, .340, .422, .041, .043), (.193, .210, .416, .038, .041), (.192, .135, .417, .048, .052), (.192, .050, .457, .035, .038)]
hind = [(.070, 1.160, -.500, .040, .080), (.146, 1.020, -.520, .076, .170, 6, 10), (.184, .885, -.490, .088, .190, 6, 8), (.178, .760, -.475, .074, .150, 6, 6), (.164, .645, -.548, .054, .095, 6, 14), (.153, .575, -.625, .043, .062, 6, 22), (.150, .515, -.660, .047, .058, 6, 10),
        (.148, .430, -.648, .037, .042), (.146, .230, -.622, .034, .039), (.145, .140, -.615, .043, .049), (.145, .050, -.575, .032, .035)]
horned.limbs(m, fore, hind, leg, rough=.004)
four.hooves(m, FRONT, HIND, .058, .134, .094, flat(HOOF))

rig = Rig(J, four.legs(FRONT, HIND))
style = horned.Style(size=1.45, rig=rig, walk=(.94, 40, 26 / 40, .085), run=(1.70, 20, 8 / 20, .13), calm=.6, carry=(12, 5, -9), drop=(.035, .045), graze=(26, 70, 30, -88), dead=((0, -4, 0), (0, -6, 0), (0, 0, 24)), lift=.20, sag=-.265, sit=-.43, heave=-14, back=-.18, ear=.7,
                     rear=17, hit=.80, hook=1, low=(38, 20, 26), bulk=.6, slow=1.25, charge=(3.31, 16, 3 / 16, .15), crash=1.0, still=horned.brooding)
anchors = {'Cast.L': ('Head', (.362, 1.515, 1.235)), 'Cast.R': ('Head', (-.362, 1.515, 1.235)), 'Mouth': ('Head', on(.412, -.120, 0.)), 'Back': ('Spine', (0, 1.31, -.12)), 'HeadTop': ('Head', (0, 1.46, 1.04)), 'Brow': ('Head', on(.090, .070, 0.)), 'Crash': ('ForeFoot.L', (0, 0, .45))}
horned.build(HERE, 'bull', m, rig, lambda s: horned.clips(s) | {'Charge': (horned.charging, s.charge[1] + 1, True, four.pace(s, s.charge) | dict(by='Brow')), 'ChargeStart': (horned.starting, 46, False, {}), 'Stomp': (horned.stomping, 55, False, dict(hits=[s.crash], by='Crash'))},
             style, anchors, dict(height=1.52, shoulder=1.45, radius=.52, mass=850), held=('Curls', 'Nostrils', 'Tail'))
