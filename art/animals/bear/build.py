"""Brown bear. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Hump over the shoulders, broad low head with a short pale snout and small round ears, long shag that hides neck and belly, whole hind feet on the ground."""
import pathlib
import sys
from math import cos, radians, sin

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np
from mathutils.bvhtree import BVHTree

import finish
import four
import paw
import ursine
from rig import Rig
from shape import Model, color, mix, oval, ring

DARK, BROWN, WARM, SAND, TIP = color(92, 68, 50), color(124, 90, 61), color(146, 107, 71), color(172, 134, 92), color(188, 154, 110)
SNOUT_, NOSE, RIM, IRIS, MOUTH, TEETH, CLAW, INNER = color(180, 147, 108), color(38, 32, 31), color(46, 34, 29), color(24, 17, 15), color(104, 56, 51), color(206, 194, 166), color(74, 64, 55), color(112, 82, 62)

O, TILT = np.array([.715, .925]), radians(20)  # poll (z, y) and how much the head points down


def on(s, h, x=None):
    """Point of the head, s along it from the poll, h above it: (z, y) or (x, y, z)."""
    z, y = O + s * np.array([cos(TILT), -sin(TILT)]) + h * np.array([sin(TILT), cos(TILT)])
    return (z, y) if x is None else (x, y, z)


J = {'Hips': (None, (0, .760, -.500)), 'Spine': ('Hips', (0, .800, -.220)), 'Chest': ('Spine', (0, .800, .080)), 'Neck': ('Chest', (0, .800, .440)), 'Neck2': ('Neck', (0, .810, .590)),
     'Head': ('Neck2', on(.020, -.085, 0.)), 'Jaw': ('Head', on(.115, -.165, 0.)), 'Tail': ('Hips', (0, .830, -.800))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Ear' + s: ('Head', on(.062, .040, m * .125)),
          'Shoulder' + s: ('Chest', (m * .110, .860, .350)), 'Upper' + s: ('Shoulder' + s, (m * .155, .650, .460)), 'Fore' + s: ('Upper' + s, (m * .160, .460, .310)), 'Cannon' + s: ('Fore' + s, (m * .152, .150, .360)), 'ForeFoot' + s: ('Cannon' + s, (m * .150, .060, .380)),
          'Thigh' + s: ('Hips', (m * .110, .740, -.500)), 'Shin' + s: ('Thigh' + s, (m * .175, .480, -.370)), 'Foot' + s: ('Shin' + s, (m * .160, .100, -.620))}
FRONT, HIND = (.150, .480), (.160, -.400)

m = Model(41)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)

COAT = ((0, 0), (.020, .30), (.085, .60), (.21, .85), (.40, .99), (.61, 1), (.80, .82), (.94, .46), (1, 0))
trunk = [((-.850, .820), (-.825, .600), .110), ((-.800, .908), (-.790, .520), .205), ((-.690, .968), (-.700, .455), .274), ((-.550, .992), (-.560, .425), .312), ((-.395, .978), (-.400, .404), .314), ((-.235, .952), (-.235, .392), .296), ((-.085, .944), (-.075, .384), .288),
         ((.055, .966), (.085, .378), .302), ((.180, 1.012), (.230, .384), .326), ((.290, 1.050), (.365, .404), .330), ((.395, 1.054), (.490, .452), .306), ((.495, 1.026), (.600, .515), .264), ((.585, .990), (.690, .585), .224), ((.665, .966), (.758, .652), .188), ((.735, .946), (.805, .715), .148)]
SPINE = [(-.60, {'Hips': 1}), (-.10, {'Spine': 1}), (.24, {'Chest': 1}), (.50, {'Neck': 1}), (.64, {'Neck2': 1}), (.80, {'Head': 1})]


def blend(a, b, t):
    return {k: a.get(k, 0) * (1 - t) + b.get(k, 0) * t for k in sorted({*a, *b}) if a.get(k, 0) * (1 - t) + b.get(k, 0) * t > 1e-6}


def spine(z):
    for (a, p), (b, q) in zip(SPINE, SPINE[1:]):
        if z < b: return blend(p, q, max(0, (z - a) / (b - a)))
    return SPINE[-1][1]


base = [spine(q[0][0]) for q in trunk]
hide = [ring(*q, COAT) for q in trunk]
for i, r in enumerate(hide):  # uneven rows, so that no line crosses the back
    for k in range(len(r)): r[k] += (m.rng.uniform(-1, 1, 3) * (.013, .010, .022) + (0, 0, .032 if k % 2 else -.032)) * (.25 if i == 1 else .7 if i == 2 else 1) if 0 < i < len(hide) - 1 else m.rng.uniform(-.004, .004, 3)


def tone(y, z, wide=.03):
    """Dark belly, brown flank, warm back, a little paler on the hump; close shades with an uneven border."""
    y += m.rng.uniform(-wide, wide); steps = ((.42, DARK), (.56, DARK * 1.14), (.70, BROWN * .94), (.84, mix_(BROWN, WARM)), (.95, WARM), (1.04, WARM * 1.05))
    at = np.interp(y, [q[0] for q in steps], range(len(steps))); i = min(int(at), len(steps) - 2); c = steps[i][1] * (1 - at + i) + steps[i + 1][1] * (at - i)
    pale = .30 * np.exp(-((z - .36) / .30) ** 2) * np.clip((y - .80) / .18, 0, 1)
    return c * (1 - pale) + SAND * pale


mix_ = lambda a, b: (a + b) / 2
m.shell('Body', hide, base, lambda c, n, i: (tone(c[1], c[2]) * (.88 if n[1] < -.4 else 1), 1), caps=(.012, 0))


def lock(path, w, wide, thick=.024):
    """One broad lock along three points (place, normal): the root lies under the skin and comes out without a step, only the tip stands off."""
    (p, n), (q, k), (e, _) = path; d = e - p; d /= np.linalg.norm(d); s = np.cross(n, d); s /= np.linalg.norm(s); wide *= m.rng.uniform(.88, 1.12)
    rows = [np.array([p - s * wide * .38 - n * .040, p - n * .018 - d * .01, p + s * wide * .38 - n * .040]),
            np.array([q - s * wide * .5 - k * .022, q + k * thick, q + s * wide * .5 - k * .022]), np.array([e + s * wide * m.rng.uniform(-.2, .2)])]
    m.shell('Locks', rows, w, lambda c, f, i: (tone(p[1] - .02, p[2], .02) * (.80 if f[1] < -.35 else .98), 1), mirror=True)


def skin(u, t):
    """Place and normal on the trunk: u counts the rings, t the corners from back (0) to belly (8)."""
    i, j = min(int(u), len(hide) - 2), min(int(t), 7); a, b = u - i, t - j; A, B = hide[i], hide[i + 1]
    p = (A[j] * (1 - b) + A[j + 1] * b) * (1 - a) + (B[j] * (1 - b) + B[j + 1] * b) * a
    n = np.cross(B[j] + B[j + 1] - A[j] - A[j + 1], A[j + 1] + B[j + 1] - A[j] - B[j]); n /= np.linalg.norm(n)
    return p, n * np.sign(n @ (p - hide[i].mean(0)))


def grow(u, t, long, wide, off=.030):
    """A lock that follows the trunk down and back."""
    long *= m.rng.uniform(.88, 1.12); at = [skin(u, t)]; x, y, gone = u, t, 0.
    for goal in (.46, 1):
        while gone < goal * long and y < 7.9 and x > .1:
            o = skin(x, y)[0]; x -= .018; y += .05; gone += np.linalg.norm(skin(x, y)[0] - o)
        p, n = skin(x, y); at.append((p + n * off * (1 if goal == 1 else .25), n))
    i = min(int(u), len(hide) - 2); lock(at, blend(base[i], base[i + 1], u - i), wide)


for q in ((12.7, 4.0, .18, .15), (12.3, 5.5, .19, .15), (11.4, 4.7, .22, .17), (11.0, 6.2, .19, .17), (12.4, 6.9, .13, .12),   # neck and throat
          (10.0, 6.9, .15, .16), (10.2, 3.6, .24, .18), (9.2, 4.5, .26, .18, .020),                                        # chest and shoulder
          (8.1, 3.8, .26, .18), (7.4, 5.4, .24, .18), (6.7, 4.3, .24, .17), (5.9, 3.5, .25, .18), (5.4, 5.2, .24, .19),   # flank
          (8.3, 6.8, .16, .16), (6.6, 6.6, .19, .17), (5.0, 6.8, .16, .16),                                              # belly
          (4.4, 4.2, .27, .19, .045), (3.3, 3.4, .25, .18, .045), (2.4, 4.8, .24, .18, .045), (1.7, 3.8, .22, .17)):      # thigh and rump
    grow(*q)

SKULL = ((0, 0), (.02, .50), (.22, .94), (.55, 1), (.86, .80), (1, .42), (1, 0))
MUZZLE = ((0, 0), (.0, .58), (.18, .90), (.56, 1), (.88, .96), (1, .80), (1, 0))
skull = [((-.030, -.040), (-.010, -.180), .110, SKULL), ((.030, .034), (.045, -.225), .165, SKULL), ((.100, .058), (.112, -.232), .186, SKULL), ((.165, .044), (.170, -.218), .172, SKULL), ((.214, -.002), (.218, -.194), .124, MUZZLE), ((.256, -.028), (.258, -.184), .100, MUZZLE),
         ((.314, -.036), (.314, -.174), .092, MUZZLE), ((.364, -.042), (.360, -.166), .083, MUZZLE), ((.392, -.056), (.384, -.156), .060, MUZZLE)]


def face(c, n, i):
    under, up = n @ [0, -cos(TILT), -sin(TILT)], n @ [0, cos(TILT), sin(TILT)]
    if under > .85: return MOUTH, 0
    if i >= 5: return SNOUT_ * (.90 if up > .5 else 1. if i < 7 else .86), 1
    if i == 4: return (SAND * .92 if up > .5 else SAND), 1
    if i == 3: return (WARM if up > .5 else BROWN * .92), 1
    return (WARM * 1.05 if up > .4 else BROWN), 1


m.shell('Head', [ring(on(*a), on(*b), w, out) for a, b, w, out in skull], {'Head': 1}, face, rough=.002, caps=(0, .004))
m.shell('Nose', [[on(q, h, x) for h, x in ((-.040, 0), (-.046, .040), (-.080, .030), (-.094, 0), (-.080, -.030), (-.046, -.040))] for q in (.374, .409)], {'Head': 1}, flat(NOSE), caps=(0, .003))
paw.fur(m, 'Cheeks', [(on(.176, -.075), on(.180, -.205), .150, 0, 0), (on(.120, -.045), on(.135, -.262), .206, .02, .07), (on(.050, -.035), on(.080, -.290), .228, .085, .08)], {'Head': 1}, lambda c, n, i: (BROWN * (1.10 if n[1] > .25 else .98 if n[1] > -.4 else .82), 1), hang=(0, -.50, -.80), rough=.004)
JAW = ((0, 0), (0, .92), (.55, 1), (1, .55), (1, 0))
m.shell('Jaw', [ring(on(*a), on(*b), w, JAW) for a, b, w in (((.120, -.180), (.126, -.258), .115), ((.200, -.176), (.205, -.250), .100), ((.268, -.171), (.270, -.234), .086), ((.328, -.166), (.327, -.218), .073), ((.360, -.162), (.354, -.198), .050))], {'Jaw': 1},
        lambda c, n, i: ((MOUTH, 0) if n @ [0, cos(TILT), sin(TILT)] > .8 else (SNOUT_ * (.86 if i > 1 else .72), 1)), rough=.001)
for bone, sign, row in (('Head', -1, ((.342, .046, .044, .011), (.292, .058, .020, .011))), ('Jaw', 1, ((.337, .038, .038, .009),))):
    for s, x, long, r in row:
        h = -.150 if sign < 0 else -.176; m.shell('Teeth' if sign < 0 else 'Teeth2', [np.array([on(s + r * cos(a), h, x + r * .8 * sin(a)) for a in (0, 2.1, 4.2)]), np.array([on(s - .007, h + sign * long, x * .96)])], {bone: 1}, flat(TEETH), mirror=True)
four.patch(m, 'Head', on, [(.236, -.048), (.216, -.058), (.194, -.048), (.186, -.028), (.206, -.022), (.226, -.034)], (.002, .003), RIM, 0, 'Lids')
four.patch(m, 'Lids', on, [(.223, -.044), (.209, -.047), (.199, -.037), (.212, -.033)], (.001, .002), IRIS, 0, 'Eyes')

# small round cups, set wide
ear = [(0, .050, .030, .30, 0), (.042, .060, .040, .60, .002), (.082, .046, .030, .60, 0), (.102, .020, .014, .50, -.004)]  # along, half width, depth, fold, bent back
root, up = np.array(on(.062, .022, .126)), np.array([.46, .88, -.02]); up /= np.linalg.norm(up); f = np.array([.24, .06, .95]); f -= up * (f @ up); f /= np.linalg.norm(f); r = np.cross(up, f)
rows = [[root + up * a + f * (b - d), root + up * a + f * b + r * w, root + up * a + f * (b - d * q), root + up * a + f * b - r * w] for a, w, d, q, b in ear]
m.shell('Ears', rows, [{'Head': .5, 'Ear.L': .5}] + [{'Ear.L': 1}] * 3, lambda c, n, i: ((BROWN * .92 if n @ f < .1 else INNER * (.75, .95, .85)[i]), 1), mirror=True, caps=(0, .004))

m.shell('Tail', [oval(0, y, z, a, b, 6, turn=180) for y, z, a, b in ((.855, -.790, .050, .035), (.810, -.850, .056, .042), (.735, -.875, .040, .034))] + [np.array([[0, .680, -.872]])], [mix('Hips', 'Tail', .5)] + [{'Tail': 1}] * 3, lambda c, n, i: (BROWN * .95, 1), rough=.004)


def leg(c, n, i):
    y = c[1]
    return (BROWN * .95 if y > .56 else DARK * 1.12 if y > .30 else DARK * .95), 1


fore = [oval(*q) for q in ((.080, .880, .340, .045, .070), (.170, .770, .360, .095, .150, 6, 8), (.205, .640, .400, .108, .165, 6, 5), (.196, .510, .355, .096, .132), (.186, .400, .330, .098, .120), (.174, .280, .342, .088, .102), (.164, .170, .360, .080, .090), (.155, .092, .366, .078, .088), (.150, .040, .366, .070, .070))]
m.shell('Legs', fore, [{'Shoulder.L': 1}, {'Shoulder.L': 1}, mix('Shoulder.L', 'Upper.L', .5), {'Upper.L': .55, 'Fore.L': .45}, {'Fore.L': 1}, {'Fore.L': 1}, mix('Fore.L', 'Cannon.L', .5), mix('Cannon.L', 'ForeFoot.L', .5), {'ForeFoot.L': 1}], leg, rough=.004, mirror=True)
hind = [oval(*q) for q in ((.070, .850, -.500, .045, .070), (.170, .750, -.500, .120, .170, 6, 10), (.212, .610, -.475, .130, .195, 6, 6), (.205, .470, -.450, .108, .150, 6, 10), (.186, .350, -.500, .096, .118, 6, 16), (.170, .235, -.560, .080, .090, 6, 20), (.162, .140, -.605, .072, .080, 6, 10), (.160, .045, -.605, .058, .064))]
m.shell('Legs', hind, [mix('Hips', 'Thigh.L', .5), {'Thigh.L': 1}, {'Thigh.L': 1}, mix('Thigh.L', 'Shin.L', .5), {'Shin.L': 1}, {'Shin.L': 1}, mix('Shin.L', 'Foot.L', .5), {'Foot.L': 1}], leg, rough=.004, mirror=True)
for p, n, w, long, wide in (((.195, .560, .245), (.45, 0, -.89), {'Upper.L': .7, 'Fore.L': .3}, .17, .14), ((.262, .600, .330), (.93, 0, -.36), {'Upper.L': 1}, .19, .16),  # elbow
                            ((.205, .560, -.655), (.35, 0, -.94), {'Thigh.L': 1}, .18, .16), ((.326, .610, -.540), (.95, 0, -.30), {'Thigh.L': 1}, .20, .17)):  # thigh
    p, n, d = np.array(p), np.array(n), np.array([0, -.92, -.38]); d -= n * (d @ n); d *= long / np.linalg.norm(d)
    lock([(p, n), (p + d * .46 + n * .006, n), (p + d + n * .022, n)], w, wide)
# locks that cut into each other go to different parts
trees, groups = [], []
for one in m.parts.pop('Locks'):
    t = BVHTree.FromPolygons(one['v'].tolist(), one['f'].tolist())
    k = next((k for k, g in enumerate(groups) if not any(t.overlap(trees[i]) for i in g)), len(groups))
    if k == len(groups): groups.append([])
    groups[k].append(len(trees)); trees.append(t); m.parts.setdefault(f'Locks{k + 1}', []).append(one)
paw.paws(m, FRONT, HIND, ((.102, .22, .10), (.092, .34, .105)), flat(DARK * .95, 1), .03, CLAW)

rig = Rig(J, paw.legs(FRONT, HIND, flat=True))
style = paw.Style(size=1.05, rig=rig, flat=True, walk=(1.05, 32, 20 / 32, .075), run=(2.10, 16, .34, .13), beat=.34, step=(.03, .02), bound=(-.05, .05), bob=(.03, .72), blade=(8, 9), long=.88, lift=.14, heave=-14, dead=((0, 0, 0), (0, 0, 0), (8, 0, 20)), meat=(8, 6, 36, 16, -26), sag=-.20, sit=-.40)
anchors = {'Cast.L': ('Head', on(.310, -.080, .085)), 'Cast.R': ('Head', on(.310, -.080, -.085)), 'Mouth': ('Head', on(.370, -.165, 0.)), 'Back': ('Spine', (0, .960, -.10)), 'HeadTop': ('Head', (0, 1.20, .76)), 'Paw.R': ('ForeFoot.R', (-.150, .050, .440))}
finish.build(HERE, 'bear', m, rig, ursine.bears, style, anchors, dict(height=1.08, shoulder=1.05, radius=.48, mass=300), held=('Cheeks', 'Teeth', 'Teeth2', 'Lids', 'Nose', 'Tail'))
