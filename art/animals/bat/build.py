"""Bat, alone, in swarms, or a vampire in its other shape. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Drawn in flight: furred body, short snout, wide ears, skin stretched over an arm and three finger bones down to the ankle."""
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
from math import tau

import numpy as np

import skinwing
from motion import K, bump, smooth
from rig import Pose, Rig
from shape import Model, color, mix, ring, tube

# the wing between its fingers makes it a bat: rim and fingers are light, the skin between them stays dark
FUR, BACK, BELLY, SKIN, THIN, BONE = color(98, 78, 72), color(78, 63, 62), color(146, 120, 102), color(74, 54, 58), color(112, 74, 72), color(176, 146, 128)
RIMS = color(158, 124, 110)
EAR, INNER, NOSE, EYE, MOUTH, CLAW = color(54, 43, 44), color(112, 78, 72), color(38, 30, 32), color(150, 116, 60), color(120, 50, 48), color(44, 36, 36)

Y = .030  # height of the wings, the belly lies on the ground
S, E, W, F3, F4, F5, KN = (.013, Y, .016), (.062, Y, -.004), (.110, Y, .030), (.226, Y - .004, -.006), (.190, Y - .004, -.102), (.118, Y - .004, -.128), (.178, Y + .002, .020)
J = {'Hips': (None, (0, .020, -.024)), 'Chest': ('Hips', (0, .023, .006)), 'Neck': ('Chest', (0, .026, .028)), 'Head': ('Neck', (0, .029, .038)), 'Jaw': ('Head', (0, .025, .050)), 'Tail': ('Hips', (0, .019, -.046))}
for s, k in (('.L', 1), ('.R', -1)):
    at = lambda q: (k * q[0], *q[1:])
    J |= {'Wing' + s: ('Chest', at(S)), 'Wing2' + s: ('Wing' + s, at(E)), 'Wing3' + s: ('Wing2' + s, at(W)), 'Wing4' + s: ('Wing2' + s, at(W)), 'Wing5' + s: ('Wing2' + s, at(W)), 'Thigh' + s: ('Hips', at((.008, .018, -.040))), 'Foot' + s: ('Thigh' + s, at((.020, .016, -.054)))}

m = Model(67)
some = lambda *tones: tones[int(m.rng.integers(len(tones)))]
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)
OVAL = ((0, .45), (.30, 1), (.72, .92), (1, .40))
trunk = [((-.056, .0215), (-.054, .0135), .0060), ((-.036, .0340), (-.034, .0050), .0165), ((-.006, .0440), (-.004, .0004), .0225), ((.018, .0470), (.022, .0030), .0235), ((.036, .0440), (.038, .0110), .0165)]
m.shell('Body', [ring(*r, OVAL) for r in trunk], [mix('Hips', 'Tail', .5), {'Hips': 1}, mix('Hips', 'Chest', .7), {'Chest': 1}, mix('Chest', 'Neck', .8)], lambda c, n, i: (some(BACK, FUR, BACK * 1.1) if n[1] > .1 else some(BELLY, BELLY * .9), 1), rough=.0010, caps=(.002, 0))
skull = [((.032, .0415), (.034, .0160), .0115), ((.042, .0455), (.043, .0175), .0140), ((.054, .0415), (.053, .0225), .0112), ((.062, .0345), (.0615, .0250), .0066)]
m.shell('Head', [ring(*r, OVAL) for r in skull], [mix('Neck', 'Head', .6)] + [{'Head': 1}] * 3, lambda c, n, i: (some(FUR, FUR * 1.1) if i < 2 else NOSE if c[2] > .0615 else FUR * .9, 1), rough=.0006, caps=(0, .001))
m.shell('Jaw', [ring((.050, .0240), (.049, .0185), .0070, ((0, 0), (0, .9), (1, .5), (1, 0))), ring((.0600, .0250), (.0590, .0212), .0042, ((0, 0), (0, .9), (1, .5), (1, 0)))], {'Jaw': 1}, lambda c, n, i: (MOUTH if n[1] > .7 else FUR * .8, 0))
m.shell('Ears', [np.array([[.0030, .0425, .0440], [.0135, .0365, .0455], [.0105, .0380, .0380]]), np.array([[.0080, .0580, .0415], [.0285, .0475, .0435], [.0180, .0500, .0350]]), np.array([[.0245, .0720, .0370]])], {'Head': 1}, lambda c, n, i: (INNER if n[2] > .5 else EAR, 0 if n[2] > .5 else 1), mirror=True)
eye = lambda k, r: np.array([[.0098 + k, .0350 + r * np.sin(a), .0535 + r * np.cos(a)] for a in np.arange(4) * np.pi / 2])
m.shell('Eyes', [eye(-.003, .0024), eye(.0014, .0016)], {'Head': 1}, flat(EYE), mirror=True)

w = lambda *q: {k: x for k, x in zip(q[::2], q[1::2])}
P = {  # corners of the skin: place, weights
    'S': ((.010, Y + .002, .022), {'Chest': 1}), 'P': ((.062, Y + .001, .022), w('Wing.L', .5, 'Wing2.L', .5)), 'W': (W, w('Wing2.L', .6, 'Wing3.L', .4)), 'K': (KN, {'Wing3.L': 1}), 'f3': (F3, {'Wing3.L': 1}), 'T3': ((.194, Y + .003, -.044), w('Wing3.L', .5, 'Wing4.L', .5)),
    'f4': (F4, {'Wing4.L': 1}), 'T2': ((.148, Y + .003, -.080), w('Wing4.L', .5, 'Wing5.L', .5)), 'f5': (F5, {'Wing5.L': 1}), 'T1': ((.068, Y + .003, -.074), w('Wing5.L', .45, 'Wing.L', .25, 'Thigh.L', .30)), 'B': ((.021, .016, -.062), {'Foot.L': 1}), 'A': ((.010, Y - .006, -.018), w('Hips', .6, 'Chest', .4)),
    'E': (E, w('Wing.L', .5, 'Wing2.L', .5)), 'M5': ((.114, Y + .009, -.044), {'Wing5.L': 1}), 'M4': ((.152, Y + .009, -.030), {'Wing4.L': 1})}
RIM = ['S', 'P', 'W', 'K', 'f3', 'T3', 'f4', 'T2', 'f5', 'T1', 'B', 'A']; names = list(P); n_ = len(names); idx = {k: i for i, k in enumerate(names)}
web = 'S P E|P W E|S E A|A E T1|A T1 B|E W M5|E M5 T1|M5 f5 T1|W M4 M5|M5 M4 T2|M5 T2 f5|M4 f4 T2|W K M4|K T3 M4|M4 T3 f4|K f3 T3'
top = [[idx[k] for k in t.split()] for t in web.split('|')]; EDGE = [sum(k in ('T3', 'f3', 'f4', 'T2', 'f5', 'T1') for k in t.split()) == 2 for t in web.split('|')]   # fields along the rear rim
faces = top + [[a + n_, c + n_, b + n_] for a, b, c in top]
for a, b in zip(RIM, RIM[1:] + RIM[:1]): i, j = idx[a], idx[b]; faces += [[j, i, i + n_], [j, i + n_, j + n_]]
for side, k in (('.L', 1), ('.R', -1)):
    v = np.array([q for q, _ in P.values()]); v = np.concatenate([v + [0, .0007, 0], v - [0, .0007, 0]]) * [k, 1, 1]; ws = [{b.replace('.L', side): x for b, x in q.items()} for _, q in P.values()] * 2
    m.add('Skin', v, [f if k > 0 else f[::-1] for f in faces], ws, [(i, i // 2 if i >= 2 * len(top) else i % len(top)) for i in range(len(faces))], lambda c, n, i: (RIMS if i >= 2 * len(top) else RIMS * (.86 if n[1] > 0 else .95) if EDGE[i % len(top)] else some(SKIN, SKIN * 1.1, THIN * .92) if n[1] > 0 else THIN, 1))

lift = lambda q, r=.0010: np.array(q) + [0, r, 0]
bone = lambda part, path, radii, ws: m.shell(part, tube([lift(q) for q in path], radii, 3, up=(0, 1, 0)), ws, lambda c, n, i: (BONE if n[1] > 0 else BONE * .85, 1), mirror=True)
m.shell('Arms', tube([lift(S), lift(E), lift(W)], (.0052, .0036, .0034), 4, tip=False, up=(0, 1, 0)), [{'Wing.L': 1}, w('Wing.L', .5, 'Wing2.L', .5), {'Wing2.L': 1}], lambda c, n, i: (FUR if i == 0 else BONE, 1), mirror=True)
bone('Fingers', [W, KN, F3], (.0030, .0022), {'Wing3.L': 1}); bone('Fingers2', [W, P['M4'][0], F4], (.0026, .0019), {'Wing4.L': 1}); bone('Fingers3', [W, P['M5'][0], F5], (.0026, .0019), {'Wing5.L': 1})
m.shell('Thumbs', tube([lift(W), (.117, Y + .006, .043)], (.0026,), 3, up=(0, 1, 0)), {'Wing2.L': 1}, flat(CLAW), mirror=True)
m.shell('Legs', tube([(.007, .019, -.036), (.020, .017, -.054), (.021, .015, -.070)], (.0050, .0030), 3, up=(0, 1, 0)), [{'Hips': .6, 'Thigh.L': .4}, mix('Thigh.L', 'Foot.L', .5), {'Foot.L': 1}], lambda c, n, i: (FUR if i == 0 else CLAW, 1 - i), mirror=True)

rig = Rig(J, {}); style = skinwing.Style(.22, rig, grip=.155, low=.0); style.toe = np.array([.001, -.001, -.014])


# --- how it moves: never two beats alike
ROUND = 60   # frames: twice three beats of 7 and a drop of 9, once to each side


def flitting(s, t, T):
    """Three quick beats up, wings half shut, it falls and throws itself to the other side, and catches itself. The head has turned to where it goes before the body does."""
    p = Pose(); f = t * 30 % ROUND; h = s.size; k = f >= 30; m = -1 if k else 1; g = f - 30 * k; drop = bump(g, 20.5, 30.5); i = min(int(g // 7), 3); v = (g - 21) / 9 if i == 3 else g / 7 - i; q = tau * v; w = tau * f / ROUND; near = 1 - drop
    up = bump(v, .46, 1.) if i < 3 else 0.; amp = (58, 50, 44, 0)[i]; top = K(g, (0, 58), (7, 50), (14, 44), (21, 40), (30, 58)); flap = 6 + (amp * math.cos(q) + (top - amp) * smooth(v) if i < 3 else top - 14 * drop)
    p.move += [m * .16 * h * -math.cos(math.pi * g / 30), h * (K(g, (0, -.10), (9, .06), (20, .24), (28, -.12), (30, -.10)) - (.10 * math.sin(q) if i < 3 else 0)), 0]
    p.add(Hips=(-7 + 24 * drop + (5 * math.cos(q - .6) - 5 if i < 3 else 0), m * (10 * math.sin(math.pi * g / 30)), m * K(g, (0, -14), (6, 6), (18, 12), (25, 26), (30, 14))), Chest=(-4 * drop, 0), Neck=(3 - 8 * drop, -m * 10 * bump(g, 14, 30)), Head=(4 - 14 * drop, -m * 26 * bump(g, 12, 30), -m * 12 * bump(g, 14, 30)), Tail=(10 * math.sin(q) * near + 24 * drop, 0), Jaw=(4 + 14 * bump(g, 16, 24), 0))
    skinwing.wing(p, .50 * up + .58 * drop, flap, 9 - 12 * math.cos(q) * near, 9 * bump(v, -.04, .5) * near - 14 * up, (14 * bump(v, .02, .52) - 28 * up) * (i < 3) - 10 * drop, 5 * bump(v, 0, .5) * near)
    for x, n in (('.L', 1), ('.R', -1)): p.turns['Thigh' + x] = (8 * math.sin(q) * near + 26 * drop, n * 8, 0)
    return p


def sailing(s, t, T):
    """Tips from edge to edge as if the air were steps, trembles at the tips, two half beats to stay up."""
    p = Pose(); u = t / T; w = tau * u; h = s.size; tilt = math.sin(w) + .35 * math.sin(3 * w); b = bump(u, .16, .26) + bump(u, .64, .74); q = math.sin(tau * 21 * u)
    p.move += [.12 * h * math.sin(w - 1), h * (-.10 * math.cos(2 * w) + .10 * b), 0]; p.add(Hips=(-3 - 4 * b, 6 * math.sin(w), 17 * tilt), Neck=(2, 8 * math.sin(w + .7)), Head=(4, 18 * math.sin(w + .8), -13 * tilt), Tail=(4 * math.sin(2 * w), 0))
    skinwing.wing(p, .08 + .10 * b, 12 + 26 * b * math.cos(tau * (u * 10 % 1)) + .8 * q, 5, 2 + 6 * b, 6 + 1.6 * q, 3); return p


def clinging(s, t, T):
    """Head down and shut like a purse. It breathes in short bursts, trembles, hooks one thumb out to see who is there, shows its teeth and packs the wing away again."""
    p = Pose(); u = t / T; pant = math.sin(tau * 14 * u) * (bump(u, .02, .22) + .7 * bump(u, .74, .94)); look = K(u, (0, 0), (.34, 0), (.38, 1), (.62, 1), (.70, 0), (1, 0)); peep = K(u, (0, 0), (.32, 0), (.40, 1), (.60, .92), (.67, 0), (1, 0)); shake_ = math.sin(tau * 40 * u) * bump(u, .68, .80)
    p.add(Hips=(90 + 2 * math.sin(tau * 2 * u) + 2 * pant, 180 + 3 * math.sin(tau * u) + 5 * shake_, 0), Chest=(4 + 2.4 * pant, 0), Neck=(16 - 44 * look, 10 * look), Head=(24 - 40 * look, 34 * look - 60 * bump(u, .48, .60), 10 * look), Jaw=(24 * bump(u, .40, .50) + 4 * abs(pant), 0), Tail=(20 + 6 * pant, 0))
    skinwing.wing(p, 1 - .34 * peep, -95 + 1.6 * pant + 44 * peep, 0, 0, 10 * peep, by=skinwing.WRAP, only='L'); skinwing.wing(p, 1 - .06 * abs(shake_), -95 + 1.6 * pant + 6 * shake_, 0, 0, 0, by=skinwing.WRAP, only='R'); return skinwing.pin(s, p, s.grip)


def dropping(s, t, T):
    """Struck in the middle of a beat: both wings fly up above it, it comes down like a leaf round its own long axis, one wing under it, and beats once more with the other. Starts from the first pose of Flying at rest height."""
    p = Pose(); k = lambda *a: K(t, *a); e = flitting(s, 0, 1.); h = s.size; x = 1 - smooth(t / .10); beat = bump(t, .74, .86) + .6 * bump(t, .90, .98)
    p.move += [k((0, 0), (.30, .16 * h), (.56, 0), (T, 0)), h * k((0, 0), (.10, .14), (.32, .55), (.56, s.low + .02), (.64, s.low + .10), (.71, s.low), (T, s.low)), h * k((0, 0), (.56, -.16), (T, -.16))]
    p.add(Hips=(k((0, 0), (.14, 34), (.36, -20), (.56, 0), (T, 0)), k((0, 0), (.30, 120), (.56, 214), (.71, 228), (T, 228)), k((0, -14), (.20, -40), (.40, 26), (.56, 0), (T, 0))), Neck=(k((0, 3), (.14, 26), (.56, -8), (.66, 12), (T, 8)), 0), Head=(k((0, 1), (.14, 22), (.56, -10), (.66, 10), (T, 4)), k((0, 0), (.6, -30), (T, -30)), 0), Jaw=(k((0, 5), (.10, 32), (.56, 14), (T, 12)), 0))
    skinwing.wing(p, k((0, 0), (.12, .30), (.40, .55), (.58, .34), (T, .44)), k((0, 64), (.12, 84), (.40, 66), (.58, 10), (.68, -2), (T, -4)) + 34 * beat, 0, 0, k((0, 0), (.3, 20), (.58, 6), (.7, 0), (T, 0)) - 10 * beat, only='L'); skinwing.wing(p, k((0, 0), (.12, .40), (.40, .80), (.58, .70), (T, .74)), k((0, 64), (.12, 80), (.40, 60), (.58, 6), (.68, -2), (T, -4)), 0, 0, k((0, 0), (.3, 16), (.58, 4), (.7, 0), (T, 0)), only='R')
    if x > 0:
        import bird
        bird.toward(p, e, x)
    return p


def bats(s):
    far = lambda f: dict(stride=round(s.speed * f / 30, 4), speed=s.speed)
    return {'Flying': (flitting, ROUND + 1, True, far(ROUND)), 'Gliding': (sailing, 91, True, far(90)), 'Hanging': (clinging, 181, True, dict(grip=s.grip)), 'Falling': (dropping, 34, False, {})}


end = lambda k: (k * F3[0], *F3[1:])
anchors = {'Cast.L': ('Wing3.L', end(1)), 'Cast.R': ('Wing3.R', end(-1)), 'Mouth': ('Head', (0, .025, .064)), 'Back': ('Chest', (0, .044, .006)), 'HeadTop': ('Head', (0, .078, .044)), 'Grip': ('Hips', (0, .015, -.068))}
skinwing.build(HERE, 'bat', m, rig, bats, style, anchors, dict(height=.07, shoulder=.03, radius=.10, mass=.04), bare=('Skin', 'Arms', 'Fingers', 'Fingers2', 'Fingers3', 'Thumbs'))
