"""Giant hunting spider. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py"""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import finish
import many
from shape import Model, color, ring, tube

DARK, BROWN, GREY, BUFF, UNDER = color(73, 59, 46), color(98, 79, 59), color(113, 101, 79), color(146, 126, 94), color(64, 55, 46)
CHITIN, RED, EYE, FACE = color(38, 31, 29), color(84, 44, 31), color(17, 14, 15), color(120, 100, 76)

J = {'Hips': (None, (0, .37, .12)), 'Abdomen': ('Hips', (0, .395, .015)), 'Head': ('Hips', (0, .41, .285)), 'Palps': ('Head', (0, .37, .37))}
for s, m in (('.L', 1), ('.R', -1)): J |= {'Fang' + s: ('Head', (m * .045, .285, .525))}
TOES = ((.60, .90), (.97, .42), (.94, -.20), (.63, -.90))
PAIRS = [((.120, .335, .300), TOES[0], (.33, .69), (.76, .30)), ((.128, .335, .225), TOES[1], (.33, .665), (.76, .28)), ((.128, .335, .150), TOES[2], (.33, .63), (.76, .265)), ((.120, .335, .075), TOES[3], (.31, .695), (.77, .31))]
LEGS = many.legs(J, PAIRS)

m = Model(7)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)
SHIELD = ((0, 0), (.02, .25), (.17, .80), (.36, 1), (.52, .90), (.80, .52), (1, 0))


def carapace(c, n, i):
    if c[1] < .385: return UNDER, 0
    if abs(c[0]) < .034 and n[1] > .5: return BUFF * (.92 if i % 2 else 1), 1
    return (DARK if n[1] > .72 else BROWN), 1


m.shell('Body', [ring(a, b, w, SHIELD) for a, b, w in (((.030, .435), (.035, .330), .060), ((.060, .480), (.075, .290), .134), ((.135, .512), (.140, .262), .190), ((.215, .520), (.215, .255), .204), ((.290, .512), (.285, .262), .172), ((.335, .498), (.330, .285), .120))], {'Hips': 1}, carapace, rough=.004, caps=(.004, 0))

BROW = ((0, 0), (.03, .34), (.22, 1), (.60, .92), (.92, .55), (1, 0))
m.shell('Head', [ring(a, b, w, BROW) for a, b, w in (((.270, .508), (.27, .33), .100), ((.335, .537), (.345, .315), .116), ((.395, .530), (.405, .325), .108), ((.432, .490), (.436, .345), .088))], {'Head': 1},
        lambda c, n, i: (UNDER, 0) if c[1] < .37 else (BUFF if n[1] > .7 and abs(c[0]) < .034 else FACE if n[2] > .5 else BROWN, 1), rough=.002, caps=(0, .008))
for x, y, z, r in ((.030, .468, .443, .020), (.068, .511, .400, .016), (.017, .431, .448, .0105), (.050, .436, .439, .0105)):  # two large ones to the front, two on the corners, a row of small ones
    d = np.array([x * (.6 if r > .017 else 1.6), .02 if y < .5 else .05, .10]); d /= np.linalg.norm(d); o = np.array([x, y, z])
    m.shell('Eyes', tube([o - d * r * .5, o + d * r * .75], (r,), 5, up=(0, 1, 0)), {'Head': 1}, flat(EYE), mirror=True)

m.shell('Jaws', tube([(.044, .415, .405), (.050, .394, .470), (.052, .340, .522), (.046, .276, .542)], (.046, .056, .053, .037), 6, False, (0, 1, .4)), {'Head': 1}, lambda c, n, i: ((BROWN, BROWN * 1.15, DARK)[min(i, 2)], 1), rough=.002, mirror=True)
m.shell('Fangs', tube([(.044, .292, .530), (.042, .236, .564), (.036, .176, .552), (.024, .122, .512)], (.025, .023, .014), 4, up=(0, 0, 1)), {'Fang.L': 1}, lambda c, n, i: (RED if i == 0 else CHITIN, 0), mirror=True)
palp = [(.078, .345, .375), (.130, .425, .475), (.153, .428, .520), (.176, .300, .645), (.168, .205, .695), (.158, .110, .715)]
rings = tube(palp, (.028, .034, .036, .032, .036), 5, up=(0, 1, 0)); many.hem(rings[3], (0, -.7, .6), .02, .10, .5)
m.shell('Palps', rings, {'Palps': 1}, lambda c, n, i: ((BROWN, GREY, BROWN, BUFF, DARK)[i], 1), rough=.002, mirror=True)

EGG = ((0, 0), (.02, .24), (.10, .58), (.26, .88), (.47, 1), (.70, .90), (.90, .52), (1, 0))
FRONT = ((.030, .428, .030, .350, .035, 0), (-.030, .524, -.020, .275, .146, 0), (-.125, .580, -.110, .222, .216, .010), (-.235, .594, -.205, .200, .245, 0))
REAR = ((-.180, .566, -.160, .226, .214, 0), (-.300, .584, -.270, .204, .238, .014), (-.385, .548, -.355, .224, .206, .018), (-.455, .492, -.430, .258, .152, .016), (-.518, .424, -.500, .306, .084, .006))


def pelt(part, rows, long, chevrons):
    """One coat of hair on the abdomen: its rings are ragged, so the bands of color between them turn into chevrons."""
    rings = [many.hem(ring((z0, y0), (z1, y1), w, EGG), (0, -.12, -1), q, .02, 1) for z0, y0, z1, y1, w, q in rows]
    if long: many.hem(rings[-1], (0, -.14, -1), long, .025, .5)
    def paint(c, n, i):
        if n[1] < -.35: return UNDER * 1.1, 1
        if n[1] > .4 and abs(c[0]) < chevrons.get(i, (0, 0))[0]: return chevrons[i][1], 1
        return (BROWN if n[1] > .15 else BROWN * .88) * (1.06, .97)[i % 2], 1
    m.shell(part, rings, {'Abdomen': 1}, paint, rough=.005, caps=(0, -.03 if long else .012), hold=(0,))


pelt('Abdomen', FRONT, .034, {1: (.050, DARK), 2: (.075, DARK)})
pelt('Pelt', REAR, 0, {1: (.115, BUFF * .92), 2: (.06, DARK), 3: (.085, BUFF * .84)})
m.shell('Spinners', tube([(.024, .352, -.49), (.030, .350, -.548), (.022, .354, -.580)], (.022, .018), 4, up=(0, 1, 0)), {'Abdomen': 1}, flat(GREY * .8, 1), mirror=True)
for z, a, size in ((-.07, 48, .09), (-.12, 92, .09), (-.17, 26, .09), (-.21, 66, .11), (-.24, 108, .10), (-.30, 42, .10), (-.32, 84, .11), (-.37, 16, .09), (-.39, 58, .10), (-.41, 104, .09), (-.45, 34, .08), (-.47, 78, .08)):  # locks that stand off
    top, low, wide = (np.interp(-z, [-q[0] for q in FRONT[1:] + REAR[2:]], [q[k] for q in FRONT[1:] + REAR[2:]]) for k in (1, 3, 4)); a = np.radians(a); out = np.array([np.sin(a), np.cos(a), 0])
    many.tuft(m, 'Locks', np.array([wide * np.sin(a) * .93, (top + low) / 2 + (top - low) / 2 * np.cos(a) * .93, z]), np.array([0, -.06, -.94]) * size + out * size * .32, out, size * .62, 'Abdomen', BROWN * (1.10, .92, 1.0)[round(a * 100) % 3])

femur = lambda c, n, i: ((UNDER, BROWN, BUFF, DARK)[i] * (.72 if n[1] < -.5 else 1), 1)
tibia = lambda c, n, i: ((DARK, BROWN, GREY, DARK)[i], 1)
foot = lambda c, n, i: ((BUFF, BROWN, DARK, CHITIN)[i], 1 if i < 3 else 0)
ROWS = (('Femora', ((-.05, .033, 0), (.26, .060, .008), (.70, .058, .018), (.84, .053, .016), (1.0, .047, 0)), .018, .026), ('Tibiae', ((-.10, .033, 0), (.03, .055, 0), (.26, .051, .018), (.60, .053, .022), (.97, .039, 0)), .055, .022), ('Feet', ((-.12, .026, 0), (.16, .036, .010), (.50, .033, .014), (.87, .026, 0)), 0, -.008))
HAIR = ((0, .50, 24, .115, BROWN * 1.08), (0, .42, -48, .10, BROWN), (1, .38, -26, .12, GREY * .95), (1, .62, 34, .115, BROWN), (2, .36, 6, .085, BROWN))
many.limbs(m, J, TOES, ROWS, (femur, tibia, foot), (1.06, 1., .94, 1.08), hair=HAIR)

rig = many.Rig(J, LEGS)
anchors = {'Cast.L': ('Foot1.L', (TOES[0][0], .02, TOES[0][1])), 'Cast.R': ('Foot1.R', (-TOES[0][0], .02, TOES[0][1])), 'Mouth': ('Head', (0, .20, .55)), 'Spinner': ('Abdomen', (0, .352, -.585)), 'Back': ('Hips', (0, .52, .16)), 'HeadTop': ('Head', (0, .56, .36)), 'Belly': ('Hips', (0, .25, .16))}
finish.build(HERE, 'spider', m, rig, many.clips, many.Style(.55), anchors, dict(height=.72, shoulder=.55, radius=.60, mass=60), held=('Fangs',))
