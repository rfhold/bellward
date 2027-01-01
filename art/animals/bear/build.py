"""Bear: a hill that guards its ground. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Mass first: the hump over the shoulders is the highest place, the back falls from there to a lower rump, a thick neck carries a broad flat skull low in front of it, and pillars with wide paws bear it all."""
import os
import pathlib
import sys
from math import cos, pi, radians, sin, tanh, tau

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import finish
import four
import paw
import prowl
import ursine
from motion import K, bump, smooth
from rig import Rig
from shape import Model, color, mix, oval, ring
from upright import rod

NIGHT, DARK, COAT, BACK = color(38, 28, 27), color(52, 36, 31), color(72, 48, 37), color(84, 57, 42)
TIP, GRIZZLE = color(138, 104, 73), color(178, 142, 100)     # the pale ends of the hair, on hump and shoulders only
FACE, SNOUT, NOSE, EYE, GLINT = color(84, 57, 43), color(126, 92, 66), color(26, 21, 23), color(20, 15, 15), color(196, 150, 96)
MOUTH, TEETH, CLAW, INNER = color(140, 54, 50), color(244, 230, 200), color(176, 156, 126), color(92, 64, 54)

Q = 1.34; O, TILT = np.array([.715, .905]), radians(22)       # size of the head; poll (z, y) and how much the head points down


def frame(o, q, tilt):
    def at(s, h, x=None):
        """Point of the head, s along it from the poll, h above it: (z, y) or (x, y, z)."""
        z, y = o + q * (s * np.array([cos(tilt), -sin(tilt)]) + h * np.array([sin(tilt), cos(tilt)]))
        return (z, y) if x is None else (x * q, y, z)
    return at


on = frame(O, Q, TILT); mark = frame(np.array([.715, .925]), 1., radians(20))    # mark: the places that the rules read stay where they were
J = {'Hips': (None, (0, .790, -.520)), 'Spine': ('Hips', (0, .830, -.230)), 'Chest': ('Spine', (0, .850, .090)), 'Neck': ('Chest', (0, .870, .440)), 'Neck2': ('Neck', (0, .850, .600)),
     'Head': ('Neck2', on(.010, -.080, 0.)), 'Jaw': ('Head', on(.115, -.155, 0.)), 'Tail': ('Hips', (0, .840, -.830)), 'Mane': ('Chest', (0, 1.08, .280)), 'Paunch': ('Spine', (0, .680, -.120))}
for s, k in (('.L', 1), ('.R', -1)):
    J |= {'Ear' + s: ('Head', on(.045, .026, k * .136)),
          'Shoulder' + s: ('Chest', (k * .130, .960, .300)), 'Upper' + s: ('Shoulder' + s, (k * .205, .720, .455)), 'Fore' + s: ('Upper' + s, (k * .228, .510, .295)), 'Cannon' + s: ('Fore' + s, (k * .205, .160, .365)), 'ForeFoot' + s: ('Cannon' + s, (k * .196, .062, .385)),
          'Thigh' + s: ('Hips', (k * .130, .780, -.530)), 'Shin' + s: ('Thigh' + s, (k * .218, .460, -.370)), 'Foot' + s: ('Shin' + s, (k * .196, .100, -.640))}
FRONT, HIND = (.192, .490), (.196, -.400)
MASS = 'MASS' in os.environ                                   # only the body without its fur, to judge the outline

Model.tones = (.95, .98, 1., 1.03)                           # broad calm planes
m = Model(41); r = m.rng
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)
SPINE = [(-.60, {'Hips': 1}), (-.12, {'Spine': 1}), (.22, {'Chest': 1}), (.50, {'Neck': 1}), (.64, {'Neck2': 1}), (.80, {'Head': 1})]


def blend(a, b, t): return {k: x for k in sorted({*a, *b}) if (x := a.get(k, 0) * (1 - t) + b.get(k, 0) * t) > 1e-6}


def spine(z):
    for (a, p), (b, q) in zip(SPINE, SPINE[1:]):
        if z < b: return blend(p, q, max(0, (z - a) / (b - a)))
    return SPINE[-1][1]


# --- trunk
HILL = ((0, 0), (.03, .20), (.15, .48), (.34, .80), (.58, 1), (.80, .88), (.94, .48), (1, 0))      # a ridge over heavy sides
HAUNCH = ((0, 0), (.03, .36), (.14, .72), (.34, .96), (.56, 1), (.80, .80), (.94, .42), (1, 0))
trunk = [((-.865, .780), (-.850, .640), .110, HAUNCH), ((-.805, .885), (-.800, .530), .230, HAUNCH), ((-.690, .965), (-.700, .470), .318, HAUNCH), ((-.540, .990), (-.550, .455), .342, HAUNCH), ((-.360, .980), (-.370, .445), .318, HAUNCH), ((-.180, 1.005), (-.170, .428), .312, HAUNCH),
         ((-.020, 1.075), (.010, .412), .330, HILL), ((.110, 1.155), (.160, .405), .358, HILL), ((.235, 1.205), (.310, .412), .368, HILL), ((.360, 1.208), (.440, .445), .350, HILL), ((.490, 1.160), (.560, .505), .306, HILL), ((.600, 1.095), (.665, .575), .262, HAUNCH), ((.690, 1.040), (.750, .640), .226, HAUNCH), ((.760, 1.000), (.800, .690), .196, HAUNCH)]


def sagging(z, q, share):
    """Weights of the corners of a ring; its lower half hangs on the joint Paunch."""
    base = spine(z); out = []
    for c in q:
        g = share * smooth((.74 - c[1]) / .22); out.append({**{b: x * (1 - g) for b, x in base.items()}, 'Paunch': g} if g > .01 else base)
    return out


def coat(c, n, i):
    if n[1] < -.45: return NIGHT, 1
    if c[1] > 1.10 and -.05 < c[2] < .55: return TIP * .88, 1            # the grizzled saddle of the hump
    return (BACK if n[1] > .62 else COAT if c[1] > .70 else DARK), 1


rings = [ring(*q) for q in trunk]; soft = lambda z: .75 * bump(z, -.52, .24)
m.shell('Body', rings, [sagging(q[0][0], c, soft(q[0][0])) for q, c in zip(trunk, rings)], coat, rough=.004, caps=(.012, 0))

# --- head: a broad flat skull, a short strong muzzle, small round ears far apart
SKULL = ((0, 0), (.02, .56), (.20, .94), (.52, 1), (.84, .78), (1, .42), (1, 0))
MUZZLE = ((0, 0), (.0, .60), (.18, .90), (.56, 1), (.88, .96), (1, .78), (1, 0))
skull = [((-.035, -.030), (-.015, -.200), .126, SKULL), ((.030, .044), (.045, -.236), .172, SKULL), ((.100, .064), (.115, -.244), .184, SKULL), ((.160, .046), (.172, -.226), .160, SKULL), ((.196, -.026), (.210, -.206), .116, MUZZLE), ((.238, -.050), (.244, -.194), .099, MUZZLE),
         ((.288, -.054), (.288, -.184), .092, MUZZLE), ((.326, -.060), (.320, -.174), .082, MUZZLE), ((.348, -.080), (.338, -.158), .058, MUZZLE)]


def face(c, n, i):
    under, up = n @ [0, -cos(TILT), -sin(TILT)], n @ [0, cos(TILT), sin(TILT)]
    if under > .85: return MOUTH, 0
    if i >= 4: return (SNOUT * (1. if i > 4 else .88) if up < .5 else SNOUT * .82), 1
    return (COAT if up > .4 else FACE), 1


m.shell('Head', [ring(on(*a), on(*b), w * Q, out) for a, b, w, out in skull], {'Head': 1}, face, rough=.002, caps=(0, .004))
m.shell('Nose', [[on(q, h, x) for h, x in ((-.046, 0), (-.052, .040), (-.086, .032), (-.104, 0), (-.086, -.032), (-.052, -.040))] for q in (.322, .364)], {'Head': 1}, flat(NOSE), caps=(0, .005))
JAW = ((0, 0), (0, .92), (.55, 1), (1, .55), (1, 0))
m.shell('Jaw', [ring(on(*a), on(*b), w * Q, JAW) for a, b, w in (((.110, -.180), (.117, -.276), .126), ((.180, -.176), (.185, -.264), .110), ((.236, -.172), (.240, -.244), .092), ((.284, -.168), (.284, -.226), .080), ((.318, -.164), (.310, -.202), .056))], {'Jaw': 1},
        lambda c, n, i: ((MOUTH, 0) if n @ [0, cos(TILT), sin(TILT)] > .8 else (SNOUT * (.80 if i > 1 else .66), 1)), rough=.001)
m.shell('Tongue', [np.array([on(s, h, x) for x, h in ((-w, -.168), (0, -.160), (w, -.168), (0, -.178))]) for s, w in ((.140, .042), (.236, .046), (.302, .032))], {'Jaw': 1}, flat(color(190, 84, 78)))
for bone, sign, row in (('Head', -1, ((.310, .054, .066, .016), (.274, .066, .030, .013), (.244, .072, .028, .013))), ('Jaw', 1, ((.298, .044, .056, .014), (.262, .058, .025, .012)))):
    for s, x, long, d in row:
        h = -.146 if sign < 0 else -.172; m.shell('Teeth' if sign < 0 else 'Teeth2', [np.array([on(s + d * cos(a), h, x + d * .8 * sin(a)) for a in (0, 2.1, 4.2)]), np.array([on(s - .007, h + sign * long, x * .96)])], {bone: 1}, flat(TEETH), mirror=True)
ear = [(0, .052, .032, .30, 0), (.042, .064, .042, .60, .002), (.082, .050, .032, .60, 0), (.102, .024, .016, .50, -.004)]  # along, half width, depth, fold, bent back
root, up = np.array(on(.045, .012, .136)), np.array([.56, .82, -.10]); up /= np.linalg.norm(up); f = np.array([.24, .20, .95]); f -= up * (f @ up); f /= np.linalg.norm(f); e = np.cross(up, f)
rows = [[root + up * a + f * (b - d), root + up * a + f * b + e * w, root + up * a + f * (b - d * q), root + up * a + f * b - e * w] for a, w, d, q, b in ear]
m.shell('Ears', rows, [{'Head': .5, 'Ear.L': .5}] + [{'Ear.L': 1}] * 3, lambda c, n, i: ((DARK if n @ f < .1 else INNER * (.80, 1., .9)[i]), 1), mirror=True, caps=(0, .005))
m.shell('Tail', [oval(0, y, z, a, b, 6, turn=180) for y, z, a, b in ((.850, -.800, .048, .036), (.810, -.850, .050, .038), (.760, -.868, .034, .028))] + [np.array([[0, .715, -.866]])], [mix('Hips', 'Tail', .5)] + [{'Tail': 1}] * 3, flat(DARK, 1), rough=.004)


for k in (1, -1): m.shell('Eyes', [np.array([on(.1905 + .020 * cos(a) * q, .000 + .017 * sin(a) * q, k * (.094 + d)) for a in (0, 1.05, 2.1, 3.14, 4.2, 5.25)[::k]]) for q, d in ((1.2, -.016), (1., .006))], {'Head': 1}, flat(EYE), caps=(0, .004))
for k in (1, -1):                                            # the brow lies over the eyes like a ledge
    m.shell('Brows', [np.array([on(.222, .000, k * .050), on(.210, .034, k * .046), on(.214, .010, k * .074)]), np.array([on(.186, .020, k * .094), on(.170, .054, k * .086), on(.176, .022, k * .122)]), np.array([on(.110, .046, k * .150)])], {'Head': 1}, flat(COAT * .92, 1))


# --- fur in few large clumps, where the outline turns. Between them the planes stay calm
def lock(part, at, way, width, long, weights, paint, sag=.55, thick=.34):
    """One broad clump: it swells behind its root, lies back and hangs down to a ragged tip."""
    a = np.array(at, float); d = np.array(way, float); d /= np.linalg.norm(d); side = np.cross(d, (0, 1, 0)); side /= np.linalg.norm(side); out = []
    for u, w in ((0, .80), (.36, 1.10), (.70, .72)):
        c = a + d * long * u - np.array([0, long * sag * u * u * .5, 0]); n = np.cross(side, d); t = width * thick * (1.2 if u == 0 else 1.)
        out.append(np.array([c + side * width * w - n * t * .5, c + n * t, c - side * width * w - n * t * .5, c - n * t * .7]))
    m.shell(part, [*out, np.array([a + d * long - np.array([0, long * sag * .5, 0]) + side * width * .25 * (1 if at[0] >= 0 else -1)])], weights, paint)


def tipped(root, tip): return lambda c, n, j: ((root if j < 1 else mix_rgb(root, tip, .5) if j < 2 else tip), 1)
def mix_rgb(a, b, t): return a * (1 - t) + b * t
def pair(part, at, way, *a, **k):
    for q in (1, -1): lock(part, (at[0] * q, *at[1:]), (way[0] * q, *way[1:]), *(({n[:-2] + '.R' if q < 0 and n.endswith('.L') else n: w for n, w in x.items()} if isinstance(x, dict) else x) for x in a), **k)


if not MASS:
    # the crest over the hump: five clumps, one behind the other, and two on each shoulder; only they are grizzled
    for x, y, z, w, long, up, who in ((.020, 1.130, .560, .120, .30, .10, mix('Neck', 'Mane', .5)), (-.030, 1.185, .430, .135, .34, .06, {'Mane': 1}), (.025, 1.195, .270, .140, .36, -.04, {'Mane': 1}), (-.020, 1.150, .120, .130, .34, -.16, mix('Mane', 'Chest', .4)), (.015, 1.075, -.010, .115, .30, -.12, mix('Chest', 'Spine', .5))):
        lock('Crest', (x, y, z), (x, up, -1), w, long, who, tipped(BACK, GRIZZLE), sag=.36, thick=.26)
    pair('Crest', (.175, 1.075, .400), (.30, -.10, -1), .110, .31, mix('Mane', 'Chest', .5), tipped(BACK, TIP), sag=.5, thick=.26)
    pair('Crest', (.215, 1.010, .200), (.22, -.20, -1), .105, .29, {'Chest': 1}, tipped(BACK, TIP), sag=.5, thick=.26)
    # cheeks: a ruff that makes the head broad and hides where the neck begins
    pair('Cheeks', on(.100, -.085, .138), (.40, -.42, -.85), .118, .215, {'Head': 1}, tipped(FACE, BACK), sag=.6)
    pair('Cheeks', on(.085, -.180, .108), (.22, -.70, -.85), .112, .190, {'Head': 1}, tipped(FACE, COAT), sag=.4)
    pair('Cheeks', (.185, .800, .690), (.32, -.50, -.90), .135, .25, mix('Neck2', 'Neck', .5), tipped(COAT, DARK), sag=.6)
    lock('Cheeks', (0, .620, .690), (.001, -.70, -.80), .130, .25, {'Neck2': 1}, tipped(COAT, DARK), sag=.4)
    # elbows, the hem of the belly, haunches
    pair('Tufts', (.310, .620, .250), (.12, -.60, -1), .098, .21, {'Upper.L': .6, 'Fore.L': .4}, tipped(COAT, DARK))
    pair('Tufts', (.345, .790, .230), (.20, -.35, -1), .092, .25, {'Shoulder.L': .6, 'Upper.L': .4}, tipped(COAT, BACK))
    for z, y in ((.130, .475), (-.090, .480), (-.300, .505)): pair('Tufts', (.165, y, z), (.06, -.26, -1), .120, .21, {'Paunch': 1}, tipped(DARK, NIGHT), sag=.35, thick=.26)
    pair('Tufts', (.275, .640, -.620), (.06, -.95, -.62), .120, .23, {'Thigh.L': 1}, tipped(COAT, DARK))
    pair('Tufts', (.205, .850, -.680), (.10, -.80, -.80), .130, .24, mix('Hips', 'Thigh.L', .5), tipped(BACK, COAT))
    lock('Tufts', (0, .930, -.690), (.001, -.62, -.90), .150, .22, {'Hips': 1}, tipped(BACK, COAT))


# --- legs: the shoulder and the haunch stand out of the trunk, pillars below, turned slightly in; the whole paw lies on the ground
def leg(c, n, i): return (COAT if c[1] > .66 else DARK if c[1] > .40 else NIGHT), 1


fore = [oval(*q) for q in ((.080, .985, .290, .050, .100), (.195, .885, .315, .110, .190, 6, 8), (.275, .735, .370, .142, .215, 6, 8), (.292, .590, .345, .134, .188, 6, -4), (.272, .455, .315, .124, .154), (.248, .325, .335, .112, .132), (.224, .205, .358, .103, .114), (.206, .110, .372, .110, .118), (.198, .045, .380, .112, .110))]
m.shell('Legs', fore, [{'Shoulder.L': 1}, {'Shoulder.L': 1}, mix('Shoulder.L', 'Upper.L', .5), {'Upper.L': .65, 'Fore.L': .35}, {'Fore.L': 1}, {'Fore.L': 1}, mix('Fore.L', 'Cannon.L', .5), mix('Cannon.L', 'ForeFoot.L', .5), {'ForeFoot.L': 1}], leg, rough=.004, mirror=True)
hind = [oval(*q) for q in ((.060, .900, -.530, .050, .110), (.180, .805, -.530, .128, .230, 6, 10), (.255, .650, -.495, .148, .262, 6, 6), (.265, .490, -.440, .130, .212, 6, 10), (.242, .365, -.495, .110, .156, 6, 18), (.218, .240, -.570, .094, .116, 6, 22), (.204, .140, -.620, .090, .100, 6, 10), (.198, .045, -.615, .084, .086))]
m.shell('Legs', hind, [mix('Hips', 'Thigh.L', .5), {'Thigh.L': 1}, {'Thigh.L': 1}, mix('Thigh.L', 'Shin.L', .5), {'Shin.L': 1}, {'Shin.L': 1}, mix('Shin.L', 'Foot.L', .5), {'Foot.L': 1}], leg, rough=.004, mirror=True)
SIZE = ((.142, .285, .108), (.118, .335, .100)); paw.paws(m, FRONT, HIND, SIZE, flat(NIGHT * 1.08, 1), 0)
for (x, z), (half, length, high), bone, long, thick in ((FRONT, SIZE[0], 'ForeFoot.L', .72, .0150), (HIND, SIZE[1], 'Foot.L', .45, .0115)):   # claws arch clear of the ground, so that the foot rolls over its toes
    for a, b, _ in (paw.PAW[2], paw.PAW[4], paw.PAW[6], paw.PAW[8]):
        p = np.array([x + a * half * .90, high * .62, z + (b - .12) * length]); out = a * .08
        m.shell('Claws', rod([p - [0, 0, .03], p + np.array([out * .5, high * .20, .050]) * long, p + np.array([out, high * .10, .100]) * long], [(thick, thick * .8), (thick * .95, thick * .7), (thick * .6, thick * .5)], 4) + [np.array([[p[0] + out * long, high * .46, p[2] + .135 * long]])], {bone: 1}, flat(CLAW), mirror=True)


# --- clips. Weight before all: each comes up from the hindquarters, and what hangs on the bones comes after them
between = prowl.between


def running(s, t, T):
    """The hill rocks: the rump flies up, then the forepaws come down with all of the weight behind them."""
    p = ursine.heavy(paw.running)(s, t, T); u = t / T; c = lambda at: cos(tau * (u - at)); h = s.size
    p.move += [0, .012 * h * c(.72) - .020 * h, .03 * h * c(.42)]; p.add(Hips=(3.5 * c(.42), 0, 2.5 * c(.1)), Chest=(-1.5 * c(.42), 0, -3 * c(.1)), Neck=(9 - 3 * c(.42), 2 * c(.1)), Head=(-7 + 3 * c(.55), 0, 3 * c(.1)), Jaw=(9 + 5 * c(.6), 0))
    return p


def swiping(s, t, T):
    """The haunches sink and wind up to the left, the front heaves up behind the raised paw; then hips, shoulders and paw come round one after the other, the head last."""
    p = ursine.swiping(s, t, T); h = s.size; k = lambda *a: K(t, *a); e = ursine.SWIPE; a = e - .10; q = lambda late, back, on: k((0, 0), (.52 + late, back), (a - .08 + late, back * 1.15), (e - .06 + late, on * .55), (.96 + late, on), (T, 0))
    rear = k((0, 0), (.18, -.30), (.58, 1), (a - .02, 1), (e, .10), (1.0, -.38), (1.22, -.05), (T, 0)); load = bump(t, .06, .64); push = bump(t, a - .06, 1.10)
    p.move += [h * k((0, 0), (a, .07), (e, -.05), (1.0, -.07), (T, 0)), h * (.040 * rear - .060 * load - .078 * bump(t, e - .12, 1.36)), h * k((0, 0), (.50, -.10), (a - .04, -.09), (e, .05), (1.0, .03), (T, 0))]
    p.add(Hips=(-15 * rear + 5 * load, q(0, -9, 11), q(0, -7, 6)), Spine=(-3 * rear, q(.02, -7, 9)), Chest=(-4 * rear, q(.05, -10, 13), q(.05, -10, 12)), Neck=(19 * rear, k((0, 0), (.60, 13), (a, 15), (e, -6), (1.0, -14), (T, 0))), Head=(-2 * rear, k((0, 0), (.60, 7), (a, 8), (e, 0), (1.04, -12), (T, 0)), k((0, 0), (a, 12), (1.0, -14), (T, 0))), Jaw=(k((0, 0), (a, 12), (e, 18), (1.1, 4), (T, 0)), 0))
    up = .060 * smooth((t - .22) / .14) * (1 - smooth((t - e) / .17)); p.feet['LF'] |= dict(y=h * max(up, .24 * (rear - .25) if t < e else 0.), pitch=26 * max(0., rear - .25) if .22 < t < e else 0.)  # it catches the weight right after the blow
    p.feet['RF']['y'] += .20 * h * max(0., rear)
    for leg, much in (('RH', 30), ('LH', 16)): p.feet[leg] = dict(pitch=much * push)
    return p


def roaring(s, t, T):
    """It rises, and does not stop to rise: up to its full height, the paws wide apart with all claws out, and roars down at whoever stands there."""
    p = ursine.roaring(s, t, T); a, b = ursine.ROAR, ursine.SINK; h = s.size; k = lambda *q: K(t, *q); up = k((0, 0), (.30, 0), (a - .10, 1), (b, 1), (2.78, 0), (T, 0)); call = k((0, 0), (a - .16, 0), (a, 1), (b, 1), (b + .22, 0), (T, 0)); w = tau * (t - a) / (b - a) if a <= t <= b else 0.
    p.move += [0, .085 * h * up, .06 * h * up]
    p.add(Hips=(-15 * up, 0), Spine=(-3 * up, 0), Chest=(5 * call, 0, 3 * sin(2 * w)), Neck=(6 * up + 5 * call, 8 * sin(2 * w), 0), Neck2=(5 * up, 0), Head=(3 * up + 6 * call, 7 * sin(2 * w), 5 * sin(2 * w)), Jaw=(12 * call, 0), Mane=(-14 * call, 0, 2 * sin(18 * w)))
    for leg, (share, (blade, (fore, turn, wide), fold, *rest)) in list(p.limp.items()): p.limp[leg] = (share, [blade, (fore + 20 * up, turn, wide * (1 + 1.1 * up)), fold + 14 * up, *rest])
    return p


LEAVES, RAM = .95, 2.0


def charging(s, t, T):
    """Up on the hind legs and a growl; it lets itself fall forward and is already running, low and flat; head and shoulder ram; then it brakes on stiff forelegs with the rump down."""
    h = s.size; k = lambda *a: K(t, *a); e = RAM
    if t < 1.02:
        growl = k((0, 0), (.30, 0), (.48, 1), (.64, 1), (.84, .3), (1.02, 0)); q = sin(tau * 14 * t) * growl
        rise = roaring(s, .975 * K(t, (0, 0), (.46, 1), (.62, 1)) if t < .62 else 2.30 + .56 * K(t, (.62, 0), (.90, 1)), 3.2)
        if t < .62: call = K(t, (.32, 0), (.52, 1), (.62, 1)); rise.add(Head=(-6 * call, 0), Neck=(5 * call, 0), Chest=(3 * call, 0), Jaw=(40 * call, 0), Mane=(-14 * call, 0))
        rise.add(Head=(0, 1.6 * q, 2 * q)); p = rise
    if t > .82 and t < 2.10:
        from dataclasses import replace
        fast = replace(s, run=(3.0 / h, 9, .28, .13), bend=19, rock=(7, .46), bob=(.045, .72)); part = .30; g = running(fast, ((t - LEAVES) % part + .10) % part, part); g.move += [0, -.028 * h, 0]; g.add(Neck=(1, 0), Head=(-5, 0), Jaw=(-3, 0), Mane=(10, 0)); paw.ears(g, s, 40)
        p = g if t > 1.02 else between(p, g, smooth((t - .82) / .18))
    if t > 1.90:
        c = paw.Pose(); late = sin(tau * 2.6 * (t - 2.16)) * bump(t, 2.16, 2.72)
        c.move += [h * k((1.90, 0), (e, -.06), (2.16, -.03), (T, 0)), h * k((1.90, -.12), (e, -.02), (2.20, -.17), (2.50, -.12), (T, 0)), h * k((1.90, -.10), (e, .26), (2.10, .20), (2.30, -.12), (2.60, -.05), (T, 0))]
        c.add(Hips=(k((1.90, 8), (e, -6), (2.22, -9), (2.50, -5), (T, 0)), k((1.90, -10), (e, 9), (2.3, 2), (T, 0)), 0), Spine=(k((1.90, 6), (e, -6), (2.25, 7), (T, 0)), k((1.90, -6), (e, 7), (T, 0))), Chest=(k((1.90, 8), (e, -9), (2.20, 8), (2.5, 4), (T, 0)), k((1.90, -8), (e, 10), (2.3, 0), (T, 0)), k((1.90, -12), (e, 15), (2.3, 0), (T, 0)) + 4 * late),
              Neck=(k((1.90, 26), (e, -4), (2.22, 18), (T, 8)), k((1.90, 10), (e, -8), (2.3, 0), (T, 0)) + 6 * late), Neck2=(k((1.90, 8), (e, -6), (T, 1)), 5 * late), Head=(k((1.90, 10), (e, -10), (2.2, -12), (T, -8)), 0, k((1.90, -14), (e, 16), (2.3, 0), (T, 0)) + 14 * late), Mane=(k((1.90, 10), (e, 14), (2.16, -22), (2.5, 6), (T, 0)), 0), Jaw=(k((1.90, 16), (e, 22), (2.4, 8), (T, 0)), 0)); paw.ears(c, s, k((1.90, 44), (2.4, 30), (T, 0)))
        ahead = k((1.90, .16), (e, .20), (2.30, .20), (2.62, .20), (2.80, 0), (T, 0)); off = bump(t, 2.60, 2.80)
        for leg, g_, high in (('LF', 1., .17), ('RF', .55, .24)): up = bump(t, 1.84, 2.17); c.feet[leg] = dict(z=ahead * g_ * h, y=h * (.05 * off + high * up), fold=26 * off + 30 * up)   # the front is off the ground in the blow, and all of it comes down after
        for leg, g_ in (('LH', .10), ('RH', .18)): c.feet[leg] = dict(z=k((1.90, 0), (e, -.10), (2.25, g_), (2.62, g_), (2.84, 0), (T, 0)) * h, y=.06 * h * (bump(t, 2.02, 2.24) + .6 * bump(t, 2.62, 2.84)), pitch=26 * bump(t, 1.90, 2.12))
        p = c if t >= 2.0 else between(p, c, smooth((t - 1.90) / .10))
    return p


def lagging(fn, loop, hold=()):
    """Crest and belly come after the bones: they swing against the way in which the trunk gathers speed."""
    def height(s, t, T):
        if loop: t %= T
        p = fn(s, min(T, max(0., t)), T); a = lambda b, i: radians(p.turns.get(b, (0, 0, 0))[i]); return np.array([p.move[1] - .80 * sin(a('Hips', 0)) - .3 * a('Chest', 0), p.move[0] + .6 * (a('Hips', 2) + a('Chest', 2)) + .5 * a('Chest', 1)])
    def go(s, t, T):
        p = fn(s, t, T); d = .045; a, b, c = (height(s, t - .05 + x, T) for x in (-d, 0, d)); up, side = (a - 2 * b + c) / d ** 2; q = 1. if loop else min(1., t / .12, (T - t) / .12, *(abs(t - x) / .12 for x in hold))
        p.add(Mane=(-12 * tanh(up / 9) * q, 0, 10 * tanh(side / 9) * q), Paunch=(-9 * tanh(up / 9) * q, 0, 10 * tanh(side / 9) * q)); return p
    return go


def stooped(fn, start=.16, end=.20):
    """The clip leaves the low head of Standing and comes back to it."""
    def go(s, t, T):
        p = fn(s, t, T); w = max(1 - smooth(t / start) if start else 0., 1 - smooth((T - t) / end) if end else 0.); p.add(Neck=(8 * w, 0), Neck2=(1 * w, 0), Head=(-8 * w, 0)); return p
    return go


HOME = dict(neck=(8,), neck2=(1,), head=(-8,))                # the low head of a bear that stands


def soft(keys):
    """The short neck of a bear goes only so far down."""
    cap = lambda v, a, b: (a + (v[0] - a) * b if v[0] > a else v[0], *v[1:]); return [(t, k | {c: cap(k[c], *q) for c, q in dict(neck=(14, .40), neck2=(6, .5)).items() if c in k}) for t, k in keys]


def waiting():
    """Leans slowly from one shoulder on the other. Then he rakes the ground with a forepaw, twice, with the whole arm behind it; puts the nose into the scrape, blows, and lifts the head to see who heard it."""
    left, right = dict(at=(.055, -.030, .01), hips=(0, 2, -3), chest=(1, 3, 8), neck=(13, -11, -3), neck2=(3, -8), head=(-6, -5, -6)), dict(at=(-.055, -.026, .0), hips=(0, -2, 3), chest=(1, -3, -8), neck=(9, 12, 3), neck2=(1, 9), head=(-8, 6, 6))
    rake = lambda t, a: [(t, dict(at=(.070, -.045, -.03), hips=(1, 3, -4), chest=(3, 6, 9), neck=(17, -4, -2), neck2=(5, 0), head=(-4, 0, -4), RF=(.0, .13, .24 + a, 4, 14, -16))), (t + .12, dict(RF=(.02, .006, .30 + a, -6, 0, -20), chest=(7, 4, 5), at=(.068, -.065, .03))), (t + .34, dict(RF=(-.02, .006, -.16, 30, 0, 18), chest=(1, -5, 9), at=(.075, -.040, -.07), hips=(1, 5, -4))), (t + .46, dict(RF=(.0, .09, -.16, 60, 40, 14)))]
    keys = [(0, dict(ears=(0, 0))), (.70, left), (1.60, left | dict(at=(.062, -.036, .01), ears=(22, 0))), (2.40, right | dict(ears=(0, 0))), (3.05, right | dict(at=(-.050, -.030, 0)))] + rake(3.55, 0) + rake(4.13, .05) + [
            (4.86, dict(RF=(0, 0, .05, 0, 0, 0), at=(.03, -.055, .03), hips=(3, 1, 0), chest=(6, 1, 2), neck=(36, 0, 0), neck2=(12, 0), head=(4, 0, 0), jaw=(0,))), (5.30, dict(at=(.02, -.060, .04), hips=(3, 0, 0), chest=(6, 0, 1), neck=(38, 0, 0), neck2=(13, 0), head=(6, 0, 0), jaw=(2,))), (5.42, dict(chest=(8, 0, 0), jaw=(16,), head=(1, 0, 0))), (5.62, dict(neck=(37, 0, 0), jaw=(2,), head=(6, 0, 0))),
            (6.10, dict(at=(0, .0, -.04), hips=(-2, 0, 0), chest=(-2, 0, 0), neck=(-14, 6, 0), neck2=(-8, 10), head=(-6, 10, 3), jaw=(3,), ears=(-10, -10))), (6.70, dict(at=(0, .0, -.04), hips=(-2, 0, 0), chest=(-2, 0, 0), neck=(-13, -8, 0), neck2=(-8, -12), head=(-6, -11, -3), jaw=(1,), ears=(-10, -10))), (7.4, dict(ears=(0, 0)))]
    return prowl.play(soft(keys), 7.4, [('RF', 6.0, 6.22, 0, 0, .05)], [('chest', (.9, 0, 0), .75, 0, 3.4), ('head', (1.8, 0, 0), 5, 6.0, 7.0)], HOME, loop=True)


AMBLE, LOPE = (1.0336 * 40 / 31.5, 40), (4.134 * 20 / 31.5, 20)


def ambling():
    """Both legs of a side go almost together, so all of him lies now on the left, now on the right, and rolls over like a barrel; the head hangs and swings to the leg that carries. The right side takes the longer time."""
    sp = dict(LH=[(.0, .62)], LF=[(.13, .75)], RH=[(.52, 1.12)], RF=[(.655, 1.255)])
    return prowl.gait(style, *AMBLE, sp, (.150, .115), dict(at=[(.08, (.0, -.050, .01)), (.34, (.085, -.018, -.01)), (.58, (.0, -.056, .01)), (.86, (-.075, -.022, -.01))],
        hips=[(.05, (1.5, -5, -3)), (.30, (-1, 1, -7)), (.56, (1.5, 5, 3)), (.82, (-1, -1, 7))], spine=[(.05, (0, 6, 0)), (.55, (0, -6, 0))], chest=[(.16, (4, -3, -2)), (.42, (0, 2, 13)), (.68, (4, 3, 2)), (.94, (0, -2, -12))],
        neck=[(.17, (22, 3, 3)), (.45, (13, -10, -5)), (.70, (22, -3, -3)), (.97, (13, 11, 5))], neck2=[(.24, (6, 0)), (.52, (2, -8)), (.77, (6, 0)), (.03, (2, 8))], head=[(.24, (-13, 0, 3)), (.55, (-8, -3, -8)), (.76, (-13, 0, -3)), (.06, (-8, 3, 8))], jaw=[(.2, (3,)), (.7, (6,))], tail=[(.1, (0, 9)), (.6, (0, -9))]),
        reach=dict(LF=.02, RF=.02, LH=.04, RH=.04), wide=dict(LF=-.05, RF=-.05, LH=-.02, RH=-.02), out=dict(LF=.07, RF=.07, LH=.06, RH=.06), back=((26, 60), (9, 30)), blade=15., peak=(None, .4))


def loping():
    """Two beats: the forepaws come down together and stop him, the rump flies up behind; the hind paws are thrown past them on the outside, dig in, and the front is lifted off again."""
    sp = dict(LF=[(.00, .30)], RF=[(.075, .375)], LH=[(.475, .775)], RH=[(.535, .835)])
    return prowl.gait(style, *LOPE, sp, (.20, .17), dict(at=[(.02, (0, -.11, .09)), (.16, (.02, -.13, .01)), (.40, (0, .035, -.05)), (.55, (0, -.06, -.02)), (.70, (-.02, -.13, .05)), (.90, (0, .00, .07))],
        hips=[(.05, (-2, 0, 2)), (.22, (15, 0, 3)), (.40, (13, 0, 0)), (.60, (-9, 0, -3)), (.80, (-14, 0, -2)), (.95, (-6, 0, 0))], spine=[(.05, (-3, 0)), (.38, (12, 0)), (.55, (16, 0)), (.80, (-6, 0))], chest=[(.06, (4, 0, -3)), (.22, (1, 0, -4)), (.45, (7, 0, 0)), (.70, (4, 0, 3)), (.90, (-4, 0, 0))],
        neck=[(.05, (17, 2)), (.20, (15, 0)), (.45, (9, -2)), (.72, (3, 0)), (.92, (11, 0))], neck2=[(.15, (4, 0)), (.65, (-3, 0))], head=[(.10, (-20, 0, 3)), (.30, (-14, 0, 0)), (.65, (-8, 0, -3))], jaw=[(.1, (22,)), (.5, (8,))], ears=[(0, (30, 30)), (.5, (38, 38))], tail=[(.2, (20, 0)), (.7, (-6, 0))]),
        reach=dict(LF=-.01, RF=.01, LH=.10, RH=.12), wide=dict(LF=-.03, RF=-.03, LH=.05, RH=.05), out=dict(LH=.05, RH=.05), back=((34, 80), (28, 46)), blade=16.)


HEELS = [('LH', .56, .70, .02, .16, .05), ('RH', .60, .74, .02, .12, .05), ('LH', 1.0, 1.14, .02, -.04, .06), ('RH', 1.14, 1.27, 0, 0, .06), ('LH', 1.30, 1.42, 0, 0, .04)]
JAWS = (0., .4022, 1.2832)                                    # where the mouth is at the bite, from the rules
CALL = (0., 1.7918, .2516)                                    # and at the roar


def pressing():
    """He comes off the ground in front and falls with both paws on what lies there, all of him on top; only then he bites, from above, and drags it back towards himself in two heaves."""
    e = .80; up = dict(LF=(.02, .42, .20, 40, 50, -10), RF=(.02, .46, .22, 40, 50, -10)); on = dict(LF=(-.05, 0, .40, 0, 0, -18), RF=(-.05, 0, .36, 0, 0, -18)); drag = dict(LF=(-.05, 0, .14, 0, 0, 4), RF=(-.05, 0, .10, 0, 0, 6))
    keys = [(.12, dict(at=(0, .01, .03), LF=(0,) * 6, RF=(0,) * 6)), (.32, dict(at=(0, -.13, -.13), hips=(-4, 0, 0), spine=(3, 0), chest=(0, 0, 0), neck=(4, 0), neck2=(8, 0), head=(-14, 0), jaw=(6,), ears=(40, 40), LF=(0, .02, .02, 26, 6, 6), RF=(0, .02, .02, 26, 6, 6))), (.52, dict(at=(0, .05, -.08), hips=(-30, 0, 0), spine=(-6, 0), chest=(-3, 0, 0), neck=(6, 0), neck2=(16, 0), head=(-6, 0), jaw=(16,)) | up),
            (.60, dict(at=(0, .05, .02), hips=(-28, 0, 0), spine=(-4, 0), chest=(0, 0, 0), jaw=(22,), LF=(-.02, .46, .36, 10, 20, -18), RF=(-.02, .48, .36, 10, 20, -18))), (.70, dict(at=(0, -.10, .16), hips=(2, 0, 0), spine=(3, 0), chest=(6, 0, 0), neck=(-6, 0), neck2=(8, 0), head=(-20, 0), jaw=(40,)) | on),
            (e, dict(at=(0, -.12, .20), hips=(8, 0, 0), spine=(4, 0), chest=(10, 0, 0), neck=(26, 0), neck2=(6, 0), head=(-14, 0, 0), jaw=(14,)) | on), (.90, dict(at=(0, -.15, .17), hips=(7, 0, 0), chest=(9, 0, 0), neck=(33, 0), head=(-2, 0, 8), jaw=(4,)) | on), (1.02, dict(at=(.02, -.13, -.02), hips=(-4, 0, 0), spine=(8, 4), chest=(2, 6, 4), neck=(20, 8), neck2=(18, 4), head=(-4, 4, 16), jaw=(4,)) | on), (1.10, dict(at=(0, -.12, .04), neck=(26, 0), chest=(5, 0, 0), head=(-4, 0, 0)) | on),
            (1.20, dict(at=(-.02, -.11, -.08), hips=(-5, 0, 0), spine=(9, -5), chest=(1, -7, -4), neck=(14, -10), neck2=(20, -5), head=(-6, -4, -18), jaw=(5,), ears=(34, 34)) | drag), (1.32, dict(jaw=(12,), neck=(10, 0), head=(-12, 0, 0), at=(0, -.04, -.03)) | drag), (1.5, dict(LF=(0,) * 6, RF=(0,) * 6))]
    return prowl.play(prowl.pinned(style, soft(keys), e, 'Head', mark(.370, -.165, 0.), JAWS, HOME, steps=HEELS), 1.5, HEELS, home=HOME)


def bellowing():
    """He gets up in two heaves, with a stagger between them, and roars down with the arms thrown wide, first to one side, then to the other; then he lets himself fall on both forepaws, so that the back goes on down without him, and shakes the head."""
    a, b = ursine.ROAR, ursine.SINK; arm = lambda up, wide, bend, turn=0.: (1., 8, up, turn, wide, bend, 26, 18)
    tall = dict(hips=(-64, 0, 0), spine=(-7, 0), chest=(-6, 0, 0), neck=(-40, 0), neck2=(16, 0), head=(2, 0, 0), ears=(46, 46))
    keys = [(.10, dict(at=(0, .01, .02))), (.30, dict(at=(0, -.16, -.13), hips=(7, 0, 0), spine=(4, 0), chest=(5, 0, 0), neck=(24, 0), neck2=(8, 0), head=(-10, 0, 0), jaw=(2,), ears=(30, 30), LH=(.0, 0, 0), RH=(.0, 0, 0))),
            (.52, dict(at=(.05, -.05, -.16), hips=(-44, 0, 5), spine=(-4, 0), chest=(0, 0, 4), neck=(10, 0), neck2=(14, 0), head=(-6, 0, 0), jaw=(8,)) | {'LF~': arm(48, 6, -70), 'RF~': arm(40, 4, -74)}), (.68, dict(at=(-.07, -.12, -.22), hips=(-40, 0, -7), spine=(2, 0), chest=(4, 0, -5), neck=(20, 4), head=(-8, 0, -5), jaw=(4,)) | {'LF~': arm(30, 8, -50), 'RF~': arm(34, 8, -46)}),
            (a - .12, tall | dict(at=(0, .08, -.05), neck=(-50, 0), jaw=(16,)) | {'LF~': arm(66, 14, -60), 'RF~': arm(62, 14, -60)}), (a, tall | dict(at=(0, .11, -.04), hips=(-63, 0, 0), chest=(-4, 0, 0), jaw=(46,)) | {'LF~': arm(58, 44, -34), 'RF~': arm(56, 46, -34)}),
            (1.42, tall | dict(at=(.05, .08, -.06), hips=(-64, 4, 5), chest=(8, 9, 4), neck=(-22, 14), neck2=(18, 8), head=(4, 12, 10), jaw=(50,)) | {'LF~': arm(46, 52, -24), 'RF~': arm(70, 34, -48)}), (1.68, tall | dict(at=(0, .10, -.05), chest=(-3, 0, 0), neck=(-34, 0), jaw=(38,)) | {'LF~': arm(60, 42, -40), 'RF~': arm(60, 42, -40)}),
            (2.0, tall | dict(at=(-.05, .08, -.06), hips=(-64, -4, -5), chest=(8, -9, -4), neck=(-22, -14), neck2=(18, -8), head=(4, -12, -10), jaw=(48,)) | {'LF~': arm(70, 34, -48), 'RF~': arm(46, 52, -24)}), (b, {}),
            (2.54, dict(at=(0, -.02, .10), hips=(-14, 0, 0), spine=(-3, 0), chest=(0, 0, 0), neck=(2, 0), neck2=(8, 0), head=(-10, 0), jaw=(10,)) | {'LF~': (0., 8, 60, 0, 6, -20, 6, 0), 'RF~': (0., 8, 60, 0, 6, -20, 6, 0)}), (2.65, dict(at=(0, -.19, .05), hips=(4, 0, 0), spine=(4, 0), chest=(6, 0, 0), neck=(12, 0), neck2=(2, 0), head=(-8, 0, 0), jaw=(4,), LF=(.03, 0, .08, 0, 0, -10), RF=(.03, 0, .10, 0, 0, -10))), (2.86, dict(at=(0, -.03, .01), hips=(-2, 0, 0), chest=(1, 0, 0), neck=(12, 0), LF=(.03, 0, .08, 0, 0, -6), RF=(.03, 0, .10, 0, 0, -6))), (3.2, dict(LF=(0,) * 6, RF=(0,) * 6, ears=(0, 0)))]
    keys = [(t, k | ({'LF': (.02, .14, .12, 0, 0, 0), 'RF': (.02, .14, .12, 0, 0, 0)} if .5 < t < 2.4 else {'LF': (.03, .10, .14, 0, 0, -10), 'RF': (.03, .12, .16, 0, 0, -10)} if t == 2.54 else {})) for t, k in keys]
    steps = [('RH', .50, .66, .06, -.10, .10), ('LH', .70, .88, .05, .06, .09), ('RH', 2.66, 2.82, 0, 0, .07), ('LH', 2.84, 3.0, 0, 0, .06)]
    keys = prowl.pinned(style, soft(keys), a, 'Head', mark(.370, -.165, 0.), CALL, HOME, steps=steps); same = next(k for t, k in keys if t == a); keys = [(t, dict(same) if t == b else k) for t, k in keys]   # the rules may hold him in the roar and begin it anew
    return prowl.play(keys, 3.2, steps, [('head', (0, 0, 14), 4.5, 2.70, 3.16), ('neck', (0, 7, 0), 4.5, 2.70, 3.16), ('jaw', (3,), 9, 1.1, 2.3)], HOME)


def tearing():
    """One paw lies on the prey. The jaws take hold and he pulls against his own paw, slowly, with all of the back, until it gives and the head flies up; he chews with the nose in the air, and the paw rakes the rest closer."""
    stand = dict(LF=(-.07, 0, .19, 0, 0, -10), RF=(.03, 0, -.04, 0, 0, 5), LH=(.03, 0, .02), RH=(.03, 0, .10), ears=(20, 20)); down = stand | dict(at=(.03, -.13, .05), hips=(8, 3, 0), spine=(3, 0), chest=(9, 4, 4), neck=(50, 6), neck2=(17, 3), head=(-6, 0, 0), jaw=(16,))
    pull = lambda q: dict(at=(.03 - .05 * q, -.13 - .03 * q, .05 - .20 * q), hips=(8 - 13 * q, 3, 0), spine=(3 + 9 * q, 0), chest=(9 - 7 * q, 4 - 8 * q, 4), neck=(50 - 8 * q, 6 - 12 * q), neck2=(17 + 6 * q, 3), head=(-6 + 14 * q, 0, 14 * q), jaw=(3,)); up = dict(at=(.0, -.06, -.05), hips=(-3, 0, 0), spine=(2, 0), chest=(-4, 0, 0), neck=(-12, 10), neck2=(-4, 8), head=(2, 6, 8))
    keys = [(0, down), (.18, down | dict(jaw=(3,), neck=(53, 6))), (.70, stand | pull(.55)), (.95, stand | pull(.42)), (1.55, stand | pull(1.) | dict(ears=(40, 40))), (1.72, stand | pull(1.06)), (1.84, stand | up | dict(jaw=(10,), neck=(-26, 12), at=(0, -.03, -.11))), (2.05, stand | up | dict(jaw=(22,)))] + [(2.25 + .17 * n, dict(jaw=((6, 17)[n % 2],), head=(2 + 5 * (n % 2), 6 - 2 * n, 8 - 3 * n))) for n in range(6)] + [(3.20, stand | up | dict(jaw=(4,), neck=(-16, -4), head=(-8, -4, -4))), (3.40, stand | up | dict(neck=(-6, -4), head=(0, -2, -3), jaw=(2,))),
            (3.80, down | dict(neck=(40, -6), neck2=(12, -4), head=(-10, -4, -6), jaw=(2,), LF=(-.02, .10, .32, 0, 10, -20), at=(-.03, -.10, .02))), (3.95, dict(LF=(-.02, .004, .36, -4, 0, -22))), (4.35, dict(LF=(-.07, .004, .19, 10, 0, -10), at=(-.02, -.12, -.03))), (4.8, down)]
    return prowl.play(soft(keys), 4.8, loop=True)


def hopping():
    """A bear does not leap, he throws himself: the front goes up, the hind legs push the belly after it, and he comes down in front first, and then again with the rump."""
    keys = [(.24, dict(at=(0, -.17, -.12), hips=(-3, 0, 0), spine=(8, 0), chest=(4, 0, 0), neck=(16, 0), neck2=(5, 0), head=(-14, 0), ears=(30, 30), LF=(0, 0, 0, 20, 0, 8), RF=(0, 0, 0, 20, 0, 8), LH=(0,) * 6, RH=(0,) * 6)), (.3667, dict(at=(0, .03, .10), hips=(-27, 0, 0), spine=(-8, 0), chest=(-5, 0, 0), neck=(0, 0), neck2=(0, 0), head=(-6, 0), jaw=(8,), LF=(0, .24, .16, 60, 60, -10), RF=(0, .20, .14, 60, 60, -10), LH=(0, .0, 0, 30), RH=(0, .0, 0, 30))),
            (.46, dict(at=(0, .15, .10), hips=(-9, 0, 0), spine=(-3, 0), chest=(1, 0, 0), neck=(8, 0), head=(-12, 0), LF=(0, .20, .26, 20, 20, -18), RF=(0, .16, .24, 20, 20, -18), LH=(.02, .12, -.10, 40, 0), RH=(.02, .10, -.10, 40, 0))), (.5667, dict(at=(0, .02, .0), hips=(12, 0, 0), spine=(4, 0), chest=(3, 0, 0), neck=(20, 0), neck2=(3, 0), head=(-14, 0), jaw=(4,), LF=(0, 0, .06, 0, 0, -10), RF=(0, 0, .04, 0, 0, -10), LH=(.03, .20, .02, 30, 0), RH=(.03, .17, -.01, 30, 0))),
            (.72, dict(at=(0, -.13, -.02), hips=(16, 0, 3), spine=(9, 0), chest=(8, 0, 0), neck=(34, 0), neck2=(7, 0), head=(-8, 0), LF=(0, 0, .06, 0, 0, 4), RF=(0, 0, .04, 0, 0, 4), LH=(.03, .03, .09, 6), RH=(.03, .09, .06, 14))), (.84, dict(at=(0, -.19, .01), hips=(-6, 0, -4), spine=(3, 0), chest=(5, 0, 0), neck=(18, 0), neck2=(3, 0), head=(-10, 0), LH=(.03, 0, .09), RH=(.03, 0, .07))), (1.02, dict(at=(0, -.01, 0), hips=(1, 0, 1), chest=(-1, 0, 0), neck=(6, 0), LF=(0, 0, .06), RF=(0, 0, .04), LH=(.03, 0, .09), RH=(.03, 0, .07)))]
    keys = [(t, {c: (tuple(v) if c not in ('LF', 'RF', 'LH', 'RH') or len(v) == 6 else (*v, *(0,) * (6 - len(v)))) for c, v in k.items()}) for t, k in keys] + [(1.35, dict(LF=(0,) * 6, RF=(0,) * 6, LH=(0,) * 6, RH=(0,) * 6))]
    return prowl.play(soft(keys), 1.35, home=HOME)


def warning():
    """The bluff: he stands stiff and sideways, huffs, and stamps with both forepaws at once, two times, the second one harder; between them the jaws clap."""
    base = dict(at=(0, -.06, -.05), hips=(3, 7, 0), spine=(5, 5), chest=(2, 6, 0), neck=(20, -10), neck2=(4, -8), head=(-22, -8, 0), ears=(50, 50), jaw=(5,), LF=(.05, 0, .06, 0, 0, -8), RF=(.05, 0, .10, 0, 0, -8), LH=(.03, 0, -.04, 0, 0, 0), RH=(.03, 0, .04, 0, 0, 0))
    stamp = lambda t, q: [(t, base | dict(at=(0, -.09, -.08))), (t + .20, base | dict(at=(0, .02, -.06), hips=(3 - 17 * q, 7, 0), chest=(-1, 6, 0), neck=(8, -10), LF=(.05, .20 * q, .10, 34, 30, -4), RF=(.05, .22 * q, .14, 34, 30, -4))), (t + .33, base | dict(at=(0, -.13 * q, .02), hips=(6, 7, 0), chest=(8 * q, 6, 0), neck=(32, -10), head=(-14, -8, 0), jaw=(16,))), (t + .50, base | dict(at=(0, -.045, -.04), chest=(1, 6, 0), neck=(18, -10)))]
    clap = lambda t: [(t, dict(jaw=(20,))), (t + .07, dict(jaw=(0,), head=(-20, -8, 3))), (t + .20, dict(jaw=(5,), head=(-22, -8, 0)))]
    keys = sorted([(0, base)] + stamp(.22, .75) + clap(1.0) + clap(1.24) + stamp(1.62, 1.15) + clap(2.42) + [(3.0, base)], key=lambda k: k[0]); return prowl.play(soft(keys), 3.0, loop=True)


def struck():
    """The blow goes into the neck: the head is torn round, the near foreleg gives, and he falls on the other one, stands there wide for a moment and shakes it off."""
    keys = [(.07, dict(at=(-.04, -.02, -.07), hips=(-3, 0, 4), spine=(3, -5), chest=(-4, -10, 9), neck=(-12, -20, 6), neck2=(-6, -18), head=(-10, -12, 26), jaw=(28,), ears=(58, 58), LF=(0, .05, .0, 26, 20, 6), RF=(0,) * 6)), (.17, dict(at=(-.12, -.12, -.12), hips=(2, 3, 9), spine=(6, -7), chest=(4, -12, 14), neck=(12, -30, 8), neck2=(6, -20), head=(-14, -14, 30), jaw=(14,), LF=(-.02, .16, -.02, 40, 52, 10), RF=(.0, 0, 0, 0, 0, -10))), (.33, dict(at=(-.05, -.20, -.02), hips=(5, 0, -3), spine=(3, 0), chest=(9, -2, -8), neck=(34, -8), neck2=(8, -6), head=(-8, -4, 6), jaw=(6,), LF=(.10, 0, .10, 0, 0, -12), RF=(.0, 0, 0, 0, 0, 10))),
            (.52, dict(at=(0, -.08, -.03), hips=(0, 0, 0), chest=(2, 2, 2), neck=(20, 6), neck2=(3, 4), head=(-10, 4, -6), jaw=(4,), LF=(.10, 0, .10, 0, 0, -8), RF=(0,) * 6, ears=(40, 40))), (.62, dict(LF=(.05, .05, .05, 16, 20, -4))), (.72, dict(LF=(0,) * 6)), (.9, {})]
    return prowl.play(soft(keys), .9, [('RH', .06, .20, .06, -.10, .06), ('RH', .58, .74, 0, 0, .05)], [('head', (0, 4, 15), 6, .34, .78)], HOME)


def sinking():
    """He does not topple. One foreleg goes, then the other, he kneels and the chin ploughs into the ground; the rump stands for a moment as if it had not heard yet; it swings, and the whole hill goes over. One breath, and the head lies down."""
    flat_ = paw.falling(style, 1., 1.); kneel = (.06, .02, -.16, 62, 0, 14)
    keys = [(.10, dict(at=(.03, -.01, -.05), hips=(-3, 0, 0), chest=(-6, 0, 4), neck=(-18, 6), neck2=(-6, 4), head=(-6, 0, 8), jaw=(20,), ears=(40, 40))), (.34, dict(at=(.09, -.12, .02), hips=(4, 3, -3), spine=(3, 4), chest=(8, 6, -6), neck=(22, 10), neck2=(6, 6), head=(-6, 4, -8), jaw=(8,), LF=(0, 0, 0, 0, 0, 0), RF=(0, .004, 0, 0, 0, 0))), (.56, dict(at=(-.06, -.10, .07), hips=(4, -4, 5), spine=(2, -4), chest=(6, -4, 10), neck=(12, -14), neck2=(4, -8), head=(-8, -6, 10), jaw=(12,), LF=(.10, 0, .14, 0, 0, -10), RF=(0, .004, 0, 0, 0, 0))),
            (.82, dict(at=(-.05, -.11, .08), hips=(11, -3, 4), spine=(3, 0), chest=(5, -2, 9), neck=(16, -8), neck2=(2, -4), head=(-14, -2, 6), jaw=(6,), RF=kneel, LF=(.10, .004, .14, 0, 0, 4))), (1.06, dict(at=(0, -.13, .10), hips=(17, 0, 0), spine=(3, 0), chest=(3, 0, 0), neck=(6, 0), neck2=(0, 0), head=(-14, 0, 0), jaw=(14,), LF=(.04, .02, -.10, 62, 0, 14), RF=kneel)), (1.22, dict(at=(.01, -.145, .14), hips=(18, 0, -2), chest=(3, 0, 0), neck=(4, 0), head=(-20, 0, 4), jaw=(3,), LF=(.04, .02, -.10, 62, 0, 14), RF=kneel)),
            (1.52, dict(at=(.07, -.15, .13), hips=(18, 3, -9), spine=(3, 0), chest=(3, 0, -2), neck=(4, 0), neck2=(0, 0), head=(-20, 0, 2), LF=(.04, .02, -.10, 62, 0, 14), RF=kneel))]
    fall = prowl.play(soft(keys), 9., [('LF', .36, .54, 0, 0, .06), ('RH', .60, .78, .05, .04, .06)], home=HOME)

    def fn(s, t, T):
        if t < 1.46: return fall(s, t, T)
        w = K(t, (1.46, 0), (1.62, .10), (1.96, 1.03), (2.10, .965), (2.26, 1), (T, 1)); p = prowl.between(fall(s, 1.46, T), flat_, min(1., w)); p.floor = 1 - (1 - smooth((t - 1.60) / .40)) ** (1 / 12)   # the kit lifts him twelve times by this share
        g = min(1., 1.5 * bump(t, 1.52, 1.98))   # the legs fold while the trunk rolls over them, or they would swing through the ground
        for leg in p.limp:
            share, v = p.limp[leg]; v = list(v); i, m = (1, 1) if leg[1] == 'F' else (0, -1)
            for n, d in enumerate((50, -90, 50), i): v[n] = (v[n][0] + m * d * g, *v[n][1:]) if isinstance(v[n], tuple) else v[n] + m * d * g
            p.limp[leg] = (share, v)
        if w > 1: p.add(Hips=(0, 0, -90 * (w - 1)))
        breath = bump(t, 2.22, 2.80); p.add(Paunch=(-6 * breath, 0), Head=(-7 * bump(t, 2.05, 2.62), 0, -6 * bump(t, 1.80, 2.2)), Neck=(-7 * bump(t, 2.05, 2.62), 0), Jaw=(9 * bump(t, 2.1, 2.7), 0))
        for leg, m, a in (('RF', 16, 1.86), ('RH', 12, 1.94), ('LF', 5, 2.0), ('LH', 4, 2.0)):
            if leg in p.limp: share, v = p.limp[leg]; i = leg[1] == 'F'; q = v[i] if isinstance(v[i], tuple) else (v[i], 0, 0); up = bump(t, a, a + .5); v = list(v); v[i] = (q[0], q[1], q[2] + (m if leg[0] == 'R' else 0) * up); p.limp[leg] = (share, v)
        return p
    return fn


def heaving(s, t, T):
    """He rolls on the belly and lies there, too heavy; the first heave does not lift him, the second brings up the front, and the rump comes last."""
    x = K(t, (0, 0), (.40, .30), (.62, .43), (.80, .485), (.98, .45), (1.30, .62), (1.62, .80), (T, 1)); p = ursine.rising(s, x, 1.); q = bump(t, .62, 1.04)
    p.add(Neck=(-10 * q, 0), Head=(4 * q, 0, 9 * sin(tau * 3 * (t - 1.62)) * bump(t, 1.62, T)), Jaw=(12 * q + 6 * bump(t, 1.1, 1.6), 0)); return p


def table(s):
    more = lambda k: ursine.bears(s)[k][3]
    return dict(Standing=(waiting(), 223, True, {}), Eating=(tearing(), 145, True, {}), Walking=ambling(), Running=loping(), Leaping=(hopping(), 41, False, dict(air=[.367, .567])), Casting=(warning(), 91, True, {}), Hurt=(struck(), 28, False, {}), Falling=(sinking(), 91, False, {}), Rising=(heaving, 61, False, {}), Bite=(pressing(), 46, False, more('Bite')), Roar=(bellowing(), 97, False, more('Roar')))


def clips(s):
    c = ursine.bears(s); own = table(s) | dict(Striking=(swiping, *c['Striking'][1:]), Dash=(charging, 88, False, dict(hits=[RAM], by='Mouth', air=[LEAVES, RAM]))); out = {}
    for k, (fn, n, loop, more) in (c | own).items():
        if k == 'Rising' or not loop and k not in table(s): fn = stooped(fn, 0 if k == 'Rising' else .16, 0 if k == 'Dash' else .20)
        out[k] = (lagging(fn, loop, more.get('hold', ())), n, loop, more)
    return out


rig = Rig(J, paw.legs(FRONT, HIND, flat=True)); rig.steady = True
style = paw.Style(size=1.05, rig=rig, flat=True, walk=(1.05, 32, 20 / 32, .085), run=(2.10, 16, .34, .15), beat=.34, step=(.03, .02), bound=(-.05, .05), bob=(.04, .72), rock=(6.4, .46), bend=15, carry=(15, 4, -15), blade=(15, 13), long=.88, lift=.14, heave=-14, dead=((0, 0, 0), (0, 0, 0), (8, 0, 20)), meat=(8, 6, 31, 13, -24), sag=-.20, sit=-.40)
anchors = {'Cast.L': ('Head', mark(.310, -.080, .085)), 'Cast.R': ('Head', mark(.310, -.080, -.085)), 'Mouth': ('Head', mark(.370, -.165, 0.)), 'Back': ('Spine', (0, .960, -.10)), 'HeadTop': ('Head', (0, 1.20, .76)), 'Paw.R': ('ForeFoot.R', (-.150, .050, .440))}
finish.build(HERE, 'bear', m, rig, clips, style, anchors, dict(height=1.08, shoulder=1.05, radius=.48, mass=300), held=('Teeth', 'Teeth2', 'Nose', 'Tail', 'Tongue', 'Claws', 'Eyes') + (() if MASS else ('Cheeks', 'Crest', 'Tufts', 'Brows')))
