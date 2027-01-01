"""Scorpion. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
A low body in dark overlapping plates with sand-pale edges, legs wide apart, a heavy right pincer and a slender left one, a thick tail high over the back that ends in an amber sting, the brightest place on it.
Bones, toes and anchors are those of the first scorpion, so that the reach of its moves stays."""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np
from dataclasses import replace
from math import cos, pi, radians, sin, tau

import claws
from motion import K, KK, bump, ring_of, smooth, tread
from shape import Model, color, ring, tube

SHELL, RIDGE, UNDER, SAND, DARK = color(58, 42, 36), color(82, 60, 48), color(96, 76, 58), color(188, 158, 112), color(30, 23, 22)
AMBER, GLOW, RUST, HOOK = color(196, 116, 40), color(236, 160, 62), color(112, 62, 38), color(44, 26, 20)
EYE, COLD = color(16, 13, 13), color(244, 214, 140)

J = {'Hips': (None, (0, .26, .10)), 'Abdomen': ('Hips', (0, .26, -.07))}
STEEP, LONG = claws.Scorpion(.36).tail, (.20, .20, .20, .22, .25, .28); at = np.array([0, .275, -.52]); back = 'Abdomen'; LINE = [at]
for k, a, l in zip(claws.TAIL, STEEP, LONG): J[k] = (back, tuple(at)); back = k; at = at + np.array([0, sin(radians(a)), cos(radians(a))]) * l; LINE.append(at)
for s, x in (('.L', 1), ('.R', -1)): J |= {'Arm' + s: ('Hips', (x * .105, .245, .255)), 'Hand' + s: ('Arm' + s, (x * .335, .300, .400)), 'Finger' + s: ('Hand' + s, (x * .372, .262, .700))}
TOES = ((.46, .47), (.66, .20), (.70, -.16), (.60, -.56))
LEGS = claws.legs(J, [((.115, .215, .195), TOES[0], (.50, .400)), ((.130, .215, .115), TOES[1], (.47, .425)), ((.130, .215, .030), TOES[2], (.47, .430)), ((.115, .215, -.050), TOES[3], (.46, .440))])

m = Model(11)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)
SHIELD = ((0, 0), (.03, .46), (.17, .86), (.44, 1), (.78, .74), (1, 0))


def plates(c, n, i):
    if n[1] < -.3: return UNDER * .8, 1
    if i % 3 == 2: return DARK, 0                             # the step under the next plate
    if i % 3 == 1: return SAND * ((.80 if abs(c[0]) < .12 else .46) if n[1] > .2 else .34), 1   # its worn edge, dull at the flanks
    return (RIDGE if abs(c[0]) < .085 else SHELL) * (1 if n[1] > .45 else .85), 1


rows = []; ZS = (-.045, -.115, -.190, -.270, -.350, -.430, -.505); WIDE = (.196, .226, .240, .234, .206, .160); HIGH = (.366, .380, .386, .380, .364, .342)
for k in range(6):
    a, b = ZS[k], ZS[k + 1]; w, y = WIDE[k], HIGH[k]
    rows += [ring((a, y - .030), (a, .150 + .004 * k), w * .88, SHIELD), ring((b + .013, y), (b + .013, .142 + .006 * k), w * 1.0, SHIELD), ring((b + .004, y + .003), (b + .004, .140 + .006 * k), w * 1.02, SHIELD)]
rows += [ring((ZS[-1] - .004, .318), (ZS[-1] - .004, .190), .122, SHIELD), ring((-.555, .318), (-.555, .216), .084, SHIELD)]
m.shell('Abdomen', rows, [{'Abdomen': 1}] * len(rows), plates, rough=.002, caps=(0, .004))


def shield(c, n, i):
    if n[1] < -.3: return UNDER * .72, 1
    if i == 0: return DARK, 0
    if i == 5 or n[2] > .7: return SAND * .86, 1               # the edge over the jaws
    return ((RIDGE if abs(c[0]) < .07 else SHELL) if n[1] > .5 else SHELL * .82), 1


m.shell('Shield', [ring((z, y), (z, b), w, SHIELD) for z, y, b, w in ((-.075, .350, .165, .160), (-.050, .374, .155, .200), (.050, .384, .150, .206), (.150, .372, .152, .190), (.240, .342, .168, .160), (.290, .318, .186, .128), (.312, .296, .200, .104))], {'Hips': 1}, shield, rough=.003, caps=(0, -.026))
for k in (1, -1):                                             # two low ridges that run together to the front, the eyes under them
    m.shell('Shield', [np.array([(k * (x - .016), y - .012, z), (k * x, y + h, z), (k * (x + .020), y - .014, z)]) for x, y, z, h in ((.086, .372, -.030, .004), (.060, .384, .070, .020), (.040, .374, .150, .024), (.030, .344, .232, .006))], {'Hips': 1}, lambda c, n, i: (RIDGE * 1.1, 1))
    m.shell('Spines', [np.array([(k * (.150 + .012 * a), .330 + .012 * b, z) for a, b in ((-1, -1), (1, -1), (0, 1))]) for z in (-.02,)] + [np.array([(k * .215, .352, -.062)])], {'Hips': 1}, lambda c, n, i: (SAND * .8, 1))
m.shell('Eyes', tube([(.052, .338, .238), (.066, .340, .262)], (.021, .013), 4, False, (0, 1, 0)), {'Hips': 1}, flat(COLD), mirror=True)
m.shell('Eyes', tube([(.104, .284, .290), (.114, .290, .312)], (.012, .008), 4, False, (0, 1, 0)), {'Hips': 1}, flat(EYE), mirror=True)
m.shell('Jaws', tube([(.044, .256, .270), (.052, .256, .338), (.048, .240, .384), (.022, .216, .424)], (.040, .046, .030), 5, up=(0, 1, 0)), {'Hips': 1}, lambda c, n, i: ((SHELL, RUST * .8, HOOK)[min(i, 2)], i < 2), rough=.002, mirror=True)

# tail: each joint swells to the rear and steps in, with two keels along the top
THICK = (.086, .083, .079, .076, .073)
KEEL = ((1.00, .34), (.86, .62), (.10, .98), (-.70, .72), (-.92, 0), (-.70, -.72), (.10, -.98), (.86, -.62), (1.00, -.34))


def joint(c, n, i, k, out):
    if i == 0: return DARK, 0
    if i == 3: return SAND * ((.42, .78, .50, .70, .46)[k % 5] if n @ out > .1 else .30), 1   # the pale rim before the next joint
    return (RIDGE * 1.06 if n @ out > .55 else SHELL if n @ out > -.3 else SHELL * .8) * (.9 if i == 4 else 1), 1


for k in range(5):
    a, b = LINE[k], LINE[k + 1]; d = (b - a) / np.linalg.norm(b - a); out = np.array([0, d[2], -d[1]]); r = THICK[k]
    rings = [a + d * LONG[k] * t + np.array([[x * r * q, 0, 0] for _, x in KEEL]) + np.outer([y for y, _ in KEEL], out) * r * q for t, q in ((-.10, .55), (.08, .78), (.50, .94), (.84, 1.10), (.93, 1.12), (1.02, .66))]
    m.shell('Tail' if k % 2 == 0 else 'Tail 2', rings, {claws.TAIL[k]: 1}, lambda c, n, i, k=k, out=out: joint(c, n, min(i, 4), k, out), rough=.0018, caps=(0, 0))
a, b = LINE[5], LINE[6]; d = (b - a) / LONG[5]; out = np.array([0, d[2], -d[1]]); at = lambda t, o: a + d * LONG[5] * t + out * o
m.shell('Sting', tube([at(-.08, 0), at(.06, -.002), at(.26, -.014), at(.46, -.012), at(.64, .014), at(.82, .022), at(1, -.026)], (.040, .066, .080, .070, .040, .021), 6, up=tuple(out)), {'Tail6': 1}, lambda c, n, i: ((SHELL, RUST, AMBER, GLOW, RUST, HOOK)[i], 0), rough=.002)

# pincers: the right one crushes, the left one holds. Built for the left side and turned over
def limb(c, n, i, edge): return (SAND * .50 if i == edge else SHELL if n[1] < .6 else RIDGE) * (.8 if n[1] < -.4 else 1), 1


for s_, k, q in (('.L', 1, .84), ('.R', -1, 1.42)):
    f = np.array([k, 1, 1]); g = q ** .6
    put = lambda part, bone, path, radii, n, tip, paint, wide=1., rough=.002, caps=(0, 0): m.shell(part, [r * f for r in tube(path, radii, n, tip, (0, 1, 0), wide)], {bone + s_: 1}, paint, rough=rough, caps=caps)
    put('Arms', 'Arm', [(.070, .235, .225), (.130, .255, .272), (.235, .290, .345), (.312, .302, .388), (.338, .302, .402), (.352, .300, .412)], [r * g for r in (.036, .044, .050, .060, .062, .040)], 6, False, lambda c, n, i: limb(c, n, i, 3), .88, caps=(0, .006))
    put('Hands', 'Hand', [(.322, .298, .385), (.345, .302, .425), (.372, .288, .500), (.378, .276, .556), (.376, .272, .578), (.374, .270, .592)], [r * g for r in (.036, .054, .062, .060, .060, .038)], 6, False, lambda c, n, i: limb(c, n, i, 3), .92, caps=(0, .004))
    # the palm and its fixed finger, on the inner side; the notches of the edge are made by its width
    x = lambda v: .345 + (v - .345) * (1 + (q - 1) * .55)
    put('Claws', 'Hand', [(.372, .270, .570), (.376, .268, .600), (x(.372), .262, .655), (x(.356), .258, .722), (x(.330), .256, .775), (x(.312), .252, .830), (.302, .249, .885), (.300, .247, .925), (.312, .246, .972)], [r * q for r in (.036, .064, .088, .076, .042, .036, .025, .020)], 7, True,
        lambda c, n, i: ((DARK, SHELL, RIDGE if n[1] > .3 else SHELL, SHELL, SAND * .9, RUST, RUST * .8, HOOK)[i] * (.8 if n[1] < -.4 else 1), i < 5), 1.12)
    put('Fingers', 'Finger', [(x(.384), .258, .690), (x(.410), .254, .730), (x(.418), .250, .795), (x(.398), .249, .850), (x(.376), .248, .900), (.332, .246, .966)], [r * q for r in (.032, .042, .034, .026, .019)], 5, True, lambda c, n, i: ((SHELL, SAND * .62, RUST, RUST * .8, HOOK)[i], i == 1), .95, .0015)

femur = lambda c, n, i: ((SHELL, RIDGE, SAND * .46, DARK)[min(i, 3)] * (.76 if n[1] < -.4 else 1), 1)
shank = lambda c, n, i: ((SHELL, RIDGE, SHELL, RUST, HOOK)[min(i, 4)], i < 4)
claws.limbs(m, J, TOES, ((((-.14, .036), (.10, .046), (.72, .050), (.94, .042)), .020), (((-.06, .032), (.06, .040), (.42, .030), (.52, .025), (.86, .014)), .034)), (femur, shank), (.92, 1., 1.06, 1.16))

rig = claws.Rig(J, LEGS)
anchors = {'Cast.L': ('Hand.L', (.33, .25, .94)), 'Cast.R': ('Hand.R', (-.33, .25, .94)), 'Pincer.L': ('Hand.L', (.33, .25, .90)), 'Pincer.R': ('Hand.R', (-.33, .25, .90)), 'Mouth': ('Hips', (0, .235, .39)), 'Sting': ('Tail6', tuple(LINE[6] + out * -.026)), 'Back': ('Hips', (0, .385, -.02)), 'HeadTop': ('Hips', (0, .45, .22))}
style = claws.Scorpion(.36, walk=(1.75, 16, .60, .24, (.10, .06, -.04, -.02)), run=(2.70, 8, .38, .30, (.16, .10, -.08, -.02)), lift=.85)

# --- its own moves. What the rules measure (body, tail and arms at the hit) is as it was
RAISED = (126, 112, 100, 84, 44, -12)                         # high and drawn back: the warning before the sting
FIN = (152, 128, 104, 70, 24, -26)                            # tail over the sand while the body runs below it


def sand_run(s, t, T):
    """Folds down into the sand, runs below it with the tail out like a fin, breaks out with open pincers and shuts them; then it stands up and shakes the sand off."""
    k = lambda *a: K(t, *a); h = s.size; out, hit = 1.65, 1.75; down = k((0, 0), (.08, .03), (.34, .55), (.60, 1), (1.56, 1), (out, .55), (hit, 0), (T, 0)); dig = k((0, 0), (.08, .8), (.50, 1), (.75, .6), (1.50, .8), (out, .2), (hit, 0), (T, 0)); o = k((0, 0), (1.56, 0), (hit, 1), (2.05, .86), (2.55, 0), (T, 0)); shake = bump(t, 2.10, 2.90); w = sin(tau * 5.5 * t) * shake
    p = claws.s_under(replace(s, under=-.52), .55 * t, dig, down); p.move += [0, h * (.02 * k((0, 0), (1.56, 0), (hit, 1), (1.95, -8), (2.30, 0), (T, 0)) + .04 * shake), h * .72 * o]; b = bump(t, 1.58, hit); p.move[1] += h * .62 * b; p.add(Hips=(5 * o - 34 * b, 5 * w, 13 * w), Abdomen=(-4 * o + 24 * b, -14 * w))
    fin = k((0, 0), (.12, .1), (.60, 1), (1.56, 1), (hit, 0), (T, 0)); claws.tail(p, s, claws.curl(s, (fin, FIN), (.2 * k((0, 0), (1.56, 0), (hit, 1), (2.2, 0), (T, 0)), claws.COIL)), [4 * sin(tau * 2.2 * t - .5 * i) * fin + 1.6 * i * w for i in range(6)])
    f = lambda *a: k(*a); arm = f((0, 0), (.55, -9), (1.52, -9), (out, 16), (hit, 5), (2.1, 6), (2.6, 0), (T, 0)), f((0, 0), (.55, -30), (1.52, -30), (out, 34), (hit, -40), (2.1, -34), (2.6, 0), (T, 0)), 0
    hand = f((0, 0), (.55, -3), (1.52, -3), (out, 6), (hit, 0), (T, 0)), f((0, 0), (.55, 10), (1.52, 10), (out, 4), (hit, 24), (2.1, 20), (2.6, 0), (T, 0)), 0
    claws.arms(p, arm, hand, f((0, 0), (1.52, 0), (out - .03, 40), (hit - .035, 40), (hit + .03, -3), (2.2, -3), (2.5, 10), (T, 0)))
    for leg, m, i, g in claws.each():
        a, b = 2.10 + .05 * i + .08 * g, 2.42 + .05 * i + .08 * g; z = (.44, .30, 0, 0)[i]; q = k((0, 0), (1.56, 0), (hit, 1), (a, 1), (b, 0), (T, 0))
        if i < 2: foot = p.feet[leg]; foot['z'] = foot.get('z', 0) + h * z * q; foot['y'] = foot.get('y', 0) + h * .20 * (bump(t, 1.60, hit + .001) + bump(t, a, b))
    return p


# --- stand, walk, run, pincers, hurt and death, from key poses. Rows of numbers, all counted from the pose in which it was built:
# body (left, up, ahead, in heights of the back), hips and rear (pitch, yaw, roll), arm and hand (up, out, twist), finger, tail (how steep its six joints stand) and side (how far each points to the left)
REST = dict(body=(0, -.10, 0), hips=(-3, 0, 0), rear=(4, 0, 0), armL=(9, -8, 0), handL=(-2, 6, 0), fingerL=(12,), armR=(4, 6, 0), handR=(0, -6, 0), fingerR=(7,), tail=(136, 118, 96, 60, 18, -26), side=(1, 3, 5, 6, 6, 6))
FEET = {'L1': (.10, .16), 'R1': (-.04, -.12), 'L2': (.02, .10), 'R2': (.10, -.04), 'L3': (.08, -.06), 'R3': (0, .06), 'L4': (-.02, -.14), 'R4': (.12, .04)}   # out, ahead: no two alike
ORDER = tuple(FEET)


def put(p, s, q):
    """Channels to a pose."""
    p.move += s.size * np.array(q['body']); p.add(Hips=tuple(q['hips']), Abdomen=tuple(q['rear'])); claws.tail(p, s, q['tail'], q['side'])
    for t, m in (('.L', 1), ('.R', -1)):
        a, h, f = (q[k + t[1]] for k in ('arm', 'hand', 'finger')); p.turns['Arm' + t] = (-a[0], m * a[1], m * a[2]); p.turns['Hand' + t] = (-h[0], m * h[1], m * h[2]); p.turns['Finger' + t] = (0, m * f[0], 0)
    return p


def read(at, keys, t, late=0., whip=0.):
    """Every channel at the time t. late: how much later the rear comes, whip: how much later each joint of the tail comes than the one before it."""
    q = {}
    for c, rest in REST.items():
        row = [(x, k[c]) for x, k in keys if c in k]
        if not row: q[c] = np.array(rest, float); continue
        q[c] = np.array([at(t - whip * i, [(x, (v[i],)) for x, v in row])[0] for i in range(6)]) if c in ('tail', 'side') else at(t - late * (c == 'rear'), row)
    return q


def play(keys, T, steps=(), whip=.03, late=.03, loop=False, feet=FEET, more=None):
    """A clip from key poses. A key names only what it sets, so that nothing has to start or stop together; a clip that does not go round begins and ends at rest.
    steps: (leg, from, to, out, ahead, lift): the foot goes there, counted from its place at rest, and stays."""
    def row(t, r):
        if loop: return ring_of(t / T, *((x / T, v) for x, v in r))
        return KK(t, *r)
    def fn(s, t, _):
        p = put(claws.Pose(), s, read(row, full, t, late, whip)); h = s.size
        for leg in ORDER:
            m = 1 if leg[0] == 'L' else -1; x0, z0 = feet[leg]; x = z = y = 0.
            for w, a, b, out, ahead, lift in steps:
                if w != leg or t <= a: continue
                u = min(1, (t - a) / (b - a)); g = smooth(u); x += (out - x) * g; z += (ahead - z) * g; y = lift * sin(pi * u ** .8) ** 1.1 if u < 1 else 0.
            p.feet[leg] = dict(x=m * h * (x0 + x), y=h * y, z=h * (z0 + z))
        return more(p, s, t) if more else p
    full = list(keys)
    if not loop:                                               # rest at both ends, for the tail so early that its tip arrives too
        for c, v in REST.items():
            mine = [x for x, k in full if c in k]
            if not mine: continue
            end = T - (whip * 5 if c in ('tail', 'side') else late if c == 'rear' else 0)
            if min(mine) > 0: full.append((0., {c: v}))
            if max(mine) < end: full.append((end, {c: v}))
        full.sort(key=lambda k: k[0])
    return fn


def waiting():
    """A trap: for whole seconds nothing moves but the tail, that balances. Then a pincer opens, or the body snaps round to what it felt, and it is still again."""
    T = 6.4; keys = [(0, dict(body=(0, -.10, 0), hips=(-3, 0, 0), rear=(4, 0, 0), side=(1, 3, 5, 6, 6, 6), tail=(136, 118, 96, 60, 18, -26))),
        (.42, dict(fingerR=(7,), armR=(4, 6, 0), handR=(0, -6, 0))), (.52, dict(fingerR=(34,), armR=(7, 12, 0), handR=(3, -8, 0))), (.98, dict(fingerR=(31,))), (1.30, dict(fingerR=(7,), armR=(4, 6, 0), handR=(0, -6, 0))),
        (.90, dict(side=(-3, -7, -12, -15, -16, -16), tail=(138, 122, 100, 62, 18, -26))), (1.62, dict(body=(0, -.10, 0), hips=(-3, 0, 0), rear=(4, 0, 0), armL=(9, -8, 0), handL=(-2, 6, 0), fingerL=(12,))),
        (1.76, dict(body=(.05, -.17, .05), hips=(-1, 11, 2), rear=(6, -9, 0), armL=(14, 4, 0), handL=(0, 0, 0), fingerL=(24,), tail=(128, 108, 88, 54, 14, -30))), (1.95, dict(side=(8, 13, 17, 18, 16, 13), tail=(140, 124, 102, 66, 24, -18))),
        (2.75, dict(body=(.05, -.16, .05), hips=(-1, 11, 2), rear=(6, -8, 0), side=(2, 4, 8, 11, 12, 13))), (2.80, dict(armL=(13, 3, 0), handL=(0, 0, 0), fingerL=(22,))),
        (3.05, dict(armL=(-5, -16, 0), handL=(-7, 12, 0), fingerL=(8,), body=(.03, -.19, .18), hips=(5, 9, 0))), (3.18, dict(armL=(2, -15, 0))), (3.30, dict(armL=(-6, -20, 0))), (3.62, dict(armL=(-5, -24, 0), handL=(-7, 16, 0), body=(.03, -.19, .18), hips=(5, 9, 0))),
        (3.80, dict(armL=(11, -4, 0), handL=(0, 4, 0), fingerL=(28,), body=(.02, -.09, -.04), hips=(-6, 7, 0), rear=(5, -5, 0), tail=(142, 126, 106, 72, 32, -8), side=(-2, -3, -2, 0, 3, 5))),
        (4.55, dict(body=(.02, -.10, -.03), hips=(-5, 6, 0), fingerL=(20,), side=(-6, -9, -10, -8, -5, -2), tail=(139, 122, 101, 66, 24, -20))), (4.66, dict(tail=(130, 106, 80, 44, 2, -48))), (4.84, dict(tail=(139, 121, 100, 64, 22, -20))),
        (5.10, dict(body=(.02, -.10, -.03), hips=(-5, 6, 0), rear=(4, -4, 0))), (5.24, dict(body=(-.05, -.15, .02), hips=(-3, -4, -2), rear=(5, 5, 0), fingerL=(12,), side=(5, 9, 13, 14, 12, 10))), (T - .27, dict(tail=REST['tail'], side=REST['side'])), (T - .05, dict(rear=REST['rear'])), (6.0, dict(body=(-.03, -.13, .01), hips=(-3, -3, -1), armL=(9, -8, 0), handL=(-2, 6, 0)))]
    steps = [('L1', 1.62, 1.75, -.06, -.20, .20), ('R2', 1.66, 1.80, .04, .22, .16), ('R4', 1.71, 1.86, -.02, .16, .12), ('L3', 1.76, 1.90, .06, -.12, .14),
             ('R1', 4.02, 4.30, -.05, .16, .34), ('R1', 4.42, 4.52, -.05, .10, .06), ('L1', 5.10, 5.22, 0, 0, .18), ('R2', 5.14, 5.28, 0, 0, .15), ('R4', 5.20, 5.36, 0, 0, .12), ('L3', 5.25, 5.38, 0, 0, .13), ('R1', 5.72, 5.88, 0, 0, .14)]
    return play(wider(sorted(keys, key=lambda k: k[0]), rest=True, side=1.5), T, steps, whip=.05, late=.04, loop=True), round(T * 30) + 1, True, {}


def wave(spans, S, lifts, keys, whip, late, frames, size=.36):
    """Two rounds of steps in one clip, no leg like another. The body has keys of its own over both."""
    def fn(s, t, T):
        u = t / T; h = s.size; p = put(claws.Pose(), s, read(lambda x, r: ring_of(x, *r), keys, u, late, whip))
        for leg in ORDER:
            m = 1 if leg[0] == 'L' else -1; i = int(leg[1]) - 1; x0, _ = FEET[leg]; z, y, w, _ = tread(u, S, spans[leg], lifts[leg], .8); out = 0. if w is None else sin(pi * w)
            p.feet[leg] = dict(x=m * h * (x0 + (.10, .07, .05, -.06)[i] * out), y=h * y, z=h * z, lean=(9, 4, -3, -9)[i] * out)
        return p
    return fn, frames + 1, True, dict(stride=round(S * size, 4), speed=round(S * size * 30 / frames, 3))


def wider(keys, rest=False, **much):
    """The keys with some channels moved further from their middle, or from the pose at rest."""
    out = [(t, dict(k)) for t, k in keys]
    for c, f in much.items():
        mine = [k for _, k in out if c in k]; mid = np.array(REST[c], float) if rest else np.mean([k[c] for k in mine], 0)
        for k in mine: k[c] = tuple(mid + f * (np.array(k[c]) - mid))
    return out


def spans(S, lands, duty, ahead):
    """lands: when each foot comes down in both rounds; ahead: middle of its way, in heights of the back."""
    return {leg: [(a, a + d, ahead[leg] + S * d / 2) for a, d in zip(q, duty[leg])] for leg, q in lands.items()}


def walking():
    """It mows: both pincers swing over the ground to one side, low and open, while the body turns with them and the tail swings against it; there it waits for a moment, shoves itself ahead, and swings back. To the right it goes further than to the left.
    The steps run from the last leg to the first on each side."""
    S = 4.0; lands = {'L4': (.00, .50), 'L3': (.115, .605), 'L2': (.225, .735), 'L1': (.345, .845), 'R4': (.255, .745), 'R3': (.365, .875), 'R2': (.480, .975), 'R1': (.590, 1.095)}
    duty = {k: q for k, q in zip(lands, ((.32, .30), (.31, .33), (.32, .30), (.29, .31), (.31, .33), (.33, .31), (.30, .32), (.31, .28)))}
    ahead = {'L1': .12, 'R1': .06, 'L2': .10, 'R2': .02, 'L3': -.06, 'R3': -.02, 'L4': -.10, 'R4': -.02}
    lifts = {'L4': (.16, .20), 'L3': (.22, .17), 'L2': (.24, .30), 'L1': (.44, .32), 'R4': (.19, .15), 'R3': (.18, .24), 'R2': (.31, .24), 'R1': (.30, .46)}
    left = dict(body=(.14, -.24, -.08), hips=(4, 15, 7), rear=(2, -20, 0)); right = dict(body=(-.18, -.30, -.12), hips=(6, -19, -9), rear=(2, 24, 0))
    keys = [(.00, left), (.12, left | dict(body=(.12, -.26, -.12), hips=(5, 13, 6))), (.04, dict(armL=(4, 30, 0), handL=(0, 6, 0), fingerL=(34,), armR=(3, -36, 0), handR=(-2, 8, 0), fingerR=(26,))), (.17, dict(armL=(5, 26, 0), armR=(3, -33, 0), fingerR=(22,), fingerL=(30,))),
            (.10, dict(side=(-10, -20, -29, -35, -38, -38), tail=(150, 134, 112, 76, 30, -16))), (.26, dict(body=(.0, .02, .24), hips=(-7, 0, 0), rear=(6, 0, 0))), (.30, dict(armL=(11, -6, 0), handL=(3, 4, 0), armR=(12, -2, 0), handR=(3, -4, 0), fingerR=(8,), fingerL=(4,))), (.31, dict(tail=(126, 102, 76, 40, 0, -44), side=(0, 0, -4, -10, -14, -16))),
            (.42, right), (.60, right | dict(body=(-.16, -.32, -.17), hips=(7, -17, -8))), (.46, dict(armR=(3, 42, 0), handR=(0, 4, 0), fingerR=(46,), armL=(2, -34, 0), handL=(-3, 10, 0), fingerL=(18,))), (.64, dict(armR=(4, 37, 0), fingerR=(40,), armL=(3, -31, 0), fingerL=(14,))),
            (.54, dict(side=(13, 25, 35, 42, 45, 46), tail=(154, 140, 120, 86, 40, -6))), (.73, dict(body=(-.02, -.02, .20), hips=(-6, 1, 0), rear=(6, 0, 0))), (.77, dict(armR=(10, -4, 0), handR=(3, -4, 0), fingerR=(2,), armL=(12, 0, 0), handL=(4, 2, 0), fingerL=(20,))), (.78, dict(tail=(128, 106, 80, 44, 4, -40), side=(0, 2, 6, 12, 16, 18)))]
    return wave(spans(S, lands, duty, ahead), S, lifts, sorted(keys, key=lambda k: k[0]), .04, .05, 37)


def running():
    """A charge: flat to the ground, the tail streams out behind and lashes from side to side, the heavy pincer is held open ahead. It goes in thrusts, one long and one short."""
    S = 5.8; lands = {'L4': (.00, .47), 'L3': (.10, .60), 'L2': (.21, .69), 'L1': (.31, .82), 'R4': (.24, .74), 'R3': (.35, .84), 'R2': (.45, .97), 'R1': (.57, 1.06)}
    duty = {k: q for k, q in zip(lands, ((.215, .20), (.20, .21), (.205, .20), (.19, .205), (.20, .21), (.21, .20), (.20, .195), (.20, .19)))}
    ahead = {'L1': .14, 'R1': .08, 'L2': .10, 'R2': .04, 'L3': -.08, 'R3': -.04, 'L4': -.08, 'R4': -.02}
    lifts = {'L4': (.20, .26), 'L3': (.26, .20), 'L2': (.24, .32), 'L1': (.46, .34), 'R4': (.24, .18), 'R3': (.20, .28), 'R2': (.34, .24), 'R1': (.32, .48)}
    keys = [(.00, dict(body=(.08, -.36, -.06), hips=(5, 9, 4), rear=(-2, -14, 0), tail=(170, 160, 146, 122, 86, 34), side=(8, 14, 20, 24, 26, 26), armR=(2, 2, 0), handR=(-2, 2, 0), fingerR=(30,), armL=(4, -30, 0), handL=(0, 18, 0), fingerL=(3,))),
            (.15, dict(body=(.02, -.06, .22), hips=(-9, 1, -2), armL=(12, -20, 0), armR=(12, -6, 0), handR=(4, 0, 0))), (.18, dict(tail=(156, 138, 114, 78, 34, -14))),
            (.30, dict(body=(-.10, -.38, .00), hips=(6, -10, -6), rear=(2, 17, 0), armR=(0, 8, 0), handR=(-3, -2, 0), fingerR=(44,), side=(-10, -17, -24, -28, -30, -29))), (.38, dict(armL=(2, -33, 0), tail=(176, 168, 156, 134, 98, 46))),
            (.45, dict(body=(-.05, -.18, .10), hips=(-4, -4, 1), fingerR=(24,))), (.57, dict(body=(.10, -.40, -.08), hips=(6, 11, 6), rear=(-2, -18, 0), armL=(5, -24, 0), fingerL=(16,), side=(7, 13, 18, 24, 28, 30), tail=(166, 154, 138, 110, 70, 20))),
            (.71, dict(body=(.00, -.08, .20), hips=(-8, 0, -3), armR=(12, -8, 0), handR=(4, 1, 0), armL=(12, -30, 0), tail=(158, 142, 120, 86, 42, -6))), (.86, dict(body=(-.08, -.34, .02), hips=(5, -8, -3), rear=(3, 12, 0), armR=(2, 5, 0), side=(-5, -9, -12, -13, -13, -12), fingerL=(3,)))]
    return wave(spans(S, lands, duty, ahead), S, lifts, keys, .035, .06, 17)


CLOSE = dict(armL=(7, -38, 0), handL=(0, 22, 0), fingerL=(-3,), armR=(7, -38, 0), handR=(0, 22, 0), fingerR=(-3,))
HELD = dict(body=(0, -.10, .52), hips=(2, 0, 0), rear=(0, 0, 0))


def seizing():
    """Stops dead, sinks back over its hind legs with the heavy pincer cocked far out; then the legs throw all of it forward and the right pincer shuts, the left one a moment later.
    The tail is dragged behind, whips over the head and rises. Two hard pulls at the prey, unlike each other, then it lets go."""
    hit, a, b, T = 14 / 30, 22 / 30, 46 / 30, 2.0
    keys = [(.09, dict(body=(0, -.24, .04), hips=(1, 0, 0), fingerR=(16,), armR=(2, 14, 0), tail=(130, 110, 90, 58, 20, -22))), (.29, dict(body=(-.20, .10, -.84), hips=(-27, -20, 9), rear=(27, 14, 0), armR=(30, 72, 0), handR=(16, 10, 0), fingerR=(54,), armL=(26, 40, 0), handL=(10, 4, 0), fingerL=(36,), tail=(176, 166, 150, 124, 84, 30), side=(5, 11, 16, 20, 20, 20))),
            (.37, dict(body=(-.21, .08, -.90), hips=(-29, -22, 10), rear=(29, 15, 0), armR=(30, 76, 0), handR=(16, 12, 0), fingerR=(56,), armL=(27, 46, 0), handL=(10, 0, 0), fingerL=(46,), tail=(180, 172, 156, 130, 90, 36))),
            (hit, dict(body=(0, .02, .72), hips=(5, 0, 0), rear=(-6, 0, 0), armR=(5, -40, 0), handR=(0, 24, 0), fingerR=(10,), armL=(5, -26, 0), handL=(0, 14, 0), fingerL=(38,), side=(0, 0, 0, 0, 0, 0))), (.50, dict(tail=(104, 80, 56, 20, -20, -62), fingerR=(-3,))),
            (.533, dict(body=(.02, -.14, .79), hips=(11, 4, -3), rear=(-9, -3, 0), armL=(4, -40, 0), handL=(-1, 24, 0), fingerL=(-3,), armR=(3, -41, 0), handR=(-2, 25, 0))), (.612, dict(tail=RAISED)), (.71, dict(rear=(0, 0, 0))), (a, HELD | CLOSE), (.87, HELD | CLOSE | dict(tail=RAISED, side=(0, 0, 0, 0, 0, 0))),
            (.99, dict(body=(.20, -.26, -.08), hips=(-16, 24, 10), rear=(14, -24, 0), armL=(20, -36, 0), armR=(17, -39, 0), side=(8, 16, 24, 30, 32, 33))), (1.09, dict(body=(.18, -.25, -.06), hips=(-15, 23, 9), tail=(138, 128, 118, 102, 62, 6))),
            (1.16, dict(body=(-.02, -.02, .50), hips=(5, -3, 0), rear=(-2, 4, 0), armL=(5, -38, 0), armR=(6, -37, 0))), (1.26, dict(body=(-.14, -.24, .08), hips=(-11, -21, -9), rear=(9, 20, 0), armR=(18, -36, 0), side=(-7, -14, -21, -26, -27, -26))), (1.36, dict(tail=RAISED, side=(0, 0, 0, 0, 0, 0))), (1.51, dict(rear=(0, 0, 0))), (b, HELD | CLOSE | dict(side=(0, 0, 0, 0, 0, 0), tail=RAISED)),
            (1.62, dict(fingerR=(26,), fingerL=(6,), body=(0, -.16, .50), tail=(140, 126, 106, 74, 32, -12))), (1.70, dict(armR=(8, -10, 0), handR=(0, 4, 0), fingerL=(24,))), (1.86, dict(body=(0, -.12, .06), hips=(-5, 0, 0), armL=(11, -4, 0)))]
    steps = [('L1', .08, .22, .06, -.34, .26), ('L1', .33, hit, 0, .44, .24), ('R1', .14, .27, .06, -.16, .20), ('R1', .36, .50, .04, .44, .30), ('L2', .37, .50, 0, .30, .16), ('R2', .39, .53, .02, .30, .18), ('R4', .10, .22, .04, .16, .10), ('L4', .38, .50, 0, .34, .12), ('R4', .41, .53, .02, .42, .12), ('L4', 1.60, 1.74, 0, 0, .12), ('R4', 1.80, 1.94, 0, 0, .10), ('L1', 1.58, 1.72, 0, 0, .20), ('R2', 1.64, 1.76, 0, 0, .15), ('L2', 1.72, 1.86, 0, 0, .14), ('R1', 1.78, 1.94, 0, 0, .24)]
    return play(keys, T, steps, whip=.024, late=.02), 61, False, dict(hits=[.467], by='Pincer.R', hold=[.733, 1.533])


def struck():
    """Knocked back and off its left legs; the tail, that weighs most, flies on over the head. It digs in, and the pincers shut before its face."""
    keys = [(.07, dict(body=(-.30, -.10, -.46), hips=(-17, -14, 17), rear=(12, 18, 0), armR=(26, 34, 0), handR=(10, -6, 0), fingerR=(44,), armL=(4, 30, 0), handL=(8, -16, 0), fingerL=(16,), tail=(112, 82, 52, 14, -26, -62), side=(-8, -14, -20, -24, -26, -26))),
            (.20, dict(body=(-.38, -.44, -.52), hips=(-4, -16, 13), rear=(6, 12, 0), armR=(18, 22, 0), armL=(20, 16, 0), fingerL=(40,), tail=(156, 140, 122, 88, 42, -4), side=(6, 12, 20, 26, 30, 32))),
            (.36, dict(body=(-.20, -.34, -.34), hips=(5, -5, -5), rear=(3, -5, 0), armR=(9, -34, 0), handR=(3, 18, 0), fingerR=(0,), armL=(11, -30, 0), handL=(2, 16, 0), fingerL=(2,), side=(-4, -6, -8, -8, -6, -4))), (.50, dict(body=(-.06, -.20, -.10), armR=(7, -28, 0), armL=(9, -26, 0)))]
    steps = [('L1', .02, .15, -.10, -.42, .44), ('L2', .04, .19, -.16, -.30, .30), ('R3', .08, .20, .14, -.24, .16), ('R4', .12, .24, .16, -.30, .16), ('L3', .18, .28, .05, -.16, .12), ('R1', .26, .38, .10, -.20, .22), ('L2', .40, .52, 0, 0, .16), ('R4', .44, .58, 0, 0, .12), ('L1', .50, .64, 0, 0, .20), ('R1', .54, .68, 0, 0, .14), ('R3', .52, .64, 0, 0, .10), ('L3', .56, .68, 0, 0, .10)]
    return play(keys, .8, steps, whip=.018, late=.02), 25, False, {}


LIE, LIMP = (193, 185, 181, 179, 178, 183), (-16, -36, -48, -44, -24, 8)   # the dead tail trails behind, no longer bent over the back
def dying():
    """The tail stabs once more, at nothing. The left legs give way and the body slams down on that side; the right ones lift it a last time, and that fails too. The tail falls down behind joint by joint, the legs draw in unevenly, and long after the rest the sting jerks."""
    T = 2.6; keys = [(.08, dict(body=(-.08, .04, -.30), hips=(-14, -8, 6), rear=(12, 6, 0), armR=(24, 24, 0), fingerR=(40,), armL=(16, 30, 0), fingerL=(34,), tail=(154, 140, 122, 94, 52, 2))),
        (.26, dict(body=(-.02, .02, -.24), hips=(-9, -4, 2), armL=(18, 26, 0))), (.30, dict(tail=(74, 52, 30, 4, -20, -58), side=(4, 8, 10, 12, 12, 12))), (.40, dict(tail=(84, 62, 42, 14, -14, -50), body=(.06, -.10, .20), hips=(7, 4, 0), rear=(-4, -4, 0))),
        (.56, dict(body=(.12, -.62, .08), hips=(5, 2, -14), rear=(-3, 8, 0), armL=(0, -4, 0), handL=(0, 14, 0), fingerL=(10,), armR=(12, 4, 0), handR=(2, -14, 0), fingerR=(22,))), (.64, dict(body=(.12, -.55, .06), hips=(1, 0, -10), armR=(-3, -2, 0))), (.72, dict(body=(.12, -.62, .04), hips=(2, -1, -12), tail=(150, 122, 92, 54, 14, -30), side=(4, 6, 6, 4, 2, 0))),
        (.92, dict(body=(.10, -.60, .02), hips=(1, -2, -11))), (1.14, dict(body=(.04, -.34, .10), hips=(-7, -7, -7), armR=(6, -4, 0), handR=(0, -20, 0), fingerR=(9,), tail=(142, 118, 96, 64, 26, -14), side=(0, -2, -4, -6, -8, -8))), (1.24, dict(body=(.03, -.33, .10), hips=(-7, -8, -5))),
        (1.40, dict(body=(-.12, -.41, -.08), hips=(3, -10, -2), rear=(2, 10, 0), armR=(-3, -10, 0), handR=(-1, 8, 0), armL=(-3, -26, 0), handL=(-1, -28, 0), fingerL=(14,))), (1.48, dict(hips=(-1, -10, -4))), (1.60, dict(body=(-.12, -.41, -.10), hips=(.6, -10, -3), rear=(0, 9, 0), armR=(-3, -10, 0), fingerR=(14,), tail=LIE, side=LIMP)),
        (2.02, dict(tail=LIE)), (2.10, dict(tail=(193, 183, 174, 160, 140, 112), side=(-16, -33, -40, -30, -8, 14), handR=(-1, 8, 0), fingerR=(14,))), (2.18, dict(fingerR=(26,))), (2.24, dict(tail=LIE, side=LIMP)), (T, dict(body=(-.12, -.41, -.10), hips=(.6, -10, -3), rear=(0, 9, 0), armL=(-3, -26, 0), handL=(-1, -28, 0), fingerL=(14,), armR=(-3, -10, 0), handR=(-1, 8, 0), fingerR=(14,), tail=LIE, side=LIMP))]
    # when each leg gives way, and when it has drawn in
    ends = {'L1': (.42, 1.30), 'L2': (.40, .95), 'L3': (.46, 1.12), 'L4': (.62, 1.62), 'R3': (1.26, 1.78), 'R1': (1.30, 2.02), 'R4': (1.34, 1.90), 'R2': (1.28, 1.66)}
    def legs(p, s, t):
        p.floor = smooth((t - .46) / .12) * 1
        for leg, m, i, g in claws.each():
            a, b = ends[leg]; q = smooth((t - a) / (b - a)); f, l, k_, _ = claws.drawn(i, q); d = (i * 3 + 5 * g) % 4 - 1.5; kick = 0.
            if leg == 'R2': kick = 34 * bump(t, 2.14, 2.52)
            if leg == 'L4': kick = 16 * bump(t, 1.70, 1.96)
            if leg == 'L2': kick = 22 * bump(t, 1.02, 1.34)
            p.limp[leg] = (min(1., 2.6 * q), (f + 5 * d, l + 6 * d * q + kick, k_ - 3 * abs(d) * q + 1.6 * kick, 1)); 
            if q > 0: p.feet[leg]['y'] = max(p.feet[leg]['y'], 1e-5)
        return p
    steps = [('L1', .04, .16, .05, -.20, .30), ('R1', .06, .20, .08, -.14, .24), ('R2', .28, .40, .10, .10, .14), ('R1', .98, 1.10, .16, .10, .16)]
    return play(keys, T, steps, whip=.05, late=.04, more=legs), round(T * 30) + 1, False, {}


BURIED = dict(body=(0, -1.667, 0), hips=(0, 0, 0), rear=(0, 0, 0), armL=(-6, -26, 0), handL=(-2, 10, 0), fingerL=(4,), armR=(-6, -26, 0), handR=(-2, 10, 0), fingerR=(4,), tail=(180, 180, 180, 180, 180, 180), side=(0, 0, 0, 0, 0, 0))   # style.under below the ground


def stinging():
    """It begins as catching holds: prey in the pincers, tail high. It drags the prey up against itself and leans back, then the tail cracks over the head like a whip; only then the pincers let go.
    The sting stays in, the body shoves twice after it; it tears itself loose backwards, and the tail flies up."""
    hit, T = 15 / 30, 1.3; shut = HELD | CLOSE
    keys = [(0, shut | dict(tail=RAISED, side=(0, 0, 0, 0, 0, 0))), (.22, dict(body=(-.08, .02, .14), hips=(-19, -8, -5), rear=(19, 6, 0), armL=(20, -37, 0), armR=(18, -38, 0), tail=(158, 146, 132, 116, 78, 24), side=(-4, -8, -12, -15, -16, -16))), (.36, dict(body=(-.08, .0, .08), hips=(-21, -9, -5), rear=(21, 7, 0), armL=(20, -38, 0), armR=(18, -38, 0), tail=(164, 154, 140, 124, 86, 30), side=(-4, -9, -13, -16, -17, -17))),
            (hit - .045, dict(tail=claws.OVER, side=(0, 0, 0, 0, 0, 0))), (hit, dict(body=(0, .16, .82), hips=(13, 0, 0), rear=(7, 0, 0)) | CLOSE), (hit + .045, dict(tail=claws.OVER, side=(0, 0, 0, 0, 0, 0))),
            (.57, dict(body=(.02, -.06, .70), hips=(5, 3, 2), rear=(2, 0, 0), armR=(10, 8, 0), handR=(4, 4, 0), fingerR=(44,), armL=(9, 2, 0), handL=(3, 4, 0), fingerL=(38,))), (.65, dict(body=(-.02, .14, .92), hips=(17, -3, -2), rear=(3, 0, 0), tail=(56, 38, 16, -6, -14, -40))), (.71, dict(body=(0, .02, .76), hips=(8, 0, 0))), (.78, dict(body=(0, .16, .90), hips=(18, 2, 1), armR=(12, 22, 0), armL=(10, 20, 0), tail=(54, 36, 14, -8, -16, -38), side=(0, 0, 0, 0, 0, 0))),
            (.90, dict(body=(.06, -.28, .02), hips=(-12, 9, 3), rear=(12, -8, 0), fingerR=(20,), fingerL=(24,))), (.96, dict(tail=(162, 150, 134, 108, 70, 26), side=(4, 10, 17, 22, 24, 25))), (1.08, dict(body=(.0, -.05, -.06), hips=(-5, -2, 0), armR=(8, 2, 0), armL=(11, -10, 0), fingerR=(5,), fingerL=(9,)))]
    old = {'L1': (0, .44), 'R1': (.04, .44), 'L2': (0, .30), 'R2': (.02, .30), 'R4': (.02, .42), 'L4': (0, .34)}
    steps = [(k, -.2, -.1, x, z, 0.) for k, (x, z) in old.items()] + [('L1', .37, hit - .01, .02, .56, .26), ('R1', .39, hit, .06, .50, .24), ('L2', .40, hit, 0, .42, .16), ('L3', .84, .96, 0, -.10, .10), ('L1', .80, .93, 0, -.08, .22), ('R1', .84, .98, 0, -.06, .28), ('R2', .82, .96, 0, 0, .16), ('L2', .88, 1.02, 0, 0, .15), ('R4', .92, 1.04, 0, 0, .10), ('L4', .96, 1.08, 0, 0, .10), ('L1', 1.06, 1.18, 0, 0, .10), ('R1', 1.10, 1.22, 0, 0, .10), ('L3', 1.08, 1.18, 0, 0, .07)]
    return play(keys, T, steps, whip=.009, late=.0), 40, False, dict(hits=[.5], by='Sting')


def tearing():
    """The left pincer nails the prey to the ground, the right one takes hold and the whole body wrenches back and round until a piece comes off, that goes to the mouth. Twice, unlike each other; then the tail shoots up: was there something? and it goes on."""
    T = 5.4; over = dict(armL=(4, -30, 0), handL=(-3, 14, 0), fingerL=(2,)); down = dict(body=(.04, -.34, .16), hips=(10, 4, 3), rear=(-8, -4, 0)); eat = lambda q=0: dict(armR=(10, -34, 0), handR=(12, -40 - q, 0))
    keys = [(0, down | over | dict(armR=(5, -14, 0), handR=(-2, 4, 0), fingerR=(26,), tail=(142, 126, 104, 66, 22, -22), side=(3, 7, 10, 12, 12, 12))), (.12, dict(armR=(4, -26, 0), handR=(-3, 12, 0), fingerR=(-2,))), (.30, dict(body=(-.02, -.30, .02), hips=(4, -5, -3))), (.46, dict(body=(.02, -.32, .10), hips=(7, 0, 0))), (.52, dict(armR=(4, -26, 0), side=(6, 12, 16, 18, 18, 17))),
            (.66, dict(body=(-.16, -.16, -.34), hips=(-8, -20, -9), rear=(12, 18, 0), armR=(12, 8, 0), handR=(6, -4, 0), fingerR=(-2,), armL=(2, -36, 0), handL=(-2, 22, 0))), (.74, dict(side=(-8, -16, -24, -30, -32, -32), tail=(158, 144, 124, 88, 40, -8))), (.92, dict(body=(-.12, -.22, -.24), hips=(-4, -15, -6), rear=(8, 13, 0), armR=(12, 6, 0))), (1.12, eat() | dict(fingerR=(-2,), body=(-.06, -.26, -.10), hips=(2, -7, -2), rear=(0, 6, 0), armL=(0, -34, 0))),
            (1.28, dict(handR=(9, -36, 0))), (1.42, dict(handR=(13, -46, 0), hips=(5, -8, -2))), (1.56, dict(handR=(9, -36, 0), hips=(2, -7, -2))), (1.72, dict(handR=(13, -46, 0), hips=(5, -8, -2), side=(-2, -4, -5, -5, -4, -3))), (1.90, dict(armR=(8, -20, 0), handR=(6, -20, 0), fingerR=(20,))),
            (2.16, down | over | dict(armR=(4, -20, 0), handR=(-3, 8, 0), fingerR=(28,))), (2.26, dict(fingerR=(-2,))), (2.44, dict(body=(.18, -.20, -.18), hips=(-4, 16, 8), rear=(6, -14, 0), armR=(8, -10, 0), handR=(4, 6, 0))), (2.52, dict(side=(8, 16, 22, 26, 27, 26), tail=(152, 138, 118, 82, 36, -10))), (2.58, dict(body=(.10, -.32, .10), hips=(8, 8, 3), rear=(-4, -6, 0), armR=(5, -22, 0))), (2.74, dict(body=(.04, -.12, -.42), hips=(-14, 3, 2), rear=(16, -4, 0), armR=(16, 2, 0), handR=(8, 0, 0))), (2.82, dict(tail=(166, 154, 136, 104, 58, 8))),
            (3.06, eat(4) | dict(body=(.02, -.22, -.14), hips=(0, 2, 0), rear=(2, 0, 0))), (3.22, dict(handR=(9, -38, 0))), (3.38, dict(handR=(13, -48, 0))), (3.52, dict(handR=(12, -46, 0), body=(.02, -.24, -.12), hips=(1, 2, 0), tail=(144, 128, 106, 68, 24, -20), side=(4, 6, 8, 9, 9, 9))),
            (3.62, dict(body=(-.04, -.04, -.14), hips=(-10, -14, 0), rear=(8, 12, 0), armL=(14, 6, 0), handL=(4, 2, 0), fingerL=(34,), handR=(12, -44, 0))), (3.70, dict(tail=(122, 96, 72, 44, 14, -30), side=(-6, -10, -12, -13, -13, -12))), (4.40, dict(body=(-.04, -.05, -.14), hips=(-9, -13, 0), rear=(8, 11, 0), armL=(13, 5, 0), handL=(4, 2, 0), fingerL=(30,), tail=(123, 98, 74, 46, 16, -28), side=(-6, -10, -12, -13, -13, -12))),
            (4.50, dict(handR=(10, -36, 0))), (4.62, dict(handR=(13, -48, 0))), (4.74, dict(handR=(10, -38, 0), fingerR=(-2,), armR=(10, -34, 0))), (4.92, over | dict(body=(.0, -.28, .06), hips=(6, -2, 0), rear=(-4, 0, 0)))]
    steps = [('R1', .58, .72, .06, -.30, .24), ('R4', .62, .74, .06, -.20, .12), ('L4', .64, .78, -.02, -.14, .12), ('R1', 1.90, 2.10, 0, 0, .20), ('R4', 1.98, 2.12, 0, 0, .10), ('L4', 2.02, 2.16, 0, 0, .10), ('L3', 2.38, 2.50, .06, -.16, .12), ('L2', 2.68, 2.82, 0, -.18, .16), ('L3', 3.00, 3.14, 0, 0, .10), ('L2', 4.80, 4.94, 0, 0, .14), ('L1', 3.55, 3.66, -.04, .12, .22), ('L1', 4.78, 4.92, 0, 0, .18)]
    return play(sorted(keys, key=lambda k: k[0]), T, steps, whip=.03, late=.03, loop=True), round(T * 30) + 1, True, {}


def threatening():
    """Reared up over its hind legs, pincers far out and high, the tail bent over all of it and trembling. It sways from one side to the other, and at each turn one pincer snaps."""
    T = 2.4; up = lambda x: dict(body=(x * .16, .06, -.30), hips=(-24, x * 9, x * 6), rear=(25, -x * 9, 0))
    keys = [(0, up(1)), (.35, up(.9)), (.06, dict(armL=(38, 34, 0), handL=(12, -4, 0), fingerL=(44,), armR=(24, 44, 0), handR=(8, 2, 0), fingerR=(30,))), (.16, dict(fingerL=(-2,), handL=(8, 4, 0))), (.30, dict(fingerL=(40,), handL=(12, -4, 0))), (.12, dict(side=(-6, -12, -16, -18, -18, -18), tail=(118, 92, 70, 46, 16, -34))), (.66, dict(body=(0, -.04, -.22), hips=(-20, 0, 0), rear=(20, 0, 0), tail=(126, 102, 80, 56, 24, -24))),
            (1.10, up(-1.15)), (1.52, up(-1.)), (1.16, dict(armR=(40, 36, 0), handR=(12, -2, 0), fingerR=(50,), armL=(24, 42, 0), handL=(8, 2, 0), fingerL=(28,))), (1.28, dict(fingerR=(-2,), handR=(8, 6, 0))), (1.36, dict(fingerR=(36,))), (1.46, dict(fingerR=(-2,))), (1.62, dict(fingerR=(42,), handR=(12, -2, 0))), (1.24, dict(side=(7, 14, 19, 22, 22, 22), tail=(116, 90, 66, 42, 12, -38))), (1.86, dict(body=(0, -.05, -.22), hips=(-20, 0, 0), rear=(20, 0, 0), tail=(126, 102, 80, 56, 24, -24)))]
    def shiver(p, s, t): w = sin(tau * 10 * t / T * 2.4); p.set['Tail5'] = p.set['Tail5'] @ claws.rx(3 * w); p.set['Tail6'] = p.set['Tail6'] @ claws.rx(5 * w); return p
    return play(sorted(keys, key=lambda k: k[0]), T, [], whip=.02, late=.03, loop=True, more=shiver, feet={k: (x + .06, z + (.10, .04, -.06, -.14)[int(k[1]) - 1]) for k, (x, z) in FEET.items()}), round(T * 30) + 1, True, {}


def springing():
    """It coils up, tail and all, over its hind legs and shoots off flat, all eight legs thrown out; the tail is left behind, and when the body slams down on its breast, the tail comes over the head."""
    T = 1.1; keys = [(.19, dict(body=(0, -.36, -.40), hips=(-10, 0, 0), rear=(12, 0, 0), armL=(4, -30, 0), handL=(0, 18, 0), fingerL=(0,), armR=(4, -26, 0), handR=(0, 14, 0), fingerR=(0,), tail=(172, 160, 142, 112, 66, 14))), (.24, dict(body=(0, -.38, -.42))),
        (.31, dict(body=(0, .22, .30), hips=(-26, 0, 0), rear=(16, 0, 0))), (.36, dict(tail=(196, 190, 184, 176, 160, 130), armL=(24, 34, 0), handL=(8, -4, 0), fingerL=(46,), armR=(22, 42, 0), handR=(8, -6, 0), fingerR=(50,))), (.45, dict(body=(0, s_lift, .36), hips=(-4, 4, 5), rear=(2, -4, 0))), (.57, dict(body=(0, .18, .24), hips=(14, 3, 3), rear=(-12, 0, 0), tail=(168, 158, 144, 124, 94, 50))),
        (.68, dict(body=(.02, -.50, .30), hips=(7, 2, -3), rear=(-6, 0, 0), armL=(6, 20, 0), armR=(6, 26, 0), handL=(0, 6, 0), handR=(0, 6, 0), fingerL=(20,), fingerR=(24,))), (.76, dict(tail=(96, 70, 44, 10, -24, -62), body=(.0, -.46, .24), hips=(3, 0, 0))), (.92, dict(body=(0, .0, -.06), hips=(-8, 0, 0), rear=(8, 0, 0), tail=(148, 132, 110, 72, 28, -16), armL=(14, -8, 0), armR=(10, 4, 0)))]
    def legs(p, s, t): was = p.feet; p.feet = {}; claws.air_legs(p, s, t, off0=.27, on0=.60, ways=((26, 14, 26), (12, 18, 20), (-16, 18, 20), (-34, 12, 26))); p.feet = {k: v | p.feet[k] for k, v in was.items()}; return p
    fn = play(keys, T, [], whip=.012, late=.02, more=legs); return fn, 34, False, dict(air=[.3, .6])


s_lift = .85
def hauled():
    """The tail wakes first: it lifts off the ground, falls, and is thrown over the back so hard that it pulls the body with it. The right legs find the ground and tip it to the left, then the left ones; it shoots up too high and sinks into its stance."""
    T = 1.7; dead = dict(body=(-.12, -.41, -.10), hips=(.6, -10, -3), rear=(0, 9, 0), armL=(-3, -26, 0), handL=(-1, -28, 0), fingerL=(14,), armR=(-3, -10, 0), handR=(-1, 8, 0), fingerR=(14,), tail=LIE, side=LIMP)
    keys = [(0, dead), (.10, dead), (.22, dict(tail=(196, 184, 170, 150, 124, 96), side=(-12, -26, -30, -22, -8, 8))), (.34, dict(tail=LIE, side=(-8, -18, -24, -22, -14, 0), fingerR=(30,), hips=(.6, -9, -3))), (.60, dict(tail=(138, 104, 70, 32, -10, -52), side=(4, 8, 10, 10, 8, 6), body=(-.12, -.40, -.08), hips=(2, -8, -3), rear=(-2, 6, 0), armL=(-3, -24, 0), handL=(-1, -20, 0))),
            (.78, dict(body=(.12, -.20, -.10), hips=(-9, -2, 16), rear=(8, 2, 0), armR=(20, 22, 0), handR=(8, 0, 0), fingerR=(40,), tail=(152, 136, 114, 78, 32, -14))), (.98, dict(body=(-.06, -.14, .06), hips=(-2, 4, -11), rear=(4, -4, 0), armL=(18, 14, 0), handL=(4, 0, 0), fingerL=(30,), armR=(6, 6, 0), side=(-8, -14, -18, -20, -20, -18))), (1.18, dict(body=(0, .10, .04), hips=(-6, 0, 2), tail=(126, 104, 80, 46, 8, -36), fingerR=(3,), fingerL=(4,))), (1.38, dict(body=(0, -.18, -.02), hips=(-1, 0, 0), side=(4, 8, 10, 11, 11, 10)))]
    back = {'R2': (.44, .66), 'R3': (.50, .70), 'R1': (.54, .76), 'R4': (.48, .72), 'L2': (.70, .90), 'L4': (.66, .88), 'L1': (.76, .98), 'L3': (.72, .92)}
    def legs(p, s, t):
        p.floor = 1 - smooth((t - .52) / .16)
        for leg, m, i, g in claws.each():
            a, b = back[leg]; q = 1 - smooth((t - a) / (b - a)); f, l, k_, _ = claws.drawn(i, q); d = (i * 3 + 5 * g) % 4 - 1.5; kick = 18 * bump(t, .16 + .03 * i, .40 + .02 * i) if leg in ('R2', 'L4', 'R3') else 0.
            p.limp[leg] = (min(1., 2.2 * q), (f + 5 * d, l + 6 * d * q + kick, k_ - 3 * abs(d) * q + kick, 1)); p.feet[leg]['y'] = max(p.feet[leg]['y'], s.size * .18 * bump(t, a, b) + 1e-5 * (q > 0))
        return p
    return play(keys, T, [], whip=.03, late=.03, more=legs), 52, False, {}


def shovels(p, s, t, dig, down, hz=4.4):
    """The legs throw sand out to the sides and sink with the body."""
    h = s.size
    for leg, m, i, g in claws.each():
        c = tau * (hz * t + .5 * g + .17 * i); f = p.feet[leg]; f |= dict(carry=smooth(down * 1.6), y=f['y'] + h * .24 * dig * (.5 - .5 * cos(c)) + 1e-5 * (down > 0) - .04 * down, x=f['x'] - m * h * .55 * down + m * h * .20 * dig * sin(c), z=f['z'] + h * (-.05, 0, 0, .05)[i] * down)
    return p


def digging():
    """Head first: the pincers shovel left, right, left, the nose bores in after them with the tail standing high over it; then the tail is pulled down like a rope, and the sting goes last."""
    T = 1.5; scoop = lambda x: dict(armL=(-6 if x > 0 else 8, 26 * x - 6, 0), handL=(-4, 8, 0), fingerL=(30 if x > 0 else 6,), armR=(8 if x > 0 else -6, -26 * x - 6, 0), handR=(-4, 8, 0), fingerR=(6 if x > 0 else 30,))
    keys = [(.12, dict(body=(0, .02, -.16), hips=(-10, 0, 0), armL=(20, 12, 0), armR=(18, 16, 0), fingerL=(34,), fingerR=(38,), tail=(130, 108, 86, 54, 14, -30))), (.24, dict(body=(.04, -.34, .16), hips=(17, 0, 0), rear=(-10, 0, 0)) | scoop(0)), (.38, dict(body=(.10, -.44, .16), hips=(19, 13, 6), rear=(-12, -10, 0), side=(-6, -10, -12, -13, -13, -12)) | scoop(1)), (.56, dict(body=(-.12, -.62, .14), hips=(22, -15, -8), rear=(-12, 12, 0), side=(8, 14, 18, 20, 20, 19), tail=(108, 88, 74, 60, 42, 16)) | scoop(-1.1)),
            (.76, dict(body=(.08, -.92, .10), hips=(20, 11, 6), rear=(-8, -8, 0), side=(-6, -12, -16, -18, -18, -17), tail=(98, 86, 80, 74, 64, 48)) | scoop(1)), (.98, dict(body=(-.04, -1.26, .05), hips=(11, -7, -4), rear=(-2, 5, 0), side=(5, 9, 12, 13, 13, 12), tail=(122, 104, 92, 84, 76, 64)) | scoop(-.6)), (1.20, dict(body=(0, -1.56, 0), hips=(3, 2, 0), tail=(168, 146, 122, 102, 90, 78))), (1.33, BURIED), (1.5, BURIED)]
    return play(keys, T, [], whip=.02, late=.03, more=lambda p, s, t: shovels(p, s, t, KK(t, (0, (0,)), (.24, (1,)), (1.0, (.9,)), (1.35, (0,)))[0], KK(t, (0, (0,)), (.24, (.10,)), (.75, (.45,)), (1.33, (1,)))[0])), 46, False, dict(rise=-.6)


def breaking():
    """One pincer stands in the air, then the other; they press down, the body bursts out nose up, drops, and shakes off the sand from the head to the sting."""
    T = 1.3; keys = [(0, BURIED), (.13, dict(body=(-.04, -1.38, -.10), hips=(-14, -8, 0), armR=(64, 4, 0), handR=(16, 0, 0), fingerR=(46,))), (.21, dict(fingerR=(4,), armR=(62, 8, 0))), (.26, dict(armL=(62, 6, 0), handL=(16, 0, 0), fingerL=(44,), body=(0, -1.26, -.10), hips=(-20, 4, 0))), (.36, dict(body=(0, -1.20, -.08), hips=(-24, 0, 0), rear=(8, 0, 0), armR=(30, 40, 0), armL=(34, 36, 0), tail=(180, 180, 180, 178, 172, 160))),
        (.52, dict(body=(0, .16, .20), hips=(-30, 0, 0), rear=(26, 0, 0), armR=(26, 46, 0), handR=(8, 0, 0), fingerR=(52,), armL=(28, 44, 0), handL=(8, 0, 0), fingerL=(48,), tail=(190, 182, 172, 150, 120, 80))), (.66, dict(body=(0, -.40, .16), hips=(6, 0, 0), rear=(-6, 0, 0), armR=(-3, 10, 0), handR=(-2, 4, 0), armL=(-3, 6, 0), handL=(-2, 4, 0), fingerR=(12,), fingerL=(12,), tail=(140, 118, 92, 54, 8, -40))), (.80, dict(body=(.04, -.02, 0), hips=(-5, 0, 0), rear=(6, 0, 0))), (1.10, dict(body=(0, -.12, 0), hips=(-3, 0, 0)))]
    def shake(p, s, t):
        for i, k in enumerate(('Hips', 'Abdomen')): w = sin(tau * 7 * (t - .05 * i)) * bump(t, .74 + .05 * i, 1.14 + .05 * i); a = p.turns[k]; p.turns[k] = (a[0], a[1] + (4, -9)[i] * w, a[2] + (13, 4)[i] * w)
        for i, k in enumerate(claws.TAIL): w = sin(tau * 7 * (t - .10 - .03 * i)) * bump(t, .84 + .02 * i, 1.20 + .015 * i); p.set[k] = p.set[k] @ claws.ry(6 * w)
        return shovels(p, s, t, KK(t, (0, (0,)), (.30, (.4,)), (.46, (1,)), (.62, (0,)))[0], KK(t, (0, (1,)), (.36, (.80,)), (.52, (.05,)), (.60, (0,)))[0])
    return play(keys, T, [], whip=.015, late=.03, more=shake), 40, False, dict(rise=-.6)


def led(entry):
    """The sand run is written on the stance in which the rig was built; it is taken over from the one above and given back to it. The feet take small steps on the way."""
    fn, n, *more = entry
    def go(s, t, T):
        p = fn(s, t, T); old = claws.stand(lambda *a: claws.tail(q := claws.Pose(), s, s.tail) or q)(s, 0, 1); new = put(claws.Pose(), s, {c: np.array(v, float) for c, v in REST.items()}); h = s.size; w = max(smooth(1 - t / .26), smooth(1 - (T - t) / .30))
        if not w: return p
        p.move += w * new.move
        for k, v in new.turns.items(): p.turns[k] = tuple(np.array(p.turns.get(k, (0, 0, 0)), float) + w * np.array(v))
        for k in p.set: p.set[k] = p.set[k] @ claws.between(np.eye(3), old.set[k].T @ new.set[k], w)
        for leg, m, i, g in claws.each():
            x, z = FEET[leg]; f = p.feet[leg]; f['x'] = f.get('x', 0) + w * (m * h * x - old.feet[leg]['x']); f['z'] = f.get('z', 0) + w * (h * z - old.feet[leg]['z']); f['y'] = f.get('y', 0) + h * .10 * (4 * w * (1 - w)) ** 2 * (1 + .3 * g)
        return p
    return go, n, *more


table = lambda s: {'Standing': waiting(), 'Eating': tearing(), 'Walking': walking(), 'Running': running(), 'Leaping': springing(), 'Striking': seizing(), 'Casting': threatening(), 'Hurt': struck(), 'Falling': dying(), 'Rising': hauled(), 'Sting': stinging(), 'Dig': digging(), 'Emerge': breaking(),
         'Dash': led((claws.stand(sand_run), 91, False, dict(air=[.6, 1.75], hits=[1.75], by='Pincer.R')))}
claws.build(HERE, 'scorpion', m, rig, table, style, anchors, dict(height=1.0, shoulder=.38, radius=.50, mass=45), held=('Tail', 'Tail 2', 'Sting', 'Claws', 'Fingers', 'Spines'))
