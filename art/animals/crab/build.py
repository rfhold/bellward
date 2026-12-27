"""Crab. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Shell broader than long with a toothed front edge, flat bent legs to both sides, two claws before the face, the right one much larger, eyes on short stalks."""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import claws
import many
from shape import Model, color, ring, tube

RED, DARK, RIM, PALE, CREAM = color(114, 75, 53), color(80, 57, 44), color(142, 106, 76), color(168, 148, 116), color(186, 170, 138)
TIP, EYE = color(56, 44, 39), color(22, 18, 17)

J = {'Hips': (None, (0, .22, 0)), 'Head': ('Hips', (0, .25, .16))}
for s, x in (('.L', 1), ('.R', -1)): J |= {'Arm' + s: ('Hips', (x * .150, .215, .135)), 'Hand' + s: ('Arm' + s, (x * .300, .240, .225)), 'Finger' + s: ('Hand' + s, (x * .275, .235, .375))}
TOES = ((.52, .27), (.62, .09), (.60, -.12), (.47, -.31))
LEGS = claws.legs(J, [((.175, .205, .085), TOES[0], (.50, .315)), ((.190, .205, .025), TOES[1], (.50, .335)), ((.185, .205, -.045), TOES[2], (.50, .325)), ((.150, .205, -.110), TOES[3], (.48, .290))])

m = Model(23)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)
EDGE = ((0, 0), (.03, .36), (.13, .74), (.40, 1), (.62, .84), (.93, .42), (1, 0))


def shell(c, n, i):
    """Darker in the middle and along the grooves, worn at the rim, pale below."""
    if n[1] < -.12: return (PALE if abs(c[0]) > .10 else CREAM * .95), 0
    far = np.hypot(c[0] / .30, (c[2] + .01) / .20)
    if abs(c[0]) < (.22 if .005 < c[2] < .085 else .11 if -.165 < c[2] < .15 else 0): return RED * .38 + DARK * .62, 1
    return (RED * .97 if far < .72 else RIM * .96), 1


m.shell('Shell', [ring((z, a), (z, b), w, EDGE) for z, a, b, w in ((-.205, .262, .185, .115), (-.165, .304, .158, .195), (-.085, .338, .144, .262), (.005, .350, .142, .298), (.085, .342, .148, .300), (.150, .318, .166, .232), (.192, .290, .200, .125))], {'Hips': 1}, shell, rough=.005, caps=(.006, .004))
for x, z, dx, dz, size in ((.292, .062, .9, .35, .050), (.280, .112, .75, .65, .046), (.236, .150, .5, .85, .040), (.180, .174, .25, 1, .034)):
    many.tuft(m, 'Teeth', (x - .016, .252, z), np.array([dx, .10, dz]) * size, (0, 1, 0), size * 1.05, 'Hips', RIM * .95)
m.shell('Eyes', tube([(.052, .262, .165), (.060, .296, .196), (.064, .322, .208), (.066, .345, .212)], (.016, .013, .021, .014), 5, False, (0, 0, 1)), {'Head': 1}, lambda c, n, i: (RIM if i == 0 else EYE, 0), mirror=True, caps=(0, .004))
m.shell('Mouth', [ring((z, a), (z, b), w, ((0, 0), (.1, .8), (.6, 1), (1, 0))) for z, a, b, w in ((.150, .250, .165, .075), (.196, .248, .172, .070), (.214, .236, .186, .050))], {'Head': 1}, lambda c, n, i: (PALE * (.86 if abs(c[0]) < .03 else .72), 0), rough=.002)


def claw(m_, k, up):
    """One arm. k: size of the hand about its joint; up: how high it is for its length."""
    s = '.L' if m_ > 0 else '.R'; H = np.array([.300, .240, .225]); put = lambda pts: [(m_ * x, y, z) for x, y, z in (H + (np.array(pts) - H) * k)]; X = lambda pts: [(m_ * x, y, z) for x, y, z in pts]
    hide = lambda c, n, i: ((DARK, RED, RIM)[min(i, 2)] if n[1] > -.35 else PALE * .85, 1)
    m.shell('Arms', tube(X([(.120, .205, .110), (.165, .218, .145), (.250, .240, .195), (.292, .246, .220)]), [q * (.8 + .2 * k) for q in (.030, .036, .044, .038)], 5, False, (0, 1, 0), .8), {'Arm' + s: 1}, hide, rough=.002, caps=(0, .004))
    def paint(c, n, i):
        if i >= 6: return TIP, 0
        if n[1] < -.35: return CREAM * .88, 0
        return (DARK, RIM, DARK, RED, RED * 1.08, RIM * .92)[i] * (1.06 if n[1] > .5 else 1), 1
    path = put([(.300, .240, .212), (.306, .242, .240), (.300, .238, .268), (.288, .234, .300), (.262, .230, .355), (.238, .222, .395), (.205, .212, .450), (.186, .212, .500)])
    m.shell('Claws', tube(path, [q * k for q in (.030, .044, .036, .064 * up, .076 * up, .046 * up, .027)], 7, True, (0, 1, 0), .74), {'Hand' + s: 1}, paint, rough=.0025 * k)
    path = put([(.272, .250, .362), (.284, .252, .400), (.272, .244, .450), (.236, .232, .490), (.202, .222, .512)])
    m.shell('Fingers', tube(path, [q * k for q in (.026, .034 * up, .029, .019)], 5, True, (0, 1, 0), .8), {'Finger' + s: 1}, lambda c, n, i: ((RED, RIM * .8, TIP, TIP)[i], i < 2), rough=.0015 * k)
    return path[-1]


BIG, SMALL = claw(-1, 1.5, 1.16), claw(1, .92, .88)

thigh = lambda c, n, i: ((DARK, RED, RED * 1.06, DARK)[min(i, 3)] if n[1] > -.45 else PALE * .8, 1)
shank = lambda c, n, i: ((DARK, RIM, RED, RIM * .85, TIP)[min(i, 4)] if n[1] > -.6 or i > 2 else PALE * .8, i < 4)
claws.limbs(m, J, TOES, ((((-.12, .024), (.12, .034), (.60, .042), (.98, .028)), .010), (((-.05, .024), (.10, .031), (.42, .029), (.54, .021), (.72, .020)), .022)), (thigh, shank), (.96, 1.04, 1., .84), n=6, flat=.58)

rig = claws.Rig(J, LEGS); tip = lambda p, s, q=.9: (p[0], p[1], p[2] - .04)
anchors = {'Cast.L': ('Hand.L', tip(SMALL, 1)), 'Cast.R': ('Hand.R', tip(BIG, -1)), 'Claw.L': ('Hand.L', tip(SMALL, 1)), 'Claw.R': ('Hand.R', tip(BIG, -1)), 'Mouth': ('Head', (0, .205, .225)), 'Back': ('Hips', (0, .350, -.02)), 'HeadTop': ('Head', (0, .40, .18))}
style = claws.many.Style(.34, walk=(1.0, 16, .60, .26, (0,) * 4), run=(1.55, 8, .40, .32, (0,) * 4), crawl=(0, .0625, .125, .1875), lift=.70)
claws.build(HERE, 'crab', m, rig, claws.crabs, style, anchors, dict(height=.37, shoulder=.34, radius=.38, mass=9))
