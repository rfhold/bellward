"""Alpine ibex, an old male and a mount. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Huge knobbed horns in one long curve over the back, short broad head with a beard, thick neck, deep chest on short strong legs, grey brown coat over dark legs."""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import four
import horned
import masses
import herd
import prowl
from motion import K, bump, smooth
from rig import Rig
from shape import Model, color, mix, oval, ring

COAT, WARM, SHADE, DARK, LEG, PALE = color(126, 101, 77), color(143, 117, 89), color(98, 78, 62), color(68, 53, 45), color(58, 46, 41), color(178, 158, 128)
NOSE, HOOF, EYE, HORN, GROOVE, TIP, INNER = color(48, 40, 38), color(44, 38, 36), color(22, 16, 14), color(124, 106, 82), color(86, 72, 57), color(70, 59, 49), color(150, 122, 98)

there = horned.Skull(.530, 1.170, 42, 1.16); on = horned.Skull(0, 0, 42, 1.16 * 1.16); on.o = np.array(there(.290, -.062)) - np.array(on(.290, -.062))   # the head is larger than life; it grows about the mouth
J = {'Hips': (None, (0, .72, -.315)), 'Spine': ('Hips', (0, .735, -.125)), 'Chest': ('Spine', (0, .735, .085)), 'Neck': ('Chest', (0, .755, .315)), 'Neck2': ('Neck', (0, .915, .425)),
     'Head': ('Neck2', on(.020, -.055, 0.)), 'Jaw': ('Head', on(.075, -.075, 0.)), 'Tail': ('Hips', (0, .835, -.500))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Ear' + s: ('Head', on(.020, -.012, m * .048)),
          'Shoulder' + s: ('Chest', (m * .09, .790, .235)), 'Upper' + s: ('Shoulder' + s, (m * .122, .610, .375)), 'Fore' + s: ('Upper' + s, (m * .118, .490, .255)),
          'Cannon' + s: ('Fore' + s, (m * .108, .285, .282)), 'ForeFoot' + s: ('Cannon' + s, (m * .106, .092, .274)),
          'Thigh' + s: ('Hips', (m * .085, .700, -.345)), 'Shin' + s: ('Thigh' + s, (m * .130, .520, -.235)), 'Hock' + s: ('Shin' + s, (m * .106, .330, -.445)), 'Foot' + s: ('Hock' + s, (m * .106, .096, -.408))}
FRONT, HIND = (.106, .338), (.106, -.342)

m = Model(41)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)

CROUP = ((0, 0), (.006, .17), (.10, .62), (.32, .94), (.56, 1), (.80, .76), (.96, .34), (1, 0))
BARREL = ((0, 0), (.006, .15), (.09, .60), (.32, .92), (.56, 1), (.79, .82), (.95, .42), (1, 0))
GIRTH = ((0, 0), (.006, .16), (.09, .56), (.32, .92), (.54, 1), (.76, .72), (.94, .34), (1, 0))
NECK = ((0, 0), (.03, .40), (.14, .72), (.34, .95), (.56, 1), (.78, .84), (.94, .48), (1, 0))
trunk = [((-.512, .790), (-.495, .640), .052, CROUP), ((-.462, .866), (-.462, .550), .124, CROUP), ((-.350, .905), (-.350, .505), .158, CROUP), ((-.215, .898), (-.215, .478), .163, CROUP), ((-.050, .884), (-.050, .432), .184, BARREL), ((.090, .893), (.100, .408), .188, BARREL),
         ((.200, .922), (.240, .412), .172, GIRTH), ((.280, .950), (.380, .470), .156, GIRTH), ((.325, 1.000), (.488, .600), .136, NECK), ((.380, 1.075), (.540, .775), .116, NECK), ((.440, 1.140), (.572, .910), .096, NECK), ((.495, 1.172), (.590, 1.005), .076, NECK)]
WIDE, HIGH, LOW = (1.0, 1.05, 1.08, 1.12, 1.14, 1.22, 1.32, 1.42, 1.42, 1.34, 1.24, 1.15), (0, 0, 0, 0, 0, 0, 0.015, 0.035, 0.04, 0.035, 0.02, 0), (0, 0, 0, 0, 0.01, 0.02, 0.03, 0.04, 0.04, 0.03, 0.02, 0.01)   # where the mass sits: share of the width, and how far back and belly stand out
trunk = [((a[0], a[1] + u), (b[0], b[1] - d), w * k, out) for (a, b, w, out), k, u, d in zip(trunk, WIDE, HIGH, LOW)]
rows = []
for i, (a, b, w, out) in enumerate(trunk):
    r = ring(a, (b[0], b[1] - .012), w * 1.07, out); n = len(r)
    for k in range(n):
        j = min(k, n - k)
        if i == 3 and j in (3, 4, 5): r[k, 0] *= .93  # hollow flank
        if i == 7 and j in (2, 3, 4): r[k, 2] += .015
        if 0 < j < n // 2: r[k] += m.rng.uniform(-.006, .006, 3)
    rows.append(r)


def coat(c, n, i):
    x, y, z = abs(c[0]), c[1], c[2]
    if x < .024 and n[1] > .6 and i < 7: return DARK * .6 + SHADE * .45, 1  # line along the back
    if i == 0: return PALE * .9, 1
    if n[1] < -.55 and z < .30: return PALE * .80, 1
    if y < .545 and z < .36: return DARK * 1.1, 1  # dark band above the pale belly
    if i >= 7 and n[2] > .55: return SHADE * .92, 1
    if i >= 7: return (COAT if n[1] > -.1 else SHADE), 1
    return (WARM if n[1] > .42 else COAT if y > .66 else SHADE), 1


m.shell('Body', rows, [{'Hips': 1}, {'Hips': 1}, {'Hips': 1}, mix('Hips', 'Spine', .25), mix('Spine', 'Chest', .25), mix('Spine', 'Chest', .8), {'Chest': 1}, mix('Chest', 'Neck', .35), {'Neck': .85, 'Neck2': .15}, mix('Neck', 'Neck2', .6), mix('Neck2', 'Head', .25), mix('Neck2', 'Head', .75)], coat, caps=(.010, .004))

hang = lambda k: lambda c, n, i: (SHADE * k * ((1.22 if n[1] > .45 else 1.08), .95, .82)[i], 1)
masses.pelt(m, 'Ruff', ((.24, .84), (.38, .90), (.51, .90)), ((.20, .66), (.34, .61), (.47, .66)), 4, .038, .065, hang(.96), seed=3)
masses.pelt(m, 'Ruff', ((.31, .99), (.42, 1.07), (.545, 1.09)), ((.24, .83), (.37, .79), (.53, .84)), 4, .038, .062, hang(1.08), seed=4)
masses.muscle(m, 'Muscles', 'Body', .700, -.330, .170, .135, .034, [{'Hips': .5, 'Thigh.L': .5}] * 3, lambda c, n, i: (WARM if n[1] > .35 else COAT if n[1] > -.2 else SHADE, 1), tilt=-14)

SKULL = ((0, 0), (0, .55), (.22, 1), (.55, .92), (.86, .62), (1, .28), (1, 0))
skull = [((-.022, -.030), (.028, -.118), .042), ((.022, .010), (.062, -.142), .064), ((.070, .022), (.098, -.140), .071), ((.125, .012), (.145, -.112), .058), ((.185, -.006), (.190, -.080), .042), ((.240, -.014), (.240, -.064), .036), ((.280, -.020), (.277, -.062), .034), ((.303, -.038), (.296, -.060), .021)]


def face(c, n, i):
    if i == 6 or i == 5 and n[2] > .55: return NOSE, 0
    if on.up(n) < -.6: return SHADE, 1
    if i == 5: return SHADE * .9, 1
    return (SHADE if on.up(n) > .62 else COAT if i < 4 else COAT * 1.08), 1


m.shell('Head', on.rings(skull, SKULL), {'Head': 1}, face, rough=.0015, caps=(0, .004))
JAW = ((0, 0), (0, .9), (.55, 1), (1, .5), (1, 0))
m.shell('Jaw', on.rings([((.100, -.075), (.108, -.140), .042), ((.165, -.062), (.172, -.112), .036), ((.225, -.052), (.227, -.092), .029), ((.268, -.050), (.266, -.084), .026), ((.290, -.052), (.285, -.074), .017)], JAW), {'Jaw': 1}, flat(SHADE * 1.1, 1), rough=.001)
beard = [((.135, -.098), (.215, -.080), .020), ((.146, -.142), (.228, -.120), .028), ((.170, -.200), (.236, -.176), .022)]
m.shell('Beard', [[on(*a, w * .5), on((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, w), on(*b, w * .5), on(*b, -w * .5), on((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, -w), on(*a, -w * .5)] for a, b, w in [(a, b, w * 1.4) for a, b, w in beard]] + [[on(.236, -.300, 0)]], {'Jaw': 1}, flat(DARK * .9, 1), rough=.002)
four.patch(m, 'Head', on, [(.122, -.034), (.108, -.045), (.088, -.042), (.076, -.026), (.090, -.013), (.110, -.018)], (.002, .005), EYE, 0, 'Eyes')
four.patch(m, 'Head', on, [(.284, -.036), (.272, -.042), (.262, -.034), (.272, -.026)], (.002, .002), NOSE * .5, 0, 'Nostrils')
horned.ear(m, on(.012, -.018, .044), (.86, .16, -.30), .030, .135, .014, SHADE, INNER)

m.shell('Crest', [ring(on(-.040, .000), on(-.030, -.050), .030), ring(on(-.004, .034), on(.004, -.040), .046), ring(on(.044, .046), on(.050, -.020), .038), ring(on(.080, .032), on(.078, .000), .018)], {'Head': 1}, flat(SHADE * .8, 1), rough=.003)

# base above the eyes, up, back and down again; the broad front carries the knobs
line = np.array([(0.047, 1.15, 0.55), (0.1, 1.315, 0.528), (0.15, 1.43, 0.46), (0.195, 1.485, 0.368), (0.232, 1.48, 0.268), (0.2515, 1.435, 0.205)])
BONE, DARK_TIP = color(196, 168, 118), color(58, 46, 38)
RIDGES = (.12, .28, .44, .60)


def horn(side):
    """One horn. It rises from the poll, turns outward and sweeps back in one arc. It narrows from the root to a sharp tip; the broad front rises in a few large steps."""
    at = [(0., 0)] + [x for r in RIDGES for x in ((r - .012, -1), (r + .022, 1))] + [(.78, 0), (.90, 0)]; way = horned.curve(line, 101); u = np.array((0., 0., 1.)); rows = []; angle = np.radians((0, 62, 128, 232, 298))
    for t, step in at:
        k = int(round(t * 100)); d = way[min(k + 2, 100)] - way[max(k - 2, 0)]; d /= np.linalg.norm(d); u = u - d * (u @ d); u /= np.linalg.norm(u); w = np.cross(d, u)
        r = .062 * (1 - t) ** .82 + .004; front = 1 + (.28 if step > 0 else -.14 if step < 0 else 0); q = np.cos(angle)
        rows.append(way[k] + r * (np.where(q > .3, q * front, q)[:, None] * u + .78 * np.sin(angle)[:, None] * w))
    rows = [np.array(r, float) * (side, 1, 1) for r in rows] + [way[-1:] * (side, 1, 1)]
    if side < 0: rows = [r[::-1] for r in rows]
    last = len(rows) - 2
    m.shell('Horns', rows, {'Head': 1}, lambda c, n, i: ((DARK_TIP if i >= last - 1 else BONE * (.84 if i % 2 and i < last - 1 else 1.) * (1 - .03 * i)), 0))


horn(1); horn(-1)

m.shell('Tail', [oval(0, y, z, a, b, 5) for y, z, a, b in ((.850, -.492, .030, .024), (.800, -.545, .036, .024), (.735, -.560, .028, .018))] + [np.array([[0, .680, -.556]])], [mix('Hips', 'Tail', .5)] + [{'Tail': 1}] * 3, lambda c, n, i: (DARK if n[2] < 0 else PALE, 1), rough=.003)


def leg(c, n, i):
    y = c[1]
    if y > .56: return (COAT if y > .66 else SHADE * 1.05), 1
    if n[2] < -.75 and y < .30: return PALE * .7, 1  # pale line down the rear of the cannon
    return (LEG * 1.12 if y > .40 else LEG), 1


fore = [(.070, .800, .228, .025, .045), (.112, .715, .262, .046, .092, 6, 8), (.132, .610, .305, .054, .096, 6, 4), (.124, .515, .280, .046, .074), (.113, .415, .268, .035, .046), (.108, .325, .280, .026, .031), (.107, .285, .286, .030, .034),
        (.106, .240, .279, .022, .025), (.106, .145, .275, .021, .024), (.106, .092, .275, .027, .031), (.106, .034, .302, .019, .021)]
hind = [(.050, .800, -.345, .025, .048), (.100, .710, -.355, .050, .118, 6, 10), (.128, .605, -.335, .062, .136, 6, 8), (.124, .515, -.325, .050, .104, 6, 6), (.114, .435, -.372, .037, .064, 6, 14), (.108, .372, -.422, .027, .039, 6, 22), (.106, .326, -.445, .029, .036, 6, 10),
        (.106, .275, -.436, .022, .026), (.106, .150, -.414, .021, .024), (.106, .096, -.408, .027, .031), (.106, .034, -.380, .019, .021)]
thick = lambda rows: [(x, y, z, a * 1.13, b * 1.10, *more) for x, y, z, a, b, *more in rows]
horned.limbs(m, thick(fore), thick(hind), leg)
four.hooves(m, FRONT, HIND, .031, .086, .066, flat(HOOF))


# ---- movement

from math import sin
HOME = dict(neck=(-10,), neck2=(3,), head=(9,), tail=(6,))     # he stands bolt upright on his rock, the horns laid back over the neck
BROW, BUTT = (0, 1.270, .620), (0., .4759, 1.0155)             # the forehead, and where it is at the butt, from the rules
SOFT = dict(Tail=(10, 0))
NECK, HEAD = 26, -14
ROLL = 23     # where he lies he holds the head turned up, or the lower horn would be in the ground
AHEAD = lambda e: dict(Standing=[(0, 1.5)], Eating=[(0, 1.5)], Walking=[(0, 1.)], Running=[(0, 1.1)], Leaping=[(0, 1.5), (.22, 1.5), (.32, 1.7), (.62, 1.5), (.85, 1.5), (1, 1.5)], Casting=[(0, .3)], Hurt=[(0, 2.0), (.05, 2.6), (.16, 2.5), (.34, 1.5), (1, 1.5)], Bound=[(0, 1.5), (.12, 1.8), (.30, 2.3), (.44, 3.3), (.60, 3.2), (.95, 1.7), (1.4, 1.5), (2, 1.5)], Striking=[(0, 1.5), (.10, 1.4), (.28, 2.3), (e - .10, 2.), (e - .035, 0), (e + .035, 0), (e + .16, 1.35), (e + .36, 1.35), (e + .55, 1.5), (2, 1.5)], Falling=[(0, 1.5), (.40, 0), (2, 0)], Rising=[(0, 0), (1.6, 0), (2.2, 1.5), (3, 1.5)])


def perching():
    """Nothing moves. Then the head is somewhere else, at once, and nothing moves again; one ear; a stamp that is a warning to the others."""
    keys = [(0, dict(ears=(0, 0))), (.90, dict(neck=(-10, 0), neck2=(3, 0), head=(9, 0), ears=(0, 0))), (1.02, dict(neck=(-13, 5), neck2=(2, 3), head=(9, 5), ears=(-6, -6))), (1.95, dict(neck=(-13, 5), neck2=(2, 3), head=(9, 5), ears=(-6, -6))), (2.02, dict(ears=(-6, 34))), (2.14, dict(ears=(-6, -6))), (2.40, dict(neck=(-13, 5), neck2=(2, 3), head=(9, 5), LF=(0,) * 6, at=(0, 0, 0))), (2.52, dict(neck=(-12, -4), neck2=(2, -3), head=(9, -5), at=(-.008, -.004, 0))), (2.62, dict(LF=(0, .16, .05, 40, 60))), (2.72, dict(LF=(0,) * 6, at=(0, -.010, 0))), (2.82, dict(at=(0, 0, 0))), (3.45, dict(neck=(-12, -4), neck2=(2, -3), head=(9, -5), ears=(0, 0))), (3.60, {}), (4., {})]
    return prowl.play(keys, 4., home=HOME, loop=True)


def plucking():
    """He nips a tuft here and one there, fast, and between them the head flies up and he looks and listens while the jaw goes."""
    up = dict(at=(0, 0, 0), hips=(0, 0, 0), spine=(0, 0), chest=(0, 0, 0), neck=(-8, 0), neck2=(3, 0), head=(8, 0), ears=(-4, -4), jaw=(1,), LF=(0, 0, .09, 0, 0, -6), RF=(0, 0, -.07, 4, 0, 4)); low = dict(at=(0, -.075, .02), hips=(5, 0, 0), spine=(3, 0), chest=(14, 0, 0), neck=(76, 0), neck2=(34, 0), head=(-52, 0), ears=(14, 14))
    nip = lambda t, m: [(t, up | low | dict(neck=(76, 7 * m), jaw=(10,))), (t + .09, up | low | dict(neck=(75, 7 * m), jaw=(1,))), (t + .19, up | low | dict(neck=(69, 2 * m), head=(-42, -5 * m, -10 * m), jaw=(3,)))]
    chew = lambda t, n: [(t + .10 * i, dict(jaw=((1, 8)[i % 2], 0, (4, -4)[i % 2]))) for i in range(n)]
    keys = [(0, up)] + nip(.34, 1) + nip(.66, -1) + [(1.05, up | dict(neck=(-11, 11), neck2=(2, 12), head=(9, 9)))] + chew(1.10, 9) + [(2.0, up | dict(neck=(-11, 11), neck2=(2, 12), head=(9, 9)))] + nip(2.32, 1) + [(2.75, up | dict(neck=(-11, -10), neck2=(2, -12), head=(9, -9)))] + chew(2.80, 9) + [(3.75, up | dict(neck=(-11, -10), neck2=(2, -12), head=(9, -9))), (4., up)]
    return prowl.play(sorted(keys, key=lambda k: k[0]), 4., loop=True)


WALK, RUN = (1.04, 28), (2.45, 14)


def picking():
    """Every hoof is lifted high and set down exactly, one before the other as on a ledge; the head is still, only the nose looks for the next place."""
    sp = herd.spans(28, 17 / 28, 0, .5, 7 / 28, 21 / 28); two = lambda a, x, y: [(a, x), (a + .25, y), (a + .5, x), (a + .75, y)]
    return prowl.gait(style, *WALK, sp, (.21, .17), dict(at=[(.05, (.012, -.060, .008)), (.30, (.016, -.040, -.004)), (.55, (-.012, -.060, .008)), (.80, (-.016, -.040, -.004))], hips=[(.05, (1, -3, 1)), (.30, (-1, 0, 2)), (.55, (1, 3, -1)), (.80, (-1, 0, -2))], chest=[(.30, (1, -2, 0)), (.80, (1, 2, 0))], neck=two(.10, (2, 0), (-3, 0)), neck2=two(.10, (6, 0), (8, 0)), head=two(.12, (13, 0), (16, 0)),
        ears=[(.1, (-4, 4)), (.6, (4, -4))], tail=[(.1, (8, -8)), (.6, (8, 8))]), reach=dict(LF=.03, RF=.03, LH=.02, RH=.02), wide=dict(LF=-.055, RF=-.055, LH=-.050, RH=-.050), back=((20, 70), (18, 60)), blade=9., fold=88, peak=(.42, .48))


def springing():
    """No gallop: both hind legs at once, a high arc with the legs drawn in, both forelegs at once, and off again like a ball."""
    sp = herd.spans(14, 3 / 14, 0, 0, .50, .57)
    return prowl.gait(style, *RUN, sp, (.34, .32), dict(at=[(.10, (0, -.120, .015)), (.31, (0, .100, 0)), (.50, (0, -.110, -.006)), (.64, (0, -.100, -.012)), (.86, (0, .060, .0))], hips=[(.08, (-14, 0, 0)), (.34, (-3, 0, 0)), (.60, (15, 0, 0)), (.86, (4, 0, 0))], spine=[(.10, (2, 0)), (.40, (-4, 0)), (.90, (9, 0))], chest=[(.12, (1, 0)), (.40, (-3, 0)), (.90, (5, 0))], neck=[(.08, (2, 0)), (.58, (14, 0))], neck2=[(.1, (4, 0)), (.6, (6, 0))], head=[(.1, (6, 0)), (.6, (2, 0))], jaw=[(0, (3,))],
        ears=[(.1, (34, 34)), (.6, (20, 20))], tail=[(.15, (50, 0)), (.65, (30, 0))]), reach=dict(LF=.01, RF=.03, LH=.07, RH=.07), wide=dict(LF=-.03, RF=-.03, LH=-.03, RH=-.03), back=((36, 88), (34, 80)), blade=12., brief=(3, 3), fold=92, peak=(.42, .42))


def popping():
    """From standing, straight up as if the ground had thrown him, all four legs tucked, and down on the same four spots."""
    leg = lambda y, z, p, f, b=0: (0, y, z, p, f, b); feet = lambda q: dict(zip(('LF', 'RF', 'LH', 'RH'), q))
    keys = [(.21, dict(at=(0, 0, 0), hips=(0, 0, 0), ears=(-4, -4), **herd.NONE)), (.31, dict(at=(0, -.200, 0), hips=(0, 0, 0), spine=(8, 0), chest=(4, 0, 0), neck=(-4, 0), neck2=(5, 0), head=(12, 0), **herd.NONE)), (.3667, dict(at=(0, .110, .01), hips=(-5, 0, 0), spine=(-3, 0), chest=(0, 0, 0), neck=(-18, 0), LF=leg(.10, .02, 50, 40), RF=leg(.09, .02, 50, 40), LH=leg(0, 0, 40, 0), RH=leg(0, 0, 40, 0))), (.51, dict(at=(0, .420, .01), hips=(2, 0, 0), spine=(9, 0), chest=(6, 0, 0), neck=(2, 0), neck2=(4, 0), head=(8, 0), ears=(30, 30), tail=(56, 0), **feet([leg(.60, .10, 86, 112), leg(.58, .07, 86, 112), leg(.52, .10, 80, -16), leg(.50, .07, 80, -16)]))),
            (.6667, dict(at=(0, .060, 0), hips=(1, 0, 0), spine=(0, 0), chest=(0, 0, 0), neck=(-12, 0), **feet([leg(.03, .02, 0, 0), leg(.02, .02, 0, 0), leg(.03, .02, 8, 0), leg(.02, .02, 8, 0)]))), (.76, dict(at=(0, -.190, 0), hips=(0, 0, 0), spine=(8, 0), chest=(5, 0, 0), neck=(10, 0), neck2=(5, 0), head=(10, 0), tail=(20, 0), **herd.NONE)), (.86, dict(at=(0, .0, 0), spine=(0, 0), chest=(0, 0, 0), neck=(-14, 0), ears=(0, 0))), (1., {})]
    return prowl.play(keys, 1., home=HOME)


def butting():
    """Up on the hind legs like a ram, the head turned aside, he hangs there and takes aim over his shoulder; then all of him falls behind the horns."""
    e = style.hit; paw = lambda y, z, p, f: (0, y, z, p, f, -6)
    keys = [(.12, dict(at=(0, -.110, -.05), hips=(3, 0, 0), spine=(6, 0), chest=(5, 0, 0), neck=(8, 0), neck2=(10, 0), head=(14, 0), ears=(30, 30), **herd.NONE)), (.32, dict(at=(0, -.040, -.10), hips=(-44, 0, 0), spine=(-4, 0), chest=(-4, 0, 0), neck=(-24, -10), neck2=(6, -12), head=(26, -8, -12), LF=paw(.62, .12, 74, 96), RF=paw(.56, .08, 70, 90), LH=(0,) * 6, RH=(0,) * 6, tail=(30, 0))), (.42, dict(at=(0, -.035, -.085), hips=(-47, 0, 0), neck=(-18, -10), neck2=(12, -12), head=(38, -6, -10), LF=paw(.66, .14, 60, 84), RF=paw(.60, .10, 58, 80))),
            (e, dict(at=(0, -.12, .12), hips=(2, 0, 0), spine=(4, 0), chest=(8, 0, 0), neck=(46, 0), neck2=(16, 0), head=(34, 0, 0), jaw=(4,), LF=(0, 0, .10, 0, 0, -6), RF=(0, 0, .04, 0, 0, -4), LH=(0, 0, 0, 24), RH=(0, 0, 0, 24), tail=(50, 0))), (.66, dict(at=(0, -.100, .03), neck=(34, 0), head=(20, 0), LH=(0, 0, 0, 12), RH=(0, 0, 0, 12))), (.82, dict(at=(0, -.02, -.01), hips=(-1, 0, 0), spine=(0, 0), chest=(0, 0, 0), neck=(-14, 0), neck2=(2, 0), head=(6, 0, 12), LH=(0,) * 6, RH=(0,) * 6, tail=(10, 0))), (.92, dict(head=(8, 0, -8), LF=(0, .06, .04, 24, 28))), (1.02, dict(LF=(0,) * 6, RF=(0,) * 6)), (35 / 30, dict(ears=(0, 0)))]
    return prowl.play(herd.sure(style, keys, e, 'Head', BROW, BUTT, HOME), 35 / 30, home=HOME)


def threatening():
    """He shows the horns: the chin on the breast, stiff legs, and the forehoof beats the rock, once and twice."""
    base = dict(at=(0, -.030, -.03), hips=(-2, 0, 0), chest=(2, 0, 0), neck=(4, 0), neck2=(12, 0), head=(24, 0), ears=(30, 30), tail=(44, 0), LF=(.03, 0, .06, 0, 0, -4), RF=(.03, 0, .02), LH=(.03, 0, .0), RH=(.03, 0, .04))
    beat = lambda t: [(t, dict(RF=(.03, 0, .02))), (t + .10, dict(RF=(.03, .17, .07, 40, 62), at=(.016, -.024, -.03))), (t + .19, dict(RF=(.03, 0, .02), at=(.006, -.050, -.03), neck=(8, 0))), (t + .30, dict(neck=(4, 0), at=(0, -.030, -.03)))]
    return prowl.play([(0, base)] + beat(.12) + beat(.46) + [(.95, dict(neck=(4, 0), head=(24, 0, 0))), (1.15, dict(neck=(6, 9), head=(24, 0, 12))), (1.45, dict(neck=(6, -9), head=(24, 0, -12))), (1.75, base), (2., base)], 2., loop=True)


def jolting():
    """He is knocked aside, stands on three hooves for a blink, and is up again before it is over."""
    keys = [(.08, dict(at=(-.075, .030, -.04), hips=(-4, 3, 6), spine=(0, -5), chest=(-2, -8, 6), neck=(-24, -6), neck2=(0, -4), head=(4, -4, 9), jaw=(14,), ears=(44, 44), LF=(-.05, .13, .02, 40, 56), RF=(.02, .08, .0, 30, 40), LH=(-.05, .06, .02, 26), RH=(0,) * 6, tail=(50, 0))), (.18, dict(at=(-.070, -.140, -.03), hips=(1, 2, -3), spine=(7, -2), chest=(5, -4, -2), neck=(4, -6), neck2=(8, -2), head=(16, -2), jaw=(3,), LF=(-.05, 0, .03), RF=(.05, 0, .0), LH=(-.05, 0, .02))), (.32, dict(at=(-.02, -.02, -.01), neck=(-16, 2), LF=(-.02, .07, .02, 24, 30), LH=(-.05, 0, .02))), (.40, dict(LF=(0,) * 6, RF=(.05, 0, 0), LH=(-.03, .05, .01, 16), ears=(20, 20))), (.47, dict(LH=(0,) * 6, RF=(.02, .04, 0, 16, 20))), (.5333, dict(RF=(0,) * 6))]
    return prowl.play(keys, 16 / 30, home=HOME)


def toppling():
    """He stiffens where he stands, the head goes back, and he falls over in one piece like a thing that was pushed off a shelf; only then do the legs let go."""
    keys = [(.10, dict(at=(.0, -.018, -.015), hips=(-2, 0, 0), chest=(-4, 0, 0), neck=(-26, 0), neck2=(-10, 0), head=(-10, 0, 0), jaw=(16,), ears=(40, 40), tail=(40, 0), **herd.NONE)), (.34, dict(at=(.05, -.030, -.015), hips=(-1, 0, -7), neck=(-30, 4), neck2=(-14, 4), head=(-14, 0, 6), RF=(0, 0, 0, 8), RH=(0, 0, 0, 14))), (.50, dict(at=(.13, -.05, -.01), hips=(0, 0, -22), spine=(1, 0), chest=(-2, 0, -2), neck=(-20, 6), neck2=(-8, 4), head=(-10, 0, 8), RF=(-.04, .03, .02, 30, 24), RH=(-.04, .03, .02, 30), LF=(0, 0, 0, 0), LH=(0, 0, 0, 10), jaw=(8,)))]
    return herd.dying(keys, (.46, .98), home=HOME, limp=1.7, bounce=.05, after=lambda p, t: p.add(Neck2=(0, 0, .4 * ROLL * K(t, (.46, 0), (.74, 1), (3, 1))), Head=(0, 0, .6 * ROLL * K(t, (.46, 0), (.74, 1), (3, 1)))).add(Neck=(-12 * bump(t, .72, 1.12), 0), Tail=(20 * bump(t, .7, 1.25), 0)))


def vaulting():
    """He rolls on his chest, gathers himself, and is on all fours in one jump."""
    def more(p, t, T):
        up = ROLL * K(t, (0, 1), (.10, 1.15), (.55, 0), (3, 0)); p.add(Neck2=(0, 0, .4 * up), Head=(0, 0, .6 * up))
        p.add(Neck=(-14 * bump(t, .55, 1.15), 0), Head=(10 * bump(t, .6, 1.2), 0, 13 * sin(6.2832 * 7 * (t - 1.7)) * bump(t, 1.66, 2.2)), Tail=(34 * bump(t, .8, 1.7), 0))
    return herd.getting(four.rising_front, ((0, 0), (.45, .31), (.80, .50), (1.05, .60), (1.32, .84), (1.60, .95), (2.3, 1)), more)


def climbing():
    """The leap on the ledge. He sits back and measures it without a stir, goes up with the knees at his chin, is a ball at the highest place, comes down on the forehooves alone and gathers the hind ones close behind them; a blink on a spot no bigger than four hooves, then he unfolds and stands as if he had always been there."""
    def fn(s, t, T):
        b, m, c, _ = horned.flight(s); R = s.rise; p = four.Pose(); k = lambda *x: K(t, *x); h = s.size; y = horned.bounding(s, t, T).move[1]; end = c + .16; still = end + .16
        p.move += [0, y + h * k((0, 0), (.30, .05), (b, 0), (c, .02), (end, .02), (still, 0), (T, 0)), h * k((0, 0), (.14, -.02), (.34, -.16), (b, .12), (m, .06), (c, -.02), (end, .02), (still, .03), (T, 0))]
        pitch = k((0, 0), (.12, 1), (.34, -17), (b, -50), (b + .10, -44), (m, -4), (c, 13), (c + .07, 12), (end, 3), (still, -3), (T, 0))
        p.add(Hips=(pitch, 0), Spine=(k((0, 0), (.34, -3), (b, -5), (m, 15), (c, 6), (end, 15), (still, 4), (T, 0)), 0), Chest=(k((0, 0), (.34, -4), (b, -3), (m, 11), (c, 2), (end, 11), (still, 2), (T, 0)), 0),
              Neck=(k((0, 0), (.10, -9), (.32, -8), (b - .06, 14), (b + .06, 20), (m, 22), (c, 10), (end, 12), (still, -6), (T, 0)), 0), Neck2=(k((0, 0), (.10, -6), (.34, 0), (b, 8), (m, 10), (c, -4), (end, 5), (T, 0)), 0),
              Head=(k((0, 0), (.10, -5), (.34, -6), (b - .06, 6), (b + .06, 8), (m, 8), (c, 4), (end, -2), (still, 2), (T, 0)), 0), Tail=(s.tail * k((0, 0), (.34, 4), (b, -34), (m, 18), (c, 62), (end, 26), (T, 0)), 0))
        four.ears(p, s, k((0, 0), (.10, -6), (.34, -6), (b, 44), (c, 30), (still, -4), (T, 0)), k((0, 0), (.10, -6), (.34, -6), (b, 44), (c, 30), (still, -4), (still + .10, 30), (still + .20, -4), (T, 0)))
        for i, leg in enumerate(four.FEET):
            front = leg[1] == 'F'; late = .025 * (i % 2)
            go = (.33 if front else b) + late; land = (c if front else end - .02) + late; near = (-.05 if front else .17) * h * (1 if i % 2 else .7); step = still + (0. if front else .03) + 1.6 * late
            if t < go: q = dict(y=0, z=0, pitch=0 if front else k((0, 0), (.36, 6), (b, 40)))
            elif t < land:
                fly = t - go; to = land - (.13 if front else .15); down = smooth((t - to) / (land - to)); up = smooth(fly / (.17 if front else .13)); under = y + h * (k((b, .52), (m, .42), (c, .20)) if front else k((b, .04), (b + .12, .16), (m, .37), (c, .40), (land, .10)))
                q = dict(y=max(0, under * up) * (1 - down) + R * down, z=(h * (k((go, 0), (b, .22), (m, .02), (c, -.05)) if front else k((go, 0), (go + .12, -.30), (m, .20), (land, .17)))) * (1 - down) + near * down, pitch=(1 - down) * (k((go, 0), (b, 66), (m, 88), (land, 40)) if front else k((go, 40), (go + .12, 74), (m, 70), (land, 20))), fold=(1 - down) * (k((go, 0), (b, 104), (m, 112), (land, 20)) if front else k((go, 0), (m, -14), (land, 0))))
            else: w = smooth((t - step) / .11); q = dict(y=R + .055 * h * sin(3.14159 * min(1, max(0, (t - step) / .11))), z=near * (1 - w), pitch=18 * bump(t, step, step + .11))
            p.feet[leg] = q
        return p
    return herd.homing(fn, HOME, .3, .3)


def ahead(fn, row, grazes=False):
    """The head is carried further ahead with the chin in, or the horns would stand in the arms of a rider. row: (time, share)."""
    def go(s, t, T):
        p = fn(s, t, T); w = K(t, *row) if len(row) > 1 else row[0][1]
        if grazes: w *= max(0., 1 - max(0., p.turns['Neck'][0] - 10) / 45)
        return p.add(Neck=(w * NECK, 0), Head=(w * HEAD, 0, 0))
    return go


def clips(s):
    c = horned.clips(s) | {'Bound': horned.bound(s)}; more = {k: v[3] for k, v in c.items()}
    e = style.hit; table = dict(Standing=(perching(), 121, True, {}), Eating=(plucking(), 121, True, {}), Walking=picking(), Running=springing(), Leaping=(popping(), 31, False, more['Leaping']), Striking=(butting(), 36, False, more['Striking']), Casting=(threatening(), 61, True, {}), Hurt=(jolting(), 17, False, {}), Falling=(toppling(), 40, False, {}),
                            Rising=(herd.homing(vaulting(), HOME, 0, .3), 70, False, {}), Bound=(climbing(), c['Bound'][1], False, more['Bound']))
    for k, row in AHEAD(e).items(): table[k] = (ahead(table[k][0], row, k == 'Eating'), *table[k][1:])
    return herd.soften(table, SOFT)


rig = Rig(J, four.legs(FRONT, HIND))
style = horned.Style(size=.90, rig=rig, walk=(1.04, 28, 17 / 28, .10), run=(2.45, 14, 4 / 14, .20), calm=.8, drop=(.045, .055), graze=(20, 70, 42, -72), dead=((0, 2, 0), (0, 3, 0), (0, 0, 24)), lift=.28, ear=.8, rear=32, hit=.56, rise=1.5)
anchors = {'Cast.L': ('Head', (.228, 1.445, -.030)), 'Cast.R': ('Head', (-.228, 1.445, -.030)), 'Mouth': ('Head', there(.290, -.062, 0.)), 'Back': ('Spine', (0, .890, -.10)), 'Seat': ('Spine', (0, .890, .03)), 'HeadTop': ('Head', (0, 1.64, .40)),
           'Brow': ('Head', (0, 1.270, .620))}
horned.build(HERE, 'ibex', m, rig, clips, style, anchors, dict(height=1.45, shoulder=.90, radius=.32, mass=90), held=('Beard', 'Crest', 'Nostrils', 'Tail'))
