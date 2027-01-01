"""Crab. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Shell broader than long with a toothed front edge, flat bent legs to both sides, two claws before the face, the right one much larger, eyes on short stalks."""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import claws
import many
from shape import Model, color, ring, tube

RED, DARK, RIM, PALE, CREAM = color(138, 62, 42), color(66, 44, 40), color(186, 128, 84), color(176, 154, 120), color(186, 170, 138)
TIP, EYE = color(56, 44, 39), color(22, 18, 17)

J = {'Hips': (None, (0, .22, 0)), 'Head': ('Hips', (0, .25, .16))}
for s, x in (('.L', 1), ('.R', -1)): J |= {'Arm' + s: ('Hips', (x * .150, .215, .135)), 'Hand' + s: ('Arm' + s, (x * .300, .240, .225)), 'Finger' + s: ('Hand' + s, (x * .275, .235, .375))}
TOES = ((.52, .27), (.62, .09), (.60, -.12), (.47, -.31))
LEGS = claws.legs(J, [((.175, .205, .085), TOES[0], (.50, .315)), ((.190, .205, .025), TOES[1], (.50, .335)), ((.185, .205, -.045), TOES[2], (.50, .325)), ((.150, .205, -.110), TOES[3], (.48, .290))])

m = Model(23)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)
EDGE = ((0, 0), (.03, .36), (.13, .74), (.40, 1), (.62, .84), (.93, .42), (1, 0))


def shell(c, n, i):
    """Darker in the middle and along the grooves, worn at the rim, pale below."""
    if n[1] < -.12: return (PALE if abs(c[0]) > .10 else CREAM * .95), 0
    far = np.hypot(c[0] / .36, (c[2] + .01) / .20)
    if abs(c[0]) < (.22 if .005 < c[2] < .085 else .11 if -.165 < c[2] < .15 else 0): return RED * .38 + DARK * .62, 1
    return (RED * .92 if far < .80 else RIM * .96), 1


m.shell('Shell', [ring((z, a), (z, b), w, EDGE) for z, a, b, w in ((-.200, .258, .185, .130), (-.162, .300, .158, .225), (-.085, .334, .144, .305), (.005, .350, .142, .350), (.080, .342, .148, .358), (.145, .316, .166, .275), (.190, .288, .200, .150))], {'Hips': 1}, shell, rough=.005, caps=(.006, .004))
for x, z, dx, dz, size in ((.352, .060, 1., .30, .098), (.318, .118, .75, .65, .074), (.250, .152, .45, .9, .062)):
    many.tuft(m, 'Teeth', (x - .016, .252, z), np.array([dx, .10, dz]) * size, (0, 1, 0), size * 1.05, 'Hips', RIM * .95)
m.shell('Eyes', tube([(.056, .262, .165), (.070, .315, .200), (.080, .362, .216), (.084, .398, .220)], (.020, .015, .032, .022), 5, False, (0, 0, 1)), {'Head': 1}, lambda c, n, i: (RIM if i == 0 else EYE, 0), mirror=True, caps=(0, .004))
m.shell('Mouth', [ring((z, a), (z, b), w, ((0, 0), (.1, .8), (.6, 1), (1, 0))) for z, a, b, w in ((.150, .250, .165, .075), (.196, .248, .172, .070), (.214, .236, .186, .050))], {'Head': 1}, lambda c, n, i: (PALE * (.86 if abs(c[0]) < .03 else .72), 0), rough=.002)


def claw(m_, k, up, broad=.74):
    """One arm. k: size of the hand about its joint; up: how high it is for its length."""
    s = '.L' if m_ > 0 else '.R'; H = np.array([.300, .240, .225]); put = lambda pts: [(m_ * x, y, z) for x, y, z in (H + (np.array(pts) - H) * k)]; X = lambda pts: [(m_ * x, y, z) for x, y, z in pts]
    hide = lambda c, n, i: ((DARK, RED, RIM)[min(i, 2)] if n[1] > -.35 else PALE * .85, 1)
    m.shell('Arms', tube(X([(.120, .205, .110), (.165, .218, .145), (.250, .240, .195), (.292, .246, .220)]), [q * (.5 + .5 * k) for q in (.030, .036, .044, .038)], 5, False, (0, 1, 0), .8), {'Arm' + s: 1}, hide, rough=.002, caps=(0, .004))
    def paint(c, n, i):
        if i >= 6: return TIP, 0
        if n[1] < -.35: return CREAM * .88, 0
        return (DARK, RIM, DARK, RED * 1.15, RED * 1.3, RIM)[i] * (1.06 if n[1] > .5 else 1), 1
    path = put([(.300, .240, .212), (.306, .242, .240), (.300, .238, .268), (.288, .234, .300), (.262, .230, .355), (.238, .222, .395), (.205, .212, .450), (.186, .212, .500)])
    m.shell('Claws', tube(path, [q * k for q in (.030, .044, .036, .064 * up, .076 * up, .046 * up, .027)], 7, True, (0, 1, 0), broad), {'Hand' + s: 1}, paint, rough=.0025 * k)
    path = put([(.272, .250, .362), (.284, .252, .400), (.272, .244, .450), (.236, .232, .490), (.202, .222, .512)])
    m.shell('Fingers', tube(path, [q * k for q in (.026, .034 * up, .029, .019)], 5, True, (0, 1, 0), broad * 1.05), {'Finger' + s: 1}, lambda c, n, i: ((RED, RIM * .8, TIP, TIP)[i], i < 2), rough=.0015 * k)
    return path[-1]


claw(-1, 1.66, 1.10, 1.30), claw(1, .74, .90, .80)
BIG, SMALL = (-.153, .213, .6555), (.20984, .22344, .48904)   # where the claws bite, as the rules read it

thigh = lambda c, n, i: ((DARK, RED, RED * 1.06, DARK)[min(i, 3)] if n[1] > -.45 else PALE * .8, 1)
shank = lambda c, n, i: ((DARK, RIM, RED, RIM * .85, TIP)[min(i, 4)] if n[1] > -.6 or i > 2 else PALE * .8, i < 4)
claws.limbs(m, J, TOES, ((((-.12, .024), (.12, .034), (.60, .042), (.98, .028)), .010), (((-.05, .024), (.10, .031), (.42, .029), (.54, .021), (.72, .020)), .022)), (thigh, shank), (.96, 1.04, 1., .84), n=6, flat=.58)

rig = claws.Rig(J, LEGS); tip = lambda p, s, q=.9: (p[0], p[1], p[2] - .04)
anchors = {'Cast.L': ('Hand.L', tip(SMALL, 1)), 'Cast.R': ('Hand.R', tip(BIG, -1)), 'Claw.L': ('Hand.L', tip(SMALL, 1)), 'Claw.R': ('Hand.R', tip(BIG, -1)), 'Mouth': ('Head', (0, .205, .225)), 'Back': ('Hips', (0, .350, -.02)), 'HeadTop': ('Head', (0, .40, .18))}
style = claws.many.Style(.34, walk=(1.0, 16, .60, .26, (0,) * 4), run=(1.55, 8, .40, .32, (0,) * 4), crawl=(0, .0625, .125, .1875), lift=.70)

# ---- movement

from math import cos, pi, sin, tau
from motion import K, bump, feet_cycle, smooth
from prowl import KK
from claws import each, stand
from rig import Pose, ry

SIDES = ('L', 'R'); FEET8 = [f'{a}{i}' for i in range(1, 5) for a in 'LR']
BITE = (.0979, .1704, .8147)       # where the big claw shuts, from the rules
# The right claw is the big one. arm: (up, out, twist), hand: (up, out, twist), fing: how far open. All in degrees; ways are shares of the height of the back.
HOME = dict(at=(0, -.12, 0), hips=(2, 0, 0), head=(0, 0), armL=(0, 0, 0), handL=(0, 0, 0), fingL=(0,), armR=(2, 0, 0), handR=(0, 0, 0), fingR=(2,), turn=(0,))


def pose(r, u=0.):
    """turn: how far the body has turned over its own feet and these with it; the feet stand where a turned crab has them."""
    p = Pose(); h = style.size; p.move += h * np.array(r['at'], float); y = r['turn'][0]; q = np.array(r['hips'], float); p.add(Hips=(q[0], q[1] + y, q[2]), Head=tuple(r['head']))
    for s, m in (('L', 1), ('R', -1)):
        a, b = r['arm' + s], r['hand' + s]; p.turns['Arm.' + s] = (-a[0], m * a[1], m * a[2]); p.turns['Hand.' + s] = (-b[0], m * b[1], m * b[2]); p.turns['Finger.' + s] = (0, m * r['fing' + s][0], 0)
    for leg, m, i, g in each():
        x, up, z = (tuple(r.get(leg, ())) + (0, 0, 0))[:3]; toe = LEGS[leg].toe; w = ry(y) @ toe - toe; p.feet[leg] = dict(x=w[0] + h * x * m, y=h * up, z=w[2] + h * z)
    return p


def rows(keys, T, home=HOME, loop=False):
    out = {}
    for c in {c for _, k in keys for c in k} | set(HOME):
        row = [(t, np.atleast_1d(np.array(k[c], float))) for t, k in keys if c in k]; n = len(HOME[c]) if c in HOME else 3; row = [(t, np.pad(v, (0, n - len(v)))) for t, v in row]; rest = np.pad(np.atleast_1d(np.array(home.get(c, 0.), float)), (0, 9))[:n]
        if not row or row[0][0] > 0: row.insert(0, (0., rest))
        if row[-1][0] < T - 1e-6: row.append((T, row[0][1] if loop else rest))
        out[c] = row
    return out


def play(keys, T, loop=False, shake=(), more=None):
    """A clip from key poses. shake: (row, size, times a second, from, to)."""
    R = rows(keys, T, loop=loop)

    def fn(s, t, _):
        r = {c: KK(t, *row) for c, row in R.items()}
        for c, size, hz, a, b in shake: w = np.array(size, float) * sin(tau * hz * (t - a)) * bump(t, a, b); r[c] = r[c] + np.pad(w, (0, len(r[c]) - len(w)))
        return pose(r)
    own = stand(fn)

    def go(s, t, T):
        p = own(s, t, T)
        if more: more(p, t)
        return p
    return go


def step(leg, a, b, frm, to, high=.22):
    """Keys of one foot that is lifted at a and set down at b. frm, to: (out, ahead)."""
    m = (a + b) / 2; return [(a, {leg: (frm[0], 0, frm[1])}), (m, {leg: ((frm[0] + to[0]) / 2, high, (frm[1] + to[1]) / 2)}), (b, {leg: (to[0], 0, to[1])})]


merge = lambda *keys: sorted((k for q in keys for k in q), key=lambda k: k[0])
OPEN, SHUT = 50, -4


def lurking():
    """Flat on the ground, and still, too long. Then it walks up on its legs, shows the big claw, opens it slowly, claps it shut, and sinks again. The little one cleans the mouth meanwhile."""
    low = HOME; up = dict(at=(.03, .10, .02), hips=(-7, -9, 2), head=(3, 6), armR=(16, 14, 8), handR=(8, 2, 0), fingR=(OPEN * .8,))
    keys = [(0, low), (1.50, low), (1.85, up | dict(fingR=(6,))), (2.35, up), (2.44, up | dict(fingR=(SHUT,), at=(.03, .07, .05), armR=(12, 8, 8))), (2.56, up | dict(fingR=(3,))), (2.95, up | dict(hips=(-7, 6, -2), head=(3, -8), fingR=(3,))), (3.45, low), (4., low)]
    pick = [k for t in (.35, .85) for k in ((t, dict(armL=(0, 0, 0), handL=(0, 0, 0), fingL=(16,))), (t + .16, dict(armL=(12, -10, 0), handL=(6, -46, 0), fingL=(2,))), (t + .34, dict(armL=(0, 0, 0), handL=(0, 0, 0), fingL=(0,))))]
    return play(merge(keys, pick, step('L2', 1.55, 1.75, (0, 0), (.06, .06), .3), step('R3', 1.62, 1.82, (0, 0), (.05, -.05), .3), step('L2', 3.1, 3.28, (.06, .06), (0, 0)), step('R3', 3.2, 3.38, (.05, -.05), (0, 0))), 4., loop=True)


def dismembering():
    """The big claw holds it down, the small one tears off a piece with a jerk and stuffs it in; the eyes stay on whoever is near."""
    hold = dict(at=(-.03, -.14, .06), hips=(9, 6, -2), head=(-6, -4), armR=(-6, -6, 0), handR=(-4, 6, 0), fingR=(9,)); keys = [(0, hold), (3., hold)]
    for t in (0., 1., 2.): keys += [(t, dict(armL=(-8, -10, 0), handL=(-5, 4, 0), fingL=(20,))), (t + .14, dict(armL=(-9, -12, 0), handL=(-6, 0, 0), fingL=(0,), hips=(11, 6, -2))), (t + .30, dict(at=(.05, -.10, -.06), hips=(3, 12, 5), armL=(0, 2, 0), handL=(4, -8, 0), fingR=(SHUT,))), (t + .48, hold | dict(armL=(10, -14, 0), handL=(8, -58, 0), fingL=(4,))), (t + .62, dict(handL=(5, -50, 0))), (t + .76, dict(armL=(10, -14, 0), handL=(8, -58, 0), fingL=(12,)))]
    keys += [(3., dict(armL=(-8, -10, 0), handL=(-5, 4, 0), fingL=(20,)))]; return play(merge(keys), 3., loop=True)


def scuttling(q, fast):
    """To its left, along the shore: two feet of each side at a time, the body level as on a rail, tilted into the way; the big claw comes after like something heavy that is dragged."""
    stride, n, duty, lift = q; order = (0, .5, .125, .625)

    def fn(s, t, T):
        u = t / T; h = s.size; w = tau * u; p = Pose()
        for leg, m, i, g in each():
            f = feet_cycle((u - .5 * g - order[i]) % 1, stride * h, duty, lift * h * (1.1, .95, .95, 1.1)[i], 0, 0); a = f['swing']; p.feet[leg] = dict(x=f['z'], y=f['y'], z=h * (.10, .03, -.03, -.10)[i] * a, lean=(8, 3, -3, -8)[i] * a)
        p.move += [h * .02 * sin(2 * w), h * (-.10 - .07 * fast + .03 * cos(4 * w + .6)), h * .02 * sin(w)]; p.add(Hips=(1.5 * sin(2 * w), 4 + 4 * fast + 2.5 * sin(w), -5 - 6 * fast + 1.5 * sin(4 * w)), Head=(-2, 6 + 6 * fast))
        for sd, m in (('.L', 1), ('.R', -1)):
            big = m < 0; up = (4 + 10 * fast if big else 6 + 8 * fast) + 2.5 * sin(2 * w - m); out = (22 + 16 * fast if big else -10 - 8 * fast) + 3 * sin(w - .7); p.turns['Arm' + sd] = (-up, m * out, 0); p.turns['Hand' + sd] = (-(2 + 3 * sin(2 * w - 1.6 - m)), m * (6 if big else -10 - 10 * fast), 0); p.turns['Finger' + sd] = (0, m * ((6 + 14 * fast) if big else 2), 0)
        return p
    return fn


def popping():
    """It presses itself flat and is flung up by all eight legs, claws thrown apart; it lands on them all at once with a clack."""
    keys = [(.18, dict(at=(0, -.34, -.03), hips=(2, 0, 0), armL=(-2, 6, 0), armR=(-2, 6, 0))), (.267, dict(at=(0, .16, 0), hips=(-10, 0, 4), armL=(10, 14, 0), armR=(12, 14, 0))), (.40, dict(at=(0, .78, .03), hips=(-4, 8, -7), head=(4, 0), armL=(22, 30, 0), handL=(0, 14, 0), fingL=(30,), armR=(20, 26, 10), handR=(0, 14, 0), fingR=(OPEN,))), (.533, dict(at=(0, .10, .02), hips=(6, 2, 0), fingR=(20,))), (.63, dict(at=(0, -.38, .02), hips=(3, 0, 0), armL=(-3, 4, 0), armR=(-3, 4, 0), handL=(0, 0, 0), handR=(0, 0, 0), fingR=(SHUT,), fingL=(0,))), (.76, dict(at=(0, .03, 0), hips=(-2, 0, 0), armR=(4, 0, 0)))]

    def more(p, t):
        for leg, m, i, g in each(): a = .250 + .012 * i; b = .533 - .010 * i; p.limp[leg] = (K(t, (0, 0), (a, 0), (a + .08, 1), (b - .11, 1), (b, 0), (1, 0)), ((14, 12, 26), (5, 26, 6), (-6, 28, 8), (-14, 14, 24))[i]); p.feet[leg]['y'] = 1e-5 if a < t < b else 0
    return play(keys, 27 / 30, more=more)


def pinned(keys, time, place):
    """The same keys with the body moved at one time so that the big claw shuts exactly there."""
    n = next(i for i, (t, _) in enumerate(keys) if abs(t - time) < 1e-6); at = np.array(keys[n][1]['at'], float); a = int(time * 30 + 1e-6); x = time * 30 - a
    for _ in range(8):
        fn = play([(t, k | (dict(at=tuple(at)) if i == n else {})) for i, (t, k) in enumerate(keys)], 9.); see = []
        for j in (a, a + 1): W, P = rig.world(*rig.solve(fn(style, j / 30, 9.))); rig.short.clear(); b, w = anchors['Claw.R']; see.append(P[b] + W[b] @ (np.array(w) - rig.at[b]))
        miss = np.array(place) - see[0] * (1 - x) - see[1] * x; at = at + miss / style.size
    print('PINNED', time, 'body at', at.round(3), 'miss mm', (miss * 1000).round(1)); return [(t, k | (dict(at=tuple(at)) if i == n else {})) for i, (t, k) in enumerate(keys)]


def snapping():
    """It turns the small side to its foe and hides the big claw behind the shell, open. Then the whole crab swings round, and there it is."""
    keys = [(.16, dict(at=(.05, -.08, -.08), hips=(-2, 12, 4), armR=(8, 18, 0), handR=(6, 20, 0), fingR=(20,))), (.32, dict(at=(.10, -.14, -.22), hips=(-6, -34, 7), head=(2, 26), armR=(20, 34, 16), handR=(8, 26, 0), fingR=(OPEN + 4,), armL=(8, -6, 0), handL=(0, -20, 0), fingL=(14,))), (.42, dict(fingR=(OPEN + 6,))), (14 / 30, dict(at=(-.10, -.10, .42), hips=(4, 20, -5), head=(0, -16), armR=(4, -38, 0), handR=(-1, 36, 0), fingR=(8,), armL=(4, 14, 0), handL=(0, 10, 0))), (.50, dict(fingR=(SHUT,))), (.62, dict(at=(-.06, -.12, .30), hips=(2, 18, -3), armR=(7, -36, 0), handR=(4, 34, 0), fingR=(SHUT,))), (.70, dict(at=(-.04, -.09, .14), hips=(-2, 14, 5), armR=(14, -20, 0), handR=(8, 16, 0))), (.95, dict(at=(0, -.02, 0), hips=(-2, 0, 0), armR=(2, 0, 0), handR=(0, 0, 0), fingR=(4,), armL=(0, 0, 0), handL=(0, 0, 0), fingL=(0,)))]
    feet = [step(leg, .34, .46 + .01 * i, (0, 0), (0, z), .26) + step(leg, .76 + .04 * i, .92 + .04 * i, (0, z), (0, 0), .20) for i, (leg, z) in enumerate((('L1', .20), ('R1', .34), ('R2', .30), ('L3', .16), ('L4', .22)))]
    return play(pinned(merge(keys, *feet), 14 / 30, BITE), 36 / 30)


def towering():
    """Up on its hind legs, both claws to the sky, belly shown, and clack, clack: small animals only do this when they mean it."""
    base = lambda m: dict(at=(.05 * m, .16, -.12), hips=(-27, 5 * m, 5 * m), head=(14, 0), armL=(24, 20, 18), handL=(18, 12, 0), armR=(22, 16, 20), handR=(20, 14, 0)); keys = [(0, base(1)), (1., base(-1)), (2., base(1))]
    for t in (.0, 1.): keys += [(t, dict(fingR=(OPEN,), fingL=(4,))), (t + .30, dict(fingR=(OPEN,), fingL=(30,))), (t + .38, dict(fingR=(SHUT,))), (t + .50, dict(fingL=(30,), fingR=(SHUT,))), (t + .58, dict(fingL=(0,))), (t + .82, dict(fingR=(OPEN,)))]
    keys += [(2., dict(fingR=(OPEN,), fingL=(4,)))]

    def more(p, t):
        w = sin(tau * t / 2)
        for leg, m, i, g in each(): p.feet[leg] |= dict(x=m * .34 * (.02, .10, .10, .06)[i], z=.34 * (-.10, .02, -.02, -.10)[i], y=.34 * ((.44 + .10 * sin(tau * t + 2 * g)) if i == 0 else 0))
    return play(merge(keys), 2., loop=True, more=more)


def flattened():
    keys = [(.07, dict(at=(-.12, -.30, -.16), hips=(-9, -14, 13), head=(-10, 6), armR=(18, -26, 0), handR=(8, -34, 0), fingR=(20,), armL=(12, -18, 0), handL=(6, -34, 0))), (.17, dict(at=(-.16, -.34, -.14), hips=(4, -10, -5), armR=(12, -30, 0), handR=(6, -40, 0), fingR=(0,))), (.32, dict(at=(-.02, .05, -.02), hips=(-6, 2, 2), head=(4, 0), armR=(10, 8, 0), handR=(4, 4, 0), fingR=(24,), armL=(4, 4, 0), handL=(0, 0, 0))), (.42, dict(fingR=(0,), at=(0, -.03, 0)))]
    return play(merge(keys, step('L1', .02, .14, (0, 0), (-.12, -.10), .34), step('L2', .04, .17, (0, 0), (-.10, 0), .24), step('L1', .28, .42, (-.12, -.10), (0, 0), .16), step('L2', .32, .46, (-.10, 0), (0, 0), .16)), 15 / 30)


# ---- the dead crab lies as it stood, flat, all legs let go, the big claw open before it
# Dead on his back: femur and shank of each leg in degrees from level in the body (there the ground is up), left and right of each pair
CURL = (((24, 26, -114), (34, 36, -128)), ((8, 34, -126), (16, 22, -110)), ((-4, 24, -112), (-14, 34, -129)), ((-32, 31, -124), (-18, 20, -106)))
BACK = dict(at=(.52, -.42, -.30), hips=(-5, 16, -180), head=(-8, 0), armL=(6, 30, 0), handL=(8, 16, 0), fingL=(24,), armR=(4, 34, 0), handR=(3, 24, 0), fingR=(38,), turn=(0,))


def curling(p, share, jog=lambda i, g: 0.):
    """Legs let go of the ground, fold past a high knee and end drawn in over the belly, each in its own way."""
    for leg, m, i, g in each():
        q = share(i, g); a = np.array(CURL[i][g], float); high = np.array((a[0] * .4, 40, -78.)); flat = np.array((0, 30, -60.))
        w = flat + (high - flat) * smooth(q / .45) + (a - high) * smooth((q - .35) / .65); j = jog(i, g)
        p.limp[leg] = (min(1., 2.2 * max(0., q)), (w[0], w[1] + .5 * j, w[2] + j, 1)); p.feet[leg]['y'] += 1e-5 * (q > 0)


def collapsing():
    """The blow lifts his front; he stands on his last legs, claws wide, and goes over backward past his small side. The big claw swings over last and hits the ground. He rocks on the shell, the legs fold in one after the other, and the claws fall open."""
    wide = dict(armR=(26, 24, 10), handR=(12, 16, 0), fingR=(OPEN,), armL=(20, 22, 0), handL=(10, 12, 0), fingL=(28,))
    keys = [(.12, wide | dict(at=(.02, .10, -.16), hips=(-24, 3, -6), head=(8, 0))), (.30, dict(at=(.14, .34, -.36), hips=(-36, 8, -40), armR=(16, 18, 6), fingR=(20,))), (.46, dict(at=(.34, .20, -.36), hips=(-26, 13, -112), armR=(-6, 6, 0), handR=(-10, -4, 0), fingR=(6,), armL=(-4, 14, 0), handL=(0, 4, 0), fingL=(8,))),
            (.60, BACK | dict(hips=(3, 17, -191), armR=(-22, 20, 0), handR=(-14, 8, 0), fingR=(4,), armL=(2, 24, 0), handL=(2, 8, 0), fingL=(10,))), (.70, dict(armR=(11, 32, 0), handR=(8, 20, 0), fingR=(8,))), (.76, dict(hips=(-9, 16, -172), armL=(8, 32, 0), fingL=(26,))), (.90, dict(hips=(-3, 16, -183), armR=(4, 34, 0), handR=(3, 24, 0))), (.96, dict(fingR=(8,))), (1.04, dict(hips=(-5.6, 16, -179))), (1.16, BACK), (1.4, BACK)]
    R = rows(keys, 1.4)

    def fn(s, t, T):
        p = stand(lambda s, t, T: pose({c: KK(t, *row) for c, row in R.items()}))(s, t, T); p.floor = smooth((t - .22) / .16)
        curling(p, lambda i, g: K(t, (0, 0), (.10 + .05 * i + .03 * g, 0), (.34 + .05 * i + .03 * g, .45), (.66, .5), (1.00 + .05 * ((3 * i + 5 * g) % 4), 1), (2, 1)), lambda i, g: 15 * bump(t, .52 + .03 * i, .84 + .02 * i) * (1 if g else -.6) + 13 * bump(t, 1.18, 1.36) * (i == 1 and g == 0)); return p
    return fn


def heaving():
    """The legs beat the air, out of time. The big claw is set against the ground and pushes, he tips back over his small side onto his feet, stands wide and clacks."""
    keys = [(0, BACK), (.10, BACK), (.24, dict(hips=(-4, 16, -172), at=(.52, -.42, -.30))), (.36, dict(hips=(-6, 17, -192), armR=(20, 12, 0), handR=(16, 4, 0), fingR=(0,), armL=(0, 22, 0), handL=(0, 6, 0), fingL=(4,))), (.56, dict(at=(.34, .16, -.26), hips=(-16, 13, -104), armR=(24, 6, 0), handR=(18, 0, 0))), (.74, dict(at=(.10, .12, -.10), hips=(-8, 6, -24), armR=(4, 6, 0), handR=(0, 0, 0))), (.86, dict(at=(.02, -.26, -.02), hips=(4, 2, 7), head=(4, 0), armL=(2, 6, 0), handL=(0, -10, 0))), (1.02, dict(at=(0, .02, -.02), hips=(5, 0, 3), armR=(6, 4, 0), handR=(4, 4, 0))), (1.18, dict(at=(0, -.06, 0), hips=(-3, 0, 0), armR=(14, 14, 0), handR=(8, 6, 0), fingR=(OPEN * .8,), armL=(4, 6, 0), handL=(0, 0, 0))), (1.32, dict(armR=(14, 14, 0), fingR=(OPEN * .8,))), (1.39, dict(fingR=(SHUT,), at=(0, -.03, .02)))]
    R = rows(keys, 1.7)

    def fn(s, t, T):
        p = stand(lambda s, t, T: pose({c: KK(t, *row) for c, row in R.items()}))(s, t, T); p.floor = 1 - smooth((t - .76) / .14)
        curling(p, lambda i, g: K(t, (0, 1), (.04 + .03 * i, 1), (.20 + .03 * i, .55), (.60, .45), (.76 + .03 * ((3 * i + 2 * g) % 4), 0), (2, 0)), lambda i, g: 20 * bump(t, .05, .66) * sin(tau * (3.1 * t + .27 * i + .5 * g))); return p
    return fn


def bunkering():
    """Down it goes, and there is only claw: the big one like a door before the face, over it two eyes."""
    a, b = 10 / 30, 40 / 30; hold = dict(at=(-.06, -.36, -.18), hips=(-3, -16, -5), head=(4, 14), armR=(12, -20, 6), handR=(10, -52, 0), fingR=(SHUT,), armL=(4, -20, 0), handL=(2, -30, 0), fingL=(0,))
    keys = [(.20, hold | dict(at=(-.06, -.40, -.20))), (a, hold), (.62, hold | dict(handR=(12, -52, 0), at=(-.06, -.35, -.17))), (.86, hold | dict(hips=(-3, -13, -5))), (1.10, hold | dict(handR=(12, -52, 0), at=(-.06, -.35, -.17))), (b, hold), (1.52, dict(at=(0, .03, 0), hips=(-5, 0, 0), armR=(8, 10, 0), handR=(4, 6, 0), fingR=(20,), armL=(2, 4, 0), handL=(0, 0, 0)))]
    return play(keys, 51 / 30)


def slipping():
    """To its left, flat as a plate: the far legs push all at once, the near ones are thrown out to catch it, and it slides on them until it stands."""
    T = 22 / 30; keys = [(.12, dict(at=(-.36, -.24, 0), hips=(0, 6, 12), head=(0, 10), armR=(4, -14, 0), handR=(0, -20, 0), armL=(6, -8, 0), handL=(0, -20, 0))), (.26, dict(at=(.42, -.10, 0), hips=(0, 10, -15), head=(0, 14), armR=(12, 34, 0), handR=(4, 24, 0), fingR=(16,), armL=(6, 10, 0), handL=(0, 6, 0))), (.44, dict(at=(.20, -.18, 0), hips=(0, 8, -8), armR=(10, 32, 0), handR=(4, 20, 0))), (.56, dict(at=(-.20, -.26, 0), hips=(0, -3, 11), head=(0, 0), armR=(4, 4, 0), handR=(0, 0, 0), fingR=(0,), armL=(2, 0, 0))), (.67, dict(at=(0, -.02, 0), hips=(0, 0, -2)))]

    def more(p, t):
        on = smooth((t - .12) / .06) * smooth((.60 - t) / .10)
        for leg, m, i, g in each():
            f = feet_cycle((2.6 * smooth((t - .12) / .46) + .5 * g + (0, .5, .125, .625)[i]) % 1, 1.35 * .34, .40, .34 * .34, 0, 0); p.feet[leg]['x'] += f['z'] * on; p.feet[leg]['y'] += f['y'] * on + 1e-5 * (0 < t < T)
    return play(keys, T, more=more)


FROM, TO, BITES = .50, 1.05, 1.15
RUSH = 7.5 / (BITES - FROM); REST = 16
def drum(ph, down=.12, lift=.115):
    """A toe in the rush: metres ahead and up. ph 0 is the middle of its touch."""
    half = RUSH / 6. * down / 2; ph = (ph + .5) % 1 - .5
    if abs(ph) <= down / 2: return -2 * half * ph / down, 0.
    u = (ph % 1 - down / 2) / (1 - down); return half * (2 * smooth(u) - 1), lift * sin(pi * u) ** .8


def rushing():
    """It ducks and turns its big side to you, and the claw opens, wide, slowly: that is the warning. Then the legs are gone, there is a flat thing with a claw ahead of it, and the claw is shut. It slides on, comes to a stop leaning back, and shakes the sand off."""
    side = 64; ahead = dict(armR=(5, 40, 0), handR=(2, 20, 0))
    keys = [(.12, dict(at=(0, -.10, -.02), turn=(0,), hips=(-3, 0, 0), fingR=(8,))), (.30, dict(at=(0, -.30, -.12), turn=(side,), hips=(0, 0, 6), head=(0, -30), armR=(17, 40, 10), handR=(8, 20, 0), fingR=(26,), armL=(4, -14, 0), handL=(0, -30, 0))), (.44, dict(at=(0, -.40, -.30), turn=(side,), hips=(0, 0, 11), head=(0, -34), armR=(20, 42, 10), handR=(9, 20, 0), fingR=(OPEN + 10,))), (FROM, dict(at=(0, -.38, -.20), turn=(side,), hips=(0, 0, 8), fingR=(OPEN + 10,))), (.60, ahead | dict(at=(0, -.20, .16), turn=(side,), hips=(0, 0, -9), head=(0, -34), fingR=(OPEN + 4,))), (TO, ahead | dict(at=(0, -.18, .16), turn=(side,), hips=(0, 0, -9), fingR=(OPEN + 4,))), (BITES - .035, dict(fingR=(OPEN + 4,))),
            (BITES, dict(at=(0, -.16, .44), turn=(42,), hips=(4, 0, -6), head=(0, -20), armR=(4, 34, 0), handR=(2, 10, 0), fingR=(8,), armL=(2, -8, 0))), (BITES + .035, dict(fingR=(SHUT,))), (1.26, dict(turn=(REST,))), (1.30, dict(at=(0, -.30, -.10), turn=(REST,), hips=(-6, 0, 10), armR=(14, 16, 0), handR=(8, 4, 0), fingR=(SHUT,))), (1.34, dict(turn=(REST,))), (1.44, dict(at=(0, -.12, -.02), turn=(8,), hips=(-2, 0, 0), armR=(6, 4, 0), handR=(2, 0, 0), handL=(0, -8, 0), head=(0, -6))), (1.60, dict(turn=(0,), at=(0, .02, 0), hips=(0, 0, 0))), (1.75, HOME), (53 / 30, HOME)]
    keys = merge(keys)

    def more(p, t):
        h = style.size; run = smooth((t - FROM + .05) / .05) * smooth((BITES + .02 - t) / .08)
        for leg, m, i, g in each():
            a = .10 + .035 * ((3 * i + 2 * g) % 4); c = 1.36 + .035 * ((3 * i + 2 * g) % 4); y = .34 * .26 * (bump(t, a, a + .20) + bump(t, c, c + .22)); q = p.feet[leg]
            # a toe is down for one picture of five and goes back as fast as the ground does at RUSH; the crab brakes in the air and stands only when it has all but stopped
            z, up = drum((6. * (t - FROM) + (((0, 3, 1, 4), (2, 0, 3, 1))[g][i]) / 5) % 1); land = 1.27 + .02 * i
            if t > 1.26: toe = LEGS[leg].toe; w = ry(REST * (1 - smooth((t - c - .01) / .19))) @ toe - toe; q['x'], q['z'] = w[0], w[2]   # stays where it landed until its own step
            q['z'] += z * run + .34 * .20 * smooth((t - BITES + .02) / .10) * smooth((c + .19 - t) / .16); q['y'] += y + up * run + .035 * smooth((t - BITES + .06) / .05) * smooth((land - t) / .05) + 1e-5 * (0 < t < 1.75); q['lean'] = (7, 2, -2, -7)[i] * run * min(1., up / .10)
    return play(pinned_more(keys, more), 53 / 30, shake=[('hips', (0, 7, 5), 9, 1.40, 1.74), ('armR', (3, 6), 9, 1.40, 1.72)], more=more)


def pinned_more(keys, more):
    """As pinned, with the legs of the rush; only the body moves, so the legs do not matter."""
    return pinned(keys, BITES, (0., .1704, .86))


def clips(s):
    go = lambda q: dict(stride=round(q[0] * s.size, 4), speed=round(q[0] * s.size * 30 / q[1], 3), side=1); at = lambda f: round(f / 30, 3); walk, run = (1.0, 16, .60, .30), (1.55, 8, .42, .36)
    return {'Standing': (lurking(), 121, True, {}), 'Eating': (dismembering(), 91, True, {}), 'Walking': (scuttling(walk, 0.), 17, True, go(walk)), 'Running': (scuttling(run, 1.), 9, True, go(run)), 'Leaping': (popping(), 28, False, dict(air=[at(8), at(16)])),
            'Striking': (snapping(), 37, False, dict(hits=[at(14)], by='Claw.R')), 'Casting': (towering(), 61, True, {}), 'Hurt': (flattened(), 16, False, {}), 'Falling': (collapsing(), 43, False, {}), 'Rising': (heaving(), 52, False, {}),
            'Guard': (bunkering(), 52, False, dict(hold=[at(10), at(40)])), 'Dash': (slipping(), 23, False, dict(side=1)), 'Pounce': (rushing(), 54, False, dict(hits=[BITES], by='Claw.R', air=[FROM, BITES]))}


claws.build(HERE, 'crab', m, rig, clips, style, anchors, dict(height=.37, shoulder=.34, radius=.38, mass=9))
