"""Bat, alone, in swarms, or a vampire in its other shape. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Drawn in flight: furred body, short snout, wide ears, skin stretched over an arm and three finger bones down to the ankle."""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import skinwing
from rig import Rig
from shape import Model, color, mix, ring, tube

FUR, BACK, BELLY, SKIN, THIN, BONE = color(142, 120, 102), color(124, 104, 90), color(166, 144, 122), color(104, 84, 78), color(130, 102, 92), color(158, 132, 116)
EAR, INNER, NOSE, EYE, MOUTH, CLAW = color(104, 84, 78), color(156, 116, 104), color(80, 64, 62), color(22, 16, 16), color(136, 74, 70), color(70, 58, 54)

Y = .030  # height of the wings, the belly lies on the ground
S, E, W, F3, F4, F5, KN = (.013, Y, .016), (.062, Y, -.004), (.110, Y, .030), (.226, Y - .004, -.006), (.172, Y - .004, -.074), (.110, Y - .004, -.084), (.178, Y + .002, .020)
J = {'Hips': (None, (0, .020, -.024)), 'Chest': ('Hips', (0, .023, .006)), 'Neck': ('Chest', (0, .026, .028)), 'Head': ('Neck', (0, .029, .038)), 'Jaw': ('Head', (0, .025, .050)), 'Tail': ('Hips', (0, .019, -.046))}
for s, k in (('.L', 1), ('.R', -1)):
    at = lambda q: (k * q[0], *q[1:])
    J |= {'Wing' + s: ('Chest', at(S)), 'Wing2' + s: ('Wing' + s, at(E)), 'Wing3' + s: ('Wing2' + s, at(W)), 'Wing4' + s: ('Wing2' + s, at(W)), 'Wing5' + s: ('Wing2' + s, at(W)), 'Thigh' + s: ('Hips', at((.008, .018, -.040))), 'Foot' + s: ('Thigh' + s, at((.020, .016, -.054)))}

m = Model(67)
some = lambda *tones: tones[int(m.rng.integers(len(tones)))]
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)
OVAL = ((0, .45), (.30, 1), (.72, .92), (1, .40))
trunk = [((-.050, .0215), (-.048, .0145), .0050), ((-.032, .0320), (-.030, .0060), .0135), ((-.004, .0400), (-.002, .0004), .0180), ((.018, .0420), (.022, .0040), .0175), ((.034, .0405), (.036, .0130), .0125)]
m.shell('Body', [ring(*r, OVAL) for r in trunk], [mix('Hips', 'Tail', .5), {'Hips': 1}, mix('Hips', 'Chest', .7), {'Chest': 1}, mix('Chest', 'Neck', .8)], lambda c, n, i: (some(BACK, FUR, BACK * 1.1) if n[1] > .1 else some(BELLY, BELLY * .9), 1), rough=.0010, caps=(.002, 0))
skull = [((.032, .0415), (.034, .0160), .0115), ((.042, .0455), (.043, .0175), .0140), ((.054, .0415), (.053, .0225), .0112), ((.062, .0345), (.0615, .0250), .0066)]
m.shell('Head', [ring(*r, OVAL) for r in skull], [mix('Neck', 'Head', .6)] + [{'Head': 1}] * 3, lambda c, n, i: (some(FUR, FUR * 1.1) if i < 2 else NOSE if c[2] > .0615 else FUR * .9, 1), rough=.0006, caps=(0, .001))
m.shell('Jaw', [ring((.050, .0240), (.049, .0185), .0070, ((0, 0), (0, .9), (1, .5), (1, 0))), ring((.0600, .0250), (.0590, .0212), .0042, ((0, 0), (0, .9), (1, .5), (1, 0)))], {'Jaw': 1}, lambda c, n, i: (MOUTH if n[1] > .7 else FUR * .8, 0))
m.shell('Ears', [np.array([[.0040, .0420, .0440], [.0125, .0370, .0450], [.0100, .0380, .0390]]), np.array([[.0085, .0530, .0425], [.0235, .0450, .0440], [.0160, .0470, .0370]]), np.array([[.0205, .0610, .0400]])], {'Head': 1}, lambda c, n, i: (INNER if n[2] > .5 else EAR, 0 if n[2] > .5 else 1), mirror=True)
eye = lambda k, r: np.array([[.0098 + k, .0350 + r * np.sin(a), .0535 + r * np.cos(a)] for a in np.arange(4) * np.pi / 2])
m.shell('Eyes', [eye(-.003, .0024), eye(.0014, .0016)], {'Head': 1}, flat(EYE), mirror=True)

w = lambda *q: {k: x for k, x in zip(q[::2], q[1::2])}
P = {  # corners of the skin: place, weights
    'S': ((.010, Y + .002, .022), {'Chest': 1}), 'P': ((.062, Y + .001, .022), w('Wing.L', .5, 'Wing2.L', .5)), 'W': (W, w('Wing2.L', .6, 'Wing3.L', .4)), 'K': (KN, {'Wing3.L': 1}), 'f3': (F3, {'Wing3.L': 1}), 'T3': ((.186, Y + .003, -.036), w('Wing3.L', .5, 'Wing4.L', .5)),
    'f4': (F4, {'Wing4.L': 1}), 'T2': ((.138, Y + .003, -.060), w('Wing4.L', .5, 'Wing5.L', .5)), 'f5': (F5, {'Wing5.L': 1}), 'T1': ((.066, Y + .003, -.056), w('Wing5.L', .45, 'Wing.L', .25, 'Thigh.L', .30)), 'B': ((.021, .016, -.062), {'Foot.L': 1}), 'A': ((.010, Y - .006, -.018), w('Hips', .6, 'Chest', .4)),
    'E': (E, w('Wing.L', .5, 'Wing2.L', .5)), 'M5': ((.112, Y + .009, -.026), {'Wing5.L': 1}), 'M4': ((.146, Y + .009, -.020), {'Wing4.L': 1})}
RIM = ['S', 'P', 'W', 'K', 'f3', 'T3', 'f4', 'T2', 'f5', 'T1', 'B', 'A']; names = list(P); n_ = len(names); idx = {k: i for i, k in enumerate(names)}
web = 'S P E|P W E|S E A|A E T1|A T1 B|E W M5|E M5 T1|M5 f5 T1|W M4 M5|M5 M4 T2|M5 T2 f5|M4 f4 T2|W K M4|K T3 M4|M4 T3 f4|K f3 T3'
top = [[idx[k] for k in t.split()] for t in web.split('|')]
faces = top + [[a + n_, c + n_, b + n_] for a, b, c in top]
for a, b in zip(RIM, RIM[1:] + RIM[:1]): i, j = idx[a], idx[b]; faces += [[j, i, i + n_], [j, i + n_, j + n_]]
for side, k in (('.L', 1), ('.R', -1)):
    v = np.array([q for q, _ in P.values()]); v = np.concatenate([v + [0, .0007, 0], v - [0, .0007, 0]]) * [k, 1, 1]; ws = [{b.replace('.L', side): x for b, x in q.items()} for _, q in P.values()] * 2
    m.add('Skin', v, [f if k > 0 else f[::-1] for f in faces], ws, [(0, i // 2 if i >= 2 * len(top) else i % len(top)) for i in range(len(faces))], lambda c, n, i: ((some(SKIN, SKIN * 1.1, THIN * .92) if n[1] > 0 else THIN), 1))

lift = lambda q, r=.0010: np.array(q) + [0, r, 0]
bone = lambda part, path, radii, ws: m.shell(part, tube([lift(q) for q in path], radii, 3, up=(0, 1, 0)), ws, lambda c, n, i: (BONE if n[1] > 0 else BONE * .85, 1), mirror=True)
m.shell('Arms', tube([lift(S), lift(E), lift(W)], (.0052, .0036, .0034), 4, tip=False, up=(0, 1, 0)), [{'Wing.L': 1}, w('Wing.L', .5, 'Wing2.L', .5), {'Wing2.L': 1}], lambda c, n, i: (FUR if i == 0 else BONE, 1), mirror=True)
bone('Fingers', [W, KN, F3], (.0030, .0022), {'Wing3.L': 1}); bone('Fingers2', [W, P['M4'][0], F4], (.0026, .0019), {'Wing4.L': 1}); bone('Fingers3', [W, P['M5'][0], F5], (.0026, .0019), {'Wing5.L': 1})
m.shell('Thumbs', tube([lift(W), (.117, Y + .006, .043)], (.0026,), 3, up=(0, 1, 0)), {'Wing2.L': 1}, flat(CLAW), mirror=True)
m.shell('Legs', tube([(.007, .019, -.036), (.020, .017, -.054), (.021, .015, -.070)], (.0050, .0030), 3, up=(0, 1, 0)), [{'Hips': .6, 'Thigh.L': .4}, mix('Thigh.L', 'Foot.L', .5), {'Foot.L': 1}], lambda c, n, i: (FUR if i == 0 else CLAW, 1 - i), mirror=True)

rig = Rig(J, {}); style = skinwing.Style(.22, rig, grip=.155, low=.0); style.toe = np.array([.001, -.001, -.014])
end = lambda k: (k * F3[0], *F3[1:])
anchors = {'Cast.L': ('Wing3.L', end(1)), 'Cast.R': ('Wing3.R', end(-1)), 'Mouth': ('Head', (0, .025, .064)), 'Back': ('Chest', (0, .044, .006)), 'HeadTop': ('Head', (0, .078, .044)), 'Grip': ('Hips', (0, .015, -.068))}
skinwing.build(HERE, 'bat', m, rig, skinwing.bats, style, anchors, dict(height=.07, shoulder=.03, radius=.10, mass=.04), bare=('Skin', 'Arms', 'Fingers', 'Fingers2', 'Fingers3', 'Thumbs'))
