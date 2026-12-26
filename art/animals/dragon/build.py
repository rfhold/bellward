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

COAL, SLATE, EARTH, SOOT, UMBER = color(64, 60, 58), color(84, 80, 78), color(80, 68, 58), color(46, 43, 42), color(102, 78, 58)
OX, WINE, BONE = color(80, 46, 40), color(56, 35, 33), color(76, 66, 59)
HORN, TIP, CLAW, TOOTH, MAW, AMBER, PUPIL, SCAR = color(66, 57, 50), color(156, 138, 108), color(48, 42, 38), color(186, 170, 136), color(100, 44, 38), color(214, 164, 82), color(18, 15, 14), color(134, 112, 98)

J = {'Hips': (None, (0, 2.0, -1.28)), 'Chest': ('Hips', (0, 1.95, .10)), 'Neck': ('Chest', (0, 2.12, 1.62)), 'Neck2': ('Neck', (0, 2.62, 2.30)), 'Neck3': ('Neck2', (0, 3.02, 2.90)),
     'Head': ('Neck3', (0, 3.28, 3.50)), 'Jaw': ('Head', (0, 3.055, 3.565)), 'Tail': ('Hips', (0, 1.70, -2.10)), 'Tail2': ('Tail', (0, 1.32, -3.20)), 'Tail3': ('Tail2', (0, .98, -4.35)), 'Tail4': ('Tail3', (0, .70, -5.55))}
for s, k in (('.L', 1), ('.R', -1)):
    J |= {'Upper' + s: ('Chest', (k * .56, 1.80, 1.18)), 'Fore' + s: ('Upper' + s, (k * .90, 1.14, .88)), 'ForeFoot' + s: ('Fore' + s, (k * .84, .32, 1.20)),
          'Thigh' + s: ('Hips', (k * .45, 1.80, -1.32)), 'Shin' + s: ('Thigh' + s, (k * .86, 1.16, -.94)), 'Foot' + s: ('Shin' + s, (k * .76, .50, -1.74)),
          'Wing' + s: ('Chest', (k * .44, 2.42, 1.00)), 'Wing2' + s: ('Wing' + s, (k * 1.62, 2.84, .60)), 'Wing3' + s: ('Wing2' + s, (k * 3.34, 3.10, 1.52))}
LEGS = dragon.legs(front=(.88, 1.94), hind=(.80, -.96)); m = Model(23)

BULL = ((0, 0), (.03, .32), (.11, .66), (.28, .93), (.50, 1), (.73, .87), (.92, .50), (1, 0))
NECK = ((0, 0), (.04, .38), (.16, .74), (.36, .97), (.58, 1), (.78, .86), (.93, .54), (1, 0))
TAIL = ((0, 0), (.05, .36), (.20, .70), (.42, .96), (.60, 1), (.80, .80), (.94, .45), (1, 0))
trunk = Trunk([((-7.10, .53), (-7.10, .43), .045, TAIL), ((-6.55, .61), (-6.52, .43), .085, TAIL), ((-5.92, .78), (-5.87, .48), .135, TAIL), ((-5.25, 1.00), (-5.18, .57), .19, TAIL), ((-4.58, 1.26), (-4.48, .69), .25, TAIL),
               ((-3.92, 1.54), (-3.79, .83), .315, TAIL), ((-3.30, 1.80), (-3.13, .96), .385, TAIL), ((-2.72, 2.03), (-2.52, 1.06), .455, TAIL), ((-2.22, 2.20), (-2.03, 1.11), .52, TAIL),
               ((-1.72, 2.31), (-1.62, 1.11), .585, BULL), ((-1.18, 2.36), (-1.13, 1.08), .645, BULL), ((-.55, 2.38), (-.55, 1.01), .69, BULL), ((.10, 2.42), (.08, .90), .745, BULL), ((.70, 2.52), (.70, .80), .795, BULL),
               ((1.20, 2.61), (1.28, .82), .775, BULL), ((1.58, 2.65), (1.82, 1.02), .665, BULL), ((1.86, 2.75), (2.18, 1.38), .535, NECK), ((2.14, 2.94), (2.54, 1.80), .44, NECK), ((2.44, 3.16), (2.86, 2.20), .375, NECK),
               ((2.76, 3.36), (3.14, 2.51), .335, NECK), ((3.10, 3.52), (3.42, 2.75), .315, NECK), ((3.42, 3.60), (3.66, 2.88), .31, NECK)],
              ('Tail4', 'Tail3', 'Tail2', 'Tail', 'Hips', 'Chest', 'Neck', 'Neck2', 'Neck3', 'Head'), {k: p for k, (_, p) in J.items()})


def flat(rgb, tint=0): return lambda c, n, i: (rgb, tint)


def hide(c, n, i):
    top, low = trunk.rows[min(i, len(trunk.rows) - 1)][:2]; t = (c[1] - low[1]) / (top[1] - low[1])
    return (COAL if n[1] > .72 else SLATE * .95 if t > .60 else EARTH if t > .28 else EARTH * .8), 1


m.shell('Body', trunk.rings(), [trunk.weights(u) for u in range(len(trunk.rows))], hide, rough=.018, caps=(.05, 0), hold=(0, 1))
cuts = [20.8, 20.0, 19.2, 18.4, 17.6, 16.8, 16.1, 15.4, 14.7, 14.0, 13.35, 12.7, 12.05, 11.4, 10.75, 10.1, 9.4, 8.6, 7.8, 7.0, 6.2]
scutes(m, 'Belly', trunk, cuts, (.80, .93), lambda c, n, i: (UMBER * (1 if i % 2 == 0 else .55), 1))

# plates: a crest from the nape to the hips, a low row on each side that rises on the tail, a last crest where both meet
def row(part, us, t, high, long, wide, k=0, lean=0.):
    for i, u in enumerate(us):
        f = trunk.weights(u); step = np.linalg.norm(trunk.at(us[min(i + 1, len(us) - 1)], 0) - trunk.at(us[max(i - 1, 0)], 0)); h = high(u) * (1, .82, 1.07, .92)[i % 4]; q = t(u) if k else 0; at = trunk.at(u, q, k or 1); up = np.array([0, 1, 0]) + np.array([k * lean, 0, 0]) if lean else at - trunk.at(u, .55, 1) * [0, 1, 1]
        plate(m, part + (' 2' if i % 2 else ''), at - unit(up) * h * .12, trunk.way(u, q, k or 1), up if k else (.10 * (-1) ** i, 1, 0), (min(long(h), step * .92), wide(h), h), f, lambda c, n, j: (SOOT * (1.25 if j < 1 else 1), 0), .62)


row('Crest', np.linspace(20.7, 9.3, 20), None, lambda u: np.interp(u, (9.3, 11, 14.5, 17.5, 21), (.15, .24, .34, .30, .17)), lambda h: max(.34, h * 1.55), lambda h: h * .24)
for k in (1, -1): row('Ridge.' + 'RL'[k > 0], np.linspace(19.4, 3.3, 27), lambda u: np.interp(u, (3.3, 8.5, 11, 14.5, 19.4), (.035, .075, .15, .17, .16)), lambda u: np.interp(u, (3.3, 5.5, 8, 10, 14, 19.4), (.17, .22, .20, .10, .10, .07)), lambda h: max(.36, h * 1.6), lambda h: max(.075, h * .26), k, .30)
row('Crest', np.linspace(2.9, .45, 9), None, lambda u: np.interp(u, (.4, 3), (.07, .18)), lambda h: max(.18, h * 1.7), lambda h: h * .24)

# legs
def muscle(c, n, i): return (SLATE * .95 if n[1] > .28 else EARTH * .85 if n[2] < -.55 or n[1] < -.35 else COAL * (1.12 if n[2] > .4 else 1)), 1


fore = [(.42, 2.16, 1.06), (.66, 1.86, 1.15), (.86, 1.48, 1.03), (.925, 1.14, .86), (.905, .90, .95), (.87, .58, 1.10), (.845, .34, 1.20), (.84, .13, 1.34)]
m.shell('Legs', rod(fore, [(.34, .20), (.50, .30), (.43, .27), (.27, .22), (.285, .235), (.185, .155), (.145, .135), (.19, .21)], 8), [{'Chest': .5, 'Upper.L': .5}, {'Upper.L': 1}, {'Upper.L': 1}, mix('Upper.L', 'Fore.L', .5), {'Fore.L': 1}, {'Fore.L': 1}, mix('Fore.L', 'ForeFoot.L', .5), {'ForeFoot.L': 1}],
        muscle, rough=.012, mirror=True, caps=(0, .02))
hind = [(.28, 2.16, -1.38), (.56, 1.88, -1.36), (.76, 1.53, -1.18), (.87, 1.17, -.96), (.85, .94, -1.22), (.79, .66, -1.58), (.76, .49, -1.76), (.76, .28, -1.68), (.77, .13, -1.56)]
m.shell('Legs', rod(hind, [(.48, .18), (.68, .33), (.58, .32), (.32, .25), (.27, .215), (.155, .14), (.155, .14), (.135, .145), (.18, .205)], 8), [{'Hips': .6, 'Thigh.L': .4}, {'Thigh.L': 1}, {'Thigh.L': 1}, mix('Thigh.L', 'Shin.L', .5), {'Shin.L': 1}, {'Shin.L': 1}, mix('Shin.L', 'Foot.L', .5), {'Foot.L': 1}, {'Foot.L': 1}],
        muscle, rough=.012, mirror=True, caps=(0, .02))
for path, size, bone, (a, b) in ((fore, .27, 'Fore.L', (3, 5)), (hind, .26, 'Shin.L', (3, 5))):  # fringe of scales behind forearm and shank
    A, B = np.array(path[a]), np.array(path[b]); w = unit(B - A); back = np.cross(w, (1, 0, 0)); back = back if back[2] < 0 else -back
    for i, t in enumerate((.12, .46, .80)): pair(m, 'Fringe' + (' 2' if i % 2 else ''), lerp(A, B, t) + back * size * (.92, .86, .62)[i], w, back, (.30 - .05 * i, .05, .13 - .02 * i), {bone: 1}, flat(SOOT * 1.2), .5)
paw(m, (.84, 0, 1.30), 'ForeFoot.L', ((-30, .42), (-6, .49), (19, .47), (45, .37)), 1.22, flat(COAL, 1), flat(CLAW))
paw(m, (.77, 0, -1.60), 'Foot.L', ((-26, .41), (-2, .48), (23, .45), (49, .34)), 1.22, flat(COAL, 1), flat(CLAW))

# head, in its own frame: z to the nose
HEAD = np.array(J['Head'][1]); H = lambda r: np.array(r, float) @ rx(14).T + HEAD; own = {'Head': 1}
SKULL = ((0, 0), (.02, .45), (.10, .82), (.34, 1), (.70, .96), (1, .80), (1, 0)); JAW = ((0, 0), (0, .92), (.35, 1), (.80, .66), (1, .30), (1, 0))
skull = [((-.20, .06), (-.08, -.30), .22), ((-.04, .25), (.0, -.36), .33), ((.16, .335), (.16, -.32), .375), ((.36, .35), (.38, -.21), .345), ((.54, .265), (.54, -.185), .265), ((.78, .175), (.78, -.175), .215), ((1.04, .135), (1.04, -.172), .195), ((1.26, .155), (1.26, -.18), .195), ((1.42, .06), (1.40, -.215), .125)]
m.shell('Head', [H(ring(a, b, w, SKULL)) for a, b, w in skull], own, lambda c, n, i: (MAW if n[1] < -.85 and i > 2 else COAL if n[1] > .5 else SLATE if i < 5 else COAL * 1.15, 1), rough=.007, caps=(0, .02))
jaw = [((.02, -.235), (.04, -.43), .27), ((.24, -.215), (.24, -.455), .28), ((.50, -.200), (.50, -.385), .235), ((.78, -.188), (.78, -.335), .19), ((1.06, -.186), (1.06, -.32), .165), ((1.27, -.195), (1.26, -.30), .115)]
m.shell('Jaw', [H(ring(a, b, w, JAW)) for a, b, w in jaw], {'Jaw': 1}, lambda c, n, i: (MAW if n[1] > .8 else EARTH if n[1] > -.4 else UMBER * .8, 1), rough=.006, caps=(0, .015))
m.shell('Eyes', [H([(x + q[0], y + q[1], z) for q in ((0, r), (.014, 0), (0, -r), (-.04, 0))]) for x, y, z, r in ((.325, .150, .405, .014), (.318, .145, .46, .050), (.288, .140, .52, .014))], own, flat(AMBER), mirror=True)
m.shell('Brows', [H(q) for q in rod([(.17, .335, .04), (.29, .325, .22), (.345, .265, .42), (.265, .235, .66)], [(.03, .05), (.055, .075), (.052, .070), (.02, .03)], 5, (0, 1, 0))], own, lambda c, n, i: (SOOT * 1.3, 0), rough=.004, mirror=True)
for path, r in (([(.19, .24, .12), (.30, .43, -.10), (.39, .55, -.44), (.42, .56, -.86), (.37, .47, -1.28)], .118), ([(.31, -.04, .10), (.45, -.05, -.10), (.53, -.03, -.38), (.52, .04, -.70)], .072)):
    m.shell('Horns', [H(q) for q in spike(path, [r * (1 - .72 * i / len(path)) for i in range(len(path) - 1)], 5, (0, 0, 1))], own, lambda c, n, i, k=len(path) - 2: (lerp(HORN, TIP, max(0, i / k - .25)), 0), rough=.005, mirror=True)


def teeth(part, bone, rows, way):
    for x, y, z, long in rows: m.shell(part, [H([(x + .024, y, z), (x - .012, y, z + .024), (x - .012, y, z - .024)]), H([(x + .012, y + way * long, z - .01)])], {bone: 1}, flat(TOOTH), mirror=True)


teeth('Teeth', 'Head', [(.222, -.160, .56, .07), (.200, -.155, .72, .13), (.176, -.153, .88, .08), (.164, -.155, 1.03, .12), (.160, -.160, 1.17, .08), (.128, -.180, 1.31, .16)], -1)
teeth('Lower teeth', 'Jaw', [(.188, -.205, .64, .08), (.168, -.200, .80, .10), (.158, -.200, .955, .07), (.146, -.205, 1.10, .13), (.075, -.210, 1.23, .09)], 1)
P = lambda q: H(np.array(q, float)); V = lambda q: np.array(q, float) @ rx(14).T
pair(m, 'Nostrils', P((.118, .110, 1.30)), V((.05, .05, 1)), V((.75, .62, .1)), (.10, .030, .012), own, flat(PUPIL)); pair(m, 'Pupils', P((.336, .146, .456)), V((0, 1, .12)), V((1, .05, .1)), (.090, .012, .006), own, flat(PUPIL))
for q, way, size in (((.335, -.17, .10), (.25, .05, -1), (.30, .06, .09)), ((.315, -.27, .24), (.25, -.05, -1), (.26, .05, .08))): pair(m, 'Jowls', P(q), -V(way), V((1, -.15, 0)), size, own if size[0] > .28 else {'Jaw': 1}, flat(SOOT * 1.25), .9)
for u, t, k, turn_, long in ((16.9, .42, 1, .35, .62), (16.5, .47, 1, .32, .72), (16.15, .53, 1, .28, .50), (10.6, .40, -1, -.5, .75), (7.4, .36, 1, .9, .55)):  # old scars
    n = trunk.at(u, t, k, 1.) - trunk.at(u, t, k); w = trunk.way(u, t, k); plate(m, 'Scars', trunk.at(u, t, k, .012), w + np.cross(n, w) * turn_ * k, n, (long, .030, .022), trunk.weights(u), flat(SCAR), .5)

# wings
fan = Fan(J, [(7.50, 2.70, .32), (6.45, 2.48, -1.58), (4.75, 2.34, -2.78), (2.95, 2.26, -2.88)], (1, (0, .65), (0, .54), (.14, .42)), ((.46, 2.30, .88), (.52, 2.08, -1.60)), trunk)
fan.skin(m, 'Skin', (0, .16, .34, .52, .70, .86, 1), lambda c, n, i: (lerp(WINE, OX, min(1, i / 4)), 1), torn={('.L', 4): .82, ('.R', 8): .84, ('.R', 2): .90, ('.L', 11): .92})
fan.bones(m, ('Fingers', 'Fingers 2', 'Fingers 3', 'Fingers 4'), (.105, .086, .080, .076), flat(BONE, 1))
S, E, W = fan.S, fan.E, fan.W; arm = lambda part, path, sizes, w: m.shell(part, rod(path, sizes, 6, (0, 1, 0)), w, lambda c, n, i: (COAL if n[1] > .3 else EARTH, 1), rough=.010, mirror=True, caps=(.03, .03))
arm('Arms', [lerp(S, E, -.17) - [0, .05, 0], S, lerp(S, E, .35), lerp(S, E, .75), lerp(S, E, 1.02)], [(.20, .40), (.25, .36), (.21, .26), (.155, .165), (.14, .145)], [{'Chest': 1}, mix('Chest', 'Wing.L', .5), {'Wing.L': 1}, {'Wing.L': 1}, {'Wing.L': 1}])
arm('Forearms', [lerp(E, W, -.03), lerp(E, W, .22), lerp(E, W, .6), lerp(E, W, .93), lerp(E, W, 1.03)], [(.135, .14), (.165, .17), (.125, .13), (.10, .105), (.115, .12)], {'Wing2.L': 1})
m.shell('Claws', spike([W + [-.02, .02, .02], W + [.07, .11, .20], W + [.11, .08, .42]], [.062, .045]), {'Wing2.L': 1}, flat(CLAW), mirror=True)

fold = dragon.folded(J, fan.tips[0], elbow=(1.71, 2.32, -2.00), wrist=(0.75, 2.60, 2.28), tip=(1.14, 2.30, -4.33), normal=(0.97, 0.11, -2.28), hand=(2.08, -0.55, 1.33))
belly, low = trunk.ground(); jaw = [({'Head': 1}, tuple(H([x, y, z])), .035) for x, y, z in ((.24, -.42, .24), (-.24, -.42, .24), (0, -.46, .24), (.15, -.33, 1.06), (-.15, -.33, 1.06), (0, -.30, 1.40), (.16, -.10, 1.43), (-.16, -.10, 1.43), (0, .09, 1.45))]
low = {k: low[k] for k in (*dragon.BACK, *dragon.LONG[:3])} | {'Head': jaw, 'Jaw': [({'Jaw': 1}, p, r) for _, p, r in jaw[3:6]]} | fan.ground()
claw = W + [.11, .08, .42]; anchors = {'Mouth': ('Head', tuple(H([0, -.19, 1.36]))), 'Back': ('Chest', (0, 2.62, .5)), 'HeadTop': ('Head', (0, 4.1, 3.4)), 'Cast.L': ('Wing2.L', tuple(claw)), 'Cast.R': ('Wing2.R', tuple(claw * [-1, 1, 1])),
           'Crash': ('ForeFoot.L', (0, .02, 1.6)), 'TailTip': ('Tail4', (0, .48, -7.0))}
finish.build(HERE, 'dragon', m, dragon.Rig(J, LEGS, fold, belly, low), dragon.clips, dragon.Style(), anchors, dict(height=4.0, shoulder=2.4, radius=1.5, mass=4500), bare=('Skin', 'Fingers', 'Fingers 2', 'Fingers 3', 'Fingers 4', 'Arms', 'Forearms'))
