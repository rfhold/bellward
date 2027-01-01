"""Werewolf: the beast, two metres tall. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
A man's skeleton that broke while it grew: shoulders and forearms far too big, ribs and backbone under bare ashen hide, a starved waist, the head hung low before the chest, a black mane that grows only where the back has burst."""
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
from motion import K, bump, smooth, tread
from rig import rx, ry
from shape import Model, color, mix, ring
from two import Gait, Hang, Rig, Style, act, lying
from upright import rod, sheet

FUR, LIGHT, MANE, DARK, DEEP = color(74, 64, 62), color(122, 110, 102), color(56, 48, 50), color(44, 38, 40), color(32, 28, 31)
SKIN, HIDE, NOSE, RIM, IRIS, MOUTH, TEETH, CLAW = color(158, 140, 126), color(134, 116, 104), color(26, 22, 23), color(22, 18, 18), color(232, 184, 72), color(92, 38, 36), color(206, 194, 164), color(40, 35, 33)
SCAR, GRAY = color(126, 88, 80), color(148, 140, 134)
MANGE, RAW, SCURF, SHANK = color(94, 82, 75), color(98, 72, 66), color(112, 99, 90), color(88, 77, 71)   # breast and belly, sore, scabby, shins: all darker than the snout
CLOTH, WORN, SEAM = color(96, 84, 74), color(124, 110, 94), color(64, 54, 48)

J = two.fingers(upright.joints(tall=2.1, legs=.95, arms=1.25, wide=1.45, head=1.2), (.040, -.100))
LEG = {'Thigh': (.157, 1.021, .000), 'Shin': (.205, .665, .150), 'Foot': (.195, .315, -.165), 'Toes': (.205, .052, .020)}
for s, k in (('.L', 1), ('.R', -1)):
    for n, p in zip(LEG, ('Hips', 'Thigh', 'Shin', 'Foot')): J[n + s] = p + s * (p != 'Hips'), np.array(LEG[n]) * [k, 1, 1]
LIFT = np.array([0, 0.03, -0.1])  # the head stands so far out of the back: when the breast lies level this is ahead and up
J['Head'] = J['Head'][0], np.array(J['Head'][1]) + LIFT; J['Neck'] = J['Neck'][0], np.array(J['Neck'][1]) + LIFT * .35
SIZE, TILT = 1.4, math.radians(12)
O = np.array([.045, 1.915]) + LIFT[[2, 1]] - (SIZE - 1.20) * (.2598 * np.array([math.cos(TILT), -math.sin(TILT)]) - .100 * np.array([math.sin(TILT), math.cos(TILT)]))  # it grows about the mouth, which stays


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

    def armed(self, W, P, q, t, s, m, held):
        """A hand that is planted near the ground lies flat on it with the fingers ahead."""
        spot = q['spot' + t]; f = spot[3] * smooth((.42 - spot[1]) / .24)
        return super().armed(W, P, q | {'aim' + t: (.10, -.30, 1., f), 'open' + t: np.array(q['open' + t]) * (1 - f) + 4 * f} if f > 0 else q, t, s, m, held)

    def grip(self, W, P, H, d, t, s, m):
        up = two.unit(np.array([0, 1., 0]) - d * d[1]); return np.stack([m * up, -d, np.cross(m * up, -d)], 1)


R = Digit(J, tip=.34, heel=.03, out=4, palm=1.30, flat=.05); R.lips = np.array(on(.235, -.100, 0.)) - at['Head']
m = Model(53)
wild = lambda c: math.sin(c[0] * 31 + c[1] * 17 + 1.3) + math.sin(c[1] * 29 - c[2] * 23)


def coat(c, n, i):
    """Light where the sky falls on it, dark below."""
    return (GRAY * .62 if n[1] > .55 and wild(c) > .5 else FUR if n[1] > .35 else DEEP if n[1] < -.45 else DARK if wild(c) < .2 else MANE), 1


def tuft(base, way, long, wide, weights, paint=coat, part='Tufts', up=(0, 0, 1)):
    base, way = np.array(base, float), two.unit(way); m.shell(part, rod([base - way * long * .25, base + way * long * .25, base + way * long], [wide * .7, wide, .002], 3, up=up), weights, paint, rough=.002)


# --- trunk: narrow waist, barrel of a chest, bare on the belly
TRUNK = [((-.080, .930), (.055, .930), .080), ((-.112, 1.000), (.074, .985), .118), ((-.092, 1.095), (.058, 1.075), .098), ((-.122, 1.200), (.088, 1.170), .126), ((-.196, 1.320), (.166, 1.265), .208), ((-.242, 1.440), (.200, 1.375), .262), ((-.252, 1.565), (.172, 1.505), .284), ((-.214, 1.680), (.112, 1.620), .236), ((-.130, 1.755), (.070, 1.705), .130)]


def bare(c, n, i=0):
    """Ashen hide: pale where bone presses, darker in the hollows, a few scars."""
    return (SCAR if wild(c * 1.7) > 1.55 else SKIN * (1.08 if n[1] > .3 else .72 if n[1] < -.5 else 1.)), 1


def mangy(c, n, i=0):
    """Grey-brown skin with thin fur, sores and scabs, nowhere the same on both sides."""
    q = math.sin(c[0] * 23 + c[1] * 13 + .7) + math.sin(c[1] * 19 - c[0] * 11 + c[2] * 9 + 2.1)
    return (RAW if q > 1.45 else SCURF if q > .75 else FUR if q < -1.1 else MANGE) * (.80 if n[1] < -.5 else 1.), 1


def hide(c, n, i):
    if n[2] < -.45: return coat(c, n, i)
    if n[2] > .3 and abs(c[0]) < .10 and c[1] > 1.40: return (SCURF if math.sin(c[0] * 31 + c[1] * 47) > .55 else MANGE), 1   # no single mark in the middle of the breast
    return mangy(c, n)[0] * (.86 if i in (1, 2) else 1.), 1


m.shell('Body', [ring(*q) for q in TRUNK], [{'Hips': 1}, {'Hips': 1}, {'Hips': .5, 'Spine': .5}, {'Spine': .7, 'Chest': .3}, {'Spine': .15, 'Chest': .85}, {'Chest': 1}, {'Chest': 1}, {'Chest': 1}, {'Chest': .6, 'Neck': .4}], hide, rough=.006, caps=(.01, 0))
m.shell('Neck', rod([(0, 1.620, -.050), LIFT * .35 + (0, 1.735, -.010), LIFT * .8 + (0, 1.830, .030), LIFT + (0, 1.880, .075)], [(.125, .120), (.104, .104), (.092, .090), (.075, .078)], 7), [{'Chest': .7, 'Neck': .3}, {'Neck': 1}, {'Neck': .4, 'Head': .6}, {'Head': 1}], coat, rough=.003)
back = lambda c, n, i: ((GRAY * .70 if n[1] > .25 and i % 3 == 0 else FUR if n[1] > .2 else MANE if n[1] > -.4 else DEEP), 1)
paw.fur(m, 'Mane', [((-.030 + LIFT[2], 1.930 + LIFT[1]), (.110 + LIFT[2], 1.800 + LIFT[1]), .074, 0, 0), ((-.090 + LIFT[2] * .8, 1.880 + LIFT[1] * .7), (.080 + LIFT[2] * .7, 1.750 + LIFT[1] * .7), .098, .030, .08), ((-.206 + LIFT[2] * .25, 1.790), (.040, 1.710), .140, .060, .12), ((-.272, 1.680), (-.040, 1.640), .186, .095, .13), ((-.270, 1.530), (-.090, 1.540), .180, (.25, .20, .13, .05), .05)],
        [{'Head': 1}, {'Head': .4, 'Neck': .6}, {'Neck': .7, 'Chest': .3}, {'Chest': 1}, {'Chest': 1}], back, hang=(0, -.99, -.06), rough=.006)
for i, (x, y, z, long) in enumerate(((.045, 1.40, -.190, .19), (-.050, 1.33, -.176, .18), (.035, 1.24, -.150, .17), (-.030, 1.16, -.124, .15))): tuft((x, y, z), (x, -.96, -.20), long, .070, {'Chest': 1} if y > 1.25 else {'Spine': .6, 'Chest': .4}, lambda c, n, i: (MANE if n[1] > -.2 else LIGHT, 1), ('Ridge', 'Ridge2')[i % 2])
for k in (1, -1):
    for x, y, z, w in ((.205, 1.330, -.04, {'Chest': 1}), (.150, 1.160, -.03, {'Spine': 1})): tuft((k * x, y, z), (k * .35, -.9, -.2), .13, .045, w)

def side(y, deg, out=1.):
    """Point on the trunk at a height: 0 is ahead, 90 the side, 180 the back."""
    f = lambda q: np.interp(y, [(a[1] + b[1]) / 2 for a, b, _ in TRUNK], [q(*u) for u in TRUNK]); z0, z1, w, a = f(lambda a, b, w: a[0]), f(lambda a, b, w: b[0]), f(lambda a, b, w: w), math.radians(deg)
    return np.array([w * out * math.sin(a), y, (z0 + z1) / 2 + (z1 - z0) / 2 * out * math.cos(a)])


for i, (y, drop) in enumerate(((1.455, .075), (1.385, .085), (1.320, .090), (1.258, .085))):
    for k in (1, -1):
        path = [side(y - drop * (1 - d / 150) + .012, d, .985) * [k, 1, 1] for d in (22, 52, 84, 116, 146)]
        m.shell(('Ribs', 'Ribs2')[i % 2], rod(path, [.004, .017, .020, .018, .006], 4), {'Chest': 1} if i < 3 else {'Chest': .7, 'Spine': .3}, lambda c, n, i: (mangy(c, n)[0] * (1.22 if n[1] > 0 else .72), 1), rough=.002)
for i, (y, w) in enumerate(((1.020, {'Hips': 1}), (1.085, {'Hips': .6, 'Spine': .4}), (1.150, {'Spine': 1}), (1.215, {'Spine': .7, 'Chest': .3}), (1.285, {'Spine': .3, 'Chest': .7}))):
    q = side(y, 180); m.shell('Backbone', rod([q + [0, .030, .020], q + [0, .010, -.026], q + [0, -.034, .012]], [.012, .022, .008], 4, up=(1, 0, 0)), w, lambda c, n, i: (SKIN * (1.05 if n[1] > 0 else .66), 1), rough=.002)

# --- head of a wolf, heavier in brow and jaw
SKULL, SNOUT, JAW = ((0, 0), (.02, .48), (.24, .96), (.55, 1), (.86, .78), (1, .40), (1, 0)), ((0, 0), (.0, .56), (.20, .92), (.56, 1), (.88, .94), (1, .78), (1, 0)), ((0, 0), (0, .92), (.55, 1), (1, .55), (1, 0))
skull = [((-.018, -.040), (.004, -.112), .054, SKULL), ((.024, .002), (.038, -.142), .080, SKULL), ((.072, .014), (.084, -.144), .095, SKULL), ((.122, .012), (.122, -.130), .090, SKULL), ((.149, -.018), (.155, -.116), .064, SNOUT), ((.183, -.032), (.187, -.108), .052, SNOUT), ((.234, -.036), (.236, -.104), .048, SNOUT), ((.276, -.040), (.272, -.101), .044, SNOUT), ((.298, -.050), (.288, -.096), .031, SNOUT)]
Up = np.array([0, math.cos(TILT), math.sin(TILT)])


def face(c, n, i):
    up, x = n @ Up, abs(c[0]) / SIZE
    if up < -.85: return MOUTH, 0
    if i >= 4: return (HIDE * (.86 if up > .5 else .66) if i > 5 else SKIN * (.92 if up > .5 else .74)), 1
    if i == 3: return (HIDE * .84 if up < .5 or x > .028 else SKIN * .92), 1
    return ((SKIN * .86 if i == 2 or x < .02 else HIDE) if up > .40 else FUR), 1


flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)
m.shell('Head', [ring(on(*a), on(*b), w * SIZE, out) for a, b, w, out in skull], {'Head': 1}, face, rough=.001, caps=(0, .003))
m.shell('Nose', [[on(q, h, x) for h, x in ((-.038, 0), (-.045, .023), (-.067, .016), (-.067, -.016), (-.045, -.023))] for q in (.284, .308)], {'Head': 1}, flat(NOSE), caps=(0, .002))
paw.fur(m, 'Cheeks', [(on(.144, -.050), on(.146, -.130), .072 * SIZE, 0, 0), (on(.096, -.026), on(.106, -.170), .122 * SIZE, .022, .08), (on(.036, -.014), on(.060, -.196), .150 * SIZE, .085, .05)], {'Head': 1}, lambda c, n, i: (FUR if n[1] > .25 else MANE if n[1] > -.4 else DEEP, 1), hang=(0, -.62, -.70), rough=.0005)
m.shell('Jaw', [ring(on(*a), on(*b), w * SIZE, JAW) for a, b, w in (((.080, -.112), (.088, -.162), .058), ((.146, -.107), (.151, -.156), .054), ((.198, -.103), (.200, -.144), .046), ((.246, -.101), (.246, -.134), .039), ((.270, -.100), (.265, -.122), .026))], {'Jaw': 1}, lambda c, n, i: ((MOUTH, 0) if n @ Up > .8 else (FUR if i > 1 else DARK, 1)), rough=.001)
for bone, sign, row in (('Head', -1, ((.250, .0290, .054, .0100), (.214, .0370, .026, .0085), (.188, .0410, .026, .0090))), ('Jaw', 1, ((.257, .0215, .046, .0085),))):
    for s, x, long, r in row:
        h = -.096 if sign < 0 else -.108; m.shell('Teeth', [np.array([on(s + r * math.cos(a), h, x + r * .8 * math.sin(a)) for a in (0, 2.1, 4.2)]), np.array([on(s - .005, h + sign * long, x * .96)])], {bone: 1}, flat(TEETH), mirror=True)
four.patch(m, 'Head', on, [(.182, -.050), (.150, -.062), (.116, -.044), (.092, -.010), (.128, -.008), (.160, -.026)], (.0015, .002), RIM, 0, 'Lids')
four.patch(m, 'Lids', on, [(.170, -.0450), (.147, -.0550), (.112, -.0290), (.140, -.0270)], (.0008, .0016), IRIS, 0, 'Eyes')
def ear(k, up, long, rows, notch):
    """A torn ear. rows: (share of its length, half width, how deep it is, share of that at the back, how far it leans back); notch: row whose outer edge is gone."""
    root, up, f = np.array(on(.022, -.006, .066 * k)), two.unit(np.array(up) * [k, 1, 1]), np.array([.42 * k, 0, .90]); f = two.unit(f - up * (f @ up)); side = np.cross(up, f) * k; out = []
    for i, (a, w, d, q, b) in enumerate(rows):
        c = root + SIZE * (up * a * long - f * b); e = .30 if i == notch else 1.; out.append([c + SIZE * (f * d - f * b), c + SIZE * side * w * e, c - SIZE * f * d * q, c - SIZE * side * w][::k] if w else [c])
    m.shell('Ears', out, [{'Head': .5, ('Ear.L' if k > 0 else 'Ear.R'): .5}] + [{'Ear.L' if k > 0 else 'Ear.R': 1}] * (len(rows) - 1), lambda c, n, i: (MANE if n @ f < .1 else HIDE * .62, 1))


ear(1, (.62, .78, -.22), .172, [(0, .038, .022, .30, 0), (.30, .042, .030, .60, .005), (.58, .031, .022, .60, .010), (.80, .018, .012, .50, .016), (1, 0, 0, 0, .024)], 2)
ear(-1, (.80, .60, -.26), .146, [(0, .038, .022, .30, 0), (.38, .042, .030, .60, .006), (.74, .032, .019, .50, .014), (1.04, 0, 0, 0, .012)], -1)


# --- arms to the knees, long hands
for s, k in (('.L', 1), ('.R', -1)):
    a, b, c = (at[q + s] for q in ('UpperArm', 'Forearm', 'Hand')); e = lambda p, x, y, z: p + np.array([k * x, y, z]); t = lambda p, q, f, x=0, z=0: p + (q - p) * f + np.array([k * x, 0, z]); U, F, H = 'UpperArm' + s, 'Forearm' + s, 'Hand' + s
    m.shell('Arms', rod([e(a, -.110, -.010, -.010), e(a, -.015, .020, 0), t(a, b, .22, .012), t(a, b, .55, .004, .004), t(a, b, .88), t(a, b, 1.0, 0, -.006), t(b, c, .22, .006), t(b, c, .58, .002), t(b, c, .92), e(c, 0, -.060, 0)],
        [(.140, .120), (.158, .140), (.128, .108), (.088, .074), (.060, .054), (.080, .070), (.112, .092), (.078, .068), (.048, .046), (.034, .048)], 8),
        [{'Chest': 1}, {'Chest': .4, U: .6}, {U: 1}, {U: 1}, mix(U, F, .25), mix(U, F, .5), {F: 1}, {F: 1}, mix(F, H, .5), {H: 1}], lambda c, n, i: (coat(c, n, i)[0] if i < 2 or n[2] < -.55 and i > 4 else (DARK if n[1] < -.2 or n[2] < 0 else FUR) if i > 4 else mangy(c, n)[0] * 1.12, 1), rough=.005)
    for q, z, long, w in ((t(a, b, .10, .070, -.02), -.10, .17, {'Chest': .2, U: .8}), (t(a, b, .50, .020, -.055), -.45, .14, {U: 1})): tuft(q, (k * .35, -.95, z), long * 1.3, .075, w, back)
    for q, z, long in ((t(b, c, .02, 0, -.060), -.75, .19), (t(b, c, .30, .010, -.080), -.60, .18), (t(b, c, .58, .004, -.058), -.50, .14)): tuft(q, (k * .10, -.85, z), long, .056, {F: 1}, back)
    p = c + R.palm['LR'[k < 0]]; o = lambda out, up, z: p + np.array([k * out, up, z]) * 2.15; dark = lambda c, n, i: (HIDE * (1.25 if n[1] > .2 or n @ [k, 0, 0] > .6 else 1), 1)
    m.shell('Hands', rod([o(-.008, .070, 0), o(-.004, .036, .001), o(.006, .010, .001), o(.008, .002, .001)], [(.034, .024), (.049, .026), (.054, .021), (.048, .016)], 6), {H: 1}, dark, rough=.002)
    for i, (z, long) in enumerate(((.022, .92), (.0075, 1.), (-.0075, .97), (-.022, .84))):
        path = [o(.007, .010, z), o(.016, .012 - .036 * long, z * 1.35), o(.011, .012 - .064 * long, z * 1.65), o(-.007, .012 - .098 * long, z * 1.85)]
        m.shell(('Fingers', 'Fingers2')[i % 2], rod(path, [.0155, .0145, .0125, .0015], 4), {'Fingers' + s: 1}, lambda c, n, i: (CLAW if i == 2 else HIDE * (1.2 if i == 0 else 1), i != 2), rough=.0003)
    m.shell('Thumbs', rod([o(-.012, .034, .014), o(-.014, .016, .033), o(-.018, -.004, .040), o(-.026, -.028, .038)], [.0170, .0160, .0125, .0015], 4), {H: 1}, lambda c, n, i: (CLAW if i == 2 else HIDE * 1.1, i != 2), rough=.001)

    # legs of a wolf: thick thigh, thin shank, hock behind, long bone down to the ball
    a, b, c, g = (at[q + s] for q in LEG); T, S, Fo, To = 'Thigh' + s, 'Shin' + s, 'Foot' + s, 'Toes' + s
    m.shell('Legs', rod([e(a, -.050, .060, -.010), e(a, .008, -.045, -.004), t(a, b, .36, .010, -.006), t(a, b, .70, .004, -.006), t(a, b, .97, 0, -.004), t(b, c, .22, .002, -.012), t(b, c, .55, 0, -.006), t(b, c, .86), t(b, c, 1., 0, -.004), t(c, g, .45), t(c, g, .92)],
        [(.095, .066), (.120, .084), (.108, .074), (.078, .058), (.058, .052), (.074, .054), (.050, .042), (.037, .033), (.046, .036), (.036, .033), (.043, .043)], 7),
        [{'Hips': 1}, {'Hips': .4, T: .6}, {T: 1}, {T: 1}, mix(T, S, .5), {S: 1}, {S: 1}, mix(S, Fo, .3), mix(S, Fo, .6), {Fo: 1}, mix(Fo, To, .5)], lambda c, n, i: (coat(c, n, i)[0] if i < 4 or n[2] < -.4 and i < 8 else (SHANK if wild(c * 1.3) < .7 else MANGE) * (1. if i < 8 else .84) * (.80 if n[1] < -.5 else 1.), 1), rough=.003)
    for q, way, long, w, j in ((t(a, b, .62, .010, -.085), (0, -.8, -.6), .15, .055, {T: 1}), (t(b, c, .35, 0, -.045), (0, -.75, -.65), .13, .042, {S: 1}), (t(c, g, .02, 0, -.020), (0, -.8, -.6), .10, .030, {Fo: 1})): tuft(q, way, long, w, j)
    tip, half, long, high = g[2] + .125, .078, .195, .078
    low = [(g[0] + a * half * .96, 0, tip + b * long) for a, b, _ in paw.PAW]; top = [(g[0] + a * half * .80, high * c, tip + long * (b * .82 - .16)) for a, b, c in paw.PAW]; m.shell('Paws', [np.array(low), np.array(top)], {To: 1}, lambda c, n, i: (SHANK * (1.15 if n[1] > .4 else .85), 1), caps=(0, high * .12))
    for a, b, _ in (paw.PAW[q] for q in (2, 4, 6, 8)):
        q = np.array([g[0] + a * half * .90, high * .24, tip + (b - .09) * long]); m.shell('Claws', rod([q, q + [a * .004, .004, .030], q + [a * .008, -.012, .062]], [.011, .0085, .001], 3), {To: 1}, flat(CLAW))

# --- what is left of trousers and shirt
n = 8; A = np.arange(n) / n * math.tau
cloth = lambda c, n, i: (SEAM if n[1] < -.5 or wild(c) < -1.3 else WORN if n[1] > .3 or wild(c) > .9 else CLOTH, 0)
waist = [[(x * math.sin(t), y - .010 * math.cos(t), (z if math.cos(t) > 0 else z + .036) * math.cos(t) - .002) for t in np.arange(10) / 10 * math.tau] for x, y, z in ((.112, 1.085, .088), (.152, 1.000, .108), (.196, .915, .124))]
sheet(m, 'Trousers', waist, [{'Hips': .7, 'Spine': .3}, {'Hips': 1}, {'Hips': 1}] and [[{'Hips': .7, 'Spine': .3}] * 10, [{'Hips': 1}] * 10, [{'Hips': 1.} if abs(math.sin(t)) < .5 else {'Hips': .55, 'Thigh.' + 'RL'[math.sin(t) > 0]: .45} for t in np.arange(10) / 10 * math.tau]], cloth, (.008, .008, .006), loop=True, rough=.004)
for s, k, hem in (('.L', 1, (.60, .69, .58, .72, .62, .74, .63, .70)), ('.R', -1, (.80, .72, .83, .70, .78, .69, .81, .74))):
    a, b = at['Thigh' + s], at['Shin' + s]; line = lambda y: a + (b - a) * (a[1] - y) / (a[1] - b[1]) * min(1, 1) + np.array([k * .008, 0, -.004]); rows = []
    for y, x, z in ((.965, .098, .132), (.860, .096, .124)): rows.append([line(y) + [x * math.sin(t), .03 * math.cos(t), z * math.cos(t)] for t in A])
    rows.append([line(max(y, .68)) * [1, 0, 1] + [.092 * math.sin(t), y, .116 * math.cos(t)] for t, y in zip(A, hem)])
    sheet(m, 'Trouser legs', rows, [[{'Hips': .4, 'Thigh' + s: .6}] * n, [{'Thigh' + s: 1.}] * n, [{'Thigh' + s: 1.}] * n], cloth, (.007, .006, .003), loop=True, rough=.004)
c, d = at['Forearm.L'], at['UpperArm.L']; mid = lambda f: d + (c - d) * f; rows = [[mid(f) + [q * math.sin(t), 0 if f < .6 else dy, q * 1.12 * math.cos(t)] for t, dy in zip(A, (0, .05, -.03, .04, -.06, .03, -.02, .05))] for f, q in ((.40, .112), (.66, .098))]
sheet(m, 'Sleeve', rows, {'UpperArm.L': 1}, cloth, (.006, .003), loop=True, rough=.003)

m.shell('Tail', rod([(0, 1.050, -.080), (0, 1.020, -.132), (0, .930, -.186), (0, .840, -.232), (0, .760, -.256), (0, .690, -.262)], [.026, .030, .034, .040, .030, .003], 6), [{'Hips': 1}, {'Hips': .3, 'Tail': .7}, {'Tail': 1}, {'Tail': .4, 'Tail2': .6}, {'Tail2': 1}, {'Tail2': 1}], lambda c, n, i: (FUR if n[1] > .2 else DARK, 1), rough=.008, hold=(5,))

# --- how it moves
s = Style(R, low=.17, back=.17, lean=(24, 0, 0), stoop=(80, 0, 0), look=(8, 0, 0), hands=((.20, -.80, .26), (.30, -.84, .02)), elbows=((1, .1, -.8), (1, .1, -.8)), feet=((.10, .13), (.10, -.15)), toe=(6, 14), knees=((.35, 0, 1), (.35, 0, 1)), more=dict(openL=(12,), openR=(16,)), slow=1.25, wind=.62, blow=.10, alert=.9, breath=1.6, leap=.42,
          walk=Gait(stride=1.62, frames=32, duty=(.625, .625), lift=(.16, .16), land=(-8, -8), heel=(26, 26), back=(48, 48), low=.14, bob=.022, sway=.05, twist=9, turn=11, tilt=4, lean=4, chest=4, look=0, nod=2.5, narrow=.6, swing=(.26, .26), rise=.08),
          run=Gait(stride=4.42, frames=14, duty=(3 / 14, 3 / 14), lift=(.34, .34), land=(-6, -6), heel=(36, 36), back=(74, 74), drop=.10, low=.20, bob=-.055, sway=.015, twist=13, turn=16, tilt=3, lean=30, chest=30, look=2, nod=4, narrow=.35, hands=(.22, -.52, .34), swing=(.50, .50), rise=.24, elbows=(1, .2, -.8)),
          cast=dict(openL=(34,), openR=(34,), jaw=(22,), hips=(0, -.12, -.02), chest=(4, 0, 0), handL=(.30, -.22, .72), handR=(.30, -.22, .72)))


W = lambda **q: two.key(s, **q)
LEG = R.leg
HITS = (-.2686 / LEG, 1.1677 / LEG, 1.4258 / LEG), (-.262 / LEG, 1.174 / LEG, 1.5349 / LEG), (.3235 / LEG, 1.1674 / LEG, 1.3688 / LEG)  # palms at the first and second blow and at the leap
SKY = (0., .0785 + .0159 / LEG, .053 + .1011 / LEG)  # brings the muzzle to its place in the howl, in legs
STAND = dict(handL=(.20, -.80, .26), handR=(.30, -.84, .02), openL=(12,), openR=(16,), jaw=(0,))
prop = lambda out, ahead, share=1., up=.075: (out, up, ahead, share)
FLAT = dict(wristL=(-50, 0, 0), wristR=(-50, 0, 0), elbowL=(1, .8, -.6), elbowR=(1, .8, -.6), openL=(20,), openR=(20,))


def on_hands(entry, S, spans, lift, out, wrist=(-50., 30.)):
    """A gait whose hands walk too. spans, lift: of the left and the right hand, as for the feet; None: that hand is left alone."""
    fn, n, loop, more = entry
    def f(style, t, T):
        p = fn(style, t, T); u = t / T
        for k, side in enumerate('LR'):
            if spans[k] is None: continue
            z, y, w, _ = tread(u, S, spans[k], lift[k]); a = 0. if w is None else math.sin(math.pi * w) ** .7
            p.q['spot' + side] = np.array([out[k] + .04 * a, .075 + y, z, 1.]); p.q['wrist' + side] = np.array([wrist[0] + (wrist[1] - wrist[0]) * a, 0, 0])
        return p
    return f, n, loop, more


def prowling():
    """On three: the right hand is a crutch. The weight falls on it with the left foot, the shoulder comes up beside the ear, the trunk rolls over it; then the long pull with the right leg. The left hand hangs and forgets that it is a hand."""
    S = 1.9246
    e = two.tramp(s, S, 38, (((0., .58, .60),), ((.46, 1.06, .52),)), (.20, .17), ((-8, 28, 46), (-4, 36, 56)),
                  dict(hips=[(0., (.90, .10, .02)), (.20, (.84, .13, .06)), (.48, (.95, .08, .00)), (.72, (.90, .10, -.05))], lean=[(.0, (32, -8, 2)), (.25, (38, -4, 5)), (.55, (28, 8, -1)), (.80, (30, 4, -4))],
                       chest=[(0., (78, 10, -4)), (.22, (88, 4, -12)), (.50, (78, -10, 2)), (.75, (74, -4, 7))], head=[(0., (14, 6, 0)), (.26, (24, 2, 6)), (.52, (9, -8, 0)), (.78, (8, 2, -4))],
                       handL=[(0., (.16, -.68, .14)), (.30, (.14, -.62, .38)), (.70, (.22, -.74, .02))], elbowL=[(0., (1, .1, -.8))], elbowR=[(0., (1, .3, -.7))], jaw=[(0., (5,)), (.28, (12,)), (.60, (4,))]), wide=(.75, .75), out=(.05, .07))
    return on_hands(e, S, (None, ((.02, .50, 1.02),)), (0, .22), (0, .46))


def coursing():
    """On four. The hands land one after the other and pull the ground under the breast, the back bends like a bow, both feet come down beside where the hands were and throw all of it ahead."""
    S = 5.683
    e = two.tramp(s, S, 18, (((.52, .70, .66),), ((.58, .76, .70),)), (.36, .36), ((-6, 44, 74), (-6, 48, 78)),
                  dict(hips=[(0., (.98, .06, 0)), (.18, (.90, .10, .02)), (.42, (.76, .20, 0)), (.62, (.70, .16, -.02)), (.84, (.90, .06, 0))], lean=[(0., (86, 0, 0)), (.20, (78, 3, 2)), (.46, (46, 0, 0)), (.66, (56, -3, -2)), (.86, (78, 0, 0))],
                       chest=[(0., (84, 0, 0)), (.20, (96, -4, -4)), (.46, (108, 0, 0)), (.68, (88, 4, 3)), (.86, (74, 0, 0))], head=[(0., (0, 0, 0)), (.22, (4, 0, 0)), (.48, (6, 0, 0)), (.74, (-8, 0, 0))],
                       elbowL=[(0., (1, .3, -.8))], elbowR=[(0., (1, .3, -.8))], jaw=[(0., (14,)), (.5, (24,))], openL=[(0., (24,))], openR=[(0., (24,))]), wide=(.55, .55), out=(.03, .03))
    return on_hands(e, S, (((.98, 1.15, 1.02),), ((.05, .22, 1.04),)), (.24, .28), (.34, .34), wrist=(-50., 46.))


def standing(T=6.4):
    """It breathes with the whole back. The nose finds something at the side and pulls the head after it, low; it listens; a shudder runs down the mane, and one hand opens and closes as if it had been a man's."""
    o = dict(hips=(0, 0, 0), lean=(24, 0, 0), chest=(80, 0, 0), head=(8, 0, 0)); at = lambda t, **q: (t, W(**q))
    return act(s, [at(0, **o, **STAND), at(.9, **o), at(1.5, head=(34, -34, -10), chest=(84, -9, -4), hips=(-.04, -.03, .03)), at(1.72, head=(26, -40, -12)), at(1.94, head=(35, -42, -12)), at(2.16, head=(26, -44, -12)), at(2.9, head=(2, -50, 4), chest=(74, -10, -4), jaw=(3,)), at(3.5, head=(2, -50, 5), hips=(-.04, -.03, .03), jaw=(3,)),
                   at(3.68, head=(10, 24, 0), chest=(78, 6, 3), hips=(.04, -.01, .0), jaw=(12,)), at(4.4, head=(12, 28, 0), chest=(78, 6, 3), openR=(16,), handR=(.30, -.84, .02), jaw=(14,)), at(4.75, openR=(-10,), handR=(.22, -.70, .14)), at(5.1, openR=(46,), head=(20, 10, 0), hips=(.03, -.01, 0), jaw=(4,)), at(5.7, **o, **STAND), at(T, **o, **STAND)],
               loop=True, waves=[('chest', (3.4, 0, 0), 4, 0), ('hips', (0, .012, 0), 4, .1), ('handL', (.02, .02, .01), 4, .2), ('handR', (.02, .02, .01), 4, .25)], shake=[('chest', (0, 0, 4), 9, 3.62, 4.1), ('head', (0, 0, 5), 9, 3.66, 4.2)])


def eating(T=5.0):
    """On all fours over it, both hands hold it down; the jaws close, the neck pulls to the side until something gives, and it swallows with the muzzle up."""
    q = FLAT | W(h=.70, z=-.10, lean=(56, 0, 0), chest=(124, 0, 0), head=(84, 0, 0), spotL=prop(.30, .92), spotR=prop(.34, .84), jaw=(26,), toeL=(20, 0), toeR=(28, 0)); up = lambda **k: W(h=.72, z=-.18, lean=(52, 0, 0), **k)
    return act(s, [(0, q), (.22, W(head=(80, 4, 4), jaw=(4,))), (.60, W(chest=(116, 14, 10), head=(48, 26, 26), h=.73, z=-.20)), (.95, W(chest=(116, -14, -10), head=(50, -28, -28), h=.73, z=-.22)), (1.30, W(chest=(114, 14, 10), head=(46, 28, 30), h=.74, z=-.28)), (1.42, up(chest=(98, 6, 4), head=(-4, 16, 8), jaw=(10,))), (1.75, up(chest=(98, 6, 4), head=(-16, 14, 6), jaw=(20,))), (1.95, up(head=(-10, 12, 5), jaw=(3,))), (2.15, up(head=(-18, 12, 5), jaw=(18,))), (2.4, up(chest=(100, 4, 2), head=(6, 6, 2), jaw=(4,))),
                   (2.9, W(chest=(102, -6, -2), head=(8, -34, 0), h=.73)), (3.7, W(chest=(102, -6, -2), head=(8, -36, 0), h=.73, jaw=(6,))), (4.1, W(chest=(116, 0, 0), head=(50, -6, 0), h=.72, jaw=(12,))), (T, q)], loop=True, shake=[('jaw', (5,), 5, 2.3, 3.5), ('head', (2.5, 0, 2.), 6, .5, 1.35)])


def leaping():
    """Down on the hands, thrown up from there with the back open, and down on the hands again."""
    return two.aloft(act(s, [(.17, FLAT | W(h=.66, z=-.06, lean=(52, 0, 0), chest=(108, 0, 0), head=(26, 0, 0), spotL=prop(.36, .72), spotR=prop(.38, .66), toeL=(16, 0), toeR=(20, 0))), (.32, W(h=1.16, z=.12, lean=(40, 0, 0), chest=(62, 0, 0), head=(8, 0, 0), handL=(.30, -.30, .72), handR=(.30, -.34, .66), spotL=(.36, .9, 1.1, 0), spotR=(.38, .9, 1.1, 0), wristL=(0, 0, 0), wristR=(0, 0, 0), toeL=(44, 0), toeR=(44, 0))), (.48, W(h=1.52, z=.12, lean=(54, 0, 0), chest=(84, 0, 0), head=(16, 0, 0), handL=(.30, -.20, .80), handR=(.30, -.26, .76), jaw=(16,), toeL=(52, 0), toeR=(56, 0))),
                             (.66, W(h=.98, z=.04, lean=(60, 0, 0), chest=(100, 0, 0), head=(14, 0, 0), handL=(.24, -.66, .58), handR=(.24, -.68, .54), toeL=(8, 0), toeR=(8, 0))), (.78, FLAT | W(h=.68, z=0, lean=(58, 0, 0), chest=(108, 0, 0), head=(28, 0, 0), spotL=prop(.38, .82), spotR=prop(.40, .74), jaw=(6,), toeL=(0, 0), toeR=(0, 0))), (.98, W(h=.90, z=0, lean=(36, 0, 0), chest=(92, 0, 0), spotL=(.38, .34, .66, 0), spotR=(.40, .34, .60, 0), wristL=(-10, 0, 0), wristR=(-10, 0, 0))), (1.2, {})],
                         [('L', .33, .64, .0, .0, .44), ('R', .35, .67, 0, 0, .40)]), s)


def striking(a=22 / 30, b=34 / 30):
    """It comes up out of its crouch over the foe, one paw behind the ear, and hangs there; the first blow turns it round, and it uses the turn for the other hand."""
    (x, y, z), (x2, y2, z2), _ = HITS
    return act(s, [(.26, W(h=.86, z=-.10, lean=(26, 8, 0), chest=(94, 18, 6), head=(26, -8, 0), handR=(.34, -.76, -.10), handL=(.12, -.60, .40), jaw=(6,))), (.52, W(h=1.10, z=-.14, lean=(4, -16, 0), chest=(30, -44, -8), head=(16, -6, -8), handR=(.60, .34, -.36), elbowR=(1, .1, -.8), wristR=(-30, 0, 0), openR=(44,), handL=(.18, -.36, .62), openL=(36,), jaw=(18,))), (a - .10, W(h=1.12, z=-.16, chest=(27, -52, -10), head=(14, -4, -10), handR=(.60, .46, -.42), jaw=(24,), spotR=(.5, y + .5, .2, 0))),
                   (a, W(h=.94, z=.34, lean=(32, 14, 0), chest=(62, 34, 6), head=(18, 4, 4), handR=(-.10, .02, .98), elbowR=(1, .1, -.2), spotR=(x, y, z, 1), wristR=(10, 0, 0), handL=(.50, -.30, -.30), elbowL=(1, .1, -.8), toeR=(30, 0), jaw=(34,))), (a + .10, W(h=.86, z=.40, lean=(36, 26, 0), chest=(76, 58, 10), head=(24, 8, 6), handR=(-.60, -.50, .50), spotR=(x - .5, y - .8, z - .5, .5), handL=(.60, .24, -.42), wristL=(-30, 0, 0), openL=(44,), toeR=(36, 0))),
                   (b - .12, W(h=.96, z=.36, lean=(24, 26, 0), chest=(48, 62, 12), head=(18, 6, 10), handR=(-.30, -.60, .30), spotR=(x - .4, y - .9, z - .7, 0), handL=(.60, .44, -.40), spotL=(.5, y2 + .4, .3, 0), jaw=(26,), toeR=(14, 0))),
                   (b, W(h=.90, z=.46, lean=(38, -14, 0), chest=(66, -34, -6), head=(18, -4, -4), handL=(-.10, .02, .98), elbowL=(1, .1, -.2), spotL=(x2, y2, z2, 1), wristL=(10, 0, 0), handR=(.54, -.46, -.28), elbowR=(1, .1, -.8), jaw=(36,), toeL=(20, 0), toeR=(0, 0))), (b + .11, W(h=.82, z=.48, lean=(42, -26, 0), chest=(82, -58, -10), head=(26, -10, -6), handL=(-.60, -.56, .46), spotL=(x2 - .5, y2 - .9, z2 - .6, .4), toeL=(26, 0))),
                   (b + .34, W(h=.86, z=.30, lean=(34, -12, 0), chest=(92, -24, -4), head=(34, -4, 0), handL=(-.10, -.80, .40), spotL=(x2 - .3, y2 - 1.1, z2 - .9, 0), wristL=(0, 0, 0), wristR=(0, 0, 0), jaw=(10,), toeL=(6, 0))), (b + .62, W(h=.98, z=.06, lean=(26, 0, 0), chest=(86, 0, 0), head=(28, 0, 0), jaw=(4,))), (2.033, {})],
               [('L', a - .16, a - .01, .02, .50, .10), ('R', b - .20, b - .02, .02, .62, .10), ('L', b + .30, b + .54, 0, 0, .06), ('R', b + .50, b + .80, 0, 0, .07)], hits=[a, b], by='Cast.R')


def pouncing(leaves=.767, h=1.10, T=2.0):
    """Down on all fours and still: the back a flat line behind the face, only the haunches tread once. Then it is long, both hands ahead, and comes down with them on its foe. The first foot lands with the blow, for the game takes the speed of the leap from the landing."""
    x, y, z = HITS[2]; low = FLAT | W(h=.68, z=-.22, lean=(62, 0, 0), chest=(108, 0, 0), head=(14, 0, 0), spotL=prop(.46, .74), spotR=prop(.46, .74), toeL=(16, 0), toeR=(20, 0), jaw=(4,))
    return two.aloft(act(s, [(.24, low), (.38, W(chest=(109, 0, 0), head=(10, 0, 0), jaw=(16,), hips=(.03, s.down(.67), -.26))), (.52, W(hips=(-.03, s.down(.67), -.27), head=(9, 0, 0))), (.64, W(h=.63, z=-.30, chest=(110, 0, 0), head=(8, 0, 0), jaw=(20,), spotL=prop(.46, .74), spotR=prop(.46, .74))), (leaves, W(h=.98, z=.22, lean=(62, 0, 0), chest=(74, 0, 0), head=(2, 0, 0), handL=(.24, .10, .86), handR=(.24, .06, .84), spotL=(.46, 1.0, 1.4, 0), spotR=(.46, 1.0, 1.4, 0), wristL=(0, 0, 0), wristR=(0, 0, 0), openL=(44,), openR=(44,), toeL=(46, 0), toeR=(46, 0), jaw=(30,))),
                             (.94, W(h=1.42, z=.24, lean=(62, 0, 0), chest=(66, 0, 0), head=(6, 0, 0), handL=(.34, .38, .74), handR=(.36, .46, .66), spotR=(.46, y + .4, z - .3, 0), toeL=(56, 0), toeR=(60, 0), jaw=(38,))), (h, W(h=1.00, z=.26, lean=(40, 0, 0), chest=(74, 0, 0), head=(18, 0, 0), handL=(.22, -.06, .92), handR=(.22, -.06, .92), spotR=(x, y, z, 1), toeL=(4, 0), toeR=(6, 0))),
                             (h + .14, FLAT | W(h=.64, z=.12, lean=(56, 0, 0), chest=(112, 0, 0), head=(40, 0, 0), handL=(.20, -.80, .60), spotL=prop(.40, 1.06), spotR=prop(.42, 1.06), toeL=(0, 0), toeR=(0, 0), jaw=(14,))), (h + .34, W(h=.62, z=.10, chest=(114, 4, 0), head=(44, 14, 10), spotL=prop(.40, 1.06), spotR=prop(.42, 1.06), jaw=(6,))), (h + .58, W(h=.86, z=.06, lean=(38, 0, 0), chest=(94, 0, 0), head=(20, 0, 0), spotL=(.40, .40, .80, 0), spotR=(.42, .40, .80, 0), wristL=(-10, 0, 0), wristR=(-10, 0, 0))), (T, {})],
                         [('L', .42, .50, 0, 0, .04), ('R', .52, .60, 0, 0, .04), ('L', leaves, h + .002, .02, .10, .62), ('R', leaves + .02, h + .03, .02, -.06, .66), ('L', h + .50, h + .68, 0, 0, .05), ('R', h + .62, h + .82, 0, 0, .05)], hits=[h], by='Cast.R'), s)


def howling(w=.70, b=.16):
    """Goes down on one hand and fills its breast; then the spine opens joint by joint, last the throat. The call swells twice, and at the end the breath is gone and it hangs in its own shoulders."""
    h = round((w + b) * 30) / 30; e = h + 1.35; o = np.array(SKY); y = 1.186 - .17 + .10
    call = W(hips=tuple(o + (0, .10, .10)), lean=(-6, 0, 0), chest=(-10, 0, 0), head=(-58, 0, 0), jaw=(26,), handL=(.62, -.70, -.16), handR=(.66, -.68, -.20), elbowL=(1, .2, -.8), elbowR=(1, .2, -.8), openL=(44,), openR=(44,), wristL=(-14, 0, 0), wristR=(-14, 0, 0))
    return act(s, [(.34, W(h=.80, z=-.04, lean=(34, 0, 0), chest=(104, 8, -8), head=(56, 0, 8), handL=(.00, -.42, .44), spotR=prop(.44, .72), wristR=(-50, 0, 0), jaw=(3,))), (h - b, W(h=.80, z=-.06, lean=(36, 0, 0), chest=(108, 8, -8), head=(60, 0, 8), handL=(-.02, -.40, .44), spotR=prop(.44, .72))), (h - b * .4, W(h=1.02, z=.0, lean=(8, 0, 0), chest=(40, 0, 0), head=(40, 0, 0), spotR=(.6, .7, .3, 0))), (h, call), (h + .50, call | dict(jaw=(16,), chest=call['chest'] + np.array([5, 4, 3]))), (h + .72, call | dict(jaw=(32,), chest=call['chest'] + np.array([-6, -3, -3]), head=call['head'] + np.array([-6, -4, -5]))), (e, call | dict(jaw=(12,))),
                   (e + .30, W(h=.88, z=0, lean=(30, 0, 0), chest=(92, 0, 0), head=(56, 0, 6), jaw=(10,), handL=(.18, -.70, .28), handR=(.24, -.72, .14), openL=(6,), openR=(6,), wristL=(0, 0, 0), wristR=(0, 0, 0))), (e + .85, {})],
               hits=[h], by='Mouth', shake=[('jaw', (2.5,), 6, h, e), ('head', (1.4, 0, 1.4), 6, h, e), ('chest', (1.2, 0, 0), 6, h, e)])


def change():
    """From someone who stands with hanging arms. It takes him in the belly, then in the back: he goes down on his hands, the shoulders come out one after the other, he throws himself up against it, and what sinks into the crouch is no longer he. Begins outside of Standing: the game puts it in place of a human."""
    near, far = dict(footL=(-.07, 0, -.11), footR=(-.07, 0, .13)), dict(footL=(0, 0, 0), footR=(0, 0, 0)); man = near | W(h=1.166, z=.17, lean=(-1, 0, 0), chest=(1, 0, 0), head=(14, 0, 0), handL=(.10, -.96, .04), handR=(.10, -.96, .04), elbowL=(.4, 0, -1), elbowR=(.4, 0, -1), openL=(-6,), openR=(-6,), jaw=(0,)); clutch = dict(elbowL=(1, 0, .2), elbowR=(1, 0, .2), openL=(-10,), openR=(-10,))
    return act(s, [(0, man), (.12, man), (.34, clutch | near | W(h=.98, z=.05, lean=(18, 8, 0), chest=(62, 14, 0), head=(60, 14, 8), handL=(-.14, -.42, .34), handR=(-.14, -.46, .32))), (.52, clutch | near | W(h=1.04, z=.10, lean=(2, -4, 0), chest=(20, -10, 0), head=(-12, -18, -10), jaw=(26,), handL=(-.10, -.44, .34), handR=(-.12, -.46, .32))),
                   (.80, FLAT | near | W(h=.66, z=-.12, lean=(48, 0, 0), chest=(112, 0, 0), head=(78, 0, 0), spotL=prop(.30, .62), spotR=prop(.32, .58), jaw=(6,))), (.96, W(chest=(108, 14, 16), head=(72, 16, 14), h=.68, z=-.12)), (1.12, W(chest=(110, -14, -16), head=(66, -16, -14), h=.68, z=-.12, jaw=(20,))), (1.24, far | W(h=.70, z=-.10, chest=(112, 0, 0), head=(60, 0, 0), spotL=prop(.42, .66), spotR=prop(.44, .62))),
                   (1.46, W(h=1.14, z=.10, lean=(-4, 0, 0), chest=(0, 0, 0), head=(-34, 0, 0), jaw=(36,), handL=(.62, -.66, -.10), handR=(.64, -.66, -.14), spotL=(.6, .8, .3, 0), spotR=(.6, .8, .3, 0), openL=(46,), openR=(46,), wristL=(-14, 0, 0), wristR=(-14, 0, 0))), (1.72, W(h=1.12, z=.08, chest=(6, 0, 0), head=(-28, 0, 0), jaw=(28,))), (1.94, W(h=.96, z=0, lean=(28, 0, 0), chest=(88, 0, 0), head=(36, 0, 0), jaw=(8,), wristL=(0, 0, 0), wristR=(0, 0, 0))), (2.2, {})],
               [('L', .98, 1.10, 0, 0, .05), ('R', 1.12, 1.24, 0, 0, .05)], shake=[('chest', (2., 0, 2.4), 9, .20, 1.25), ('head', (3., 0, 3.), 9, .20, 1.25)])


def casting(T=2.4):
    q = W(h=.90, z=.02, lean=(24, 0, 0), chest=(72, 0, 0), head=(20, 0, 0), handL=(.34, -.30, .62), handR=(.34, -.30, .62), openL=(40,), openR=(40,), jaw=(20,))
    return act(s, [(0, q), (1.0, W(h=.84, z=-.02, chest=(90, 6, 3), head=(36, 4, 4), handL=(.22, -.52, .52), handR=(.20, -.50, .54), openL=(4,), openR=(4,), jaw=(6,))), (1.3, W(h=.96, z=.06, chest=(56, -6, -3), head=(4, -4, -4), handL=(.44, -.18, .62), handR=(.46, -.14, .60), openL=(46,), openR=(46,), jaw=(34,))), (T, q)], loop=True)


def hurt():
    """The blow only turns it; the head has already come back with open jaws before the body has."""
    return act(s, [(.08, W(h=.90, z=-.20, lean=(12, -12, 0), chest=(66, -34, -16), head=(30, -40, -20), handL=(.20, -.40, .56), handR=(.56, -.60, .10), openL=(44,), openR=(44,), jaw=(14,))), (.20, W(h=.84, z=-.18, lean=(24, -8, 0), chest=(84, -22, -10), head=(14, 6, 8), jaw=(40,))), (.36, W(h=.88, z=-.06, chest=(90, -6, -2), head=(16, 8, 6), jaw=(30,))), (.633, {})], [('R', .02, .14, .05, -.18, .06), ('R', .34, .54, 0, 0, .06)])


LAIN = lying(s) | dict(chest=(94 - s.base['chest'][0], 8, 6), head=(50 - s.base['head'][0], 60, 60), handL=(.46, -.01, .60), handR=(.50, -.01, -.40), footL=(.10, .135, -.74), footR=(.06, .135, -.62), spotL=(0, 0, 0, 0), spotR=(0, 0, 0, 0), wristL=(0, 0, 0), wristR=(0, 0, 0))


def falling():
    """The hind legs go first. It still stands on its hands and wants to go on, one arm gives way, the shoulder hits the ground, and the head comes last and heavy."""
    f = lambda t: smooth((t - .60) / .30)
    return act(s, [(.12, W(h=.98, z=-.12, lean=(12, 0, 4), chest=(56, 6, 6), head=(-16, 10, 10), jaw=(34,), handL=(.40, -.50, .40), handR=(.44, -.60, .30), openL=(44,), openR=(44,))), (.36, FLAT | W(h=.60, z=-.10, lean=(44, 0, 6), chest=(100, 4, 4), head=(40, 6, 0), jaw=(16,), spotL=prop(.40, .84), spotR=prop(.42, .74), toeL=(50, 0), toeR=(54, 0))), (.62, W(h=.46, z=-.04, lean=(58, 0, 8), chest=(94, -4, 2), head=(12, -8, -6), jaw=(26,), spotL=prop(.42, .84), spotR=prop(.42, .74), toeL=(70, 0), toeR=(74, 0), footL=(.04, 0, -.20), footR=(.04, 0, -.16))),
                   (.90, dict(LAIN, hips=(.04, s.down(.24), .16), chest=(96 - s.base['chest'][0], 14, 22), head=(-10, 34, 30), jaw=(20,), footL=(.08, 0, -.60), footR=(.06, 0, -.50))), (1.08, dict(LAIN, head=(54 - s.base['head'][0], 62, 62))), (1.18, dict(LAIN, head=(42 - s.base['head'][0], 60, 58))), (1.533, LAIN)], floor=f)


def rising():
    """The haunches come first, the face still lies on the ground; it is pushed along a little, then it gets its hands under itself, shakes the head and is on its feet."""
    return act(s, [(0, LAIN), (.16, LAIN), (.36, FLAT | W(h=.42, z=.04, lean=(86, 0, 0), chest=(98, 6, 8), head=(36, 40, 40), spotL=prop(.48, .78, up=.085), spotR=prop(.50, .56, up=.085))), (.60, FLAT | W(h=.70, z=-.06, lean=(74, 0, 0), chest=(108, 0, 0), head=(62, 16, 14), spotL=prop(.46, .70), spotR=prop(.46, .60), footL=(.04, 0, -.10), footR=(.02, 0, -.06), toeL=(40, 0), toeR=(44, 0), kneeL=s.base['kneeL'], kneeR=s.base['kneeR'], jaw=(4,))), (.90, W(h=.74, z=-.06, lean=(62, 0, 0), chest=(104, 0, 0), head=(58, 0, 0), spotL=prop(.46, .70), spotR=prop(.46, .60), footL=(0, 0, 0), footR=(0, 0, 0), toeL=(16, 0), toeR=(18, 0))), (1.30, W(h=.74, z=-.04, lean=(56, 0, 0), chest=(102, 0, 0), head=(34, 0, 0), jaw=(10,), spotL=prop(.46, .70), spotR=prop(.46, .60))),
                   (1.62, W(h=.98, z=.02, lean=(24, 0, 0), chest=(74, 0, 0), head=(8, 0, 0), jaw=(24,), spotL=(.44, .5, .6, 0), spotR=(.44, .5, .5, 0), wristL=(0, 0, 0), wristR=(0, 0, 0), toeL=(0, 0), toeR=(0, 0))), (2.0, {})], [('L', .34, .60, .04, -.10, .08), ('R', .46, .74, .02, -.06, .08), ('L', .74, .90, 0, 0, .05), ('R', .90, 1.06, 0, 0, .05)], shake=[('head', (0, 9, 14), 5, .92, 1.42), ('chest', (0, 3, 6), 5, .96, 1.42)], floor=lambda t: 1 - smooth((t - .16) / .30))


table = two.clips(s, striking()) | {'Standing': standing(), 'Eating': eating(), 'Walking': prowling(), 'Running': coursing(), 'Leaping': leaping(), 'Casting': casting(), 'Hurt': hurt(), 'Falling': falling(), 'Rising': rising(), 'Pounce': pouncing(), 'Howl': howling(), 'Change': change()}
EARS = {'Striking': 40, 'Pounce': 4, 'Casting': 40, 'Hurt': 50, 'Running': 6, 'Falling': 30, 'Rising': 30, 'Howl': 46, 'Change': 40, 'Leaping': 26}


def rest(p, name, t, T):
    """Ears, tail, and long claws that stay above the ground."""
    loop = table[name][2]; f = 1. if loop else smooth(t / .16) * (1. if name == 'Falling' else smooth((T - t) / .3)); f = smooth((T - t) / .3) if name == 'Rising' else f; e = EARS.get(name, 0) * f
    a, b = (bump(t / T, .12, .30), bump(t / T, .50, .78)) if name == 'Standing' else (0, 0); p.turns['Ear.L'] = (-e, 0, -.4 * e + 16 * a); p.turns['Ear.R'] = (-e, 0, .4 * e - 16 * b)
    w = math.tau * t / T; p.turns['Tail'] = (0, (5 if loop else 0) * math.sin(w), 0)


hangs = [Hang('Tail', at['Tail2'], stiff=110, weight=.4, drag=9, wind=.5, most=75), Hang('Tail2', at['Tail2'] + [0, -.30, -.07], stiff=70, weight=.4, drag=7, wind=.5, most=60)]
L, Rr = (at['Hand' + q] + R.palm[q[1]] for q in ('.L', '.R'))
two.build(HERE, 'werewolf', m, s, table, {'Cast.L': ('Hand.L', L), 'Cast.R': ('Hand.R', Rr), 'Mouth': ('Head', on(.272, -.100, 0.)), 'Back': ('Chest', (0, 1.48, -.25)), 'HeadTop': ('Head', (0, 2.16, .06))},
          dict(height=2.0, shoulder=1.55, radius=.42, mass=130), held=('Tail', 'Claws'), hangs=hangs, also=rest)
