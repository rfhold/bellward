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
from rig import Rig
from shape import Model, color, mix, oval, ring

BAY, WARM, SHADE, BELLY, HAIR, BLACK = color(120, 72, 46), color(139, 88, 57), color(94, 57, 39), color(104, 68, 47), color(47, 36, 30), color(50, 39, 34)
NOSE, HOOF, EYE, INNER, MOUTH, TEETH, WHITE = color(66, 54, 51), color(62, 54, 48), color(20, 15, 14), color(128, 90, 68), color(74, 44, 42), color(196, 184, 156), color(196, 184, 166)

O, TILT = np.array([1.010, 2.010]), radians(54)  # poll (z, y) and how steep the head hangs


def on(s, h, x=None):
    """Point of the head, s along it from the poll, h above it: (z, y) or (x, y, z)."""
    z, y = O + s * np.array([cos(TILT), -sin(TILT)]) + h * np.array([sin(TILT), cos(TILT)])
    return (z, y) if x is None else (x, y, z)


J = {'Hips': (None, (0, 1.245, -.470)), 'Spine': ('Hips', (0, 1.280, -.195)), 'Chest': ('Spine', (0, 1.280, .145)), 'Belly': ('Spine', (0, .95, .26)), 'Neck': ('Chest', (0, 1.300, .560)), 'Neck2': ('Neck', (0, 1.620, .790)),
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
sag = [0, 0, 0, .25, .65, .8, .6, .25, 0, 0, 0, 0, 0, 0]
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

crest = [(.475, 1.505), (.525, 1.528), (.615, 1.608), (.735, 1.744), (.855, 1.874), (.960, 1.972), (1.022, 2.018)]
hold = [{'Chest': 1}, mix('Chest', 'Neck', .4), {'Neck': .85, 'Neck2': .15}, mix('Neck', 'Neck2', .6), mix('Neck2', 'Head', .25), mix('Neck2', 'Head', .75), {'Head': 1}]
strand = lambda c, n, i: (HAIR * (1.45 if n[1] > .5 else (.95, 1.25)[i % 2]), 1)
mount.fall(m, crest, hold, 13, ((0, .05), (.09, .15), (.20, .27), (.45, .30), (.80, .24), (.92, .17), (1, .05)), strand)
m.shell('Forelock', [[on(s, h, x), on(s + .004, g, x * .7), on(s + .004, g, -x * .6), on(s, h, -x)] for s, h, g, x in ((-.004, -.012, .026, .030), (.060, .000, .038, .032), (.130, .004, .034, .022))] + [[on(.195, .016, -.010)]], {'Head': 1}, flat(HAIR * 1.2, 1))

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
m.shell('Tail', [oval(0, y, z, a, b, 6) for y, z, a, b in hang] + [np.array([[.012, .470, -.880]])], down, swish, rough=.005)
for x, zs, end in ((.040, -.905, .560), (-.044, -.895, .640), (-.010, -.835, .540)):
    mount.lock(m, 'Locks', [(x * .5, 1.160, zs * .985), (x, .960, zs), (x * 1.15, .760, zs), (x * .9, end, zs + .012)], (.026, .034, .024), [mix('Tail', 'Tail2', .3), {'Tail2': 1}, {'Tail2': 1}, {'Tail2': 1}], swish, n=4, flat=.8)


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

rig = Rig(J, four.legs(FRONT, HIND))
style = four.Style(size=1.5, rig=rig, walk=(1.142, 32, 20 / 32, .085), run=(3.11, 14, .25, .17), drop=(.05, .06), graze=(11, 82, 34, -76), dead=((0, 0, 0), (0, 2, 0), (14, 0, 20)), lift=.24, ear=.9, tall=True, calm=.6, nod=1.4, carry=(12, 5, -8), tugs=(.12, .40, .60, .78), tail=-.5, flop=(16, 3), reach=(.035, .02))
anchors = {'Cast.L': ('Head', on(.51, -.05, .066)), 'Cast.R': ('Head', on(.51, -.05, -.066)), 'Mouth': ('Head', on(.570, -.086, 0.)), 'Back': ('Spine', (0, 1.425, -.14)), 'Seat': ('Spine', (0, 1.410, .06)), 'HeadTop': ('Head', (0, 2.260, .98)),
           'Hoof.L': ('Foot.L', (.140, .025, -.625)), 'Hoof.R': ('Foot.R', (-.140, .025, -.625)), 'ForeHoof.L': ('ForeFoot.L', (.140, .025, .535)), 'ForeHoof.R': ('ForeFoot.R', (-.140, .025, .535))}
if __name__ == '__main__': finish.build(HERE, 'horse', m, rig, mount.horses, style, anchors, dict(height=2.05, shoulder=1.5, radius=.48, mass=480), held=('Lids', 'Teeth', 'Mane', 'Forelock', 'Nostrils', 'Tail', 'Locks'))
