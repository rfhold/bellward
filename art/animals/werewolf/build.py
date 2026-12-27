"""Werewolf: the beast, two metres tall on the legs of a wolf. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Hunched, a grey mane over huge shoulders, wolf head carried low and ahead, arms to the knees with long claws, narrow waist in the remains of trousers, hocks high off the ground."""
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import four
import paw
import two
import upright
from motion import K, bump, smooth
from rig import rx, ry
from shape import Model, color, mix, ring
from two import Gait, Hang, Rig, Style, act
from upright import rod, sheet

FUR, LIGHT, MANE, DARK, DEEP = color(108, 93, 80), color(140, 123, 105), color(164, 150, 132), color(76, 64, 56), color(56, 47, 43)
SKIN, HIDE, NOSE, RIM, IRIS, MOUTH, TEETH, CLAW = color(112, 87, 74), color(82, 66, 59), color(34, 29, 29), color(28, 22, 21), color(150, 112, 52), color(98, 50, 46), color(200, 188, 160), color(54, 47, 42)
CLOTH, WORN, SEAM = color(134, 112, 82), color(160, 140, 108), color(92, 76, 58)

J = two.fingers(upright.joints(tall=2.1, legs=.95, arms=1.25, wide=1.45, head=1.2), (.040, -.100))
LEG = {'Thigh': (.157, 1.021, .000), 'Shin': (.205, .665, .150), 'Foot': (.195, .315, -.165), 'Toes': (.205, .052, .020)}
for s, k in (('.L', 1), ('.R', -1)):
    for n, p in zip(LEG, ('Hips', 'Thigh', 'Shin', 'Foot')): J[n + s] = p + s * (p != 'Hips'), np.array(LEG[n]) * [k, 1, 1]
SIZE, O, TILT = 1.20, np.array([.045, 1.915]), math.radians(12)


def on(s, h, x=None):
    """Point of the head, as in the wolf: s along it from the poll, h above it, in sizes of the wolf."""
    s = s if s < .15 else .15 + (s - .15) * .90
    z, y = O + SIZE * (s * np.array([math.cos(TILT), -math.sin(TILT)]) + h * np.array([math.sin(TILT), math.cos(TILT)])); return (z, y) if x is None else (x * SIZE, y, z)


J['Jaw'] = 'Head', np.array(on(.075, -.098, 0.))
J['Tail'] = 'Hips', np.array([0, 1.040, -.130]); J['Tail2'] = 'Tail', np.array([0, .860, -.235])
for s, k in (('.L', 1), ('.R', -1)): J['Ear' + s] = 'Head', np.array(on(.030, -.004, k * .056))
at = {k: np.array(x, float) for k, (_, x) in J.items()}


class Digit(Rig):
    """Stands on the balls of its feet: Toes stays planted, Foot is the long bone up to the hock. The hock opens when the leg gets too short and folds in a crouch."""
    def legged(self, W, P, q, t, s, m, move):
        x, y, z = np.array(q['foot' + t]) * self.leg; pitch, yaw = q['toe' + t]; at, foot, ball = self.at, 'Foot' + s, 'Toes' + s; Y = ry(yaw * m)
        a, b = np.linalg.norm(at['Shin' + s] - at['Thigh' + s]), np.linalg.norm(at[foot] - at['Shin' + s]); root = P['Hips'] + W['Hips'] @ (at['Thigh' + s] - at['Hips'])
        G = Y @ rx(pitch if pitch < 0 else max(min(pitch * .6, math.degrees(math.asin(min(1, max(0, y) * .8)))), pitch - 62)); mid = self.pin[t] + [m * x, y, z]
        mid[1] = max(mid[1], .001 - ((self.block[t][1] - at[ball]) @ G[1]).min()) if pitch < 0 or pitch > 62 or self.clear else mid[1]
        bone = at[foot] - at[ball]; hock = lambda e: mid + Y @ rx(max(pitch, 0) + e) @ bone; far = lambda e: np.linalg.norm(hock(e) - root); top = (a + b) * .985; add = 0.
        if far(0) > top and pitch < 62:
            lo, hi = 0., 60.
            for _ in range(24): add = (lo + hi) / 2; lo, hi = (add, hi) if far(add) > top else (lo, add)
        elif pitch < 40: add = -22 * smooth(((a + b) * .74 - far(0)) / .22) * (1 - max(pitch, 0) / 40)
        goal = hock(add); F = Y @ rx(max(pitch, 0) + add)
        if self.clear: low = ((self.block[t][0] - at[foot]) @ F[1]).min() + goal[1]; goal[1] += max(0, self.clear - low)
        miss = self.limb(W, P, None, 'Hips', ['Thigh' + s, 'Shin' + s, foot], goal, two.unit(np.array(q['knee' + t]) * [m, 1, 1]), np.array([.12 * m, 0, 1])); W[foot] = F; W[ball] = G
        if miss > 2e-4: self.short.append((t, round(float(miss), 4)))


R = Digit(J, tip=.34, heel=.03, out=4, palm=1.30, flat=.05); R.lips = np.array(on(.235, -.100, 0.)) - at['Head']
m = Model(53)
wild = lambda c: math.sin(c[0] * 31 + c[1] * 17 + 1.3) + math.sin(c[1] * 29 - c[2] * 23)


def coat(c, n, i):
    """Light where the sky falls on it, dark below."""
    return (MANE * .95 if n[1] > .55 else DEEP if n[1] < -.55 else LIGHT if n[1] > .15 or wild(c) > 1.1 else DARK if wild(c) < -1.2 else FUR), 1


def tuft(base, way, long, wide, weights, paint=coat, part='Tufts', up=(0, 0, 1)):
    base, way = np.array(base, float), two.unit(way); m.shell(part, rod([base - way * long * .25, base + way * long * .25, base + way * long], [wide * .7, wide, .002], 3, up=up), weights, paint, rough=.002)


# --- trunk: narrow waist, barrel of a chest, bare on the belly
TRUNK = [((-.090, .930), (.065, .930), .095), ((-.135, 1.000), (.095, .985), .152), ((-.118, 1.095), (.092, 1.075), .138), ((-.138, 1.200), (.115, 1.175), .152), ((-.182, 1.320), (.160, 1.285), .202), ((-.212, 1.440), (.182, 1.395), .240), ((-.215, 1.555), (.155, 1.515), .250), ((-.180, 1.660), (.105, 1.620), .205), ((-.115, 1.745), (.070, 1.705), .120)]


def hide(c, n, i):
    if n[2] > .35 and 1 <= i <= 5: return (SKIN * (1.12 if n[1] > .1 else .82 if i in (2, 4) else 1) if abs(c[0]) < .13 else FUR), 1
    return coat(c, n, i)


m.shell('Body', [ring(*q) for q in TRUNK], [{'Hips': 1}, {'Hips': 1}, {'Hips': .5, 'Spine': .5}, {'Spine': .7, 'Chest': .3}, {'Spine': .15, 'Chest': .85}, {'Chest': 1}, {'Chest': 1}, {'Chest': 1}, {'Chest': .6, 'Neck': .4}], hide, rough=.006, caps=(.01, 0))
m.shell('Neck', rod([(0, 1.640, -.030), (0, 1.740, .000), (0, 1.830, .040), (0, 1.880, .080)], [(.110, .110), (.100, .098), (.092, .088), (.075, .078)], 7), [{'Chest': .7, 'Neck': .3}, {'Neck': 1}, {'Neck': .4, 'Head': .6}, {'Head': 1}], coat, rough=.003)
back = lambda c, n, i: ((MANE * (1.06 if i % 2 else .94) if n[1] > .1 or n[2] < -.6 and wild(c) > -.3 else LIGHT if n[2] < .2 or n[1] > -.2 else FUR if n[1] > -.6 else DARK), 1)
paw.fur(m, 'Mane', [((-.040, 1.950), (.120, 1.800), .085, 0, 0), ((-.120, 1.900), (.150, 1.735), .140, .040, .10), ((-.200, 1.815), (.170, 1.655), .190, .060, .13), ((-.262, 1.700), (.182, 1.560), .238, .075, .12), ((-.272, 1.560), (.186, 1.450), .262, (.20, .16, .13, .11), .08)],
        [{'Head': 1}, {'Head': .4, 'Neck': .6}, {'Neck': .7, 'Chest': .3}, {'Chest': 1}, {'Chest': 1}], back, hang=(0, -.95, -.22), rough=.006)
for i, (x, y, z, long) in enumerate(((.045, 1.40, -.190, .19), (-.050, 1.33, -.176, .18), (.035, 1.24, -.150, .17), (-.030, 1.16, -.124, .15))): tuft((x, y, z), (x, -.96, -.20), long, .070, {'Chest': 1} if y > 1.25 else {'Spine': .6, 'Chest': .4}, lambda c, n, i: (MANE if n[1] > -.2 else LIGHT, 1), ('Ridge', 'Ridge2')[i % 2])
for k in (1, -1):
    for x, y, z, w in ((.205, 1.330, -.04, {'Chest': 1}), (.150, 1.160, -.03, {'Spine': 1})): tuft((k * x, y, z), (k * .35, -.9, -.2), .13, .045, w)

# --- head of a wolf, heavier in brow and jaw
SKULL, SNOUT, JAW = ((0, 0), (.02, .48), (.24, .96), (.55, 1), (.86, .78), (1, .40), (1, 0)), ((0, 0), (.0, .56), (.20, .92), (.56, 1), (.88, .94), (1, .78), (1, 0)), ((0, 0), (0, .92), (.55, 1), (1, .55), (1, 0))
skull = [((-.018, -.040), (.004, -.112), .054, SKULL), ((.024, .002), (.038, -.142), .080, SKULL), ((.072, .014), (.084, -.144), .095, SKULL), ((.122, .012), (.122, -.130), .090, SKULL), ((.149, -.018), (.155, -.116), .064, SNOUT), ((.183, -.032), (.187, -.108), .052, SNOUT), ((.234, -.036), (.236, -.104), .048, SNOUT), ((.276, -.040), (.272, -.101), .044, SNOUT), ((.298, -.050), (.288, -.096), .031, SNOUT)]
Up = np.array([0, math.cos(TILT), math.sin(TILT)])


def face(c, n, i):
    up, x = n @ Up, abs(c[0]) / SIZE
    if up < -.85: return MOUTH, 0
    if i >= 4: return (DARK * (1.1 if i < 6 else .85) if up > .5 and x < .022 else FUR * (1.05 if i < 6 else .85) if up > .5 else LIGHT * (.92 if i < 6 else .75)), 1
    if i == 3: return (LIGHT if up > .5 and x > .028 else DARK * .95), 1
    return ((MANE * .92 if x > .02 else LIGHT) if up > .40 else FUR), 1


flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)
m.shell('Head', [ring(on(*a), on(*b), w * SIZE, out) for a, b, w, out in skull], {'Head': 1}, face, rough=.001, caps=(0, .003))
m.shell('Nose', [[on(q, h, x) for h, x in ((-.038, 0), (-.045, .023), (-.067, .016), (-.067, -.016), (-.045, -.023))] for q in (.284, .308)], {'Head': 1}, flat(NOSE), caps=(0, .002))
paw.fur(m, 'Cheeks', [(on(.144, -.050), on(.146, -.130), .072 * SIZE, 0, 0), (on(.096, -.026), on(.106, -.170), .122 * SIZE, .022, .08), (on(.036, -.014), on(.060, -.196), .150 * SIZE, .085, .05)], {'Head': 1}, lambda c, n, i: (MANE if n[1] > .25 else LIGHT if n[1] > -.4 else FUR, 1), hang=(0, -.62, -.70), rough=.0005)
m.shell('Jaw', [ring(on(*a), on(*b), w * SIZE, JAW) for a, b, w in (((.080, -.112), (.088, -.162), .058), ((.146, -.107), (.151, -.156), .054), ((.198, -.103), (.200, -.144), .046), ((.246, -.101), (.246, -.134), .039), ((.270, -.100), (.265, -.122), .026))], {'Jaw': 1}, lambda c, n, i: ((MOUTH, 0) if n @ Up > .8 else (FUR if i > 1 else DARK, 1)), rough=.001)
for bone, sign, row in (('Head', -1, ((.250, .0225, .036, .0078), (.214, .0300, .016, .0070), (.188, .0340, .018, .0078))), ('Jaw', 1, ((.257, .0175, .032, .0068),))):
    for s, x, long, r in row:
        h = -.096 if sign < 0 else -.108; m.shell('Teeth', [np.array([on(s + r * math.cos(a), h, x + r * .8 * math.sin(a)) for a in (0, 2.1, 4.2)]), np.array([on(s - .005, h + sign * long, x * .96)])], {bone: 1}, flat(TEETH), mirror=True)
four.patch(m, 'Head', on, [(.168, -.047), (.146, -.057), (.126, -.046), (.118, -.029), (.140, -.028), (.157, -.036)], (.0015, .002), RIM, 0, 'Lids')
four.patch(m, 'Lids', on, [(.155, -.0450), (.141, -.049), (.131, -.0385), (.143, -.0345)], (.0008, .0016), IRIS, 0, 'Eyes')
ear = [(0, .036, .020, .30, 0), (.040, .044, .030, .60, .006), (.086, .032, .021, .60, .012), (.120, .013, .010, .50, .020), (.136, 0, 0, 0, .026)]
root, up = np.array(on(.026, -.014, .062)), np.array([.42, .86, -.28]); up /= np.linalg.norm(up); f = np.array([.36, 0, .93]); f -= up * (f @ up); f /= np.linalg.norm(f); r = np.cross(up, f)
rows = [[root + SIZE * (up * a + f * (b - d) - f * b * 2), root + SIZE * (up * a + r * w - f * b), root + SIZE * (up * a - f * d * q - f * b), root + SIZE * (up * a - r * w - f * b)] if w else [root + SIZE * (up * a - f * b)] for a, w, d, q, b in ear]
m.shell('Ears', rows, [{'Head': .5, 'Ear.L': .5}] + [{'Ear.L': 1}] * 4, lambda c, n, i: ((LIGHT if i < 2 else FUR) if n @ f < .1 else HIDE, 1), mirror=True)

# --- arms to the knees, long hands
for s, k in (('.L', 1), ('.R', -1)):
    a, b, c = (at[q + s] for q in ('UpperArm', 'Forearm', 'Hand')); e = lambda p, x, y, z: p + np.array([k * x, y, z]); t = lambda p, q, f, x=0, z=0: p + (q - p) * f + np.array([k * x, 0, z]); U, F, H = 'UpperArm' + s, 'Forearm' + s, 'Hand' + s
    m.shell('Arms', rod([e(a, -.110, -.010, -.010), e(a, -.015, .020, 0), t(a, b, .22, .012), t(a, b, .55, .004, .004), t(a, b, .88), t(a, b, 1.0, 0, -.006), t(b, c, .22, .006), t(b, c, .58, .002), t(b, c, .92), e(c, 0, -.060, 0)],
        [(.105, .095), (.118, .100), (.100, .080), (.076, .062), (.056, .050), (.062, .055), (.074, .060), (.054, .047), (.041, .040), (.030, .044)], 7),
        [{'Chest': 1}, {'Chest': .4, U: .6}, {U: 1}, {U: 1}, mix(U, F, .25), mix(U, F, .5), {F: 1}, {F: 1}, mix(F, H, .5), {H: 1}], lambda c, n, i: ((MANE if n[1] > .45 else LIGHT) if i < 2 and n[1] > -.4 else HIDE if i > 7 else coat(c, n, i)[0], 1), rough=.004)
    for q, z, long, w in ((t(a, b, .10, .070, -.02), -.10, .17, {'Chest': .2, U: .8}), (t(a, b, .50, .020, -.055), -.45, .14, {U: 1})): tuft(q, (k * .35, -.95, z), long, .055, w, back)
    for q, z, long in ((t(b, c, .02, 0, -.045), -.75, .15), (t(b, c, .30, .010, -.055), -.60, .14), (t(b, c, .58, .004, -.040), -.50, .11)): tuft(q, (k * .10, -.85, z), long, .044, {F: 1}, back)
    p = c + R.palm['LR'[k < 0]]; o = lambda out, up, z: p + np.array([k * out, up, z]) * 1.9; dark = lambda c, n, i: (HIDE * (1.25 if n[1] > .2 or n @ [k, 0, 0] > .6 else 1), 1)
    m.shell('Hands', rod([o(-.008, .070, 0), o(-.004, .036, .001), o(.006, .010, .001), o(.008, .002, .001)], [(.034, .024), (.049, .026), (.054, .021), (.048, .016)], 6), {H: 1}, dark, rough=.002)
    for i, (z, long) in enumerate(((.022, .92), (.0075, 1.), (-.0075, .97), (-.022, .84))):
        path = [o(.007, .010, z), o(.016, .012 - .036 * long, z * 1.35), o(.011, .012 - .064 * long, z * 1.65), o(-.007, .012 - .098 * long, z * 1.85)]
        m.shell(('Fingers', 'Fingers2')[i % 2], rod(path, [.0155, .0145, .0125, .0015], 4), {'Fingers' + s: 1}, lambda c, n, i: (CLAW if i == 2 else HIDE * (1.2 if i == 0 else 1), i != 2), rough=.0003)
    m.shell('Thumbs', rod([o(-.012, .034, .014), o(-.014, .016, .033), o(-.018, -.004, .040), o(-.026, -.028, .038)], [.0170, .0160, .0125, .0015], 4), {H: 1}, lambda c, n, i: (CLAW if i == 2 else HIDE * 1.1, i != 2), rough=.001)

    # legs of a wolf: thick thigh, thin shank, hock behind, long bone down to the ball
    a, b, c, g = (at[q + s] for q in LEG); T, S, Fo, To = 'Thigh' + s, 'Shin' + s, 'Foot' + s, 'Toes' + s
    m.shell('Legs', rod([e(a, -.050, .060, -.010), e(a, .008, -.045, -.004), t(a, b, .36, .010, -.006), t(a, b, .70, .004, -.006), t(a, b, .97, 0, -.004), t(b, c, .22, .002, -.012), t(b, c, .55, 0, -.006), t(b, c, .86), t(b, c, 1., 0, -.004), t(c, g, .45), t(c, g, .92)],
        [(.115, .080), (.142, .102), (.124, .088), (.092, .070), (.064, .058), (.080, .062), (.058, .049), (.041, .037), (.046, .037), (.039, .036), (.044, .044)], 7),
        [{'Hips': 1}, {'Hips': .4, T: .6}, {T: 1}, {T: 1}, mix(T, S, .5), {S: 1}, {S: 1}, mix(S, Fo, .3), mix(S, Fo, .6), {Fo: 1}, mix(Fo, To, .5)], lambda c, n, i: (coat(c, n, i)[0] if i < 6 else (LIGHT if n[2] > .5 else FUR) if i < 8 else DARK * 1.15, 1), rough=.003)
    for q, way, long, w, j in ((t(a, b, .62, .010, -.085), (0, -.8, -.6), .15, .055, {T: 1}), (t(b, c, .35, 0, -.045), (0, -.75, -.65), .13, .042, {S: 1}), (t(c, g, .02, 0, -.020), (0, -.8, -.6), .10, .030, {Fo: 1})): tuft(q, way, long, w, j)
    tip, half, long, high = g[2] + .125, .078, .195, .078
    low = [(g[0] + a * half * .96, 0, tip + b * long) for a, b, _ in paw.PAW]; top = [(g[0] + a * half * .80, high * c, tip + long * (b * .82 - .16)) for a, b, c in paw.PAW]; m.shell('Paws', [np.array(low), np.array(top)], {To: 1}, lambda c, n, i: (HIDE * (1.35 if n[1] > .4 else 1), 1), caps=(0, high * .12))
    for a, b, _ in (paw.PAW[q] for q in (2, 4, 6, 8)):
        q = np.array([g[0] + a * half * .90, high * .24, tip + (b - .09) * long]); m.shell('Claws', rod([q, q + [a * .004, .004, .030], q + [a * .008, -.012, .062]], [.011, .0085, .001], 3), {To: 1}, flat(CLAW))

# --- what is left of trousers and shirt
n = 8; A = np.arange(n) / n * math.tau
cloth = lambda c, n, i: (SEAM if n[1] < -.5 or wild(c) < -1.3 else WORN if n[1] > .3 or wild(c) > .9 else CLOTH, 0)
waist = [[(x * math.sin(t), y - .010 * math.cos(t), (z if math.cos(t) > 0 else z + .036) * math.cos(t) - .002) for t in np.arange(10) / 10 * math.tau] for x, y, z in ((.146, 1.085, .102), (.196, 1.000, .126), (.232, .915, .140))]
sheet(m, 'Trousers', waist, [{'Hips': .7, 'Spine': .3}, {'Hips': 1}, {'Hips': 1}] and [[{'Hips': .7, 'Spine': .3}] * 10, [{'Hips': 1}] * 10, [{'Hips': 1.} if abs(math.sin(t)) < .5 else {'Hips': .55, 'Thigh.' + 'RL'[math.sin(t) > 0]: .45} for t in np.arange(10) / 10 * math.tau]], cloth, (.008, .008, .006), loop=True, rough=.004)
for s, k, hem in (('.L', 1, (.60, .69, .58, .72, .62, .74, .63, .70)), ('.R', -1, (.80, .72, .83, .70, .78, .69, .81, .74))):
    a, b = at['Thigh' + s], at['Shin' + s]; line = lambda y: a + (b - a) * (a[1] - y) / (a[1] - b[1]) * min(1, 1) + np.array([k * .008, 0, -.004]); rows = []
    for y, x, z in ((.965, .112, .150), (.860, .108, .142)): rows.append([line(y) + [x * math.sin(t), .03 * math.cos(t), z * math.cos(t)] for t in A])
    rows.append([line(max(y, .68)) * [1, 0, 1] + [.100 * math.sin(t), y, .128 * math.cos(t)] for t, y in zip(A, hem)])
    sheet(m, 'Trouser legs', rows, [[{'Hips': .4, 'Thigh' + s: .6}] * n, [{'Thigh' + s: 1.}] * n, [{'Thigh' + s: 1.}] * n], cloth, (.007, .006, .003), loop=True, rough=.004)
c, d = at['Forearm.L'], at['UpperArm.L']; mid = lambda f: d + (c - d) * f; rows = [[mid(f) + [q * math.sin(t), 0 if f < .6 else dy, q * 1.12 * math.cos(t)] for t, dy in zip(A, (0, .05, -.03, .04, -.06, .03, -.02, .05))] for f, q in ((.40, .088), (.66, .080))]
sheet(m, 'Sleeve', rows, {'UpperArm.L': 1}, cloth, (.006, .003), loop=True, rough=.003)

m.shell('Tail', rod([(0, 1.050, -.090), (0, 1.020, -.150), (0, .930, -.200), (0, .820, -.255), (0, .690, -.290), (0, .560, -.300)], [.036, .048, .064, .072, .056, .003], 6), [{'Hips': 1}, {'Hips': .3, 'Tail': .7}, {'Tail': 1}, {'Tail': .4, 'Tail2': .6}, {'Tail2': 1}, {'Tail2': 1}], lambda c, n, i: (DARK if i == 4 else MANE * .95 if n[2] < -.2 and i % 2 else LIGHT if n[2] < .1 else FUR, 1), rough=.008, hold=(5,))

# --- how it moves
s = Style(R, low=.09, back=.03, lean=(11, 0, 0), stoop=(35, 0, 0), look=(10, 0, 0), hands=((.26, -.80, .42), (.30, -.84, .24)), elbows=((1, .1, -.8), (1, .1, -.8)), feet=((.10, .13), (.10, -.15)), toe=(6, 14), knees=((.35, 0, 1), (.35, 0, 1)), more=dict(openL=(12,), openR=(16,)), slow=1.25, wind=.62, blow=.10, alert=.9, breath=1.6, leap=.42,
          walk=Gait(stride=1.62, frames=32, duty=(.625, .625), lift=(.16, .16), land=(-8, -8), heel=(26, 26), back=(48, 48), low=.14, bob=.022, sway=.05, twist=9, turn=11, tilt=4, lean=4, chest=4, look=0, nod=2.5, narrow=.6, swing=(.26, .26), rise=.08),
          run=Gait(stride=4.42, frames=14, duty=(3 / 14, 3 / 14), lift=(.34, .34), land=(-6, -6), heel=(36, 36), back=(74, 74), drop=.10, low=.20, bob=-.055, sway=.015, twist=13, turn=16, tilt=3, lean=30, chest=30, look=2, nod=4, narrow=.35, hands=(.22, -.52, .34), swing=(.50, .50), rise=.24, elbows=(1, .2, -.8)),
          cast=dict(openL=(34,), openR=(34,), jaw=(22,), hips=(0, -.12, -.02), chest=(4, 0, 0), handL=(.30, -.22, .72), handR=(.30, -.22, .72)))


def howl(w=.70, b=.16):
    """Folds over its arms and draws breath, then it stands up to its full height, arms open, the muzzle to the sky."""
    h = round((w + b) * 30) / 30; e = h + 1.35; call = dict(hips=(0, .10, .02), lean=(-16, 0, 0), chest=(-46, 0, 0), head=(-68, 0, 0), jaw=(24,), handL=(.66, -.62, .02), handR=(.68, -.60, .00), elbowL=(1, .2, -.8), elbowR=(1, .2, -.8), openL=(40,), openR=(40,), wristL=(-14, 0, 0), wristR=(-14, 0, 0))
    return act(s, [(h - b, dict(hips=(0, -.16, -.02), lean=(8, 0, 0), chest=(16, 0, 0), head=(22, 0, 0), handL=(.04, -.58, .50), handR=(.04, -.60, .46), openL=(-6,), openR=(-6,))), (h, call), (e - .35, call | dict(head=(-72, 0, -4))), (e, call | dict(jaw=(12,))), (e + .85, {})],
               hits=[h], by='Mouth', shake=[('jaw', (2.5,), 6, h, e), ('head', (1.2, 0, 1.2), 6, h, e), ('chest', (1., 0, 0), 6, h, e)])


def change():
    """From someone who stands bent, arms at the sides, through three cramps up to its full height. Begins outside of Standing: the game puts it in place of a human."""
    man = dict(hips=(0, .07, .02), lean=(-12, 0, 0), chest=(-34, 0, 0), head=(4, 0, 0), handL=(.10, -.96, .04), handR=(.10, -.96, .04), elbowL=(.4, 0, -1), elbowR=(.4, 0, -1), openL=(-6,), openR=(-6,), footL=(-.07, 0, -.11), footR=(-.07, 0, .13)); clutch = dict(elbowL=(1, 0, .2), elbowR=(1, 0, .2), openL=(-10,), openR=(-10,))
    return act(s, [(0, man), (.12, man), (.45, clutch | dict(hips=(0, -.10, -.04), lean=(4, 6, 0), chest=(14, 10, 0), head=(34, 10, 8), handL=(-.14, -.42, .34), handR=(-.14, -.46, .32), footL=(-.07, 0, -.11), footR=(-.07, 0, .13))), (.62, clutch | dict(hips=(0, -.08, -.04), chest=(4, -6, 0), head=(14, -14, -8), jaw=(16,), handL=(-.14, -.42, .34), handR=(-.14, -.46, .32))),
                   (.92, clutch | dict(hips=(0, -.24, -.02), lean=(12, 0, 0), chest=(30, 0, 0), head=(40, 0, 0), jaw=(6,), handL=(-.10, -.44, .38), handR=(-.10, -.46, .36), footL=(-.07, 0, -.11))), (1., dict(footL=(0, 0, 0), footR=(-.07, 0, .13))), (1.2, dict(hips=(0, -.20, -.02), lean=(8, 0, 0), chest=(22, 0, 0), head=(24, 0, 0), handL=(.30, -.70, .40), handR=(.32, -.72, .34), openL=(20,), openR=(20,), footR=(0, 0, 0))),
                   (1.50, dict(hips=(0, .10, 0), lean=(-14, 0, 0), chest=(-38, 0, 0), head=(-34, 0, 0), jaw=(30,), handL=(.62, -.66, .06), handR=(.64, -.66, .04), openL=(44,), openR=(44,))), (1.72, dict(hips=(0, .08, 0), chest=(-34, 0, 0), jaw=(24,))), (2.2, {})],
               [('L', .92, 1., 0, 0, .05), ('R', 1., 1.2, 0, 0, .05)], shake=[('chest', (2., 0, 2.4), 9, .30, 1.15), ('head', (3., 0, 3.), 9, .30, 1.15)])


table = two.clips(s, two.claws(s, wind=.62, blow=.10, gap=.40)) | {'Pounce': two.pounce(s, wind=.62, air=.40, by='Cast.R'), 'Howl': howl(), 'Change': change()}
EARS = {'Striking': 40, 'Pounce': 44, 'Casting': 40, 'Hurt': 50, 'Running': 34, 'Falling': 30, 'Rising': 30, 'Howl': 46, 'Change': 40, 'Leaping': 26}


def rest(p, name, t, T):
    """Ears, tail, and long claws that stay above the ground."""
    loop = table[name][2]; f = 1. if loop else smooth(t / .16) * (1. if name == 'Falling' else smooth((T - t) / .3)); f = smooth((T - t) / .3) if name == 'Rising' else f; e = EARS.get(name, 0) * f
    a, b = (bump(t / T, .12, .30), bump(t / T, .50, .78)) if name == 'Standing' else (0, 0); p.turns['Ear.L'] = (-e, 0, -.4 * e + 16 * a); p.turns['Ear.R'] = (-e, 0, .4 * e - 16 * b)
    w = math.tau * t / T; p.turns['Tail'] = (0, (5 if loop else 0) * math.sin(w), 0)
    if name == 'Eating': p.q['spotL'] = p.q['spotL'] + [0, .13, 0, 0]; p.q['handR'] = p.q['handR'] + [.04, .12, 0]
    if name == 'Rising':
        i = round(t * 30) - 9; high = (.5785, .6149, .6321, .6079, .5171, .3600, .3492, .3603, .3666, .3682, .3660, .3602, .3670, .3511, .3496)
        if 0 <= i < len(high): p.high = high[i]   # hands and feet carry the trunk here, not its lowest corner
        up = bump(t, .10, 1.5)
        for side in 'LR':
            p.q['open' + side] = p.q['open' + side] + 70 * bump(t, .02, 1.3)
            if 'spot' + side in p.q: p.q['spot' + side] = p.q['spot' + side] + [0, .09 * up, 0, 0]


hangs = [Hang('Tail', at['Tail2'], stiff=110, weight=.4, drag=9, wind=.5, most=75), Hang('Tail2', at['Tail2'] + [0, -.30, -.07], stiff=70, weight=.4, drag=7, wind=.5, most=60)]
L, Rr = (at['Hand' + q] + R.palm[q[1]] for q in ('.L', '.R'))
two.build(HERE, 'werewolf', m, s, table, {'Cast.L': ('Hand.L', L), 'Cast.R': ('Hand.R', Rr), 'Mouth': ('Head', on(.272, -.100, 0.)), 'Back': ('Chest', (0, 1.48, -.25)), 'HeadTop': ('Head', (0, 2.16, .06))},
          dict(height=2.0, shoulder=1.55, radius=.42, mass=130), held=('Tail', 'Claws'), hangs=hangs, also=rest)
