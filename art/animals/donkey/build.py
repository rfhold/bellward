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
import masses
import herd
import prowl
from motion import K, bump, smooth
from rig import Rig
from shape import Model, color, mix, oval, ring

DUN, WARM, SHADE, CROSS, PALE, LEG = color(108, 92, 76), color(124, 106, 87), color(86, 73, 62), color(57, 45, 38), color(200, 183, 155), color(116, 102, 87)
NOSE, HOOF, EYE, INNER, MOUTH, TEETH = color(84, 74, 70), color(56, 49, 45), color(22, 17, 16), color(186, 166, 144), color(74, 44, 42), color(196, 184, 156)

O, TILT = np.array([.735, 1.545]), radians(48)  # poll (z, y) and how steep the head hangs


def there(s, h, x=None):
    """Point of the head, s along it from the poll, h above it: (z, y) or (x, y, z)."""
    z, y = O + s * np.array([cos(TILT), -sin(TILT)]) + h * np.array([sin(TILT), cos(TILT)])
    return (z, y) if x is None else (x, y, z)


BIG, LIPS = 1.26, np.array(there(.485, -.072))   # the head is larger than life; it grows about the mouth, so the bite stays where it was
def on(s, h, x=None):
    z, y = LIPS + BIG * (np.array(there(s, h)) - LIPS)
    return (z, y) if x is None else (x * BIG, y, z)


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
WIDE, HIGH, LOW = (1.0, 1.05, 1.06, 1.08, 1.24, 1.3, 1.24, 1.1, 1.06, 1.02, 1.0, 1.0, 1.05, 1.1), (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0), (0, 0, 0.01, 0.03, 0.055, 0.065, 0.05, 0.02, 0.01, 0, 0, 0, 0, 0)   # where the mass sits: share of the width, and how far back and belly stand out
trunk = [((a[0], a[1] + u), (b[0], b[1] - d), w * k, out) for (a, b, w, out), k, u, d in zip(trunk, WIDE, HIGH, LOW)]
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
    if i >= 9: return (WARM * .96 if n[1] > .15 else DUN * .90), 1
    if i == 0: return DUN, 1
    return (WARM if n[1] > .45 else DUN if y > .84 else SHADE), 1


m.shell('Body', rows, weights, coat, caps=(.010, .006))

masses.muscle(m, 'Muscles', 'Body', .915, -.375, .205, .160, .036, [{'Hips': .5, 'Thigh.L': .5}] * 3, lambda c, n, i: (WARM if n[1] > .35 else DUN if n[1] > -.2 else SHADE, 1), tilt=-14)
# short ragged brush along the neck, then the forelock
line = np.array([(.350, 1.162), (.400, 1.180), (.470, 1.248), (.545, 1.343), (.622, 1.438), (.695, 1.515), (.742, 1.548)]); far = np.r_[0, np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))]
base = [{'Chest': 1}, mix('Chest', 'Neck', .4), {'Neck': .85, 'Neck2': .15}, mix('Neck', 'Neck2', .6), mix('Neck2', 'Head', .25), mix('Neck2', 'Head', .75), {'Head': 1}]
hair, hold = [], []
for i, u in enumerate(np.linspace(0, 1, 11)):
    s = u * far[-1]; k = min(int(np.searchsorted(far, s, 'right')) - 1, 5); g = (s - far[k]) / (far[k + 1] - far[k]); at = line[k] * (1 - g) + line[k + 1] * g; d = line[k + 1] - line[k]; d /= np.linalg.norm(d); up = np.array([-d[1], d[0]])
    high = np.interp(u, (0, .12, .45, .85, 1), (.012, .075, .110, .105, .050)) * (1.12 if i % 2 else .92) + m.rng.uniform(-.004, .004); w = np.interp(u, (0, .2, 1), (.018, .032, .026))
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
ear = [(0, .026, .022, .30, 0), (.075, .052, .042, .62, .004), (.180, .072, .048, .66, .004), (.280, .064, .038, .62, -.006), (.355, .038, .022, .55, -.018), (.410, 0, 0, 0, -.026)]  # along, half width, depth, fold, bent back
root, up = np.array(on(.022, -.004, .046)), np.array([.46, .86, -.22]); up /= np.linalg.norm(up); f = np.array([.38, 0, .92]); f -= up * (f @ up); f /= np.linalg.norm(f); r = np.cross(up, f)
rows = [[root + up * a + f * (b - d), root + up * a + f * b + r * w, root + up * a + f * (b - d * q), root + up * a + f * b - r * w] if w else [root + up * a + f * b] for a, w, d, q, b in ear]
m.shell('Ears', rows, [{'Head': .5, 'Ear.L': .5}] + [{'Ear.L': 1}] * 5, lambda c, n, i: ((CROSS * 1.15 if i > 2 else DUN) if n @ f < .1 else CROSS * 1.5 if i > 3 else INNER * (.62, .80, .86, .66)[i], 1), mirror=True)

hang = [(1.090, -.560, .030, .030), (1.030, -.612, .024, .022), (.900, -.634, .017, .016), (.760, -.632, .015, .014), (.700, -.632, .036, .032), (.590, -.640, .062, .056), (.470, -.640, .044, .040)]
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


# ---- movement

HOME = dict(neck=(15,), neck2=(7,), head=(-4,), tail=(-4,), ears=(24, 24))     # the neck is carried low, the big head hangs from it, the ears lean apart
MOUTH, BITE = there(.485, -.072, 0.), (0., .7042, 1.362)                      # where the mouth is at the bite and at both calls, from the rules
CALLS = ((0., 1.325, 1.1881), (0., 1.1753, 1.2429))
SOFT = dict(Belly=(9, 9), Tail2=(12, -12))


def dozing():
    """It sleeps on three legs with the head sinking, wakes with a jerk, sends each ear round on its own like a sail, and shakes the head until the ears slap."""
    rest = dict(at=(.016, -.010, 0), hips=(0, 0, 3.4), spine=(0, 0, -2.4), RH=(0, 0, .02, 40))
    keys = [(0, dict(ears=(24, 24))), (.6, rest | dict(neck=(22, 1), neck2=(8, 0), head=(0, 0), ears=(40, 36), jaw=(3,))), (1.45, rest | dict(neck=(34, 2), neck2=(10, 1), head=(6, 0, 3), ears=(58, 54), jaw=(7,))), (1.62, rest | dict(neck=(8, -2), neck2=(4, 0), head=(-6, 0), ears=(-10, -10), jaw=(1,))), (2.0, dict(neck=(8, 5), neck2=(5, 8), head=(-5, 8), ears=(-10, 62))), (2.35, dict(ears=(64, -10), neck=(8, 6), neck2=(5, 9), head=(-5, 9))), (2.7, dict(ears=(-8, 40), at=(.016, -.010, 0), RH=(0, 0, .02, 40))),
            (2.95, dict(at=(-.016, -.010, 0), hips=(0, 0, -3.4), spine=(0, 0, 2.4), RH=(0,) * 6, LH=(0, 0, .02, 40), neck=(22, 0), neck2=(8, 0), head=(0, 0), ears=(44, 44))), (3.5, dict(neck=(22, 0), neck2=(8, 0), head=(0, 0), ears=(48, 48), tail=(-4, 0))), (3.7, dict(neck=(14, -4), neck2=(6, -5), head=(-5, -5), ears=(20, 30), tail=(12, 16), tail2=(4, 24))), (3.95, dict(tail=(12, -16), tail2=(4, -26))), (4.2, dict(tail=(-2, 0), tail2=(0, 4), ears=(10, 60))), (4.55, dict(at=(-.012, -.008, 0), hips=(0, 0, -2.4), spine=(0, 0, 1.6), LH=(0, 0, .02, 30), neck=(16, -3), ears=(30, 16))), (5., dict(LH=(0,) * 6))]
    return prowl.play(keys, 5., shake=[('head', (0, 3, 20), 5., 2.95, 3.5), ('ears', (26, -26), 5., 2.98, 3.5), ('neck', (0, 5, 0), 5., 2.95, 3.5)], home=HOME, loop=True)


def munching():
    """It eats what there is: the head stays down and the big jaw grinds from side to side; one step on, and on it goes."""
    low = dict(at=(0, -.012, .01), hips=(2, 0, 0), spine=(2, 0), chest=(5, 0, 0), neck=(76, 0), neck2=(34, 0), head=(-66, 0, 0), LF=(0, 0, .11, 0, 0, -5), RF=(0, 0, -.07, 4, 0, 3), LH=(0, 0, -.03), RH=(0, 0, .04), ears=(30, 30), jaw=(4,), tail=(-4, 0))
    rip = lambda t, m: [(t, dict(neck=(76, 6 * m), neck2=(34, 5 * m), head=(-66, 2 * m, 4 * m), jaw=(12,))), (t + .10, dict(jaw=(2,))), (t + .24, dict(neck=(71, 6 * m), neck2=(30, 5 * m), head=(-52, 0, 6 * m)))]
    grind = lambda t, n, m: [(t + .19 * i, dict(jaw=((2, 9)[i % 2], 0, (7, -7)[i % 2]), ears=(30 + 8 * (i % 2), 38 - 8 * (i % 2)))) for i in range(n)]
    keys = [(0, low)] + rip(.2, 1) + [(.62, dict(neck=(73, 3), neck2=(33, 3), head=(-58, 0, 3)))] + grind(.66, 5, 1) + rip(1.75, -1) + [(2.15, dict(neck=(73, -4), neck2=(33, -4), head=(-58, 0, -3)))] + grind(2.2, 7, -1) + [(2.6, dict(tail=(10, 14), tail2=(2, 22))), (2.85, dict(tail=(10, -14), tail2=(2, -22))), (3.1, dict(tail=(-4, 0), tail2=(0, 0))), (3.72, low), (4., low)]
    return prowl.play(keys, 4., loop=True)


WALK, RUN = (1.142, 28), (2.22, 14)


def plodding():
    """Short and choppy: the feet hardly leave the ground, fore and hind foot of a side almost meet, and the heavy head nods down on each step while the ears swing after it."""
    sp = herd.spans(28, 18 / 28, 0, .5, .18, .68); n = lambda a, x, y: [(a, x), (a + .25, y), (a + .5, x), (a + .75, y)]
    return prowl.gait(style, *WALK, sp, (.080, .070), dict(at=n(.08, (0, -.058, .010), (0, -.030, -.010)), hips=[(.05, (1, -2, 2.6)), (.30, (-1, 0, 0)), (.55, (1, 2, -2.6)), (.80, (-1, 0, 0))], chest=[(.20, (1, -1.5, 2)), (.70, (1, 1.5, -2))], neck=n(.22, (31, 0), (15, 0)), neck2=n(.26, (12, 0), (3, 0)), head=n(.28, (4, 0), (-14, 0)),
        ears=[(.05, (12, 22)), (.30, (50, 58)), (.55, (22, 12)), (.80, (58, 50))], jaw=[(0, (2,))], tail=[(.1, (-4, -5)), (.6, (-4, 5))], tail2=[(.25, (0, -10)), (.75, (0, 10))], belly=[(.15, (2, 0, -3)), (.65, (2, 0, 3))]), reach=dict(LF=.035, RF=.035, LH=.02, RH=.02), wide=dict(LF=-.02, RF=-.02, LH=-.02, RH=-.02), back=((26, 50), (24, 40)), blade=8., fold=44)


def jogging():
    """It does not gallop, it trots as fast as it can: two feet and two feet across, stiff, a hop between, head up, ears flat back and flapping."""
    sp = herd.spans(14, 5 / 14, 0, .5, .5, 0); two = lambda a, x, y: [(a, x), (a + .25, y), (a + .5, x), (a + .75, y)]
    return prowl.gait(style, *RUN, sp, (.17, .15), dict(at=two(.16, (0, -.085, .005), (0, -.012, -.005)), hips=[(.18, (-1, -2, 1.5)), (.43, (2, 0, 0)), (.68, (-1, 2, -1.5)), (.93, (2, 0, 0))], chest=[(.2, (0, 2, -1)), (.7, (0, -2, 1))], neck=two(.24, (18, 0), (4, 0)), neck2=two(.28, (8, 0), (0, 0)), head=two(.30, (-14, 0), (-24, 0)), jaw=two(.2, (9,), (4,)),
        ears=[(.0, (56, 70)), (.25, (76, 80)), (.5, (70, 56)), (.75, (80, 76))], tail=[(.2, (26, 8)), (.7, (26, -8))], tail2=two(.35, (10, 0), (-14, 0)), belly=two(.22, (-6, 0), (5, 0))), reach=dict(LF=.015, RF=.015, LH=.05, RH=.05), wide=dict(LF=-.02, RF=-.02, LH=-.02, RH=-.02), back=((32, 74), (28, 56)), blade=11., brief=(3, 3), fold=64, peak=(.42, .42))


def hopping():
    """It would rather not. It stops short, nose down to the thing, and then goes over it much too high from all fours, legs hanging, and lands like a sack."""
    dangle = lambda y, z, p, f: (0, y, z, p, f)
    keys = [(.10, dict(at=(0, -.02, -.04), neck=(34, 0), neck2=(12, 0), head=(-6, 0), ears=(-12, -12))), (.24, dict(at=(0, -.135, -.03), hips=(-3, 0, 0), spine=(7, 0), chest=(3, 0, 0), neck=(8, 0), neck2=(4, 0), head=(-10, 0), ears=(30, 30), **herd.NONE)), (.3667, dict(at=(0, .085, .02), hips=(-9, 0, 0), spine=(2, 0), neck=(-6, 0), neck2=(0, 0), head=(-14, 0), ears=(80, 80), jaw=(8,), LF=dangle(.13, .02, 60, 50), RF=dangle(.12, .0, 58, 46), LH=dangle(0, 0, 36, 0), RH=dangle(0, 0, 36, 0))),
            (.51, dict(at=(0, .240, .02), hips=(4, 0, 0), spine=(8, 0), chest=(4, 0, 0), neck=(8, 0), ears=(20, 20), tail=(30, 0), LF=dangle(.27, .05, 60, 70), RF=dangle(.26, .02, 60, 70), LH=dangle(.27, .02, 70, -8), RH=dangle(.25, -.02, 70, -8))), (.6667, dict(at=(0, .015, .01), hips=(3, 0, 0), spine=(3, 0), chest=(0, 0, 0), neck=(4, 0), LF=dangle(.02, .06, 0, 0), RF=dangle(0, .03, 0, 0), LH=dangle(.03, .04, 10, 0), RH=dangle(.02, .02, 10, 0))), (.78, dict(at=(0, -.130, .02), hips=(1, 0, 0), spine=(6, 0), chest=(5, 0, 0), neck=(42, 0), neck2=(14, 0), head=(4, 0), ears=(70, 70), tail=(-6, 0), LF=(0, 0, .06), RF=(0, 0, .03), LH=(0, 0, .04), RH=(0, 0, .02))), (.90, dict(at=(0, -.01, 0), hips=(0, 0, 0), neck=(6, 0), neck2=(4, 0), head=(-8, 0), ears=(10, 10), LF=(0, .03, .03, 14, 16), LH=(0, .02, .02, 10))), (1., dict(**herd.NONE))]
    return prowl.play(keys, 1., home=HOME)


def snapping():
    """No show: ears down, the neck shoots out flat from where it is, the yellow teeth close, and it is back in its place as if nothing had been."""
    e = .44; keys = [(.12, dict(ears=(78, 78))), (.30, dict(at=(0, -.070, -.090), hips=(-4, 0, 0), spine=(4, 0), chest=(2, -3, 0), neck=(20, -9), neck2=(20, -5), head=(8, 0, -4), jaw=(3,), LF=(0,) * 6, RF=(0,) * 6)), (e, dict(at=(0, -.06, .10), hips=(2, 0, 0), chest=(5, 0, 0), spine=(-2, 0), neck=(34, 0), neck2=(-2, 0), head=(-36, 0, 0), jaw=(27,), LF=(0,) * 6, tail=(16, 0))), (.50, dict(jaw=(1,), neck=(37, 0), head=(-34, 0, 5))), (.62, dict(at=(0, -.05, .02), neck=(30, 6), neck2=(6, 4), head=(-10, 4, 14), jaw=(4,), tail=(-4, 0))), (.82, dict(at=(0, -.01, 0), chest=(0, 0, 0), hips=(0, 0, 0))), (.95, dict(ears=(50, 50))), (1.0667, dict(ears=(24, 24)))]
    return prowl.play(herd.sure(style, keys, e, 'Head', MOUTH, BITE, HOME), 1.0667, home=HOME)


def refusing():
    """No. Forefeet planted out in front, weight on the haunches, the head goes from side to side and the ears with it, and one hind foot stamps."""
    base = dict(at=(0, -.075, -.070), hips=(-6, 0, 0), spine=(4, 0), chest=(3, 0, 0), neck=(28, 0), neck2=(10, 0), head=(-8, 0), ears=(66, 66), jaw=(4,), tail=(-8, 0), LF=(.05, 0, .13, 0, 0, -10), RF=(.05, 0, .10, 0, 0, -9), LH=(.03, 0, .06), RH=(.03, 0, .03)); no = lambda t, m: (t, dict(neck=(27, 9 * m), neck2=(9, 13 * m), head=(-8, 14 * m, 6 * m), chest=(3, 2 * m, 0), ears=(66 - 16 * m, 66 + 16 * m)))
    stamp = [(1.38, dict(LH=(.03, 0, .06))), (1.50, dict(LH=(.03, .10, .07, 34), hips=(-5, 0, 3))), (1.60, dict(LH=(.03, 0, .06), at=(0, -.085, -.07), tail=(6, 14))), (1.75, dict(tail=(-8, -8)))]
    return prowl.play(sorted([(0, base), no(.25, 1), no(.55, -1), no(.85, 1), no(1.12, -.7), (1.40, base), (2., base)] + stamp, key=lambda k: k[0]), 2., loop=True)


def cringing():
    """It makes itself small: tail in, back up, head down between the shoulders, ears flat."""
    keys = [(.09, dict(at=(-.020, -.060, .015), hips=(6, 0, -2), spine=(11, 0), chest=(5, 4, 0), neck=(30, 12), neck2=(18, 8), head=(-2, 6, 10), jaw=(10,), ears=(84, 84), tail=(-16, 0), tail2=(-14, 0), **herd.NONE)), (.24, dict(at=(-.024, -.085, .0), hips=(5, 0, -1), spine=(9, 0), chest=(5, 2, 0), neck=(34, 7), neck2=(16, 4), head=(-4, 3, 4), jaw=(3,), RH=(0, .03, .02, 16))), (.38, dict(at=(-.01, -.02, 0), RH=(0,) * 6, spine=(3, 0), ears=(60, 60))), (.5333, dict(ears=(24, 24)))]
    return prowl.play(keys, 16 / 30, home=HOME)


def flopping():
    """All four legs go apart at once and it lands on its belly like a table whose legs break; there it stays a moment, astonished, before it tips over."""
    keys = [(.10, dict(at=(0, .012, -.01), neck=(-4, 0), neck2=(0, 0), head=(-14, 0, 6), jaw=(18,), ears=(-14, -14), **herd.NONE)), (.30, dict(at=(0, -.17, .01), hips=(2, 0, 0), spine=(3, 0), neck=(20, 4), neck2=(6, 2), head=(-14, 0, -5), ears=(20, 60), jaw=(8,), LF=(.09, 0, .10, 0, 0, -10), RF=(.10, 0, .04, 0, 0, -6), LH=(.08, 0, -.06, 20), RH=(.09, 0, -.02, 16))), (.48, dict(at=(0, -.345, .02), hips=(3, 0, 1), tail=(26, 0), tail2=(30, 0), spine=(4, 0), chest=(2, 0, 0), neck=(46, 4), neck2=(10, 2), head=(-30, 0, 0), ears=(84, 84), jaw=(3,), LF=herd.kneel(.9), RF=herd.kneel(.9), LH=(.05, 0, .06, 30), RH=(.05, 0, .06, 30))), (.62, dict(at=(0, -.372, .02), hips=(3, 0, -3), neck=(38, 5), ears=(50, 50))), (.76, dict(at=(.01, -.372, .02), hips=(3, 0, -9), neck=(34, 6), ears=(40, 60)))]
    return herd.dying(keys, (.72, 1.22), home=HOME, limp=2.2, after=lambda p, t: p.add(Neck=(-6 * bump(t, .92, 1.29), 0), Tail=(0, 10 * bump(t, .9, 1.29))))


def rousing():
    """Up in front, and there it sits like a dog and thinks it over; then the behind comes too."""
    def more(p, t, T): p.add(Neck=(9 * bump(t, .75, 1.65), 10 * bump(t, .85, 1.55)), Head=(0, 10 * bump(t, .9, 1.5), 0), Tail=(0, 14 * bump(t, 1.7, T)), **{'Ear.L': (0, 0, 20 * bump(t, .8, 1.2)), 'Ear.R': (0, 0, -20 * bump(t, 1.1, 1.5))})
    return herd.getting(four.rising_front, ((0, 0), (.45, .30), (.78, .52), (1.42, .60), (1.78, .80), (2.02, .93), (2.3, 1)), more)


def lashing():
    """Nothing gives it away but the ears. Croup up, both hind hooves out as one, short and hard; and once more, smaller, so that it is understood."""
    e = four.KICK; out = lambda y, z, p, f: (-.02, y, z, p, f)
    keys = [(.12, dict(ears=(84, 84))), (.33, dict(at=(0, -.050, .02), hips=(-2, 0, 0), spine=(8, 0), chest=(3, 0, 0), neck=(44, 0), neck2=(14, 0), head=(-6, 0), tail=(-12, 0), LH=(0,) * 6, RH=(0,) * 6)), (.38, dict(at=(0, .01, .03), hips=(6, 0, 0), LH=(0, 0, 0, 34), RH=(0, 0, 0, 34))), (.45, dict(at=(0, .180, .04), hips=(19, 0, 0), spine=(3, 0), chest=(-2, 0, 0), neck=(58, 0), LH=out(.38, .08, 82, -12), RH=out(.38, .08, 82, -12))),
            (e, dict(at=(0, .275, -.020), hips=(33, 0, 0), spine=(-6, 0), chest=(-10, 0, 0), neck=(62, 0), neck2=(8, 0), head=(-22, 0), jaw=(14,), tail=(48, 0), tail2=(-8, 0), LH=out(.804, -.662, 110, 0), RH=out(.79, -.65, 110, 0))), (.59, dict(at=(0, .265, -.015), hips=(31, 0, 0), LH=out(.77, -.58, 106, 0), RH=out(.76, -.58, 106, 0))), (.72, dict(at=(0, .06, .02), hips=(9, 0, 0), spine=(4, 0), chest=(-2, 0, 0), neck=(36, 0), head=(-14, 0), tail=(30, 0), LH=out(.20, .02, 50, -12), RH=out(.20, .02, 50, -12))), (.80, dict(at=(0, -.075, .02), hips=(-2, 0, 0), spine=(7, 0), chest=(2, 0, 0), neck=(34, 0), LH=(0,) * 6, RH=(0,) * 6)),
            (.93, dict(at=(0, .06, .0), hips=(13, 0, 0), spine=(-1, 0), chest=(-3, 0, 0), neck=(44, 0), tail=(30, 0), LH=out(.34, -.28, 86, -6), RH=out(.32, -.26, 84, -6))), (1.06, dict(at=(0, -.045, .01), hips=(-1, 0, 0), spine=(3, 0), chest=(1, 0, 0), neck=(16, 12), neck2=(6, 10), head=(-4, 10), jaw=(2,), tail=(-4, 0), LH=(0,) * 6, RH=(0,) * 6)), (1.2, dict(at=(0, -.005, 0), neck=(12, 14), neck2=(6, 14), head=(-4, 12), ears=(20, 70))), (1.4, dict(ears=(24, 24)))]
    return prowl.play(keys, 1.4, home=HOME)


def bracing():
    """Four posts: the forefeet go out in front one after the other, the behind sinks, the neck is stretched flat as if someone pulled at the halter, and there it stays."""
    a, b = four.STAND; steps = [('RF', .04, .18, .06, .17, .07), ('LF', .17, .33, .06, .20, .07), ('RH', .08, .22, .05, .10, .05), ('LH', .20, .35, .05, .12, .05), ('LF', 2.40, 2.54, 0, 0, .06), ('RF', 2.52, 2.66, 0, 0, .06), ('LH', 2.42, 2.56, 0, 0, .05), ('RH', 2.54, 2.68, 0, 0, .05)]
    still = dict(at=(0, -.135, -.075), hips=(-9, 0, 0), spine=(5, 0), chest=(4, 0, 0), neck=(43, 0), neck2=(-8, 0), head=(-40, 0), ears=(86, 86), jaw=(5,), tail=(-14, 0), tail2=(-10, 0), belly=(0, 0)); pull = lambda t, m: (t, still | dict(at=(.012 * m, -.140, -.082), neck=(42, 4 * m), head=(-40, 3 * m, 4 * m), belly=(4, 0)))
    keys = [(.12, dict(ears=(70, 70))), (a, still), (.9, still | pull(.9, 1)[1]), (1.4, still | pull(1.4, -1)[1]), (1.9, still | pull(1.9, .7)[1]), (b, still | dict(belly=(0, 0))), (2.58, dict(at=(0, -.03, -.01))), (2.7333, {})]
    return prowl.play(keys, 82 / 30, steps, home=HOME)


def braying():
    """It breathes in with the whole body, the ribs swell and the neck goes up; then the mouth opens as far as it will go and it shouts, once in and once out, tail pumping."""
    a, b = four.CALL; keys = [(.26, dict(at=(0, -.045, -.045), hips=(-3, 0, 0), spine=(5, 0), chest=(4, 0, 0), neck=(24, 0), neck2=(14, 0), head=(-2, 0), ears=(8, 8), jaw=(2,), belly=(-6, 0), tail=(-6, 0), **herd.NONE)), (a, dict(at=(0, -.03, .02), hips=(2, 0, 0), spine=(-3, 0), chest=(-4, 0, 0), neck=(0, 0), neck2=(-10, 0), head=(-40, 0), ears=(66, 66), jaw=(30,), belly=(9, 0), tail=(28, 0), tail2=(16, 0))), (.72, dict(jaw=(24,), belly=(5, 0), head=(-42, 0, 3))), (.88, dict(at=(0, -.045, -.030), hips=(-3, 0, 0), spine=(5, 0), chest=(1, 0, 0), neck=(6, 0), neck2=(-2, 0), head=(-30, 0), jaw=(7,), belly=(-7, 0), tail=(0, 0), tail2=(0, 0))),
              (b, dict(at=(0, -.05, .04), hips=(3, 0, 0), spine=(-2, 0), chest=(2, 0, 0), neck=(16, 0), neck2=(-6, 0), head=(-42, 0), jaw=(34,), ears=(80, 80), belly=(11, 0), tail=(32, 0), tail2=(20, 0))), (1.40, dict(jaw=(27,), belly=(4, 0), head=(-40, 0, -4), at=(0, -.045, .03))), (1.62, dict(at=(0, -.02, 0), hips=(0, 0, 0), jaw=(6,), neck=(26, 0), neck2=(8, 0), head=(-8, 0), belly=(0, 0), tail=(0, 0), ears=(50, 50))), (1.9, dict(ears=(24, 24)))]
    keys = herd.sure(style, keys, a, 'Head', MOUTH, CALLS[0], HOME); keys = herd.sure(style, keys, b, 'Head', MOUTH, CALLS[1], HOME)
    return prowl.play(keys, 1.9, shake=[('jaw', (2.5, 0, 0), 11., .42, .82), ('jaw', (2.5, 0, 0), 11., 1.04, 1.50)], home=HOME)


def clips(s):
    more = {k: v[3] for k, v in four.equids(s).items()}
    return herd.soften(dict(Standing=(dozing(), 151, True, {}), Eating=(munching(), 121, True, {}), Walking=plodding(), Running=jogging(), Leaping=(hopping(), 31, False, more['Leaping']), Striking=(snapping(), 33, False, more['Striking']), Casting=(refusing(), 61, True, {}), Hurt=(cringing(), 17, False, {}), Falling=(flopping(), 40, False, {}),
                            Rising=(herd.homing(rousing(), HOME, 0, .3), 70, False, {}), Kick=(lashing(), 43, False, more['Kick']), Brace=(bracing(), 83, False, more['Brace']), Bray=(braying(), 58, False, more['Bray'])), SOFT)


rig = Rig(J, four.legs(FRONT, HIND))
style = four.Style(size=1.15, rig=rig, walk=(1.142, 28, 18 / 28, .085), run=(2.22, 14, .3496, .1487), drop=(.0438, .0542), graze=(11, 76, 40, -76), dead=((0, 0, 0), (0, 2, 0), (14, 0, 20)), lift=.20, ear=.9, tall=True, calm=.55, nod=1.5, carry=(13, 5, -9), tugs=(.12, .40, .60, .78), tail=-.5, flop=(16, 3), reach=(.035, .02))
anchors = {'Cast.L': ('Head', there(.44, -.04, .060)), 'Cast.R': ('Head', there(.44, -.04, -.060)), 'Mouth': ('Head', there(.485, -.072, 0.)), 'Back': ('Spine', (0, 1.140, -.12)), 'Seat': ('Spine', (0, 1.130, .06)), 'HeadTop': ('Head', (0, 1.88, .72)),
           'Hoof.L': ('Foot.L', (.108, .02, -.480)), 'Hoof.R': ('Foot.R', (-.108, .02, -.480))}
finish.build(HERE, 'donkey', m, rig, clips, style, anchors, dict(height=1.6, shoulder=1.15, radius=.38, mass=160), held=('Lids', 'Teeth', 'Mane', 'Forelock', 'Nostrils', 'Tail'))
