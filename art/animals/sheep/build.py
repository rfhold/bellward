"""Upland sheep. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Without the part `Fleece` it is a shorn sheep."""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import finish
import four
from rig import Rig
from shape import Model, color, mix, oval, ring, tube

WOOL, SHADE, SHORN, DARK, LEG = color(196, 182, 154), color(160, 144, 118), color(178, 160, 134), color(66, 54, 48), color(60, 49, 44)
NOSE, HOOF, EYE, HORN, TIP, INNER = color(38, 32, 31), color(42, 36, 34), color(150, 112, 62), color(142, 122, 94), color(104, 88, 70), color(112, 84, 74)

J = {'Hips': (None, (0, .60, -.30)), 'Spine': ('Hips', (0, .61, -.13)), 'Chest': ('Spine', (0, .61, .05)), 'Neck': ('Chest', (0, .58, .23)), 'Neck2': ('Neck', (0, .71, .355)),
     'Head': ('Neck2', (0, .835, .45)), 'Jaw': ('Head', (0, .77, .505)), 'Tail': ('Hips', (0, .70, -.50))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Ear' + s: ('Head', (m * .046, .900, .438)),
          'Shoulder' + s: ('Chest', (m * .08, .67, .18)), 'Upper' + s: ('Shoulder' + s, (m * .105, .53, .29)), 'Fore' + s: ('Upper' + s, (m * .10, .42, .19)),
          'Cannon' + s: ('Fore' + s, (m * .09, .25, .207)), 'ForeFoot' + s: ('Cannon' + s, (m * .09, .078, .198)),
          'Thigh' + s: ('Hips', (m * .07, .58, -.32)), 'Shin' + s: ('Thigh' + s, (m * .11, .44, -.23)), 'Hock' + s: ('Shin' + s, (m * .092, .285, -.405)), 'Foot' + s: ('Hock' + s, (m * .092, .082, -.376))}
FRONT, HIND = (.09, .250), (.092, -.324)

m = Model(23)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)

trunk = [((-.475, .63), (-.47, .51), .045), ((-.42, .675), (-.42, .45), .098), ((-.30, .695), (-.30, .43), .128), ((-.13, .685), (-.14, .41), .138), ((.04, .688), (.03, .385), .146), ((.17, .705), (.18, .37), .128),
         ((.245, .725), (.31, .42), .106), ((.285, .78), (.40, .55), .080), ((.335, .85), (.45, .68), .062), ((.395, .90), (.49, .775), .048)]
m.shell('Body', [ring(*r) for r in trunk], [{'Hips': 1}, {'Hips': 1}, mix('Hips', 'Spine', .15), mix('Spine', 'Chest', .15), mix('Spine', 'Chest', .8), {'Chest': 1}, mix('Chest', 'Neck', .4), {'Neck': .85, 'Neck2': .15}, mix('Neck', 'Neck2', .8), mix('Neck2', 'Head', .7)],
        lambda c, n, i: (DARK if i >= 8 else SHORN, 1), rough=.004, caps=(.008, 0))

# the fleece parts along the back and breaks into heavy clumps; its lower edge hangs unevenly
CLUMPS = ((.045, 0), (0, .20), (.07, .60), (.27, .94), (.54, 1), (.80, .88), (1, .56), (.90, 0))
coat = [((-.548, .700), (-.535, .50), .085), ((-.492, .765), (-.505, .385), .182), ((-.365, .802), (-.370, .345), .236), ((-.215, .794), (-.215, .350), .250), ((-.06, .786), (-.06, .335), .262), ((.09, .796), (.09, .325), .254),
        ((.205, .818), (.225, .340), .226), ((.285, .855), (.345, .415), .186), ((.330, .908), (.425, .555), .150), ((.350, .935), (.455, .655), .112)]
rows = []
for i, r in enumerate(coat):
    q = ring(*r, CLUMPS); c = q.mean(0); n = len(q); half = n // 2; inner = 0 < i < len(coat) - 1
    for k in range(n):
        j = min(k, n - k)
        if inner and 1 < j < half: q[k] += (q[k] - c) * (m.rng.choice([-.07, -.02, .03, .08]) + (.02 if (i + j) % 2 else -.02)); q[k, 2] += m.rng.uniform(-.034, .034) * (1 if i < 7 else .35)  # rings lie close at the neck
        if inner and j in (half - 1, half - 2): q[k, 1] += (.022 if (i + (k > half)) % 2 else -.022) + m.rng.uniform(-.034, .030)
        if j: q[k] += m.rng.uniform(-.011, .011, 3)
    rows.append(q)


def wool(c, n, i):
    groove = abs(c[0]) < .035 and n[1] > .3
    low = np.clip((c[1] - .34) / .30, 0, 1)
    if not groove: low = np.clip(low + .5 * np.sin(c[2] * 17 + c[1] * 23) * np.sin(c[2] * 9 - c[0] * 15), 0, 1)  # patches run over several facets
    return (SHADE * .72 if groove else SHADE * (1 - low) + WOOL * low), 1


m.shell('Fleece', rows, [{'Hips': 1}, {'Hips': 1}, mix('Hips', 'Spine', .15), mix('Hips', 'Spine', .7), mix('Spine', 'Chest', .4), {'Chest': 1}, {'Chest': 1}, mix('Chest', 'Neck', .45), {'Neck': .8, 'Neck2': .2}, mix('Neck', 'Neck2', .5)], wool, caps=(.012, -.02))
m.shell('Fleece', [oval(0, y, z, a, b, 7, 12) for y, z, a, b in ((.925, .462, .040, .040), (.950, .462, .050, .052), (.978, .455, .028, .030))], {'Head': 1}, flat(WOOL * .92, 1), rough=.005, caps=(0, .004))

SKULL = ((0, 0), (.02, .52), (.26, 1), (.62, .88), (.96, .5), (1, 0))
skull = [((.398, .900), (.455, .780), .036), ((.428, .938), (.498, .772), .058), ((.480, .938), (.538, .765), .062), ((.545, .902), (.575, .760), .048), ((.615, .852), (.628, .750), .038), ((.668, .806), (.668, .738), .036), ((.692, .782), (.688, .742), .025)]
m.shell('Head', [ring(*r, SKULL) for r in skull], {'Head': 1}, lambda c, n, i: (NOSE if i >= 5 and n[2] > .1 else DARK * (1.25 if n[1] > .5 else 1), 0), rough=.0015, caps=(0, .004))
JAW = ((0, 0), (0, .9), (.55, 1), (1, .5), (1, 0))
m.shell('Jaw', [ring(*r, JAW) for r in (((.505, .790), (.518, .744), .038), ((.58, .768), (.588, .724), .031), ((.64, .752), (.642, .716), .024), ((.676, .744), (.673, .720), .017))], {'Jaw': 1}, flat(DARK * .85), rough=.001)
m.shell('Eyes', [oval(x, y, z, rx, rz, 4) for x, y, z, rx, rz in ((.053, .893, .508, .003, .007), (.058, .881, .514, .007, .016), (.055, .869, .519, .003, .008))], {'Head': 1}, flat(EYE), mirror=True)
m.shell('Ears', tube([(.040, .900, .438), (.095, .906, .428), (.150, .888, .424), (.190, .862, .424)], (.013, .028, .024), 4, flat=.40, up=(0, .3, 1)), [{'Head': .4, 'Ear.L': .6}] + [{'Ear.L': 1}] * 3, lambda c, n, i: (INNER if n[2] > .5 else DARK, 0), mirror=True)
horn = [(.030, .925, .468), (.066, .972, .440), (.112, .978, .385), (.150, .935, .345), (.170, .875, .350), (.180, .838, .392), (.190, .845, .436)]
m.shell('Horns', tube(horn, (.024, .024, .022, .020, .017, .012), 5), {'Head': 1}, lambda c, n, i: (HORN * (1.08 if i % 2 else .88) if i < 4 else TIP, 0), rough=.001, mirror=True)
m.shell('Tail', [oval(0, y, z, a, b, 5) for y, z, a, b in ((.715, -.515, .026, .022), (.650, -.568, .042, .028), (.560, -.578, .036, .024))] + [np.array([[0, .490, -.570]])], [mix('Hips', 'Tail', .5)] + [{'Tail': 1}] * 3, flat(SHADE, 1), rough=.005)

limb = lambda c, n, i: (SHORN * .8 if c[1] > .40 else LEG, 1)
fore = [oval(*q) for q in ((.055, .665, .185, .02, .035), (.095, .60, .205, .042, .080), (.108, .52, .235, .046, .088), (.103, .435, .208, .040, .060), (.095, .355, .200, .030, .038), (.090, .285, .206, .022, .025), (.090, .250, .210, .025, .029),
                          (.090, .215, .204, .018, .020), (.090, .125, .199, .016, .019), (.090, .080, .198, .021, .025), (.090, .045, .216, .017, .021))]
m.shell('Legs', fore, [{'Shoulder.L': 1}, {'Shoulder.L': 1}, mix('Shoulder.L', 'Upper.L', .5), {'Upper.L': .55, 'Fore.L': .45}, {'Fore.L': 1}, {'Fore.L': 1}, mix('Fore.L', 'Cannon.L', .5), {'Cannon.L': 1}, {'Cannon.L': 1}, mix('Cannon.L', 'ForeFoot.L', .5), {'ForeFoot.L': 1}], limb, rough=.0015, mirror=True)
hind = [oval(*q) for q in ((.040, .66, -.31, .02, .035), (.088, .585, -.315, .048, .095), (.108, .505, -.300, .052, .108), (.106, .435, -.295, .042, .085), (.100, .372, -.338, .031, .054, 6, 14), (.094, .322, -.382, .022, .034, 6, 22), (.092, .282, -.405, .024, .031, 6, 10),
                          (.092, .240, -.396, .018, .021), (.092, .130, -.380, .016, .019), (.092, .084, -.376, .021, .025), (.092, .047, -.357, .017, .021))]
m.shell('Legs', hind, [mix('Hips', 'Thigh.L', .5), {'Thigh.L': 1}, {'Thigh.L': 1}, mix('Thigh.L', 'Shin.L', .5), {'Shin.L': 1}, {'Shin.L': 1}, mix('Shin.L', 'Hock.L', .5), {'Hock.L': 1}, {'Hock.L': 1}, mix('Hock.L', 'Foot.L', .5), {'Foot.L': 1}], limb, rough=.0015, mirror=True)
four.hooves(m, FRONT, HIND, .021, .060, .050, flat(HOOF))

style = four.Style(size=.75, walk=(1.0, 29, .64, .10), run=(2.3, 14, .27, .20), graze=(20, 58, 42, -73), dead=((0, 9, 0), (0, 13, 0), (-10, 0, 24)), ram=True, lift=.26, ear=.7)
anchors = {'Cast.L': ('Head', (.190, .845, .436)), 'Cast.R': ('Head', (-.190, .845, .436)), 'Mouth': ('Head', (0, .744, .682)), 'Back': ('Spine', (0, .79, -.06)), 'HeadTop': ('Head', (0, 1.0, .44))}
finish.build(HERE, 'sheep', m, Rig(J, four.legs(FRONT, HIND)), four.clips, style, anchors, dict(height=1.0, shoulder=.78, radius=.30, mass=55), bare=('Fleece',))
