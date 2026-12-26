"""Grey wolf, hunts in packs. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Long low head, thick ruff on a narrow deep chest, light rear, long legs close together on large paws, hanging tail, dark saddle over pale legs."""
import pathlib
import sys
from math import cos, radians, sin

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import finish
import four
import paw
from rig import Rig
from shape import Model, color, mix, oval, ring

SADDLE, GREY, BROWN, SAND, PALE, TIP = color(76, 64, 54), color(122, 108, 93), color(142, 117, 88), color(170, 146, 113), color(206, 188, 157), color(52, 44, 40)
RUST, NOSE, RIM, IRIS, MOUTH, TEETH, CLAW, INNER = color(120, 98, 76), color(34, 29, 29), color(28, 22, 21), color(138, 104, 56), color(92, 50, 47), color(204, 192, 166), color(84, 72, 62), color(168, 142, 116)

O, TILT = np.array([.594, .884]), radians(16)  # poll (z, y) and how much the head points down


def on(s, h, x=None):
    """Point of the head, s along it from the poll, h above it: (z, y) or (x, y, z)."""
    z, y = O + s * np.array([cos(TILT), -sin(TILT)]) + h * np.array([sin(TILT), cos(TILT)])
    return (z, y) if x is None else (x, y, z)


J = {'Hips': (None, (0, .675, -.300)), 'Spine': ('Hips', (0, .690, -.130)), 'Chest': ('Spine', (0, .690, .060)), 'Neck': ('Chest', (0, .675, .335)), 'Neck2': ('Neck', (0, .740, .465)),
     'Head': ('Neck2', on(.020, -.060, 0.)), 'Jaw': ('Head', on(.082, -.100, 0.)), 'Tail': ('Hips', (0, .700, -.430)), 'Tail2': ('Tail', (0, .500, -.505))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Ear' + s: ('Head', on(.036, -.006, m * .054)),
          'Shoulder' + s: ('Chest', (m * .055, .750, .240)), 'Upper' + s: ('Shoulder' + s, (m * .082, .565, .385)), 'Fore' + s: ('Upper' + s, (m * .082, .440, .275)),
          'Cannon' + s: ('Fore' + s, (m * .076, .165, .335)), 'ForeFoot' + s: ('Cannon' + s, (m * .075, .050, .348)),
          'Thigh' + s: ('Hips', (m * .060, .665, -.335)), 'Shin' + s: ('Thigh' + s, (m * .098, .455, -.235)), 'Hock' + s: ('Shin' + s, (m * .080, .235, -.415)), 'Foot' + s: ('Hock' + s, (m * .078, .046, -.362))}
FRONT, HIND = (.075, .405), (.078, -.300)

m = Model(23)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)

RUMP = ((0, 0), (.05, .50), (.24, .90), (.50, 1), (.76, .82), (.95, .38), (1, 0))
DEEP = ((0, 0), (.04, .42), (.20, .84), (.44, 1), (.72, .82), (.93, .40), (1, 0))
trunk = [((-.456, .640), (-.446, .565), .034, RUMP), ((-.432, .712), (-.430, .522), .076, RUMP), ((-.345, .764), (-.345, .505), .102, RUMP), ((-.220, .768), (-.220, .520), .094, RUMP), ((-.085, .762), (-.085, .503), .094, RUMP), ((.050, .770), (.050, .455), .112, DEEP),
         ((.170, .788), (.175, .418), .120, DEEP), ((.265, .800), (.290, .412), .116, DEEP), ((.390, .812), (.462, .530), .092, DEEP), ((.505, .836), (.560, .680), .074, DEEP), ((.590, .860), (.618, .745), .060, DEEP)]
base = [{'Hips': 1}, {'Hips': 1}, {'Hips': 1}, mix('Hips', 'Spine', .45), mix('Hips', 'Spine', .95), mix('Spine', 'Chest', .5), {'Chest': 1}, {'Chest': 1}, mix('Chest', 'Neck', .7), mix('Neck', 'Neck2', .7), mix('Neck2', 'Head', .6)]


def coat(c, n, i):
    x, y, z = abs(c[0]), c[1], c[2]
    if n[1] < -.45: return PALE * .80, 1
    if n[1] > .55: return SADDLE, 1
    if i == 0: return SAND * .9, 1
    return (GREY if y > .66 else BROWN if y > .57 else SAND), 1


m.shell('Body', [ring(*q) for q in trunk], base, coat, rough=.004, caps=(.010, 0))


def cape(c, n, i):
    if n[1] > .50: return SADDLE * (1.08 if n[2] < 0 else .92), 1
    if c[1] > .66: return GREY * (.80 if i == 3 else .92), 1
    return (BROWN if c[1] > .53 else SAND * .95), 1


def ruff(c, n, i):
    if abs(c[0]) < .055 and n[1] > .5: return SADDLE * (1.35 if i % 2 else 1.1), 1
    if c[1] > .72: return (GREY * 1.18 if i % 2 else GREY * .88), 1
    return (SAND * .92 if n[1] > -.05 and c[1] > .60 else SAND * 1.08 if n[1] > -.5 else PALE * .84), 1


# the ruff hangs from the cheeks to the breast, the cape lies over the shoulders; both hems end in locks
paw.fur(m, 'Cape', [((.430, .838), (.560, .560), .100, 0, 0), ((.350, .844), (.500, .470), .134, 0, .05), ((.235, .834), (.380, .422), .142, .02, .08), ((.115, .812), (.250, .424), .132, .035, .10), ((.040, .792), (.170, .444), .119, (.110, .110, .100, .015), .05)],
        [mix('Chest', 'Neck', .8), mix('Chest', 'Neck', .4), {'Chest': 1}, {'Chest': 1}, mix('Spine', 'Chest', .75)], cape, rough=.006)
paw.fur(m, 'Ruff', [((.580, .866), (.655, .715), .070, 0, 0), ((.540, .874), (.650, .625), .124, .02, .08), ((.470, .866), (.610, .545), .156, .035, .14), ((.400, .858), (.556, .485), .164, .050, .16), ((.355, .848), (.515, .470), .148, .110, .08)],
        [mix('Neck2', 'Head', .6), mix('Neck2', 'Head', .15), mix('Neck', 'Neck2', .5), mix('Chest', 'Neck', .8), mix('Chest', 'Neck', .55)], ruff, rough=.007)

SKULL = ((0, 0), (.02, .48), (.24, .96), (.55, 1), (.86, .78), (1, .40), (1, 0))
SNOUT = ((0, 0), (.0, .56), (.20, .92), (.56, 1), (.88, .94), (1, .78), (1, 0))
skull = [((-.018, -.040), (.004, -.112), .052, SKULL), ((.024, .004), (.038, -.140), .075, SKULL), ((.072, .014), (.084, -.140), .088, SKULL), ((.116, .008), (.122, -.128), .083, SKULL), ((.149, -.022), (.155, -.114), .057, SNOUT), ((.183, -.036), (.187, -.106), .045, SNOUT),
         ((.234, -.041), (.236, -.103), .042, SNOUT), ((.276, -.042), (.272, -.100), .039, SNOUT), ((.298, -.050), (.288, -.096), .028, SNOUT)]


def face(c, n, i):
    """Dark forehead and a narrow dark bridge, pale brows, cheeks and lips."""
    under, up, x = n @ [0, -cos(TILT), -sin(TILT)], n @ [0, cos(TILT), sin(TILT)], abs(c[0])
    if under > .85: return MOUTH, 0
    if i >= 4: return (RUST * (.92 if i < 6 else .62) if up > .5 and x < .019 else SAND * (.98 if i < 6 else .75) if up > .5 else PALE * (.96 if i < 6 else .80)), 1
    if i == 3: return (GREY * .82 if up > .5 and x < .028 else PALE * .92), 1
    if up > .40: return (SADDLE * (1.25 if x < .030 else 1.5) if i < 2 else SADDLE * 1.35 if x < .030 else GREY * .95), 1
    return BROWN, 1


m.shell('Head', [ring(on(*a), on(*b), w, out) for a, b, w, out in skull], {'Head': 1}, face, rough=.001, caps=(0, .003))
m.shell('Nose', [[on(q, h, x) for h, x in ((-.040, 0), (-.046, .021), (-.066, .014), (-.066, -.014), (-.046, -.021))] for q in (.284, .306)], {'Head': 1}, flat(NOSE), caps=(0, .002))
paw.fur(m, 'Cheeks', [(on(.144, -.058), on(.146, -.128), .064, 0, 0), (on(.096, -.036), on(.106, -.164), .112, .015, .08), (on(.040, -.024), on(.064, -.188), .140, .075, .09)], {'Head': 1}, lambda c, n, i: (PALE * (.90 if n[1] > .25 else .98 if n[1] > -.4 else .82), 1), hang=(.0, -.42, -.80), rough=.003)
JAW = ((0, 0), (0, .92), (.55, 1), (1, .55), (1, 0))
m.shell('Jaw', [ring(on(*a), on(*b), w, JAW) for a, b, w in (((.084, -.112), (.090, -.156), .053), ((.146, -.106), (.151, -.149), .048), ((.198, -.101), (.200, -.136), .040), ((.246, -.099), (.246, -.128), .034), ((.270, -.098), (.265, -.118), .022))], {'Jaw': 1},
        lambda c, n, i: ((MOUTH, 0) if n @ [0, cos(TILT), sin(TILT)] > .8 else (PALE * (.92 if i > 1 else .80), 1)), rough=.001)
for bone, sign, row in (('Head', -1, ((.250, .0195, .030, .0068), (.214, .0265, .015, .0066), (.188, .0300, .018, .0076))), ('Jaw', 1, ((.257, .0145, .027, .0058),))):
    for s, x, long, r in row:
        h = -.096 if sign < 0 else -.106; m.shell('Teeth', [np.array([on(s + r * cos(a), h, x + r * .8 * sin(a)) for a in (0, 2.1, 4.2)]), np.array([on(s - .005, h + sign * long, x * .96)])], {bone: 1}, flat(TEETH), mirror=True)
four.patch(m, 'Head', on, [(.168, -.050), (.146, -.057), (.126, -.046), (.118, -.029), (.140, -.028), (.157, -.038)], (.0015, .002), RIM, 0, 'Lids')
four.patch(m, 'Lids', on, [(.155, -.0465), (.141, -.049), (.131, -.0385), (.143, -.0345)], (.0008, .0016), IRIS, 0, 'Eyes')

# ears: upright cups with a round tip, open to the front
ear = [(0, .034, .018, .30, 0), (.034, .043, .029, .60, .003), (.074, .033, .021, .60, .002), (.102, .015, .010, .50, -.003), (.112, 0, 0, 0, -.004)]  # along, half width, depth, fold, bent back
root, up = np.array(on(.034, -.012, .058)), np.array([.36, .92, .04]); up /= np.linalg.norm(up); f = np.array([.30, 0, .95]); f -= up * (f @ up); f /= np.linalg.norm(f); r = np.cross(up, f)
rows = [[root + up * a + f * (b - d), root + up * a + f * b + r * w, root + up * a + f * (b - d * q), root + up * a + f * b - r * w] if w else [root + up * a + f * b] for a, w, d, q, b in ear]
m.shell('Ears', rows, [{'Head': .5, 'Ear.L': .5}] + [{'Ear.L': 1}] * 4, lambda c, n, i: ((RUST * (.95 if i < 2 else .62) if n @ f < .1 else INNER * (.72, .92, .84, .6)[i]), 1), mirror=True)

hang = [(.728, -.400, .030, .030), (.690, -.468, .042, .036), (.600, -.504, .056, .046), (.490, -.516, .066, .056), (.385, -.518, .057, .050), (.300, -.512, .036, .032)]
m.shell('Tail', [oval(0, y, z, a, b, 6, turn=180) for y, z, a, b in hang] + [np.array([[0, .236, -.502]])], [mix('Hips', 'Tail', .3), {'Tail': 1}, {'Tail': 1}, mix('Tail', 'Tail2', .5), {'Tail2': 1}, {'Tail2': 1}, {'Tail2': 1}],
        lambda c, n, i: (TIP if i > 3 else SADDLE * (1.1 if i % 2 else .95) if i == 0 or n[2] < -.3 else GREY if abs(n[0]) > .4 else SAND, 1), rough=.005)


def leg(c, n, i):
    y = c[1]
    if c[2] > 0 and y < .42 and n[2] > .72: return GREY * .80, 1  # dark line down the front of the foreleg
    return (GREY if y > .60 else BROWN if y > .46 else SAND if y > .22 else PALE * .84), 1


fore = [oval(*q) for q in ((.036, .735, .255, .016, .034), (.066, .660, .290, .030, .066, 6, 10), (.086, .562, .330, .040, .074, 6, 6), (.083, .470, .300, .035, .060), (.081, .385, .290, .028, .042), (.080, .280, .312, .024, .032), (.076, .178, .331, .026, .031), (.075, .108, .338, .023, .028), (.075, .056, .347, .028, .034), (.075, .024, .360, .031, .036))]
m.shell('Legs', fore, [{'Shoulder.L': 1}, {'Shoulder.L': 1}, mix('Shoulder.L', 'Upper.L', .5), {'Upper.L': .55, 'Fore.L': .45}, {'Fore.L': 1}, {'Fore.L': 1}, mix('Fore.L', 'Cannon.L', .5), {'Cannon.L': 1}, mix('Cannon.L', 'ForeFoot.L', .5), {'ForeFoot.L': 1}], leg, rough=.002, mirror=True)
hind = [oval(*q) for q in ((.026, .712, -.325, .016, .034), (.056, .655, -.330, .036, .070, 6, 12), (.091, .556, -.312, .048, .108, 6, 5), (.099, .456, -.300, .042, .092, 6, 8), (.092, .372, -.335, .032, .062, 6, 16), (.084, .295, -.385, .023, .038, 6, 26), (.080, .235, -.415, .022, .034, 6, 10),
                          (.078, .140, -.391, .018, .024), (.078, .052, -.362, .024, .032), (.078, .024, -.348, .026, .036))]
m.shell('Legs', hind, [mix('Hips', 'Thigh.L', .5), {'Thigh.L': 1}, {'Thigh.L': 1}, mix('Thigh.L', 'Shin.L', .5), {'Shin.L': 1}, {'Shin.L': 1}, mix('Shin.L', 'Hock.L', .5), {'Hock.L': 1}, mix('Hock.L', 'Foot.L', .5), {'Foot.L': 1}], leg, rough=.002, mirror=True)
paw.paws(m, FRONT, HIND, ((.048, .096, .060), (.042, .088, .054)), flat(PALE * .74, 1), .005, CLAW)

rig = Rig(J, paw.legs(FRONT, HIND))
style = paw.Style(size=.80, rig=rig, step=(-.0262, -.0154), long=.74, flop=(18, 9))
anchors = {'Cast.L': ('Head', on(.238, -.060, .052)), 'Cast.R': ('Head', on(.238, -.060, -.052)), 'Mouth': ('Head', on(.272, -.100, 0.)), 'Back': ('Spine', (0, .780, -.02)), 'HeadTop': ('Head', (0, 1.16, .64))}
finish.build(HERE, 'wolf', m, rig, paw.wolves, style, anchors, dict(height=.96, shoulder=.80, radius=.30, mass=45), held=('Cheeks', 'Teeth', 'Lids', 'Nose', 'Tail'))
