"""Red deer stag. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py"""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import finish
import four
from rig import Rig
from shape import Model, color, mix, oval, ring, tube

RUST, WARM, DARK, LEG, PALE, BELLY = color(146, 88, 54), color(160, 101, 64), color(98, 63, 45), color(86, 58, 45), color(205, 174, 134), color(122, 84, 60)
FACE, NOSE, HOOF, EYE, HORN, TIP, INNER = color(126, 83, 58), color(46, 38, 36), color(48, 41, 39), color(20, 15, 14), color(138, 108, 78), color(214, 196, 162), color(170, 130, 106)

J = {'Hips': (None, (0, 1.04, -.46)), 'Spine': ('Hips', (0, 1.06, -.22)), 'Chest': ('Spine', (0, 1.06, .08)), 'Neck': ('Chest', (0, 1.10, .43)), 'Neck2': ('Neck', (0, 1.42, .60)),
     'Head': ('Neck2', (0, 1.75, .71)), 'Jaw': ('Head', (0, 1.665, .80)), 'Tail': ('Hips', (0, 1.13, -.72))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Ear' + s: ('Head', (m * .062, 1.84, .675)),
          'Shoulder' + s: ('Chest', (m * .11, 1.17, .28)), 'Upper' + s: ('Shoulder' + s, (m * .15, .90, .46)), 'Fore' + s: ('Upper' + s, (m * .145, .745, .305)),
          'Cannon' + s: ('Fore' + s, (m * .13, .43, .335)), 'ForeFoot' + s: ('Cannon' + s, (m * .13, .125, .322)),
          'Thigh' + s: ('Hips', (m * .10, 1.02, -.50)), 'Shin' + s: ('Thigh' + s, (m * .155, .77, -.36)), 'Hock' + s: ('Shin' + s, (m * .125, .50, -.655)), 'Foot' + s: ('Hock' + s, (m * .125, .135, -.605))}
LEGS = four.legs(front=(.13, .405), hind=(.125, -.52))


def coat(c, n, i):
    x, y, z = c
    if z < -.60 and y > .80 and abs(x) < .15: return PALE, 1
    if y < .80 and n[1] < -.5: return BELLY, 1
    if z > .52 and y > .95 or z > .42 and y > 1.30: return DARK, 1
    if n[1] > .8: return WARM * .86, 1  # darker line along the back
    return (WARM if y > 1.0 else RUST), 1


def leg(c, n, i):
    y = c[1]
    return (RUST if y > .70 else RUST * .78 if y > .58 else LEG), 1


def flat(rgb, tint=0):
    return lambda c, n, i: (rgb, tint)


def face(c, n, i):
    z = c[2]
    if i >= 5: return NOSE, 0
    if i == 4: return FACE * (.72 if n[1] > 0 else 1.25), 1
    return (DARK if n[1] > .55 else FACE), 1


m = Model(11)
HAUNCH = ((0, 0), (.06, .5), (.26, .9), (.52, 1), (.78, .8), (.95, .36), (1, 0))
trunk = [((-.745, 1.09), (-.735, .90), .070), ((-.665, 1.180), (-.67, .80), .155), ((-.50, 1.228), (-.50, .765), .200), ((-.28, 1.208), (-.29, .775), .196), ((-.05, 1.192), (-.06, .705), .228),
         ((.15, 1.208), (.14, .645), .236), ((.31, 1.256), (.34, .628), .208), ((.40, 1.285), (.53, .700), .176), ((.445, 1.37), (.650, .90), .140), ((.50, 1.51), (.705, 1.17), .112),
         ((.555, 1.65), (.750, 1.39), .092), ((.61, 1.77), (.785, 1.57), .078), ((.66, 1.82), (.80, 1.67), .062)]
m.shell('Body', [ring(a, b, w, HAUNCH) for a, b, w in trunk],
        [mix('Hips', 'Spine', t) for t in (0, 0, .1, .5)] + [mix('Spine', 'Chest', .35), mix('Spine', 'Chest', .85), {'Chest': 1}, mix('Chest', 'Neck', .3), mix('Chest', 'Neck', .75), {'Neck': .85, 'Neck2': .15}, mix('Neck', 'Neck2', .75), mix('Neck2', 'Head', .3), mix('Neck2', 'Head', .8)],
        coat, rough=.007, caps=(.012, 0))


# rough mane: two coats over the neck whose hems hang in locks
LOCKS = ((0, 0), (.05, .42), (.16, .74), (.32, .95), (.50, 1), (.68, .93), (.84, .70), (.95, .38), (1, 0))


def coats(rows, part, weights, tone):
    out = []
    for back, throat, width, down, fold in rows:  # down: how far locks hang, fold: how far they stand out
        r = ring(back, throat, width, LOCKS); c = r.mean(0); n = len(r)
        for i in range(n):
            up = i % 2; r[i] += (r[i] - c) * fold * (1 if up else -1) + np.array([0, -.95, -.12]) * down * ((1 if up else .1) * m.rng.uniform(.75, 1.2))
        out.append(r)
    m.shell(part, out, weights, lambda c, n, i: (DARK * (tone[i] if n[1] > -.75 else .6), 1), rough=.006, hold=(0,))


coats([((.445, 1.42), (.735, 1.10), .140, 0, .0), ((.425, 1.36), (.755, .985), .160, 0, .05), ((.405, 1.315), (.735, .885), .178, .02, .07), ((.40, 1.30), (.690, .830), .174, .12, .04)], 'Ruff',
      [{'Neck': .9, 'Neck2': .1}, mix('Chest', 'Neck', .75), mix('Chest', 'Neck', .55), mix('Chest', 'Neck', .4)], (.86, .92, .80, .8))
coats([((.592, 1.728), (.798, 1.560), .084, 0, 0), ((.540, 1.63), (.795, 1.37), .110, 0, .03), ((.495, 1.52), (.782, 1.17), .136, 0, .06), ((.462, 1.44), (.765, 1.05), .160, .035, .07), ((.455, 1.42), (.740, 1.01), .158, .11, .04)], 'Mane',
      [mix('Neck2', 'Head', .2), mix('Neck', 'Neck2', .7), {'Neck': .85, 'Neck2': .15}, mix('Chest', 'Neck', .8), mix('Chest', 'Neck', .7)], (1.12, 1.05, 1.0, .92, .9))

skull = [((.625, 1.835), (.715, 1.665), .050), ((.675, 1.888), (.765, 1.655), .080), ((.755, 1.880), (.825, 1.640), .086), ((.845, 1.812), (.875, 1.640), .060), ((.945, 1.742), (.955, 1.632), .042), ((1.02, 1.700), (1.025, 1.605), .044), ((1.062, 1.668), (1.055, 1.608), .032)]
SKULL = ((0, 0), (.02, .52), (.26, 1), (.62, .86), (.96, .5), (1, 0))
m.shell('Head', [ring(a, b, w, SKULL) for a, b, w in skull], {'Head': 1}, face, rough=.002, caps=(0, .006))
JAW = ((0, 0), (.0, .9), (.55, 1), (1, .5), (1, 0))
m.shell('Jaw', [ring(a, b, w, JAW) for a, b, w in (((.775, 1.690), (.79, 1.615), .052), ((.88, 1.650), (.885, 1.592), .042), ((.98, 1.622), (.98, 1.575), .030), ((1.035, 1.612), (1.03, 1.580), .022))],
        {'Jaw': 1}, lambda c, n, i: ((PALE if n[1] < -.4 else FACE) * .62, 1), rough=.001)
m.shell('Eyes', [oval(x, y, z, rx, rz, 4) for x, y, z, rx, rz in ((.074, 1.822, .772, .004, .010), (.080, 1.802, .780, .010, .024), (.076, 1.782, .788, .005, .012))], {'Head': 1}, flat(EYE), mirror=True)
ear = [(.055, 1.838, .672), (.105, 1.865, .650), (.165, 1.888, .628), (.225, 1.893, .612)]
m.shell('Ears', tube(ear, (.018, .036, .034), 4, flat=.38, up=(0, -.5, 1)), [{'Head': .4, 'Ear.L': .6}, {'Ear.L': 1}, {'Ear.L': 1}, {'Ear.L': 1}], lambda c, n, i: ((INNER * .8 if n[2] > .4 else DARK), 1), mirror=True)
m.shell('Tail', [oval(0, y, z, a, b, 5) for y, z, a, b in ((1.145, -.715, .026, .020), (1.09, -.765, .036, .024), (1.00, -.785, .032, .020))] + [np.array([[0, .925, -.782]])], [mix('Hips', 'Tail', .5)] + [{'Tail': 1}] * 3, lambda c, n, i: (DARK if n[2] < 0 else PALE, 1), rough=.003)

fore = [oval(*q) for q in ((.080, 1.175, .29, .03, .05), (.150, 1.04, .325, .070, .130), (.164, .885, .375, .070, .142), (.150, .765, .335, .056, .095), (.138, .63, .322, .042, .056), (.131, .50, .333, .030, .036), (.130, .435, .340, .034, .040),
                          (.130, .37, .332, .024, .027), (.130, .20, .324, .021, .025), (.130, .128, .322, .028, .033), (.130, .070, .350, .022, .027))]
m.shell('Legs', fore, [{'Shoulder.L': 1}, {'Shoulder.L': 1}, mix('Shoulder.L', 'Upper.L', .5), {'Upper.L': .55, 'Fore.L': .45}, {'Fore.L': 1}, {'Fore.L': 1}, mix('Fore.L', 'Cannon.L', .5), {'Cannon.L': 1}, {'Cannon.L': 1}, mix('Cannon.L', 'ForeFoot.L', .5), {'ForeFoot.L': 1}],
        leg, rough=.0025, mirror=True)
hind = [oval(*q) for q in ((.060, 1.165, -.49, .03, .06), (.140, 1.03, -.490, .078, .165), (.162, .885, -.465, .078, .182), (.150, .765, -.455, .058, .140), (.138, .655, -.535, .042, .086, 6, 14), (.128, .565, -.612, .030, .052, 6, 22), (.125, .495, -.655, .032, .044, 6, 10),
                          (.125, .42, -.640, .024, .030), (.125, .21, -.612, .021, .025), (.125, .138, -.605, .028, .033), (.125, .075, -.577, .022, .027))]
m.shell('Legs', hind, [mix('Hips', 'Thigh.L', .5), {'Thigh.L': 1}, {'Thigh.L': 1}, mix('Thigh.L', 'Shin.L', .5), {'Shin.L': 1}, {'Shin.L': 1}, mix('Shin.L', 'Hock.L', .5), {'Hock.L': 1}, {'Hock.L': 1}, mix('Hock.L', 'Foot.L', .5), {'Foot.L': 1}],
        leg, rough=.0025, mirror=True)
four.hooves(m, (.13, .405), (.125, -.52), .028, .090, .078, flat(HOOF))

beam = [(.040, 1.86, .705), (.062, 1.94, .685), (.140, 2.06, .610), (.262, 2.20, .550), (.360, 2.36, .535), (.398, 2.53, .585), (.360, 2.69, .670)]
bone = lambda c, n, i: (TIP if i >= 5 else HORN * (.92 + .11 * i), 0)
tip = lambda c, n, i: ((HORN * 1.05, HORN * 1.35, TIP)[i], 0)
m.shell('Antlers', tube(beam, (.036, .033, .030, .028, .027, .021), 5), {'Head': 1}, bone, rough=.002, mirror=True)
for path, r in (([(.066, 1.930, .690), (.095, 1.940, .800), (.122, 2.000, .905), (.128, 2.120, .965)], .023), ([(.125, 2.035, .625), (.185, 2.055, .735), (.225, 2.120, .825), (.235, 2.225, .870)], .019),
                ([(.290, 2.240, .545), (.375, 2.300, .640), (.425, 2.390, .710), (.430, 2.510, .735)], .021), ([(.372, 2.430, .550), (.445, 2.520, .510), (.490, 2.625, .505), (.490, 2.730, .540)], .020), ([(.385, 2.555, .600), (.320, 2.635, .560), (.285, 2.720, .550), (.280, 2.800, .575)], .018)):
    m.shell('Tines', tube(path, (r, r * .88, r * .62), 4), {'Head': 1}, tip, rough=.001, mirror=True)

anchors = {'Cast.L': ('Head', (.36, 2.69, .67)), 'Cast.R': ('Head', (-.36, 2.69, .67)), 'Mouth': ('Head', (0, 1.605, 1.045)), 'Back': ('Spine', (0, 1.20, -.08)), 'HeadTop': ('Head', (0, 2.80, .62))}
finish.build(HERE, 'stag', m, Rig(J, LEGS), four.clips, four.Style(size=1.25), anchors, dict(height=1.9, shoulder=1.25, radius=.42, mass=180))
