"""Farm hen. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py"""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import bird
import finish
import flock
from motion import K, bump, smooth
from rig import Rig
from shape import Model, color, mix, oval, ring, tube

RUST, BACK, BREAST, HACKLE = color(166, 92, 50), color(134, 70, 40), color(192, 124, 72), color(204, 136, 66)
QUILL, TAIL, SHEEN = color(86, 52, 38), color(46, 38, 37), color(58, 50, 46)
COMB, FACE, BEAK, HORN, LEG, CLAW, EYE = color(196, 34, 26), color(176, 52, 40), color(172, 134, 78), color(120, 92, 60), color(184, 142, 66), color(74, 58, 46), color(44, 26, 20)

J = {'Hips': (None, (0, .225, -.040)), 'Chest': ('Hips', (0, .230, .010)), 'Neck': ('Chest', (0, .235, .035)), 'Neck2': ('Neck', (0, .305, .108)), 'Head': ('Neck2', (0, .372, .100)), 'Jaw': ('Head', (0, .366, .132)), 'Tail': ('Hips', (0, .262, -.112))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Wing' + s: ('Chest', (m * .070, .222, .036)), 'Wing2' + s: ('Wing' + s, (m * .080, .224, -.048)),
          'Thigh' + s: ('Hips', (m * .034, .222, -.030)), 'Shin' + s: ('Thigh' + s, (m * .048, .172, .022)), 'Foot' + s: ('Shin' + s, (m * .046, .100, -.030)), 'Toes' + s: ('Foot' + s, (m * .046, .012, .000))}

m = Model(11)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)
EGG = ((0, 0), (.07, .52), (.32, .94), (.66, .92), (.94, .44), (1, 0))

trunk = [((-.138, .288), (-.120, .236), .022), ((-.105, .286), (-.096, .182), .052), ((-.055, .274), (-.058, .142), .074), ((.000, .268), (-.004, .124), .083), ((.045, .278), (.066, .131), .080), ((.066, .300), (.119, .178), .065),
         ((.078, .325), (.130, .240), .045), ((.084, .350), (.124, .292), .030), ((.090, .376), (.120, .338), .021)]
ROUND = (1.1, 1.26, 1.30, 1.30, 1.28, 1.18, 1.05, 1.0, 1.0)   # a ball on two legs
rings = [ring((a[0], a[1] + .012 * (k > 1.2)), (b[0], b[1] - .012 * (k > 1.2)), w * k, EGG) for (a, b, w), k in zip(trunk, ROUND)]


def hold(p):
    """The breast stays with the chest, the neck bends above it."""
    up = np.clip((p[1] - .225) / .075, 0, 1) * np.clip((p[2] - .02) / .05, 0, 1)
    far = np.clip((p[1] - .290) / .055, 0, 1)
    return {'Chest': 1 - up, 'Neck': up * (1 - far), 'Neck2': up * far}


def coat(c, n, i):
    t = np.clip((c[1] - .15) / .12, 0, 1)
    return (BREAST * (1 - t) + HACKLE * t if c[2] > -.01 else (BACK if n[1] > .35 else RUST) * (1 - .25 * (c[2] < -.08))), 1


m.shell('Body', rings, [{'Hips': 1}, {'Hips': 1}, mix('Hips', 'Chest', .2), mix('Hips', 'Chest', .8)] + [[hold(p) for p in r] for r in rings[4:]], coat, rough=.0025, caps=(.004, 0))

# long feathers of the neck, their tips in points over the shoulders
cape = [ring((.084, .374), (.126, .336), .022, EGG), ring((.058, .328), (.132, .286), .040, EGG), ring((.006, .281), (.139, .236), .067, EGG)]
for k in range(len(cape[2])):
    q = cape[2][k]; q += (np.array([0, -.020, -.006]) if k % 2 else np.array([0, .010, .006])) + m.rng.uniform(-.004, .004, 3)
m.shell('Hackle', cape, [{'Neck2': 1}, [{'Neck': .55, 'Neck2': .45}] * len(cape[1]), [{'Chest': .55, 'Neck': .45}] * len(cape[2])], lambda c, n, i: (HACKLE * (1.0 if i else .92), 1), rough=.0015, caps=(0, -.03))


def out(y, z):
    """Half width of the trunk."""
    best = []
    for r in rings[:6]:
        half = r[:len(EGG)]; o = np.argsort(half[:, 1]); best.append((np.interp(z, [0], [half[:, 2].mean()]), np.interp(y, half[o, 1], half[o, 0])))
    return np.interp(z, [b[0] for b in best], [b[1] for b in best])


def plate(rows, thick):
    """Thin shield on the flank from (z, top, bottom, z shift of the bottom)."""
    res = []
    for z, a, b, d in rows:
        pts = []
        for t, k in ((0, 0), (.30, 1), (.70, 1), (1, 0), (.65, -.35), (.35, -.35)):
            y = a + (b - a) * t; pts.append((max(out(y, z), .034) + .009 + thick * k, y, z + d * t))
        res.append(np.array(pts))
    return res


shield = plate([(.066, .258, .240, .002), (.050, .276, .212, .004), (.012, .284, .188, -.002), (-.032, .281, .186, -.010), (-.072, .272, .200, -.012), (-.100, .258, .226, -.004)], .009)
m.shell('Wings', shield, [{'Chest': .3, 'Wing.L': .7}] + [{'Wing.L': 1}] * 3 + [mix('Wing.L', 'Wing2.L', .5), {'Wing2.L': 1}], lambda c, n, i: (BACK * (1.25 if c[1] > .25 else 1.05) if i % 2 else RUST * .92, 1), mirror=True)
for name, a, b, z0, z1, rgb in (('Quills', .276, .244, -.062, -.138, BACK * .9), ('Quills2', .258, .220, -.064, -.156, QUILL), ('Quills3', .236, .198, -.060, -.140, TAIL * 1.3)):  # flight feathers
    mid = (a + b) / 2; half = (a - b) / 2; lean = np.clip((out(mid + .012, -.05) - out(mid - .012, -.05)) / .024, -.9, .9)
    rows = [np.array([(max(out(mid + rise, z), .036) + .005 + x + lean * y, mid + rise + y, z) for x, y in ((0, h), (.005, 0), (0, -h), (-.003, 0))]) for z, rise, h in ((z0, 0, half * .7), ((z0 + z1) / 2, .002, half), (z1 + .024, .005, half * .75))]
    m.shell(name, rows + [np.array([[max(out(mid, z1), .036) + .002, mid + .009, z1]])], {'Wing2.L': 1}, flat(rgb, 1), mirror=True)

for name, y, z, dy, dz, x, wide, lean in (('Tail', .272, -.104, .128, -.070, .0085, .034, .008), ('Tail2', .264, -.106, .092, -.104, .020, .034, .06), ('Tail3', .252, -.108, .050, -.106, .032, .032, .10)):  # folded like a roof
    p = [(x * .8, y, z), (x, y + dy * .45, z + dz * .5), (x * 1.2, y + dy * .80, z + dz * .84), (x * 1.3, y + dy, z + dz)]
    m.shell(name, tube(p, (wide * .8, wide, wide * .72), 4, up=(-lean, -dz, dy), flat=.18), [mix('Hips', 'Tail', .5)] + [{'Tail': 1}] * 3, lambda c, n, i: (SHEEN if i % 2 else TAIL, 1), rough=.0006, mirror=True)

SKULL = ((0, 0), (.22, .8), (.62, 1), (1, .35))
skull = [((.082, .384), (.096, .346), .013), ((.098, .400), (.112, .345), .0195), ((.122, .401), (.130, .349), .0185), ((.142, .388), (.144, .358), .011)]
def crown(r):
    a = ring(*r, SKULL + ((1, 0),)); return np.delete(a, 4, 0)  # flat below
m.shell('Head', [crown(r) for r in skull], {'Head': 1}, lambda c, n, i: (FACE, 0) if i >= 1 and c[1] < .388 and c[2] > .106 else (HACKLE * .9, 1), rough=.0006)
m.shell('Beak', tube([(0, .3745, .136), (0, .3745, .152), (0, .366, .172)], (.0095, .0070), 4, up=(0, 1, 0), flat=.85), {'Head': 1}, lambda c, n, i: (BEAK if i else HORN, 0))
m.shell('Jaw', tube([(0, .3635, .134), (0, .3635, .150), (0, .3640, .164)], (.0055, .0042), 4, up=(0, 1, 0), flat=1.2), {'Jaw': 1}, flat(BEAK * .85))
m.shell('Eyes', [np.array([[.0140, .382, .1275]]), oval(.0165, .3825, .1275, .0001, .0032, 4), np.array([[.0195, .3825, .1275]])], {'Head': 1}, flat(EYE), mirror=True)
saw = [(.158, .384, .392), (.146, .391, .430), (.134, .396, .412), (.120, .397, .450), (.106, .397, .420), (.092, .394, .440), (.080, .390, .408), (.066, .392, .404)]
m.shell('Comb', [np.array([(0, a - .004, z), (.0095, (a * 2 + b) / 3, z), (0, b, z), (-.0095, (a * 2 + b) / 3, z)]) for z, a, b in saw], {'Head': 1}, flat(COMB), rough=.0005)
m.shell('Wattles', [oval(.007, .362, .138, .0040, .0055, 4), oval(.011, .342, .138, .0070, .0110, 4), np.array([[.0095, .322, .136]])], {'Head': 1}, flat(COMB * .95), mirror=True)

drum = [oval(.040, .212, -.014, .020, .038), oval(.050, .168, .010, .027, .037), oval(.049, .132, -.008, .018, .025), oval(.046, .104, -.027, .0105, .013)]
m.shell('Legs', drum, [mix('Hips', 'Thigh.L', .6), mix('Thigh.L', 'Shin.L', .6), {'Shin.L': 1}, mix('Shin.L', 'Foot.L', .25)], lambda c, n, i: (RUST * .9 if i < 2 else BACK, 1), rough=.001, mirror=True)
shank = [oval(.046, .114, -.028, .0055, .007, 5), oval(.046, .098, -.029, .0078, .0095, 5), oval(.046, .055, -.014, .0056, .0068, 5), oval(.046, .010, .000, .0074, .0085, 5)]
scales = lambda c, n, i: (LEG * (1.06 if i % 2 else .90), 0)
m.shell('Feet', shank, [{'Shin.L': .6, 'Foot.L': .4}, {'Foot.L': 1}, {'Foot.L': 1}, mix('Foot.L', 'Toes.L', .6)], scales, rough=.0004, mirror=True)
for name, a, long, near in (('Toes', 4, .056, .003), ('Toes2', 42, .044, .0095), ('Toes2', -36, .046, .0095), ('Toes', 180, .026, .003)):
    d = np.array([np.sin(np.radians(a)), 0, np.cos(np.radians(a))]); o = np.array([.046, 0, 0])
    m.shell(name, tube([o + d * near + [0, .0070, 0], o + d * long * .62 + [0, .0055, 0], o + d * long + [0, .0012, 0]], (.0066, .0054), 4, up=(0, 1, 0), flat=.85), {'Toes.L': 1}, lambda c, n, i: (CLAW if i and n[2] ** 2 < 2 and abs(c - o)[[0, 2]].max() > long * .60 else LEG, 0), mirror=True)

rig = Rig(J, bird.legs(.050, .056))
anchors = {'Cast.L': ('Wing2.L', (.050, .236, -.150)), 'Cast.R': ('Wing2.R', (-.050, .236, -.150)), 'Mouth': ('Head', (0, .366, .172)), 'Back': ('Chest', (0, .278, -.02)), 'HeadTop': ('Head', (0, .424, .118))}

# ---- movement

HOME = dict(at=(0, -.01, 0), hips=(-3,), tail=(10,), head=(.01, -.02, 0))
PANIC = 30


def minding():
    """She looks at everything twice, with one eye and then with the other, and forgets the foot that she has just lifted."""
    keys = [(1.05, dict(at=(0, -.01, 0), hips=(-3, 0, 0), L=(0,) * 5)), (1.30, dict(at=(-.07, -.015, 0), hips=(-3, 0, 5), L=(-.03, .20, .02, 58, -24))), (2.30, dict(at=(-.07, -.01, 0), hips=(-4, 0, 5), L=(-.03, .24, .03, 62, -26))), (2.50, dict(at=(-.02, -.03, 0), hips=(-2, 0, 1), L=(0, .04, .02, 10, -6))), (2.58, dict(L=(0,) * 5)), (2.95, dict(at=(0, -.05, 0), hips=(-3, 0, 0), wing=(0,) * 7, tail=(10,))), (3.15, dict(wing=(.34, 14, 0, 0, 0, 0, 0), at=(0, .02, 0), tail=(22,))), (3.45, dict(wing=(.10, 4), tail=(4,)))]
    eyes = ((.12, (.03, -.01, -4, 52, 14)), (.42, (.03, .01, 2, 40, 26)), (.72, (.04, 0, -4, -50, -14)), (1.12, (.02, .05, 10, -34, -30)), (1.62, (.05, -.02, -8, 10, 0)), (1.86, (.05, -.02, -4, 58, 10)), (2.34, (.0, .06, 14, 0, 0)), (2.60, (.02, 0, -2, -46, -20)), (3.0, (0, -.03, -6, 0, 0)), (3.62, (0, 0, 0, 0, 0)))
    return flock.play(keys, 4., HOME, eyes, quick=.07, shake=[('hips', (0, 6, 5), 9, 3.0, 3.6), ('head', (0, 0, 0, 0, 16), 9, 3.0, 3.6)], loop=True)


def scratching():
    """Two kicks with one foot, two with the other, back, a look with one eye at what came to light, and then it is gone in three strokes."""
    low = dict(at=(0, -.10, -.03), hips=(24, 0, 0), chest=(6, 0), tail=(2,), head=(-.30, .12, 34), jaw=(0,), L=(0, 0, .04, 0, 0), R=(0, 0, -.02, 0, 0), wing=(0,) * 7); keys = [(0, low)]
    for foot, t, m in (('L', .08, 1), ('R', .66, -1)):
        home_ = low[foot]
        for i in (0, 1): a = t + .24 * i; keys += [(a + .07, {foot: (.03, .15, .20, 24, -24), 'at': (-.06 * m, -.07, -.01), 'hips': (18, -4 * m, 5 * m)}), (a + .19, {foot: (.05, .012, -.24, 34, 0), 'at': (-.07 * m, -.11, .01), 'hips': (29, 8 * m, 6 * m), 'tail': (18,)})]
        keys += [(t + .50, {foot: home_, 'at': (0, -.10, -.03), 'hips': (24, 0, 0), 'tail': (2,)})]
    peck = lambda t: [(t, dict(head=(-.42, .12, 44), jaw=(22,), hips=(28, 0, 0))), (t + .06, dict(head=(-.735, .17, 66), jaw=(12,), hips=(36, 0, 0), at=(0, -.12, 0), tail=(-4,))), (t + .13, dict(head=(-.50, .13, 50), jaw=(0,), hips=(30, 0, 0)))]
    keys += [(1.22, dict(head=(-.30, .10, 30), at=(0, -.09, -.08), hips=(22, 0, 0)))] + peck(1.62) + peck(1.80) + peck(2.02) + [(2.36, dict(head=(.02, .0, -16), hips=(2, 0, 0), at=(0, -.03, -.04), jaw=(14,), tail=(8,))), (2.46, dict(jaw=(0,))), (2.56, dict(head=(.03, .0, -20), jaw=(12,))), (2.66, dict(jaw=(0,))), (3., low)]
    return flock.play(keys, 3., None, ((1.24, (.02, 0, 0, 44, 30)), (1.55, (0,) * 5), (2.70, (0, 0, 0, -30, 0)), (2.90, (0,) * 5)), quick=.07, loop=True)


def pacing(s):
    """The head stands in the air like a nail in a wall and the body walks away under it; then the head is ahead again. Each foot is lifted as if the grass were wet."""
    return flock.gait(s, (.62, 22, .62, .17), dict(at=[(0, (0, -.060, 0)), (.31, (.060, -.030, .01)), (.5, (0, -.060, 0)), (.81, (-.060, -.030, .01))], hips=[(0, (2, -9, 0)), (.31, (-2, 0, 7)), (.5, (2, 9, 0)), (.81, (-2, 0, -7))], chest=[(0, (0, 6, 0)), (.5, (0, -6, 0))], tail=[(.1, (14, 6)), (.35, (4, 0)), (.6, (14, -6)), (.85, (4, 0))], head=[(0, (-.03, -.03, 2)), (.5, (-.03, -.03, 2))]), still=.80, back=88, fold=26, reach=.03, close=.045)


def fleeing(s):
    """All of her goes at once and not in one direction: wings, neck, voice, and the feet out to the sides."""
    return flock.gait(s, (1.55, 10, .36, .19), dict(at=[(.18, (.075, -.085, 0)), (.43, (0, -.010, 0)), (.68, (-.075, -.085, 0)), (.93, (0, -.010, 0))], hips=[(0, (17, -12, 0)), (.18, (21, 0, 11)), (.5, (17, 12, 0)), (.68, (21, 0, -11))], chest=[(0, (-4, 7, 0)), (.5, (-4, -7, 0))], tail=[(0, (4, 10)), (.5, (4, -10))], head=[(.1, (.0, .16, -10, 9, 8)), (.35, (.04, .12, -4, 0, 0)), (.6, (.0, .16, -10, -9, -8)), (.85, (.04, .12, -4, 0, 0))], jaw=[(.1, (18,)), (.35, (4,)), (.6, (18,)), (.85, (4,))],
        wing=[(.02, (.95, 74, 8, 0, 14, 0, 0)), (.27, (1., -14, 18, 0, 0, 0, 0)), (.52, (.95, 74, 8, 0, 14, 0, 0)), (.77, (1., -14, 18, 0, 0, 0, 0))]), heel=55, back=92, land=4, close=-.035)


def fluttering():
    """Four beats too many for a hop so small. The feet hang down and look for the ground."""
    beat = lambda t, f: (t, dict(wing=(.97, f, 8, 0, 8, 0, 0)))
    keys = [(.17, dict(at=(0, -.14, -.05), hips=(15, 0, 0), head=(-.18, .06, 8), tail=(-4,), wing=(0,) * 7)), (.27, dict(at=(0, .08, .02), hips=(-18, 0, 0), head=(.14, .08, -14), tail=(24,), jaw=(20,))), (.45, dict(at=(0, .62, .06), hips=(-6, 0, 4), head=(.66, .06, -2), jaw=(8,))), (.62, dict(at=(0, .16, .03), hips=(-16, 0, -4), head=(.20, .05, 12), tail=(26,))), (.71, dict(at=(0, -.15, .03), hips=(10, 0, 0), head=(-.16, .06, 6), jaw=(0,), tail=(-6,))), (.80, dict(at=(0, .0, 0), hips=(-4, 0, 0)))]
    keys += [beat(.24, 78), beat(.32, -26), beat(.39, 62), beat(.46, -22), beat(.53, 56), beat(.60, -10), beat(.67, 48), beat(.74, 8)] + flock.air(.25, .645, ((-4, 0, 8), 24, -8, 52), .06, .06)
    return flock.play(keys, 26 / 30, HOME)


def pecking_():
    """She makes herself tall and wide, and then only the beak was meant."""
    keys = [(.20, dict(at=(0, .03, -.09), hips=(-18, 0, 0), chest=(-4, 0), head=(.08, -.14, -14), wing=(.72, 30, 0, 0, 20, 0, 0), tail=(26,), jaw=(18,))), (.308, dict(at=(0, -.055, .12), hips=(25, 0, 0), chest=(7, 0), head=(-.27, .36, 26), wing=(.85, 58, -10, 0, 8, 0, 0), tail=(-18,), jaw=(2,), L=(0, 0, .17), R=(0, 0, 0, 20, 0))), (.38, dict(at=(0, -.05, .09), hips=(20, 0, 0), head=(-.24, .28, 22), wing=(.45, 20))), (.52, dict(at=(0, -.02, -.02), hips=(-6, 0, 0), chest=(0, 0), head=(.05, -.03, -10, 20, 0), wing=(.12, 6), jaw=(12,), L=(0, .0, .17), R=(0,) * 5, tail=(16,))), (.60, dict(L=(0, .07, .08, 30, -12), jaw=(0,))), (.68, dict(L=(0,) * 5))]
    keys.insert(1, (.26, dict(L=(0, .12, .10, 36, -16)))); keys.insert(0, (.18, dict(L=(0,) * 5))); return flock.play(keys, .7, HOME)


def scolding():
    """She lets the wings hang to the ground, puts up the tail and goes from side to side in front of you; every step a word."""
    side = lambda t, m: [(t, dict(at=(.09 * m, -.085, -.02), hips=(6, 16 * m, 7 * m), chest=(0, 8 * m), tail=(34, -12 * m), head=(-.16, .13, 6, 14 * m, 12 * m)))]
    keys = side(0, 1) + side(1., -1) + [(2., side(0, 1)[0][1])] + [(.25 * i, dict(jaw=(4,), wing=(.62, -6, 6, 0, 26, 0, 0))) for i in range(9)] + [(.25 * i + .10, dict(jaw=(24,), wing=(.72, 4, 10, 0, 22, 0, 0))) for i in range(8)]
    keys += [(.30, dict(R=(0,) * 5)), (.45, dict(R=(0, .11, 0, 34, -14))), (.60, dict(R=(0,) * 5)), (1.30, dict(L=(0,) * 5)), (1.45, dict(L=(0, .11, 0, 34, -14))), (1.60, dict(L=(0,) * 5))]
    return flock.play(keys, 2., None, loop=True)


def squawking():
    keys = [(.10, dict(at=(-.05, .07, -.08), hips=(-16, -10, 10), head=(.06, -.14, -24, -30, 16), jaw=(28,), wing=(.95, 66, 0, 0, 20, 0, 0), tail=(28,), L=(0, .09, -.03, 30, -10), R=(.03, .10, -.06, 34, -10))), (.20, dict(at=(-.03, -.10, -.05), hips=(8, -4, -4), head=(-.10, .05, 8, -10, -6), wing=(.80, -4, 10, 0, 0, 0, 0), jaw=(8,), L=(0, 0, 0, 0, 0), R=(0, 0, 0, 0, 0))), (.30, dict(at=(-.01, -.02, 0), hips=(-5, 0, 2), wing=(.40, 26), head=(.03, 0, -6, 12, 0), jaw=(14,), tail=(16,)))]
    return flock.play(keys, 14 / 30, HOME)


DEAD = dict(at=(0.05, -0.3, 0.06), hips=(-7, 12, -1.2), chest=(4, 4, 0), tail=(-100, 8, -10, 0), head=(-0.8, 0.28, 32, 38, 112), jaw=(10,), wing=(0.1, -6, 0, 0, 0, 0, 0), wingR=(0.86, -7, -10, -52, 6, 0, 10))
LEGS = dict(L=((44, 38, -20), 40, -10, 77), R=((28, 28, 15), 48, 6, 81))


def dropping_():
    """One leap with everything she has, then nothing holds: the legs run on for a step, the breast is on the ground, the wing slides out."""
    keys = [(.09, dict(at=(0, .06, -.06), hips=(-18, 0, -5), head=(.06, -.14, -28), jaw=(28,), wing=(.95, 70, 0, 0, 20, 0, 0), tail=(28,), L=(0, .08, 0, 30, 0), R=(0, .08, 0, 30, 0))), (.20, dict(at=(.03, -.08, .02), hips=(6, 6, 8), head=(-.04, .08, 0, 10, 20), wing=(.85, -4), L=(0,) * 5, R=(0, 0, .12))), (.32, dict(at=(-.05, -.06, .08), hips=(10, -6, -10), head=(-.06, .10, 10, -16, -30), wing=(.80, 34), L=(0, 0, .10), jaw=(14,))), (.50, dict(at=(.04, -.26, .10), hips=(16, 8, 14), head=(-.40, .26, 26, 20, 40), wing=(.60, 10), tail=(4,)))]
    return flock.dying(keys, DEAD, (.42, .74), HOME, LEGS, kick=((.80, 'R', 16), (.93, 'L', -8)))


def rising_():
    """She has only slept, it seems: up, a shake, and one look round whether anybody saw."""
    keys = [(.30, dict(at=(0, -.28, 0), hips=(8, 0, 4), head=(-.30, .10, -4), wing=(.70, 30), jaw=(12,))), (.44, dict(wing=(.75, -6))), (.62, dict(at=(0, -.14, .02), hips=(16, 0, 0), head=(-.08, .10, 4), wing=(.55, 34), jaw=(4,), tail=(-4,))), (.78, dict(at=(0, .02, 0), hips=(-8, 0, 0), head=(.05, -.03, -8), wing=(.22, 10), tail=(20,), jaw=(0,))), (1.10, dict(at=(0, -.01, 0), hips=(-3, 0, 0), wing=(.14, 5), head=(.02, -.02, -4, 34, 10))), (1.16, dict(head=(.02, -.02, -4, 34, 10)))]
    return flock.getting(keys, DEAD, .34, HOME, LEGS, (.26, .60), shake=[('hips', (0, 8, 6), 9, .74, 1.14), ('head', (0, 0, 0, 0, 22), 9, .74, 1.10)])


def clips(s):
    return {'Standing': (minding(), 121, True, {}), 'Eating': (scratching(), 91, True, {}), 'Walking': pacing(s), 'Running': fleeing(s), 'Leaping': (fluttering(), 27, False, dict(air=[8 / 30, 18 / 30])), 'Striking': (pecking_(), 22, False, dict(hits=[9 / 30])), 'Casting': (scolding(), 61, True, {}), 'Hurt': (squawking(), 15, False, {}), 'Falling': (dropping_(), 32, False, {}), 'Rising': (rising_(), 40, False, {})}


finish.build(HERE, 'chicken', m, rig, clips, bird.Style(.42, rig), anchors, dict(height=.42, shoulder=.28, radius=.10, mass=2.5), bare=('Hackle', 'Wings', 'Quills', 'Quills2', 'Quills3'))
