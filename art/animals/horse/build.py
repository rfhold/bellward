"""Riding horse, a bay. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Long neck that grows out of high withers, dark mane fallen to the right, full dark tail, round croup, deep chest over a drawn-up flank, fine black legs, short ears."""
import pathlib
import sys
from math import cos, radians, sin

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import finish
import four
import mount
import masses
import herd
import prowl
from motion import K, bump, smooth
from rig import Rig
from shape import Model, color, mix, oval, ring

BAY, WARM, SHADE, BELLY, HAIR, BLACK = color(120, 72, 46), color(139, 88, 57), color(94, 57, 39), color(104, 68, 47), color(47, 36, 30), color(50, 39, 34)
NOSE, HOOF, EYE, INNER, MOUTH, TEETH, WHITE = color(66, 54, 51), color(62, 54, 48), color(20, 15, 14), color(128, 90, 68), color(74, 44, 42), color(196, 184, 156), color(196, 184, 166)

O, TILT = np.array([1.010, 2.010]), radians(54)  # poll (z, y) and how steep the head hangs


def there(s, h, x=None):
    """Point of the head, s along it from the poll, h above it: (z, y) or (x, y, z)."""
    z, y = O + s * np.array([cos(TILT), -sin(TILT)]) + h * np.array([sin(TILT), cos(TILT)])
    return (z, y) if x is None else (x, y, z)


BIG, LIPS = 1.14, np.array(there(.570, -.086))   # the head is larger than life; it grows about the mouth, so the bite stays where it was
def on(s, h, x=None):
    z, y = LIPS + BIG * (np.array(there(s, h)) - LIPS)
    return (z, y) if x is None else (x * BIG, y, z)


J = {'Hips': (None, (0, 1.245, -.470)), 'Spine': ('Hips', (0, 1.280, -.195)), 'Chest': ('Spine', (0, 1.280, .145)), 'Neck': ('Chest', (0, 1.300, .560)), 'Mane': ('Neck', (0, 1.7, 0.7)), 'Neck2': ('Neck', (0, 1.620, .790)),
     'Head': ('Neck2', on(.030, -.090, 0.)), 'Jaw': ('Head', on(.135, -.125, 0.)), 'Tail': ('Hips', (0, 1.400, -.745)), 'Tail2': ('Tail', (0, 1.020, -.850))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Ear' + s: ('Head', on(.030, .010, m * .050)),
          'Shoulder' + s: ('Chest', (m * .115, 1.380, .345)), 'Upper' + s: ('Shoulder' + s, (m * .165, 1.063, .580)), 'Fore' + s: ('Upper' + s, (m * .158, .874, .398)),
          'Cannon' + s: ('Fore' + s, (m * .142, .489, .437)), 'ForeFoot' + s: ('Cannon' + s, (m * .140, .163, .430)),
          'Thigh' + s: ('Hips', (m * .120, 1.220, -.515)), 'Shin' + s: ('Thigh' + s, (m * .180, .945, -.360)), 'Hock' + s: ('Shin' + s, (m * .140, .593, -.711)), 'Foot' + s: ('Hock' + s, (m * .140, .170, -.658))}
FRONT, HIND = (.140, .541), (.140, -.554)

m = Model(41)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)

BARREL = ((0, 0), (.02, .22), (.11, .62), (.30, .92), (.54, 1), (.79, .80), (.96, .34), (1, 0))
GIRTH = ((0, 0), (.02, .17), (.12, .54), (.30, .88), (.52, 1), (.77, .66), (.95, .28), (1, 0))
CROUP = ((0, 0), (.02, .26), (.10, .66), (.28, .94), (.52, 1), (.78, .74), (.95, .30), (1, 0))
NECK = ((0, 0), (.02, .24), (.14, .58), (.36, .88), (.60, 1), (.82, .82), (.95, .44), (1, 0))
trunk = [((-.770, 1.310), (-.745, 1.050), .078, CROUP), ((-.710, 1.408), (-.710, .930), .188, CROUP), ((-.575, 1.474), (-.575, .870), .254, CROUP), ((-.405, 1.496), (-.395, .856), .268, CROUP), ((-.205, 1.446), (-.195, .836), .250, BARREL), ((.010, 1.402), (.010, .775), .280, BARREL),
         ((.200, 1.424), (.205, .738), .264, GIRTH), ((.330, 1.486), (.355, .742), .230, GIRTH), ((.420, 1.516), (.455, .775), .218, GIRTH), ((.520, 1.530), (.680, .900), .188, GIRTH), ((.615, 1.612), (.795, 1.120), .140, NECK),
         ((.735, 1.748), (.862, 1.340), .106, NECK), ((.855, 1.878), (.930, 1.520), .086, NECK), ((.965, 1.978), (1.010, 1.690), .074, NECK)]
base = [{'Hips': 1}, {'Hips': 1}, {'Hips': 1}, mix('Hips', 'Spine', .25), mix('Hips', 'Spine', .8), mix('Spine', 'Chest', .35), mix('Spine', 'Chest', .8), {'Chest': 1}, {'Chest': 1}, mix('Chest', 'Neck', .4), {'Neck': .85, 'Neck2': .15}, mix('Neck', 'Neck2', .6), mix('Neck2', 'Head', .25), mix('Neck2', 'Head', .75)]
sag = [0] * 14
WIDE, HIGH, LOW = (1.1, 1.18, 1.2, 1.12, 0.88, 0.9, 1.1, 1.3, 1.36, 1.38, 1.3, 1.26, 1.24, 1.2), (0, 0, 0.012, 0.01, 0, 0, 0, 0.01, 0.02, 0.035, 0.045, 0.045, 0.04, 0.02), (0, 0, 0, -0.06, -0.11, -0.06, 0.02, 0.045, 0.04, 0.03, 0.02, 0.01, 0, 0)   # where the mass sits: share of the width, and how far back and belly stand out
trunk = [((a[0], a[1] + u), (b[0], b[1] - d), w * k, out) for (a, b, w, out), k, u, d in zip(trunk, WIDE, HIGH, LOW)]
rows, weights = [], []
for i, (a, b, w, out) in enumerate(trunk):
    r = ring(a, b, w, out); n = len(r); q = []
    for k in range(n):
        j = min(k, n - k); share = sag[i] * max(0., (out[j][0] - .42) / .58) ** .8
        q.append({b_: x * (1 - share) for b_, x in base[i].items()} | ({'Belly': share} if share else {}))
        if i == 4 and j in (3, 4): r[k, 0] *= .92   # hollow of the flank
        if i == 3 and j == 2: r[k] *= (1.08, 1, 1)  # point of the hip
        if i in (7, 8) and 1 < j < 5: r[k, 2] += .045 * (j - 1) / 3
        if i == 9 and j in (4, 5): r[k, 0] *= 1.10  # point of the shoulder
        if 0 < j < n // 2: r[k] += m.rng.uniform(-.005, .005, 3)
    rows.append(r); weights.append(q)


def coat(c, n, i):
    y, z = c[1], c[2]
    if n[1] < -.45 and z < .50: return BELLY, 1
    if i >= 9: return (WARM * .92 if n[1] > .15 else BAY * .88 if n[2] > .5 else BAY * .96), 1
    if n[1] > .80: return BAY * .84, 1  # darker line along the back
    return (WARM if n[1] > .30 else BAY if y > 1.10 else SHADE), 1


m.shell('Body', rows, weights, coat, caps=(.012, .006))

crest = [(.455, 1.525), (.520, 1.560), (.610, 1.650), (.728, 1.786), (.846, 1.914), (.945, 2.010), (1.000, 2.062)]
hold = [{'Chest': 1}, mix('Chest', 'Neck', .4), {'Neck': .85, 'Neck2': .15}, mix('Neck', 'Neck2', .6), mix('Neck2', 'Head', .25), mix('Neck2', 'Head', .75), {'Head': 1}]
strand = lambda c, n, i: (HAIR * (1.45 if n[1] > .5 else (.95, 1.25)[i % 2]), 1)
mount.fall(m, crest, hold, 9, ((0, .10), (.12, .30), (.30, .46), (.60, .46), (.85, .36), (1, .12)), strand, high=.030, thick=.016, slant=-.22, ragged=(.80, .90))
m.shell('Forelock', [[on(s, h, x), on(s + .004, g, x * .7), on(s + .004, g, -x * .6), on(s, h, -x)] for s, h, g, x in ((-.004, -.012, .026, .030), (.060, .000, .038, .032), (.130, .004, .034, .022))] + [[on(.195, .016, -.010)]], {'Head': 1}, flat(HAIR * 1.2, 1))

masses.muscle(m, 'Muscles', 'Body', 1.190, -.500, .270, .215, .050, [{'Hips': .5, 'Thigh.L': .5}] * 3, lambda c, n, i: (WARM if n[1] > .35 else BAY if n[1] > -.2 else SHADE, 1), tilt=-14)
masses.muscle(m, 'Muscles', 'Body', 1.215, .400, .285, .150, .046, [{'Chest': .5, 'Shoulder.L': .5}] * 3, lambda c, n, i: (WARM if n[1] > .35 else BAY if n[1] > -.2 else SHADE, 1), tilt=-20)
masses.drape(m, 'Mane', crest, hold, ((.04, .40, .30, .02, 2, .026), (.50, .84, .50, .16, 2, .062), (.78, 1., .40, .14, 2, .046), (.30, .62, .62, .08, 3, .070)), lambda c, n, i: (HAIR * (1.6 if n[1] > .5 else (1.30, 1.05, .7)[i]), 1), loose='Mane', torn=.15, lift=(.026, .085), seed=4)

SKULL = ((0, 0), (.0, .48), (.18, .96), (.50, 1), (.84, .76), (1, .34), (1, 0))
skull = [((-.020, -.050), (.055, -.180), .050), ((.036, .008), (.105, -.232), .078), ((.118, .017), (.180, -.246), .098), ((.215, .012), (.262, -.212), .088), ((.330, -.004), (.346, -.126), .062), ((.430, -.012), (.436, -.088), .050),
         ((.515, -.006), (.517, -.084), .057), ((.576, -.018), (.568, -.084), .053), ((.604, -.046), (.590, -.084), .036)]


def face(c, n, i):
    under = n @ [0, -cos(TILT), -sin(TILT)]
    if under > .85 and i > 3: return MOUTH, 0
    if i > 5: return NOSE, 1
    if i == 5: return BAY * .4 + NOSE * .5, 1
    if i == 2 and abs(c[0]) < .030 and under < -.6: return WHITE, 1  # star
    if under > .5: return SHADE, 1
    return (WARM if n[1] > .5 else BAY), 1


m.shell('Head', [ring(on(*a), on(*b), w, SKULL) for a, b, w in skull], {'Head': 1}, face, rough=.0015, caps=(0, .004))
JAW = ((0, 0), (0, .92), (.55, 1), (1, .55), (1, 0))
jaw = [((.205, -.105), (.215, -.216), .055), ((.315, -.094), (.320, -.172), .048), ((.414, -.076), (.417, -.136), .042), ((.495, -.070), (.495, -.128), .046), ((.550, -.070), (.546, -.127), .044), ((.580, -.072), (.573, -.112), .030)]
m.shell('Jaw', [ring(on(*a), on(*b), w, JAW) for a, b, w in jaw], {'Jaw': 1}, lambda c, n, i: (MOUTH, 0) if n @ [0, cos(TILT), sin(TILT)] > .8 else (NOSE * (.95 if i > 1 else 1) if i > 1 else SHADE * .8, 1), rough=.001)
for bone, h, d, row in (('Head', -.084, -.014, ((.545, .026), (.565, .020))), ('Jaw', -.086, .013, ((.522, .027), (.542, .024)))):
    m.shell('Teeth', [[on(s, h - d * .5, w), on(s + .002, h + d, w * .9), on(s + .002, h + d, -w * .9), on(s, h - d * .5, -w)] for s, w in row], {bone: 1}, flat(TEETH))
four.patch(m, 'Head', on, [(.214, -.070), (.190, -.085), (.156, -.080), (.132, -.054), (.155, -.036), (.190, -.040)], (.0015, .002), SHADE * .55, 1, 'Lids')
four.patch(m, 'Head', on, [(.201, -.066), (.184, -.074), (.162, -.071), (.147, -.054), (.162, -.045), (.186, -.049)], (.0035, .005), EYE, 0, 'Eyes')
four.patch(m, 'Head', on, [(.556, -.044), (.540, -.052), (.526, -.038), (.540, -.024)], (.002, .0025), NOSE * .4, 0, 'Nostrils')

ear = [(0, .018, .016, .30, 0), (.040, .031, .028, .62, .005), (.090, .033, .028, .66, .009), (.135, .020, .017, .58, .010), (.168, 0, 0, 0, .014)]  # along, half width, depth, fold, bent forward
root, up = np.array(on(.022, -.004, .048)), np.array([.22, .97, .02]); up /= np.linalg.norm(up); f = np.array([.40, 0, .92]); f -= up * (f @ up); f /= np.linalg.norm(f); r = np.cross(up, f)
m.shell('Ears', [[root + up * a + f * (b - d), root + up * a + f * b + r * w, root + up * a + f * (b - d * q), root + up * a + f * b - r * w] if w else [root + up * a + f * b] for a, w, d, q, b in ear],
        [{'Head': .5, 'Ear.L': .5}] + [{'Ear.L': 1}] * 4, lambda c, n, i: ((HAIR * 1.3 if i > 2 else BAY) if n @ f < .1 else INNER * (.55, .75, .80, .5)[i], 1), mirror=True)

swish = lambda c, n, i: (HAIR * ((1.35 if n[1] > .4 else 1.) * (1.12 if i % 2 else .92)), 1)
hang = [(1.415, -.725, .040, .034), (1.385, -.805, .040, .036), (1.250, -.868, .052, .046), (1.020, -.872, .066, .052), (.800, -.866, .064, .048), (.620, -.872, .044, .034)]
down = [mix('Hips', 'Tail', .3), {'Tail': 1}, {'Tail': 1}, mix('Tail', 'Tail2', .5), {'Tail2': 1}, {'Tail2': 1}, {'Tail2': 1}]
m.shell('Tail', [oval(0, y, z, a * 1.55, b * 1.5, 6) for y, z, a, b in hang] + [np.array([[.012, .470, -.880]])], down, swish, rough=.005)
for x, zs, end in ((.072, -.925, .500), (-.078, -.905, .620), (-.010, -.835, .440)):
    mount.lock(m, 'Locks', [(x * .5, 1.160, zs * .985), (x, .960, zs), (x * 1.15, .760, zs), (x * .9, end, zs + .012)], (.044, .058, .038), [mix('Tail', 'Tail2', .3), {'Tail2': 1}, {'Tail2': 1}, {'Tail2': 1}], swish, n=4, flat=.8)


def leg(c, n, i):
    x, y, z = c
    if z < 0 and x > 0 and y < .30: return WHITE * (.95 if y > .18 else .85), 1  # one white sock
    if y > (.62 if z > 0 else .74): return (BAY if y > .96 else BAY * .90 if n[0] * x > -.02 else SHADE), 1
    return (SHADE * .72 if y > (.52 if z > 0 else .60) else BLACK * (1.15 if y > .2 else .95)), 1


fore = [oval(*q) for q in ((.085, 1.390, .350, .035, .060), (.132, 1.245, .395, .062, .118, 6, 12), (.172, 1.065, .458, .072, .126, 6, 6), (.162, .920, .428, .060, .108), (.150, .770, .420, .047, .070), (.144, .605, .436, .034, .045), (.142, .500, .447, .041, .050),
                          (.140, .410, .437, .026, .034), (.140, .250, .432, .024, .031), (.140, .167, .430, .033, .042), (.140, .052, .479, .024, .030))]
m.shell('Legs', fore, [{'Shoulder.L': 1}, {'Shoulder.L': 1}, mix('Shoulder.L', 'Upper.L', .5), {'Upper.L': .55, 'Fore.L': .45}, {'Fore.L': 1}, {'Fore.L': 1}, mix('Fore.L', 'Cannon.L', .5), {'Cannon.L': 1}, {'Cannon.L': 1}, mix('Cannon.L', 'ForeFoot.L', .5), {'ForeFoot.L': 1}], leg, rough=.002, mirror=True)
hind = [oval(*q) for q in ((.065, 1.360, -.515, .030, .065), (.130, 1.235, -.545, .060, .145, 6, 24), (.184, 1.080, -.525, .086, .208, 6, 22), (.176, .930, -.500, .068, .174, 6, 10), (.156, .790, -.590, .051, .116, 6, 14), (.146, .680, -.664, .035, .062, 6, 22), (.141, .590, -.711, .040, .056, 6, 10),
                          (.140, .495, -.694, .029, .038), (.140, .260, -.668, .026, .034), (.140, .175, -.658, .034, .043), (.140, .052, -.614, .024, .030))]
m.shell('Legs', hind, [mix('Hips', 'Thigh.L', .5), {'Thigh.L': 1}, {'Thigh.L': 1}, mix('Thigh.L', 'Shin.L', .5), {'Shin.L': 1}, {'Shin.L': 1}, mix('Shin.L', 'Hock.L', .5), {'Hock.L': 1}, {'Hock.L': 1}, mix('Hock.L', 'Foot.L', .5), {'Foot.L': 1}], leg, rough=.002, mirror=True)
four.hoof(m, FRONT, HIND, .049, .128, .092, flat(HOOF))


# ---- movement

CURL = dict(LF=.55, LH=.40)     # drawn in a little where it lies: a stretched leg would dip into a slope
HOME = dict(neck=(14,), neck2=(5,), head=(-3,), tail=(4,))     # the neck leads and he looks along his nose; any higher and it goes through the hands of a rider
MOUTH, BITE = there(.570, -.086, 0.), (0., .9175, 1.7372)      # where the mouth is at the bite, from the rules
HOOF, STRIKE = (.140, .025, .535), (.1756, 2.033, 1.0501)      # and the left forehoof when he strikes out
SOFT = dict(Mane=(-15, 13), Tail2=(12, -10))


def listening():
    """Never quite at rest: the head goes up to a sound and each ear hears for itself; he blows, shakes the mane out, shifts to the other hind leg and stamps once at the flies."""
    left = dict(at=(.012, -.006, 0), hips=(0, 0, 2.4), spine=(0, 0, -1.6), RH=(0, 0, 0, 34)); right = dict(at=(-.012, -.006, 0), hips=(0, 0, -2.4), spine=(0, 0, 1.6), LH=(0, 0, 0, 34))
    keys = [(0, dict(ears=(0, 0))), (.50, left | dict(neck=(20, -5), neck2=(6, -4), head=(-5, -4), ears=(0, 26), tail=(4, 0))), (.78, dict(neck=(5, 6), neck2=(2, 8), head=(-4, 8), ears=(-8, -8))), (1.10, dict(neck=(5, 11), neck2=(2, 13), head=(-3, 12), ears=(-8, -8))), (1.55, dict(neck=(6, 11), neck2=(2, 13), head=(-2, 12), ears=(-8, 30), tail=(3, 0), tail2=(0, 0))), (1.72, dict(tail=(9, 14), tail2=(4, 24))), (1.95, dict(tail=(9, -14), tail2=(4, -26))), (2.20, dict(tail=(4, 4), tail2=(0, 8), ears=(-6, -8))),
            (2.35, left | dict(neck=(12, 0), neck2=(4, 0), head=(-4, 0), ears=(10, 10))), (2.62, right | dict(neck=(20, 0), neck2=(8, 0), head=(-8, 0), RH=(0,) * 6, ears=(26, 26))), (3.05, dict(neck=(20, 0), neck2=(7, 0), head=(-10, 0))), (3.30, dict(neck=(10, -8), neck2=(4, -9), head=(-3, -8), ears=(-6, -8))), (3.85, dict(neck=(10, -11), neck2=(4, -12), head=(-3, -11), ears=(24, -8))), (3.98, right | dict(RF=(0,) * 6)), (4.10, dict(RF=(0, .13, .05, 40, 46))), (4.20, dict(RF=(0, .10, .04, 24, 34))), (4.27, dict(RF=(0,) * 6)), (4.55, right | dict(neck=(13, -5), neck2=(5, -5), head=(-3, -4), ears=(8, 4))), (5.0, dict(LH=(0,) * 6))]
    return prowl.play(keys, 5., shake=[('head', (0, 2, 13), 5.5, 2.58, 3.10), ('neck', (0, 7, 0), 5.5, 2.55, 3.05)], home=HOME, loop=True)


def grazing():
    """He tears the grass off with short jerks to the side and goes on by a step; once the head comes up, chewing, because he heard something."""
    low = dict(at=(0, -.022, .02), hips=(2, 0, 0), spine=(2, 0), chest=(7, 2, 0), neck=(89, 5), neck2=(34, 3), head=(-76, 0, 3), LF=(0, 0, .13, 0, 0, -5), RF=(0, 0, -.08, 4, 0, 3), LH=(0, 0, -.03), RH=(0, 0, .05), ears=(12, 12), jaw=(4,), tail=(2, 0))
    tear = lambda t, m: [(t, dict(jaw=(3,), neck=(89, 5 * m), head=(-76, 0, 3 * m))), (t + .13, dict(neck=(85, -7 * m), neck2=(31, -5 * m), head=(-66, -4 * m, -9 * m))), (t + .30, dict(neck=(89, 3 * m), neck2=(34, 2 * m), head=(-76, 0, 2 * m), jaw=(8,)))]
    keys = [(0, low)] + tear(.25, 1) + tear(.68, -1) + [(1.12, dict(LF=(0, 0, .13, 0, 0, -5))), (1.35, low | dict(chest=(4, 0, 0), jaw=(3,))), (1.72, dict(neck=(22, 9), neck2=(8, 9), head=(2, 9, 0), at=(0, -.010, -.01), chest=(1, 1, 0), ears=(-8, -8), tail=(3, 0), tail2=(0, 0)))] + [(1.80 + .13 * i, dict(jaw=((1, 7)[i % 2], 0, (3, -3)[i % 2]))) for i in range(7)] + [(2.30, dict(neck=(20, 11), neck2=(7, 12), head=(3, 11, 0), ears=(-8, 20), tail=(8, 13), tail2=(3, 22))), (2.52, dict(tail=(7, -10), tail2=(3, -20))), (2.95, low | dict(neck=(80, 6)))] + tear(3.30, 1) + [(3.8, low | dict(tail2=(0, 0))), (4., low)]
    return prowl.play(keys, 4., loop=True)


WALK, RUN = (1.142, 32), (3.11, 14)


def striding():
    """Four even beats on long legs. The hip drops on the leg that swings, the neck pushes against every foreleg that lands, and the tail swings from hock to hock."""
    sp = herd.spans(32, 20 / 32, 0, .5, .25, .75); two = lambda a, x, y, *o: [(a, x), (a + .25, y), (a + .5, o[0] if o else x), (a + .75, o[1] if o else y)]
    return prowl.gait(style, *WALK, sp, (.105, .080), dict(at=[(.06, (.0, -.058, .006)), (.31, (.014, -.036, -.004)), (.56, (.0, -.058, .006)), (.81, (-.014, -.036, -.004))], hips=[(.05, (.8, -3.5, 1.0)), (.31, (-.8, 0, 3.4)), (.55, (.8, 3.5, -1.0)), (.81, (-.8, 0, -3.4))], spine=[(.05, (0, 3, 0)), (.31, (0, 0, -2)), (.55, (0, -3, 0)), (.81, (0, 0, 2))],
        chest=[(.30, (.8, -3, .6)), (.56, (-.6, 0, 1.8)), (.80, (.8, 3, -.6)), (.06, (-.6, 0, -1.8))], neck=[(.02, (17, 1)), (.27, (5, 2)), (.52, (17, -1)), (.77, (5, -2))], neck2=[(.08, (8, 1)), (.33, (1, 2)), (.58, (8, -1)), (.83, (1, -2))], head=[(.10, (-11, 0, 1)), (.36, (-1, -2, 0)), (.60, (-11, 0, -1)), (.86, (-1, 2, 0))],
        ears=[(.1, (12, 4)), (.6, (2, 14))], tail=[(.05, (6, -7)), (.55, (6, 7))], tail2=[(.18, (3, -11)), (.68, (3, 11))]), reach=dict(LF=.045, RF=.045, LH=.03, RH=.03), wide=dict(LF=-.03, RF=-.03, LH=-.03, RH=-.03), out=dict(LH=.03, RH=.03), back=((28, 58), (24, 44)), blade=9.)


def galloping():
    """Hind, hind, fore, fore, and then all four are gathered under him in the air. The croup drops and drives, the neck is thrown out with each forefoot and comes up again; mane and tail lie on the wind."""
    sp = herd.spans(14, 3 / 14, 0, .14, .43, .57)
    return prowl.gait(style, *RUN, sp, (.24, .21), dict(at=[(.05, (0, -.075, .012)), (.28, (0, -.100, .0)), (.55, (0, -.068, -.012)), (.75, (0, -.045, -.004)), (.92, (0, -.022, .008))], hips=[(.06, (-7.5, 0, 1.5)), (.30, (1, 0, 0)), (.60, (7.5, 0, -1.5)), (.86, (.5, 0, 0))], spine=[(.10, (2.5, 0)), (.42, (-2.5, 0)), (.90, (6, 0))], chest=[(.12, (1.5, 0, -1.5)), (.45, (-1, 0, 0)), (.70, (0, 0, 1.5)), (.92, (3, 0, 0))],
        neck=[(.02, (14, 0)), (.30, (18, 0)), (.60, (37, 0)), (.84, (24, 0))], neck2=[(.10, (4, 0)), (.40, (2, 0)), (.68, (13, 0))], head=[(.08, (-17, 0, 1)), (.38, (-15, 0, 0)), (.66, (-29, 0, -1))], jaw=[(0, (3,)), (.5, (6,))], ears=[(.1, (34, 30)), (.6, (24, 28))], tail=[(.15, (44, 3)), (.65, (58, -3))], tail2=[(.35, (8, 5)), (.85, (30, -5))]),
        reach=dict(LF=.01, RF=.04, LH=.07, RH=.08), wide=dict(LF=-.034, RF=-.034, LH=-.034, RH=-.034), back=((36, 88), (32, 74)), blade=12., brief=(3, 3), fold=78, peak=(.42, .42))


def jumping():
    """He sinks on the hocks with the head up, looks at it, goes off both hind legs and pulls the knees to the chin; in the air the neck reaches out and the back is round; he lands on one forefoot after the other and steps away from under himself."""
    tuck = lambda y, z, p, f: (0, y, z, p, f, -10); keys = [(.16, dict(at=(0, -.085, -.035), hips=(-3, 0, 0), spine=(4, 0), chest=(0, 0, 0), neck=(-12, 0), neck2=(8, 0), head=(6, 0), ears=(-6, -6), tail=(-4, 0), LF=(0,) * 6, RF=(0,) * 6)), (.26, dict(at=(0, -.050, -.01), hips=(-19, 0, 0), spine=(-2, 0), chest=(-3, 0, 0), neck=(-8, 0), LF=tuck(.24, .06, 80, 60), RF=tuck(.20, .04, 74, 56), LH=(0,) * 6, RH=(0,) * 6)), (.3667, dict(at=(0, .075, .06), hips=(-20, 0, 0), spine=(-4, 0), neck=(10, 0), neck2=(4, 0), head=(-6, 0), tail=(26, 0), LF=tuck(.46, .10, 92, 96), RF=tuck(.44, .08, 92, 92), LH=(0, 0, 0, 40), RH=(0, 0, 0, 40))),
            (.50, dict(at=(0, .225, .05), hips=(-3, 0, 0), spine=(6, 0), chest=(5, 0, 0), neck=(34, 0), neck2=(5, 0), head=(-20, 0), ears=(20, 20), tail=(44, 0), tail2=(16, 0), LF=tuck(.46, .20, 70, 70), RF=tuck(.44, .16, 74, 76), LH=(0, .26, -.26, 88, -10), RH=(0, .24, -.24, 88, -10))), (.6667, dict(at=(0, .035, .02), hips=(14, 0, 0), spine=(3, 0), chest=(1, 0, 0), neck=(-2, 0), neck2=(2, 0), head=(-4, 0), LF=(0, .03, .08, -4, 0, -8), RF=(0, 0, .04, 0, 0, -8), LH=(0, .36, .02, 70, -14), RH=(0, .34, -.02, 72, -14))),
            (.78, dict(at=(0, -.105, .02), hips=(7, 0, 0), spine=(7, 0), chest=(5, 0, 0), neck=(26, 0), neck2=(8, 0), head=(-10, 0), tail=(24, 0), tail2=(20, 0), LF=(0, 0, .08, 0, 0, 4), RF=(0, 0, .04, 0, 0, 6), LH=(0, 0, .05, 0, 0), RH=(0, .04, .02, 20, -6))), (.88, dict(at=(0, -.035, .0), hips=(-3, 0, 0), spine=(2, 0), neck=(-9, 0), LF=(0, 0, .08, 0, 0, 2), RF=(0, .04, .02, 20, 20, 2), LH=(0, 0, .05), RH=(0,) * 6)), (1., dict(LF=(0,) * 6, RF=(0,) * 6, LH=(0,) * 6))]
    return prowl.play(keys, 1., home=HOME)


def snapping():
    """Ears flat, the neck winds up to the side like a snake, a forefoot stamps down, and the teeth come round and in from above; he tears and swings the head away."""
    e = .44; ears_ = dict(ears=(66, 66)); keys = [(.10, dict(neck=(-10, -6), head=(12, -4)) | ears_), (.25, dict(at=(-.018, -.055, -.115), hips=(-6, 2, -2), spine=(4, 2), chest=(-1, -5, -2), neck=(-22, -24, -4), neck2=(10, -14), head=(24, -4, -10), tail=(16, 0), LF=(0, .20, .05, 46, 60, -4))), (.34, dict(at=(-.012, -.060, -.05), neck=(4, -20, 0), neck2=(8, -10), head=(4, 4, -4), jaw=(30,), LF=(0, .09, .15, 10, 20, -8))),
            (e, dict(at=(0, -.06, .11), hips=(3, 0, 0), spine=(0, 0), chest=(7, 0, 0), neck=(28, 0, 0), neck2=(6, 0), head=(-34, 0, 0), jaw=(20,), LF=(0, 0, .17, 0, 0, -8))), (.50, dict(jaw=(1,), neck=(32, 3), head=(-30, 0, 8))), (.66, dict(at=(.01, -.045, .02), chest=(1, 5, 2), neck=(4, 22, 4), neck2=(4, 12), head=(-8, 6, 20), jaw=(6,), tail=(26, 0), tail2=(20, 0), LF=(0, 0, .17, 0, 0, 2))), (.80, dict(at=(0, -.01, -.01), neck=(-14, 8), head=(6, 2, -4), jaw=(2,), LF=(0, .06, .07, 24, 24))), (.93, dict(LF=(0,) * 6, ears=(30, 30))), (1.0667, dict(ears=(0, 0)))]
    return prowl.play(herd.sure(style, keys, e, 'Head', MOUTH, BITE, HOME), 1.0667, home=HOME)


def fretting():
    """He will not have it: dances from one forefoot on the other, the neck arched up, the head thrown."""
    base = dict(at=(0, -.050, -.045), hips=(-5, 0, 0), spine=(3, 0), chest=(-2, 0, 0), neck=(-20, 0), neck2=(16, 0), head=(20, 0), ears=(46, 46), jaw=(4,), tail=(28, 0), tail2=(10, 0), LH=(.02, 0, .06), RH=(.02, 0, .02), LF=(0,) * 6, RF=(0,) * 6)
    lift = lambda t, leg, m: [(t, dict({leg: (0,) * 6})), (t + .17, dict({leg: (0, .20, .10, 40, 62, -4)}) | dict(at=(-.020 * m, -.040, -.05), chest=(-3, 4 * m, 3 * m), neck=(-23, 8 * m), head=(16, 5 * m, 6 * m))), (t + .32, dict({leg: (0, .02, .05, 4, 8)})), (t + .37, dict({leg: (0,) * 6}))]
    keys = sorted([(0, base)] + lift(.10, 'LF', -1) + lift(.58, 'RF', 1) + lift(1.02, 'LF', -1) + lift(1.50, 'RF', 1) + [(.96, dict(neck=(-14, 0), head=(26, 0))), (2., base)], key=lambda k: k[0]); return prowl.play(keys, 2., loop=True)


def flinching():
    """He shies: the whole front jumps aside, away from the blow, the head flies up with the white of the eye."""
    keys = [(.10, dict(at=(-.050, .012, -.050), hips=(-7, 3, 4), spine=(0, -5), chest=(-3, -8, 5), neck=(-8, -10), neck2=(-2, -8), head=(-20, -6, 14), jaw=(16,), ears=(56, 56), LF=(-.02, .10, .02, 30, 40), RF=(.04, .07, .0, 24, 30), LH=(0,) * 6, RH=(0,) * 6, tail=(18, 0))), (.22, dict(at=(-.062, -.070, -.045), hips=(1, 2, -3), spine=(5, -3), chest=(4, -5, -2), neck=(16, -12), neck2=(6, -6), head=(-8, -4, 4), jaw=(4,), LF=(-.03, 0, .03, 0, 0, -4), RF=(.05, 0, .0), RH=(0, .03, -.02, 20))), (.38, dict(at=(-.02, -.02, -.01), neck=(20, 2), ears=(40, 40), LF=(-.015, .04, .02, 18, 20), RH=(0,) * 6)), (.5333, dict(LF=(0,) * 6, RF=(0,) * 6))]
    return prowl.play(keys, 16 / 30, home=HOME)


def collapsing():
    """The head is thrown up, the forelegs buckle one after the other, he ploughs in on his knees with the croup still high, and then the long body tips over; the neck strikes last."""
    knee = herd.kneel
    keys = [(.12, dict(at=(.01, -.035, -.03), hips=(-3, 0, 0), chest=(-4, 0, 3), neck=(-30, 6), neck2=(-6, 4), head=(-8, 0, 8), jaw=(22,), ears=(50, 50), LF=(0,) * 6, RF=(0,) * 6, tail=(22, 0))), (.30, dict(at=(.012, -.10, .02), hips=(6, 0, -3), spine=(3, 0), chest=(5, 2, -4), neck=(6, 8), neck2=(6, 4), head=(-10, 0, -6), jaw=(10,), LF=(0,) * 6, RF=knee(.35))),
            (.48, dict(at=(.02, -.28, .08), hips=(14, 0, -7), spine=(3, 0), chest=(4, 0, -4), neck=(26, 8), neck2=(6, 2), head=(-22, 0, -4), RF=knee(.85), LF=knee(.6), LH=(0, 0, 0, 10), RH=(0, 0, 0, 10), tail=(30, 0), tail2=(20, 0))), (.66, dict(at=(.05, -.42, .09), hips=(10, 0, -24), spine=(2, 0), chest=(3, 0, -6), neck=(8, 8), neck2=(2, 2), head=(-16, 0, 6), RF=knee(1.), LF=knee(1.), LH=(0, 0, 0, 22), RH=(0, 0, 0, 22)))]
    return herd.dying(keys, curl=CURL, roll=(.62, 1.18), home=HOME, limp=2.2, after=lambda p, t: p.add(Neck=(-9 * bump(t, .84, 1.28), 6 * bump(t, .86, 1.24)), Head=(-6 * bump(t, .9, 1.29), 0), Tail=(0, 10 * bump(t, .8, 1.28))))


def scrambling():
    """Forefeet out, one heave that fails, then up in front with the head thrown high, the croup after it, and he shakes himself."""
    def more(p, t, T): p.add(Neck=(-12 * bump(t, .95, 1.45) + 5 * bump(t, .55, .95), 7 * sin(6.2832 * 6 * (t - 1.75)) * bump(t, 1.72, T)), Head=(6 * bump(t, .95, 1.4), 0, 12 * sin(6.2832 * 6 * (t - 1.75)) * bump(t, 1.72, T)))
    return herd.getting(four.rising_front, ((0, 0), (.42, .30), (.70, .47), (.88, .53), (1.02, .53), (1.52, .80), (1.86, .92), (2.3, 1)), more, curl=CURL)


def lashing():
    """The head goes down between the knees, the back rounds, and both hind legs go out together, high, with a grunt; he drops on them and looks round whether it hit."""
    e = four.KICK; out = lambda y, z, p, f: (-.02, y, z, p, f)
    keys = [(.10, dict(ears=(60, 60), neck=(4, 10), head=(4, 10))), (.29, dict(at=(0, -.075, .02), hips=(-4, 0, 0), spine=(8, 0), chest=(4, 0, 0), neck=(38, 0), neck2=(16, 0), head=(-4, 0), tail=(-8, 0), tail2=(-6, 0), LH=(0,) * 6, RH=(0,) * 6)), (.345, dict(at=(0, -.015, .035), hips=(3, 0, 0), spine=(6, 0), LH=(0, 0, 0, 30), RH=(0, 0, 0, 30))), (.43, dict(at=(0, .200, .050), hips=(17, 0, 0), spine=(4, 0), chest=(0, 0, 0), neck=(52, 0), LH=out(.42, .10, 82, -12), RH=out(.40, .10, 82, -12))),
            (e, dict(at=(0, .305, -.020), hips=(32, 0, 0), spine=(-6, 0), chest=(-8, 0, 0), neck=(56, 0), neck2=(8, 0), head=(-20, 0), jaw=(10,), tail=(46, 0), tail2=(-10, 0), LH=out(.80, -.66, 112, 0), RH=out(.77, -.64, 110, 0))), (.61, dict(at=(0, .295, -.010), hips=(30, 0, 0), LH=out(.79, -.62, 108, 0), RH=out(.75, -.60, 106, 0), tail2=(30, 0))), (.78, dict(at=(0, .090, .02), hips=(11, 0, 0), spine=(3, 0), chest=(-3, 0, 0), neck=(24, 0), neck2=(8, 0), head=(-10, 0), tail=(40, 0), LH=out(.30, -.08, 62, -14), RH=out(.34, -.06, 62, -14))), (.93, dict(at=(0, -.085, .01), hips=(-4, 0, 0), spine=(5, 0), chest=(2, 0, 0), neck=(-6, 6), neck2=(6, 10), head=(8, 8), jaw=(3,), tail=(-6, 0), tail2=(20, 0), LH=(0,) * 6, RH=(0, .03, .0, 10, 0))), (.98, dict(RH=(0,) * 6)), (1.12, dict(at=(0, -.012, 0), hips=(1, 0, 0), neck=(-14, 14), neck2=(4, 14), head=(8, 12), ears=(20, 40))), (1.4, dict(ears=(0, 0)))]
    return prowl.play(keys, 1.4, home=HOME)


def rearing():
    """He goes up in one breath with the forelegs drawn in, hangs there, neck bent and mouth open, boxes with the right hoof and strikes with the left, and comes down on stiff legs so that the croup bounces."""
    e = mount.REAR; arm = lambda share, up, bend, down, foot: (share, -4, up, 0, 2, bend, down, foot); up = dict(at=(0, -.10, -.15), hips=(-50, 0, 0), spine=(-5, 0), chest=(-3, 0, 0), tail=(46, 0), tail2=(10, 0))
    keys = [(.10, dict(ears=(30, 30))), (.20, dict(at=(0, -.075, -.05), hips=(3, 0, 0), spine=(4, 0), chest=(2, 0, 0), neck=(10, 0), neck2=(12, 0), head=(8, 0), ears=(54, 54), tail=(-4, 0), LF=(0,) * 6, RF=(0,) * 6, **{'LF~': arm(0, 4, -60, 100, 46), 'RF~': arm(0, 4, -52, 100, 46)})), (.38, dict(at=(0, .00, -.10), hips=(-28, 0, 0), spine=(0, 0), neck=(-26, 0), neck2=(16, 0), head=(18, 0), LF=(0, .20, .08, 34, 40), RF=(0, .24, .08, 34, 40), **{'LF~': arm(1, 4, -62, 104, 46), 'RF~': arm(1, 4, -56, 104, 46)})),
            (.60, up | dict(neck=(-40, 0), neck2=(18, 0), head=(24, 0), jaw=(14,), LF=(0, .34, .12, 34, 40), RF=(0, .34, .12, 34, 40), **{'LF~': arm(1, 6, -70, 108, 48), 'RF~': arm(1, 0, -50, 100, 46)})), (.73, up | dict(at=(0, -.085, -.16), hips=(-53, 3, 3), neck=(-44, 6), neck2=(20, 0), head=(26, 4), **{'LF~': arm(1, 8, -74, 108, 48), 'RF~': arm(1, -24, -22, 26, 14)})), (e, up | dict(hips=(-50, -2, -2), neck=(-20, -4), neck2=(14, 0), head=(6, 0), jaw=(18,), **{'LF~': arm(1, -20, -14, 8, 8), 'RF~': arm(1, 2, -56, 92, 40)})),
            (1.04, dict(at=(0, -.02, -.07), hips=(-20, 0, 0), spine=(0, 0), chest=(0, 0, 0), neck=(-6, 0), neck2=(8, 0), head=(-2, 0), jaw=(5,), tail=(36, 0), tail2=(30, 0), LF=(0, .22, .08, 14, 20), RF=(0, .20, .08, 14, 20), **{'LF~': arm(.6, -10, -20, 20, 10), 'RF~': arm(.6, -8, -30, 40, 20)})), (1.16, dict(at=(0, -.09, .02), hips=(6, 0, 0), spine=(4, 0), chest=(5, 0, 0), neck=(20, 0), neck2=(8, 0), head=(-12, 0), LF=(0,) * 6, RF=(0,) * 6, **{'LF~': arm(0, -10, -20, 20, 10), 'RF~': arm(0, -8, -30, 40, 20)})), (1.30, dict(at=(0, -.010, 0), hips=(-1, 0, 0), spine=(1, 0), chest=(0, 0, 0), neck=(-14, 0), neck2=(5, 0), head=(10, 0), tail=(0, 0), tail2=(-8, 0), ears=(24, 24))), (1.6, dict(ears=(0, 0)))]
    return prowl.play(herd.sure(style, keys, e, 'ForeFoot.L', HOOF, STRIKE, HOME), 1.6, home=HOME)


def clips(s):
    more = {k: v[3] for k, v in mount.horses(s).items()}
    return herd.soften(dict(Standing=(listening(), 151, True, {}), Eating=(grazing(), 121, True, {}), Walking=striding(), Running=galloping(), Leaping=(jumping(), 31, False, more['Leaping']), Striking=(snapping(), 33, False, more['Striking']), Casting=(fretting(), 61, True, {}), Hurt=(flinching(), 17, False, {}), Falling=(collapsing(), 40, False, {}),
                            Rising=(herd.homing(scrambling(), HOME, 0, .3), 70, False, {}), Kick=(lashing(), 43, False, more['Kick']), Rear=(rearing(), 49, False, more['Rear'])), SOFT)


rig = Rig(J, four.legs(FRONT, HIND))
style = four.Style(size=1.5, rig=rig, walk=(1.142, 32, 20 / 32, .085), run=(3.11, 14, .25, .17), drop=(.05, .06), graze=(11, 82, 34, -76), dead=((0, 0, 0), (0, 2, 0), (14, 0, 20)), lift=.24, ear=.9, tall=True, calm=.6, nod=1.4, carry=(12, 5, -8), tugs=(.12, .40, .60, .78), tail=-.5, flop=(16, 3), reach=(.035, .02))
anchors = {'Cast.L': ('Head', there(.51, -.05, .066)), 'Cast.R': ('Head', there(.51, -.05, -.066)), 'Mouth': ('Head', there(.570, -.086, 0.)), 'Back': ('Spine', (0, 1.425, -.14)), 'Seat': ('Spine', (0, 1.410, .06)), 'HeadTop': ('Head', (0, 2.260, .98)),
           'Hoof.L': ('Foot.L', (.140, .025, -.625)), 'Hoof.R': ('Foot.R', (-.140, .025, -.625)), 'ForeHoof.L': ('ForeFoot.L', (.140, .025, .535)), 'ForeHoof.R': ('ForeFoot.R', (-.140, .025, .535))}
if __name__ == '__main__': finish.build(HERE, 'horse', m, rig, clips, style, anchors, dict(height=2.05, shoulder=1.5, radius=.48, mass=480), held=('Lids', 'Teeth', 'Mane', 'Forelock', 'Nostrils', 'Tail', 'Locks'))
