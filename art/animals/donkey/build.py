"""Working donkey, the first mount. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Long upright ears, large plain head with a pale muzzle, straight back over a hanging belly, dark cross, thin legs, tail with a tuft."""
import pathlib
import sys
from math import cos, radians, sin

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import finish
import four
from rig import Rig
from shape import Model, color, mix, oval, ring

DUN, WARM, SHADE, CROSS, PALE, LEG = color(136, 120, 101), color(154, 137, 115), color(110, 96, 82), color(57, 45, 38), color(200, 183, 155), color(116, 102, 87)
NOSE, HOOF, EYE, INNER, MOUTH, TEETH = color(84, 74, 70), color(56, 49, 45), color(22, 17, 16), color(186, 166, 144), color(74, 44, 42), color(196, 184, 156)

O, TILT = np.array([.735, 1.545]), radians(48)  # poll (z, y) and how steep the head hangs


def on(s, h, x=None):
    """Point of the head, s along it from the poll, h above it: (z, y) or (x, y, z)."""
    z, y = O + s * np.array([cos(TILT), -sin(TILT)]) + h * np.array([sin(TILT), cos(TILT)])
    return (z, y) if x is None else (x, y, z)


J = {'Hips': (None, (0, .955, -.36)), 'Spine': ('Hips', (0, .98, -.15)), 'Chest': ('Spine', (0, .98, .11)), 'Belly': ('Spine', (0, .72, .20)), 'Neck': ('Chest', (0, 1.00, .42)), 'Neck2': ('Neck', (0, 1.21, .565)),
     'Head': ('Neck2', on(.025, -.075, 0.)), 'Jaw': ('Head', on(.115, -.105, 0.)), 'Tail': ('Hips', (0, 1.06, -.560)), 'Tail2': ('Tail', (0, .73, -.628))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Ear' + s: ('Head', on(.030, .008, m * .046)),
          'Shoulder' + s: ('Chest', (m * .09, 1.06, .265)), 'Upper' + s: ('Shoulder' + s, (m * .128, .815, .445)), 'Fore' + s: ('Upper' + s, (m * .124, .670, .305)),
          'Cannon' + s: ('Fore' + s, (m * .112, .375, .335)), 'ForeFoot' + s: ('Cannon' + s, (m * .110, .125, .330)),
          'Thigh' + s: ('Hips', (m * .09, .935, -.395)), 'Shin' + s: ('Thigh' + s, (m * .138, .725, -.275)), 'Hock' + s: ('Shin' + s, (m * .108, .455, -.545)), 'Foot' + s: ('Hock' + s, (m * .108, .130, -.505))}
FRONT, HIND = (.110, .415), (.108, -.425)

m = Model(31)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)

# the ridge of the back is one narrow facet on each side: it carries the dark stripe
BARREL = ((0, 0), (.004, .13), (.07, .55), (.27, .89), (.55, 1), (.80, .80), (.96, .36), (1, 0))
GIRTH = ((0, 0), (.004, .13), (.07, .55), (.27, .89), (.50, 1), (.76, .64), (.95, .27), (1, 0))  # narrow between the elbows
CROUP = ((0, 0), (.004, .14), (.10, .56), (.30, .90), (.55, 1), (.80, .74), (.96, .30), (1, 0))
NECK = ((0, 0), (.006, .24), (.12, .62), (.32, .90), (.56, 1), (.80, .84), (.95, .46), (1, 0))
trunk = [((-.590, 1.010), (-.565, .800), .055, CROUP), ((-.545, 1.092), (-.540, .690), .135, CROUP), ((-.430, 1.158), (-.430, .640), .188, CROUP), ((-.300, 1.166), (-.300, .605), .204, CROUP), ((-.150, 1.142), (-.150, .560), .216, BARREL), ((.010, 1.128), (.010, .533), .230, BARREL),
         ((.150, 1.132), (.155, .545), .212, GIRTH), ((.262, 1.152), (.275, .578), .186, GIRTH), ((.312, 1.160), (.345, .604), .176, GIRTH), ((.395, 1.180), (.515, .680), .146, GIRTH), ((.470, 1.250), (.612, .850), .110, NECK),
         ((.545, 1.345), (.660, 1.020), .088, NECK), ((.625, 1.440), (.695, 1.170), .074, NECK), ((.700, 1.520), (.738, 1.290), .064, NECK)]
base = [{'Hips': 1}, {'Hips': 1}, {'Hips': 1}, mix('Hips', 'Spine', .25), mix('Hips', 'Spine', .8), mix('Spine', 'Chest', .35), mix('Spine', 'Chest', .8), {'Chest': 1}, {'Chest': 1}, mix('Chest', 'Neck', .4), {'Neck': .85, 'Neck2': .15}, mix('Neck', 'Neck2', .6), mix('Neck2', 'Head', .25), mix('Neck2', 'Head', .75)]
sag = [0, 0, 0, .35, .75, .9, .7, .3, 0, 0, 0, 0, 0, 0]  # how much each ring breathes with the belly
rows, weights = [], []
for i, (a, b, w, out) in enumerate(trunk):
    r = ring(a, b, w, out); n = len(r); q = []
    for k in range(n):
        j = min(k, n - k); share = sag[i] * max(0., (out[j][0] - .42) / .58) ** .8
        q.append({b_: x * (1 - share) for b_, x in base[i].items()} | ({'Belly': share} if share else {}))
        if i == 4 and j in (3, 4): r[k, 0] *= .93   # hollow of the flank before the hip
        if i == 3 and j == 2: r[k] *= (1.10, 1, 1)  # point of the hip
        if i in (7, 8) and 1 < j < 5: r[k, 2] += .035 * (j - 1) / 3  # the shoulder stripe runs forward and down
        if 0 < j < n // 2 and j != 1 and i not in (7, 8): r[k] += m.rng.uniform(-.005, .005, 3)
    rows.append(r); weights.append(q)


def coat(c, n, i):
    x, y, z = abs(c[0]), c[1], c[2]
    if x < .022 and n[1] > .25 and i < 9: return CROSS, 1
    if i == 7 and y > .95: return CROSS, 1
    if y < .60 and n[1] < -.35 and z < .50: return PALE * .82, 1
    if n[1] < -.25 and z < .45: return PALE * .62, 1
    if i == 5 and c[0] > 0 and y > 1.05: return DUN * .35 + PALE * .5, 1  # hair that grew back pale where the pack rubbed
    if i >= 9: return (WARM * .96 if n[1] > .15 else DUN * .90), 1
    if i == 0: return DUN, 1
    return (WARM if n[1] > .45 else DUN if y > .84 else SHADE), 1


m.shell('Body', rows, weights, coat, caps=(.010, .006))

# short ragged brush along the neck, then the forelock
line = np.array([(.350, 1.162), (.400, 1.180), (.470, 1.248), (.545, 1.343), (.622, 1.438), (.695, 1.515), (.742, 1.548)]); far = np.r_[0, np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))]
base = [{'Chest': 1}, mix('Chest', 'Neck', .4), {'Neck': .85, 'Neck2': .15}, mix('Neck', 'Neck2', .6), mix('Neck2', 'Head', .25), mix('Neck2', 'Head', .75), {'Head': 1}]
hair, hold = [], []
for i, u in enumerate(np.linspace(0, 1, 11)):
    s = u * far[-1]; k = min(int(np.searchsorted(far, s, 'right')) - 1, 5); g = (s - far[k]) / (far[k + 1] - far[k]); at = line[k] * (1 - g) + line[k + 1] * g; d = line[k + 1] - line[k]; d /= np.linalg.norm(d); up = np.array([-d[1], d[0]])
    high = np.interp(u, (0, .12, .45, .85, 1), (.008, .046, .072, .070, .030)) * (1.12 if i % 2 else .92) + m.rng.uniform(-.004, .004); w = np.interp(u, (0, .2, 1), (.010, .017, .014))
    a, b = at - up * .024, at + up * high + d * .014; hair.append([(w, a[1], a[0]), (w * .55, b[1], b[0]), (-w * .55, b[1], b[0]), (-w, a[1], a[0])]); q = {}
    for part, x in ((base[k], 1 - g), (base[k + 1], g)):
        for j, y in part.items(): q[j] = q.get(j, 0) + x * y
    hold.append(q)
m.shell('Mane', hair, hold, lambda c, n, i: (CROSS * (1.3 if abs(n[0]) > .7 else .95), 1))
m.shell('Forelock', [[on(s, h, x), on(s + .004, g, x * .7), on(s + .004, g, -x * .7), on(s, h, -x)] for s, h, g, x in ((-.002, -.012, .020, .026), (.045, -.004, .030, .024), (.092, .004, .024, .013))] + [[on(.128, .012, 0)]], {'Head': 1}, flat(CROSS * 1.15, 1))

SKULL = ((0, 0), (.0, .50), (.20, .96), (.52, 1), (.84, .72), (1, .30), (1, 0))
skull = [((-.026, -.050), (.045, -.160), .050), ((.030, .006), (.090, -.202), .074), ((.100, .014), (.150, -.214), .089), ((.185, .006), (.220, -.182), .080), ((.280, -.006), (.292, -.110), .059), ((.365, -.010), (.368, -.076), .049),
         ((.440, .000), (.440, -.070), .054), ((.495, -.014), (.486, -.070), .050), ((.520, -.040), (.505, -.070), .034)]


def face(c, n, i):
    under = n @ [0, -cos(TILT), -sin(TILT)]
    if under > .85 and i > 3: return MOUTH, 0
    if i > 4: return (PALE * .94 if i < 7 else PALE * .55 + NOSE * .35), 1
    if i == 4: return DUN * .4 + PALE * .5, 1
    if under > .5: return SHADE * 1.05, 1
    return (WARM if n[1] > .5 else DUN), 1


m.shell('Head', [ring(on(*a), on(*b), w, SKULL) for a, b, w in skull], {'Head': 1}, face, rough=.0015, caps=(0, .004))
JAW = ((0, 0), (0, .92), (.55, 1), (1, .55), (1, 0))
jaw = [((.175, -.090), (.185, -.186), .050), ((.270, -.080), (.275, -.152), .045), ((.355, -.064), (.358, -.122), .040), ((.425, -.060), (.425, -.114), .043), ((.474, -.060), (.470, -.114), .042), ((.500, -.062), (.494, -.100), .029)]
m.shell('Jaw', [ring(on(*a), on(*b), w, JAW) for a, b, w in jaw], {'Jaw': 1}, lambda c, n, i: (MOUTH if n @ [0, cos(TILT), sin(TILT)] > .8 else PALE * (.86 if i > 1 else .55), 0 if n @ [0, cos(TILT), sin(TILT)] > .8 else 1), rough=.001)
for bone, h, d, row in (('Head', -.070, -.013, ((.471, .025), (.489, .019))), ('Jaw', -.074, .012, ((.449, .026), (.467, .023)))):  # front teeth, the lower row behind the upper
    m.shell('Teeth', [[on(s, h - d * .5, w), on(s + .002, h + d, w * .9), on(s + .002, h + d, -w * .9), on(s, h - d * .5, -w)] for s, w in row], {bone: 1}, flat(TEETH))
four.patch(m, 'Head', on, [(.188, -.066), (.166, -.079), (.134, -.074), (.112, -.050), (.133, -.033), (.166, -.037)], (.0015, .002), DUN * .35 + PALE * .55, 1, 'Lids')
four.patch(m, 'Head', on, [(.176, -.062), (.160, -.069), (.140, -.066), (.126, -.050), (.140, -.041), (.162, -.045)], (.0035, .005), EYE, 0, 'Eyes')
four.patch(m, 'Head', on, [(.476, -.040), (.462, -.047), (.450, -.036), (.462, -.024)], (.002, .0025), NOSE * .5, 0, 'Nostrils')

# ears: cupped leaves that stand up, open forward and a little out
ear = [(0, .018, .016, .30, 0), (.050, .033, .030, .62, .004), (.115, .043, .034, .66, .004), (.175, .038, .027, .62, -.003), (.222, .023, .015, .55, -.010), (.256, 0, 0, 0, -.013)]  # along, half width, depth, fold, bent back
root, up = np.array(on(.022, -.004, .046)), np.array([.24, .96, -.13]); up /= np.linalg.norm(up); f = np.array([.38, 0, .92]); f -= up * (f @ up); f /= np.linalg.norm(f); r = np.cross(up, f)
rows = [[root + up * a + f * (b - d), root + up * a + f * b + r * w, root + up * a + f * (b - d * q), root + up * a + f * b - r * w] if w else [root + up * a + f * b] for a, w, d, q, b in ear]
m.shell('Ears', rows, [{'Head': .5, 'Ear.L': .5}] + [{'Ear.L': 1}] * 5, lambda c, n, i: ((CROSS * 1.15 if i > 2 else DUN) if n @ f < .1 else CROSS * 1.5 if i > 3 else INNER * (.62, .80, .86, .66)[i], 1), mirror=True)

hang = [(1.090, -.560, .030, .030), (1.030, -.612, .024, .022), (.900, -.634, .017, .016), (.760, -.632, .015, .014), (.700, -.632, .028, .024), (.590, -.640, .040, .034), (.470, -.640, .030, .025)]
m.shell('Tail', [oval(0, y, z, a, b, 5) for y, z, a, b in hang] + [np.array([[0, .345, -.628]])], [mix('Hips', 'Tail', .3), {'Tail': 1}, {'Tail': 1}, mix('Tail', 'Tail2', .4)] + [{'Tail2': 1}] * 4, lambda c, n, i: (CROSS * (1.1 if i % 2 else .92) if i > 2 or n[2] < -.7 else DUN * .95, 1), rough=.003)


def leg(c, n, i):
    x, y, z = c
    if y > .62: return (DUN if y > .72 else DUN * .92), 1
    if n[0] < -.35: return PALE * .62, 1  # pale inner side
    return (SHADE * .70 if .33 < y < .42 else LEG if y > .16 else LEG * .80), 1


fore = [oval(*q) for q in ((.070, 1.065, .270, .026, .045), (.100, .950, .300, .044, .088, 6, 12), (.136, .815, .352, .056, .094, 6, 6), (.128, .705, .328, .046, .082), (.118, .580, .322, .036, .052), (.113, .460, .334, .027, .035), (.111, .385, .343, .032, .040),
                          (.110, .315, .335, .021, .027), (.110, .190, .331, .019, .025), (.110, .128, .330, .026, .033), (.110, .040, .367, .0185, .023))]  # ends inside the hoof
m.shell('Legs', fore, [{'Shoulder.L': 1}, {'Shoulder.L': 1}, mix('Shoulder.L', 'Upper.L', .5), {'Upper.L': .55, 'Fore.L': .45}, {'Fore.L': 1}, {'Fore.L': 1}, mix('Fore.L', 'Cannon.L', .5), {'Cannon.L': 1}, {'Cannon.L': 1}, mix('Cannon.L', 'ForeFoot.L', .5), {'ForeFoot.L': 1}], leg, rough=.002, mirror=True)
hind = [oval(*q) for q in ((.050, 1.040, -.395, .024, .050), (.096, .945, -.415, .044, .105, 6, 24), (.138, .825, -.398, .064, .156, 6, 22), (.133, .712, -.372, .050, .122, 6, 8), (.120, .605, -.440, .036, .076, 6, 14), (.112, .520, -.508, .026, .046, 6, 22), (.108, .452, -.545, .030, .042, 6, 10),
                          (.108, .380, -.532, .022, .028), (.108, .200, -.512, .020, .026), (.108, .134, -.505, .026, .033), (.108, .040, -.471, .0185, .023))]
m.shell('Legs', hind, [mix('Hips', 'Thigh.L', .5), {'Thigh.L': 1}, {'Thigh.L': 1}, mix('Thigh.L', 'Shin.L', .5), {'Shin.L': 1}, {'Shin.L': 1}, mix('Shin.L', 'Hock.L', .5), {'Hock.L': 1}, {'Hock.L': 1}, mix('Hock.L', 'Foot.L', .5), {'Foot.L': 1}], leg, rough=.002, mirror=True)
four.hoof(m, FRONT, HIND, .036, .096, .072, flat(HOOF))

rig = Rig(J, four.legs(FRONT, HIND))
style = four.Style(size=1.15, rig=rig, walk=(1.142, 28, 18 / 28, .085), run=(2.22, 14, .3496, .1487), drop=(.0438, .0542), graze=(11, 76, 40, -76), dead=((0, 0, 0), (0, 2, 0), (14, 0, 20)), lift=.20, ear=.9, tall=True, calm=.55, nod=1.5, carry=(13, 5, -9), tugs=(.12, .40, .60, .78), tail=-.5, flop=(16, 3), reach=(.035, .02))
anchors = {'Cast.L': ('Head', on(.44, -.04, .060)), 'Cast.R': ('Head', on(.44, -.04, -.060)), 'Mouth': ('Head', on(.485, -.072, 0.)), 'Back': ('Spine', (0, 1.140, -.12)), 'Seat': ('Spine', (0, 1.130, .06)), 'HeadTop': ('Head', (0, 1.88, .72)),
           'Hoof.L': ('Foot.L', (.108, .02, -.480)), 'Hoof.R': ('Foot.R', (-.108, .02, -.480))}
finish.build(HERE, 'donkey', m, rig, four.equids, style, anchors, dict(height=1.6, shoulder=1.15, radius=.38, mass=160), held=('Lids', 'Teeth', 'Mane', 'Forelock', 'Nostrils', 'Tail'))
