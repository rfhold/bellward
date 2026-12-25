"""Farm hen. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py"""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import bird
import finish
from rig import Rig
from shape import Model, color, mix, oval, ring, tube

RUST, BACK, BREAST, HACKLE = color(150, 82, 46), color(120, 64, 38), color(172, 104, 60), color(178, 108, 54)
QUILL, TAIL, SHEEN = color(86, 52, 38), color(46, 38, 37), color(58, 50, 46)
COMB, FACE, BEAK, HORN, LEG, CLAW, EYE = color(152, 40, 32), color(148, 58, 46), color(172, 134, 78), color(120, 92, 60), color(184, 142, 66), color(74, 58, 46), color(44, 26, 20)

J = {'Hips': (None, (0, .225, -.040)), 'Chest': ('Hips', (0, .230, .010)), 'Neck': ('Chest', (0, .235, .035)), 'Neck2': ('Neck', (0, .305, .108)), 'Head': ('Neck2', (0, .372, .100)), 'Jaw': ('Head', (0, .366, .132)), 'Tail': ('Hips', (0, .262, -.112))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Wing' + s: ('Chest', (m * .070, .222, .036)), 'Wing2' + s: ('Wing' + s, (m * .080, .224, -.048)),
          'Thigh' + s: ('Hips', (m * .034, .222, -.030)), 'Shin' + s: ('Thigh' + s, (m * .048, .172, .022)), 'Foot' + s: ('Shin' + s, (m * .046, .100, -.030)), 'Toes' + s: ('Foot' + s, (m * .046, .012, .000))}

m = Model(11)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)
EGG = ((0, 0), (.07, .52), (.32, .94), (.66, .92), (.94, .44), (1, 0))

trunk = [((-.138, .288), (-.120, .236), .022), ((-.105, .286), (-.096, .182), .052), ((-.055, .274), (-.058, .142), .074), ((.000, .268), (-.004, .124), .083), ((.045, .278), (.066, .131), .080), ((.066, .300), (.119, .178), .065),
         ((.078, .325), (.130, .240), .045), ((.084, .350), (.124, .292), .030), ((.090, .376), (.120, .338), .021)]
rings = [ring(*r, EGG) for r in trunk]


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
            y = a + (b - a) * t; pts.append((max(out(y, z), .034) + .002 + thick * k, y, z + d * t))
        res.append(np.array(pts))
    return res


shield = plate([(.066, .258, .240, .002), (.050, .276, .212, .004), (.012, .284, .188, -.002), (-.032, .281, .186, -.010), (-.072, .272, .200, -.012), (-.100, .258, .226, -.004)], .009)
m.shell('Wings', shield, [{'Chest': .3, 'Wing.L': .7}] + [{'Wing.L': 1}] * 3 + [mix('Wing.L', 'Wing2.L', .5), {'Wing2.L': 1}], lambda c, n, i: (BACK * (1.25 if c[1] > .25 else 1.05) if i % 2 else RUST * .92, 1), mirror=True)
for name, a, b, z0, z1, rgb in (('Quills', .276, .244, -.062, -.138, BACK * .9), ('Quills2', .258, .220, -.064, -.156, QUILL), ('Quills3', .236, .198, -.060, -.140, TAIL * 1.3)):  # flight feathers
    mid = (a + b) / 2; half = (a - b) / 2; lean = np.clip((out(mid + .012, -.05) - out(mid - .012, -.05)) / .024, -.9, .9)
    rows = [np.array([(max(out(mid + rise, z), .036) - .001 + x + lean * y, mid + rise + y, z) for x, y in ((0, h), (.005, 0), (0, -h), (-.003, 0))]) for z, rise, h in ((z0, 0, half * .7), ((z0 + z1) / 2, .002, half), (z1 + .024, .005, half * .75))]
    m.shell(name, rows + [np.array([[max(out(mid, z1), .036) + .002, mid + .009, z1]])], {'Wing2.L': 1}, flat(rgb, 1), mirror=True)

for name, y, z, dy, dz, x, wide, lean in (('Tail', .272, -.104, .098, -.066, .0065, .025, .008), ('Tail2', .264, -.106, .080, -.088, .014, .026, .06), ('Tail3', .252, -.108, .052, -.096, .022, .025, .10)):  # folded like a roof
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
saw = [(.152, .386, .391), (.144, .392, .410), (.135, .397, .404), (.125, .398, .420), (.115, .398, .408), (.103, .397, .418), (.092, .392, .402), (.080, .394, .401)]
m.shell('Comb', [np.array([(0, a - .004, z), (.0036, (a * 2 + b) / 3, z), (0, b, z), (-.0036, (a * 2 + b) / 3, z)]) for z, a, b in saw], {'Head': 1}, flat(COMB), rough=.0005)
m.shell('Wattles', [oval(.007, .360, .137, .0025, .004, 4), oval(.009, .345, .136, .0036, .0078, 4), np.array([[.0085, .333, .135]])], {'Head': 1}, flat(COMB * .95), mirror=True)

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
finish.build(HERE, 'chicken', m, rig, bird.clips, bird.Style(.42, rig), anchors, dict(height=.42, shoulder=.28, radius=.10, mass=2.5), bare=('Hackle', 'Wings', 'Quills', 'Quills2', 'Quills3'))
