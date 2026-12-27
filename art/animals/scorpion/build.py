"""Scorpion. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Flat body in overlapping plates, low legs that spread from the front half, long pincers held wide, a thick jointed tail in a high arc over the back."""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np
from math import cos, radians, sin

import claws
from shape import Model, color, ring, tube

SAND, STRAW, AMBER, RUST, DARK, PALE = color(150, 127, 91), color(163, 142, 104), color(121, 91, 58), color(92, 66, 44), color(54, 42, 33), color(172, 156, 122)
EYE = color(20, 16, 15)

J = {'Hips': (None, (0, .26, .10)), 'Abdomen': ('Hips', (0, .26, -.07))}
STEEP, LONG = claws.Scorpion(.36).tail, (.20, .20, .20, .22, .25, .28); at = np.array([0, .275, -.52]); back = 'Abdomen'; LINE = [at]
for k, a, l in zip(claws.TAIL, STEEP, LONG): J[k] = (back, tuple(at)); back = k; at = at + np.array([0, sin(radians(a)), cos(radians(a))]) * l; LINE.append(at)
for s, x in (('.L', 1), ('.R', -1)): J |= {'Arm' + s: ('Hips', (x * .105, .245, .255)), 'Hand' + s: ('Arm' + s, (x * .335, .300, .400)), 'Finger' + s: ('Hand' + s, (x * .372, .262, .700))}
TOES = ((.46, .47), (.66, .20), (.70, -.16), (.60, -.56))
LEGS = claws.legs(J, [((.115, .215, .195), TOES[0], (.50, .400)), ((.130, .215, .115), TOES[1], (.47, .425)), ((.130, .215, .030), TOES[2], (.47, .430)), ((.115, .215, -.050), TOES[3], (.46, .440))])

m = Model(11)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)
SHIELD = ((0, 0), (.03, .46), (.17, .86), (.44, 1), (.78, .74), (1, 0))


def plates(c, n, i):
    if n[1] < -.3: return PALE * .8, 1
    if i % 2: return DARK, 0          # the step under the next plate
    if abs(n[1]) < .45: return SAND * .92, 1
    return ((AMBER * .92 if abs(c[0]) < .085 else (AMBER + SAND) * .48) * (1.08, .90)[i // 2 % 2]), 1


rows = []; ZS = (-.045, -.115, -.190, -.270, -.350, -.430, -.505); WIDE = (.178, .200, .210, .204, .182, .146); HIGH = (.368, .380, .384, .376, .360, .340)
for k in range(6):
    a, b = ZS[k], ZS[k + 1]; w, y = WIDE[k], HIGH[k]
    rows += [ring((a, y - .022), (a, .150 + .004 * k), w * .90, SHIELD), ring((b + .004, y + .002), (b + .004, .140 + .006 * k), w, SHIELD)]
rows += [ring((ZS[-1] - .004, .318), (ZS[-1] - .004, .190), .112, SHIELD), ring((-.555, .312), (-.555, .222), .070, SHIELD)]
m.shell('Abdomen', rows, [{'Abdomen': 1}] * len(rows), plates, rough=.0025, caps=(0, .004))


def shield(c, n, i):
    if n[1] < -.3: return PALE * .72, 1
    if n[2] > .6: return RUST, 1
    return (AMBER * (.80 if c[2] > .16 else .90) if n[1] > .55 else SAND * .85), 1


m.shell('Shield', [ring((z, y), (z, b), w, SHIELD) for z, y, b, w in ((-.075, .352, .165, .150), (-.050, .372, .155, .186), (.050, .378, .150, .192), (.150, .368, .152, .176), (.240, .342, .168, .146), (.300, .306, .190, .108))], {'Hips': 1}, shield, rough=.003, caps=(0, -.012))
m.shell('Eyes', tube([(.022, .366, .155), (.030, .388, .165)], (.015, .010), 5, False, (0, 0, 1)), {'Hips': 1}, flat(EYE), mirror=True)
m.shell('Eyes', tube([(.098, .290, .285), (.108, .296, .306)], (.011, .008), 4, False, (0, 1, 0)), {'Hips': 1}, flat(EYE), mirror=True)
m.shell('Jaws', tube([(.040, .262, .270), (.046, .262, .330), (.044, .250, .368), (.022, .232, .402)], (.036, .042, .030), 5, up=(0, 1, 0)), {'Hips': 1}, lambda c, n, i: ((AMBER, STRAW, DARK)[min(i, 2)], i < 2), rough=.002, mirror=True)

# tail: each joint swells to the rear and steps in, with two keels along the top
THICK = (.062, .062, .062, .063, .062)
KEEL = ((1.00, .34), (.86, .62), (.10, .98), (-.70, .72), (-.92, 0), (-.70, -.72), (.10, -.98), (.86, -.62), (1.00, -.34))


def joint(c, n, i, k, out):
    if i == 0: return DARK, 0
    rgb = AMBER * .95 if n @ out > .55 else (SAND + AMBER) * .5 if n @ out > -.3 else SAND * .95
    return rgb * (1, 1, .96, .86, .70)[k] * (.82 if i == 3 else 1), 1


for k in range(5):
    a, b = LINE[k], LINE[k + 1]; d = (b - a) / np.linalg.norm(b - a); out = np.array([0, d[2], -d[1]]); r = THICK[k]
    rings = [a + d * LONG[k] * t + np.array([[x * r * q, 0, 0] for _, x in KEEL]) + np.outer([y for y, _ in KEEL], out) * r * q for t, q in ((-.10, .55), (.10, .84), (.52, .98), (.88, 1.10), (1.02, .72))]
    m.shell('Tail' if k % 2 == 0 else 'Tail 2', rings, {claws.TAIL[k]: 1}, lambda c, n, i, k=k, out=out: joint(c, n, min(i, 3), k, out), rough=.0018, caps=(0, 0))
a, b = LINE[5], LINE[6]; d = (b - a) / LONG[5]; out = np.array([0, d[2], -d[1]]); at = lambda t, o: a + d * LONG[5] * t + out * o
m.shell('Sting', tube([at(-.10, 0), at(.10, -.004), at(.34, -.012), at(.54, -.002), at(.72, .014), at(1, -.026)], (.030, .062, .066, .040, .019), 6, up=tuple(out)), {'Tail6': 1}, lambda c, n, i: ((DARK, RUST, RUST * .85, DARK, DARK * .7)[i], i < 3), rough=.002)

# pincers: the arm goes out, the hand forward; the outer finger moves
arm = lambda c, n, i: ((AMBER * .8, SAND, SAND * 1.04, AMBER)[min(i, 3)] * (.8 if n[1] < -.4 else .92 if n[1] > .6 else 1), 1)
m.shell('Arms', tube([(.070, .235, .225), (.130, .255, .272), (.235, .290, .345), (.325, .302, .395), (.350, .300, .412)], (.034, .040, .046, .050, .040), 6, False, (0, 1, 0), .85), {'Arm.L': 1}, arm, rough=.002, mirror=True, caps=(0, .006))
m.shell('Hands', tube([(.322, .298, .385), (.345, .302, .425), (.372, .288, .500), (.378, .276, .565), (.374, .270, .590)], (.034, .050, .055, .048, .036), 6, False, (0, 1, 0), .9), {'Hand.L': 1}, arm, rough=.002, mirror=True, caps=(0, .004))
palm = tube([(.372, .270, .570), (.374, .268, .605), (.366, .262, .665), (.352, .258, .725), (.330, .256, .775), (.308, .252, .845), (.300, .248, .905), (.312, .246, .962)], (.034, .058, .076, .068, .037, .027, .019), 6, True, (0, 1, 0), 1.12)
m.shell('Claws', palm, {'Hand.L': 1}, lambda c, n, i: ((DARK, SAND * .95, SAND, (SAND + AMBER) * .5, RUST, RUST * .72, DARK)[i] * (.8 if n[1] < -.4 else 1), i < 5), rough=.002, mirror=True)
m.shell('Fingers', tube([(.380, .258, .690), (.402, .254, .735), (.408, .250, .800), (.384, .248, .880), (.330, .246, .958)], (.030, .036, .029, .019), 5, True, (0, 1, 0), .95), {'Finger.L': 1}, lambda c, n, i: ((RUST, RUST, RUST * .72, DARK)[i], i == 1), rough=.0015, mirror=True)

femur = lambda c, n, i: ((AMBER, SAND, STRAW, AMBER)[min(i, 3)] * (.76 if n[1] < -.4 else 1), 1)
shank = lambda c, n, i: ((AMBER * .8, STRAW, SAND, AMBER, RUST)[min(i, 4)], i < 4)
claws.limbs(m, J, TOES, ((((-.14, .030), (.10, .038), (.55, .043), (.92, .036)), .014), (((-.06, .027), (.06, .032), (.42, .026), (.52, .022), (.86, .013)), .030)), (femur, shank), (.90, 1., 1.04, 1.12))

rig = claws.Rig(J, LEGS)
anchors = {'Cast.L': ('Hand.L', (.33, .25, .94)), 'Cast.R': ('Hand.R', (-.33, .25, .94)), 'Pincer.L': ('Hand.L', (.33, .25, .90)), 'Pincer.R': ('Hand.R', (-.33, .25, .90)), 'Mouth': ('Hips', (0, .235, .39)), 'Sting': ('Tail6', tuple(LINE[6] + out * -.026)), 'Back': ('Hips', (0, .385, -.02)), 'HeadTop': ('Hips', (0, .45, .22))}
style = claws.Scorpion(.36, walk=(1.75, 16, .60, .24, (.10, .06, -.04, -.02)), run=(2.70, 8, .38, .30, (.16, .10, -.08, -.02)), lift=.85)
claws.build(HERE, 'scorpion', m, rig, claws.scorpions, style, anchors, dict(height=1.0, shoulder=.38, radius=.50, mass=45), held=('Tail', 'Tail 2', 'Sting', 'Claws', 'Fingers'))
