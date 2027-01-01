"""The Black dragon of the volcano. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py"""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import dragon
import finish
from dragon import Fan, Model, Trunk, lerp, pair, paw, plate, scutes, spike, unit
from rig import rx
from shape import color, mix, ring
from upright import rod

# cold and dark above, so that neither the rock nor the light of the lava has his color; pale below, and the throat glows like embers
COAL, SLATE, EARTH, SOOT, UMBER = color(44, 47, 58), color(66, 72, 84), color(94, 99, 106), color(34, 35, 44), color(214, 182, 136)
OX, WINE, BONE = color(132, 54, 50), color(74, 36, 46), color(104, 106, 114)
HORN, TIP, CLAW, TOOTH, MAW, AMBER, PUPIL, SCAR = color(112, 104, 98), color(232, 214, 176), color(206, 190, 158), color(246, 234, 206), color(178, 58, 40), color(255, 196, 64), color(18, 15, 14), color(176, 150, 142)
EMBER = color(240, 138, 62)

J = {'Hips': (None, (0, 2.0, -1.28)), 'Chest': ('Hips', (0, 1.95, .10)), 'Neck': ('Chest', (0, 2.20, 1.50)), 'Neck2': ('Neck', (0, 2.92, 2.06)), 'Neck3': ('Neck2', (0, 3.32, 2.54)),
     'Head': ('Neck3', (0, 3.48, 3.26)), 'Jaw': ('Head', (0, 3.192, 3.343)), 'Tail': ('Hips', (0, 1.70, -2.10)), 'Tail2': ('Tail', (0, 1.32, -3.20)), 'Tail3': ('Tail2', (0, .98, -4.35)), 'Tail4': ('Tail3', (0, .70, -5.55))}
for s, k in (('.L', 1), ('.R', -1)):
    J |= {'Upper' + s: ('Chest', (k * .56, 1.80, 1.18)), 'Fore' + s: ('Upper' + s, (k * .90, 1.14, .88)), 'ForeFoot' + s: ('Fore' + s, (k * .84, .32, 1.20)),
          'Thigh' + s: ('Hips', (k * .45, 1.80, -1.32)), 'Shin' + s: ('Thigh' + s, (k * .86, 1.16, -.94)), 'Foot' + s: ('Shin' + s, (k * .76, .50, -1.74)),
          'Wing' + s: ('Chest', (k * .44, 2.42, 1.00)), 'Wing2' + s: ('Wing' + s, (k * 1.62, 2.84, .60)), 'Wing3' + s: ('Wing2' + s, (k * 3.34, 3.10, 1.52))}
for s, k in (('.L', 1), ('.R', -1)): J['WingTip' + s] = 'Wing3' + s, (k * 5.42, 2.94, .92)   # half way out on the first finger
J['Throat'] = 'Neck2', (0, 3.16, 2.86)                                                       # under the jaw; what hangs below it swells to the front
LEGS = dragon.legs(front=(.88, 1.94), hind=(.80, -.96)); m = Model(23)

BULL = ((0, 0), (.03, .32), (.11, .66), (.28, .93), (.50, 1), (.73, .87), (.92, .50), (1, 0))
NECK = ((0, 0), (.04, .38), (.16, .74), (.36, .97), (.58, 1), (.78, .86), (.93, .54), (1, 0))
TAIL = ((0, 0), (.05, .36), (.20, .70), (.42, .96), (.60, 1), (.80, .80), (.94, .45), (1, 0))
trunk = Trunk([((-7.10, .53), (-7.10, .44), .035, TAIL), ((-6.55, .60), (-6.53, .45), .062, TAIL), ((-5.92, .74), (-5.88, .52), .095, TAIL), ((-5.25, .94), (-5.19, .63), .135, TAIL), ((-4.58, 1.18), (-4.50, .78), .18, TAIL),
               ((-3.92, 1.45), (-3.81, .94), .235, TAIL), ((-3.30, 1.72), (-3.15, 1.10), .30, TAIL), ((-2.72, 1.98), (-2.54, 1.22), .385, TAIL), ((-2.22, 2.20), (-2.03, 1.25), .49, TAIL),
               ((-1.72, 2.34), (-1.62, 1.20), .58, BULL), ((-1.18, 2.38), (-1.13, 1.22), .60, BULL), ((-.55, 2.34), (-.55, 1.24), .57, BULL), ((.10, 2.40), (.08, 1.04), .67, BULL), ((.70, 2.56), (.70, .84), .81, BULL),
               ((1.20, 2.70), (1.28, .84), .83, BULL), ((1.56, 2.84), (1.84, 1.10), .71, BULL), ((1.72, 3.00), (2.14, 1.60), .50, NECK), ((1.80, 3.22), (2.26, 2.22), .375, NECK), ((1.90, 3.50), (2.38, 2.70), .30, NECK),
               ((2.15, 3.71), (2.60, 3.00), .27, NECK), ((2.58, 3.84), (2.96, 3.18), .265, NECK), ((3.10, 3.84), (3.32, 3.18), .29, NECK)],
              ('Tail4', 'Tail3', 'Tail2', 'Tail', 'Hips', 'Chest', 'Neck', 'Neck2', 'Neck3', 'Head'), {k: p for k, (_, p) in J.items()})


def flat(rgb, tint=0): return lambda c, n, i: (rgb, tint)


def hide(c, n, i):
    top, low = trunk.rows[min(i, len(trunk.rows) - 1)][:2]; t = (c[1] - low[1]) / (top[1] - low[1])
    return (COAL if n[1] > .72 else SLATE * .95 if t > .60 else EARTH if t > .28 else EARTH * .8), 1


m.shell('Body', trunk.rings(), [trunk.weights(u) for u in range(len(trunk.rows))], hide, rough=.018, caps=(.05, 0), hold=(0, 1))
cuts = [20.8, 19.5, 18.5, 17.2, 16.2, 14.9, 13.9, 12.6, 11.7, 10.4, 9.0, 7.9, 6.4]
scutes(m, 'Belly', trunk, cuts, (.80, .93), lambda c, n, i: (lerp(UMBER, EMBER, min(1, max(0, (c[2] - 1.5) / .9)) * (c[1] > 1.3)) * (1 if i % 2 == 0 else .62), 1))

# the front of the neck swells on a joint of its own
def swell(v):
    best = min(((np.linalg.norm(p - v), u, t) for u in np.arange(15.4, 20.7, .2) for t in np.arange(.4, 1.25, .05) for p in [trunk.at(u, min(1, t)) * [0, 1, 1] + max(0, t - 1) * np.array([0, -.2, .3])]), key=lambda q: q[0]) if 1.3 < v[1] < 3.5 and v[2] > 1.5 else (9, 0, 0)
    _, u, t = best; return 0. if _ > .6 else .95 * dragon.smooth((t - .50) / .35) * dragon.bump(u, 15.4, 20.6)


for part in ('Body', 'Belly'):
    for piece in m.parts[part]:
        piece['w'] = [({b: x * (1 - q) for b, x in w.items()} | {'Throat': q} if (q := swell(np.array(v) * [0, 1, 1])) > .02 else w) for v, w in zip(piece['v'], piece['w'])]

# the blades of the back
# few and uneven: small on the nape, tall between the wings, then ever lower; some have a broken neighbour at their side
for i, (u, h, back) in enumerate(((20.6, .22, .9), (19.3, .40, .8), (17.9, .30, .9), (16.5, .58, .75), (14.9, .86, .7), (13.35, .66, .8), (12.1, .38, .9), (10.7, .52, .8), (9.1, .34, .9), (7.5, .42, .8), (5.7, .24, 1.), (4.3, .30, .9), (2.7, .17, 1.))):
    at = trunk.at(u, 0); way = trunk.way(u); up = unit(at - trunk.at(u, .55) * [0, 1, 1]); w = trunk.weights(u)
    plate(m, 'Crest' + (' 2' if i % 2 else ''), at - up * h * .15, way, up + [(.10, -.07, .04)[i % 3], 0, 0], (h * 1.25, h * .15, h * 1.1), w, lambda c, n, j: ((SOOT * 1.3, SOOT * 1.6, HORN * 1.1, TIP)[min(j, 3)], 0), back)
    if i in (3, 5, 9): k = 1 if i % 4 == 1 else -1; q = trunk.at(u - .5, .10, k); plate(m, 'Crest', q - up * h * .1, way, up + [k * .5, 0, 0], (h * .7, h * .10, h * .55), trunk.weights(u - .5), lambda c, n, j: (SOOT * 1.1, 0), .9)
# the end of the tail: a flat blade like a spear, one barb torn off
E_ = trunk.at(.55, .5) * [0, 1, 1]; WAY = trunk.way(.9)
plate(m, 'Crest', E_ - WAY * .30, WAY, (0, 1, .1), (1.70, .27, .07), trunk.weights(.3), lambda c, n, j: (SOOT * 1.15, 0), .1)
plate(m, 'Crest', E_ - WAY * .12 + [.16, 0, 0], WAY + [-.85, 0, 0], (0, 1, .1), (.80, .13, .05), trunk.weights(.3), lambda c, n, j: (SOOT * 1.15, 0), .1)

# legs
def muscle(c, n, i): return (SLATE * .95 if n[1] > .28 else EARTH * .85 if n[2] < -.55 or n[1] < -.35 else COAL * (1.12 if n[2] > .4 else 1)), 1


fore = [(.42, 2.16, 1.06), (.66, 1.86, 1.15), (.86, 1.48, 1.03), (.925, 1.14, .86), (.905, .90, .95), (.87, .58, 1.10), (.845, .34, 1.20), (.84, .13, 1.34)]
m.shell('Legs', rod(fore, [(.34, .20), (.50, .30), (.43, .27), (.27, .22), (.285, .235), (.185, .155), (.145, .135), (.19, .21)], 8), [{'Chest': .5, 'Upper.L': .5}, {'Upper.L': 1}, {'Upper.L': 1}, mix('Upper.L', 'Fore.L', .5), {'Fore.L': 1}, {'Fore.L': 1}, mix('Fore.L', 'ForeFoot.L', .5), {'ForeFoot.L': 1}],
        muscle, rough=.012, mirror=True, caps=(0, .02))
hind = [(.28, 2.16, -1.38), (.56, 1.88, -1.36), (.76, 1.53, -1.18), (.87, 1.17, -.96), (.85, .94, -1.22), (.79, .66, -1.58), (.76, .49, -1.76), (.76, .28, -1.68), (.77, .13, -1.56)]
m.shell('Legs', rod(hind, [(.48, .18), (.68, .33), (.58, .32), (.32, .25), (.27, .215), (.155, .14), (.155, .14), (.135, .145), (.18, .205)], 8), [{'Hips': .6, 'Thigh.L': .4}, {'Thigh.L': 1}, {'Thigh.L': 1}, mix('Thigh.L', 'Shin.L', .5), {'Shin.L': 1}, {'Shin.L': 1}, mix('Shin.L', 'Foot.L', .5), {'Foot.L': 1}, {'Foot.L': 1}],
        muscle, rough=.012, mirror=True, caps=(0, .02))
last, m.rng = m.rng, np.random.default_rng(1)   # dice of their own: a claw whose lowest corner lies badly seems to slide
paw(m, (.84, 0, 1.30), 'ForeFoot.L', ((-30, .42), (-6, .49), (19, .47), (45, .37)), 1.22, flat(COAL, 1), flat(CLAW))
paw(m, (.77, 0, -1.60), 'Foot.L', ((-26, .41), (-2, .48), (23, .45), (49, .34)), 1.22, flat(COAL, 1), flat(CLAW))
m.rng = last

# head, in its own frame: z to the nose
HEAD = np.array(J['Head'][1]); BIG = 1.30; H = lambda r: np.array(r, float) * BIG @ rx(14).T + HEAD; own = {'Head': 1}
SKULL = ((0, 0), (.02, .45), (.10, .82), (.34, 1), (.70, .96), (1, .80), (1, 0)); JAW = ((0, 0), (0, .92), (.35, 1), (.80, .66), (1, .30), (1, 0))
skull = [((-.20, .06), (-.08, -.30), .22), ((-.04, .25), (.0, -.36), .33), ((.16, .335), (.16, -.32), .375), ((.36, .35), (.38, -.21), .345), ((.54, .265), (.54, -.185), .265), ((.78, .175), (.78, -.175), .215), ((1.04, .135), (1.04, -.172), .195), ((1.26, .155), (1.26, -.18), .195), ((1.42, .06), (1.40, -.215), .125)]
m.shell('Head', [H(ring(a, b, w, SKULL)) for a, b, w in skull], own, lambda c, n, i: (MAW if n[1] < -.85 and i > 2 else COAL if n[1] > .5 and i < 4 else SLATE * 1.05 if n[1] > .5 else EARTH if i < 5 else SLATE, 1), rough=.007, caps=(0, .02))
jaw = [((.02, -.235), (.04, -.43), .27), ((.24, -.215), (.24, -.455), .28), ((.50, -.200), (.50, -.385), .235), ((.78, -.188), (.78, -.335), .19), ((1.06, -.186), (1.06, -.32), .165), ((1.27, -.195), (1.26, -.30), .115)]
m.shell('Jaw', [H(ring(a, b, w, JAW)) for a, b, w in jaw], {'Jaw': 1}, lambda c, n, i: (MAW if n[1] > .8 else UMBER * .92 if n[1] > -.4 else UMBER * .8, 1), rough=.006, caps=(0, .015))
m.shell('Eyes', [H([(x + q[0], y + q[1], z) for q in ((0, r), (.014, 0), (0, -r), (-.04, 0))]) for x, y, z, r in ((.332, .165, .36, .018), (.335, .160, .45, .072), (.290, .145, .55, .018))], own, flat(AMBER), mirror=True)
m.shell('Brows', [H(q) for q in rod([(.17, .345, -.02), (.30, .365, .18), (.375, .300, .42), (.265, .235, .72)], [(.04, .06), (.070, .095), (.062, .085), (.02, .03)], 5, (0, 1, 0))], own, lambda c, n, i: (SOOT * 1.3, 0), rough=.004, mirror=True)
for path, r in (([(.19, .22, .12), (.33, .33, -.14), (.43, .27, -.54), (.45, .12, -.98), (.37, .06, -1.36)], .135), ([(.31, -.04, .10), (.45, -.05, -.10), (.53, -.03, -.38), (.52, .04, -.70)], .072)):
    m.shell('Horns', [H(q) for q in spike(path, [r * (1 - .72 * i / len(path)) for i in range(len(path) - 1)], 5, (0, 0, 1))], own, lambda c, n, i, k=len(path) - 2: (lerp(HORN, TIP, max(0, i / k - .25)), 0), rough=.005, mirror=True)


def teeth(part, bone, rows, way):
    for x, y, z, long in rows: m.shell(part, [H([(x + .024, y, z), (x - .012, y, z + .024), (x - .012, y, z - .024)]), H([(x + .012, y + way * long, z - .01)])], {bone: 1}, flat(TOOTH), mirror=True)


teeth('Teeth', 'Head', [(.222, -.160, .56, .07), (.200, -.155, .72, .13), (.176, -.153, .88, .08), (.164, -.155, 1.03, .12), (.160, -.160, 1.17, .08), (.128, -.180, 1.31, .16)], -1)
teeth('Lower teeth', 'Jaw', [(.188, -.205, .64, .08), (.168, -.200, .80, .10), (.158, -.200, .955, .07), (.146, -.205, 1.10, .13), (.075, -.210, 1.23, .09)], 1)
P = lambda q: H(np.array(q, float)); V = lambda q: np.array(q, float) @ rx(14).T
pair(m, 'Nostrils', P((.118, .110, 1.30)), V((.05, .05, 1)), V((.75, .62, .1)), (.10, .030, .012), own, flat(PUPIL)); pair(m, 'Pupils', P((.352, .160, .455)), V((0, 1, .12)), V((1, .05, .1)), (.150, .020, .010), own, flat(PUPIL))
for q, way, size in (((.335, -.17, .10), (.25, .05, -1), (.30, .06, .09)), ((.315, -.27, .24), (.25, -.05, -1), (.26, .05, .08))): pair(m, 'Jowls', P(q), -V(way), V((1, -.15, 0)), size, own if size[0] > .28 else {'Jaw': 1}, flat(SOOT * 1.25), .9)
for u, t, k, turn_, long in ((16.9, .42, 1, .35, .62), (16.5, .47, 1, .32, .72), (16.15, .53, 1, .28, .50), (10.6, .40, -1, -.5, .75), (7.4, .36, 1, .9, .55)):  # old scars
    n = trunk.at(u, t, k, 1.) - trunk.at(u, t, k); w = trunk.way(u, t, k); plate(m, 'Scars', trunk.at(u, t, k, .012), w + np.cross(n, w) * turn_ * k, n, (long, .030, .022), trunk.weights(u), flat(SCAR), .5)

# wings
fan = Fan(J, [(7.50, 2.70, .32), (6.45, 2.48, -1.58), (4.75, 2.34, -2.78), (2.95, 2.26, -2.88)], (1, (0, .65), (0, .54), (.14, .42)), ((.46, 2.30, .88), (.52, 2.08, -1.60)), trunk)
fan.skin(m, 'Skin', (0, .16, .34, .52, .70, .86, 1), lambda c, n, i: (lerp(WINE, OX, min(1, i / 5)), 1), torn={('.L', 4): .82, ('.R', 8): .84, ('.R', 2): .90, ('.L', 11): .92})
fan.bones(m, ('Fingers', 'Fingers 2', 'Fingers 3', 'Fingers 4'), (.105, .086, .080, .076), flat(BONE, 1))
S, E, W = fan.S, fan.E, fan.W; arm = lambda part, path, sizes, w: m.shell(part, rod(path, sizes, 6, (0, 1, 0)), w, lambda c, n, i: (COAL if n[1] > .3 else EARTH, 1), rough=.010, mirror=True, caps=(.03, .03))
arm('Arms', [lerp(S, E, -.17) - [0, .05, 0], S, lerp(S, E, .35), lerp(S, E, .75), lerp(S, E, 1.02)], [(.20, .40), (.25, .36), (.21, .26), (.155, .165), (.14, .145)], [{'Chest': 1}, mix('Chest', 'Wing.L', .5), {'Wing.L': 1}, {'Wing.L': 1}, {'Wing.L': 1}])
arm('Forearms', [lerp(E, W, -.03), lerp(E, W, .22), lerp(E, W, .6), lerp(E, W, .93), lerp(E, W, 1.03)], [(.135, .14), (.165, .17), (.125, .13), (.10, .105), (.115, .12)], {'Wing2.L': 1})
m.shell('Claws', spike([W + [-.02, .02, .02], W + [.07, .11, .20], W + [.11, .08, .42]], [.062, .045]), {'Wing2.L': 1}, flat(CLAW), mirror=True)

fold = dragon.folded(J, fan.tips[0], elbow=(1.02, 2.35, -.25), wrist=(2.00, 3.72, .30), tip=(1.75, 1.75, -3.40), normal=(1, .30, .1), hand=(1, .30, 0))
belly, low = trunk.ground(); jaw = [({'Head': 1}, tuple(H([x, y, z])), .035) for x, y, z in ((.24, -.42, .24), (-.24, -.42, .24), (0, -.46, .24), (.15, -.33, 1.06), (-.15, -.33, 1.06), (0, -.30, 1.40), (.16, -.10, 1.43), (-.16, -.10, 1.43), (0, .09, 1.45))]
low = {k: low[k] for k in (*dragon.BACK, *dragon.LONG[:3])} | {'Head': jaw, 'Jaw': [({'Jaw': 1}, p, r) for _, p, r in jaw[3:6]]} | fan.ground()
claw = W + [.11, .08, .42]; anchors = {'Mouth': ('Head', tuple(H([0, -.19, 1.36]))), 'Back': ('Chest', (0, 2.62, .5)), 'HeadTop': ('Head', (0, 4.2, 3.2)), 'Cast.L': ('Wing2.L', tuple(claw)), 'Cast.R': ('Wing2.R', tuple(claw * [-1, 1, 1])),
           'Crash': ('ForeFoot.L', (0, .02, 1.6)), 'TailTip': ('Tail4', (0, .48, -7.0))}
finish.build(HERE, 'dragon', m, dragon.Rig(J, LEGS, fold, belly, low), dragon.clips, dragon.Style(), anchors, dict(height=4.0, shoulder=2.4, radius=1.5, mass=4500), bare=('Skin', 'Fingers', 'Fingers 2', 'Fingers 3', 'Fingers 4', 'Arms', 'Forearms'))
