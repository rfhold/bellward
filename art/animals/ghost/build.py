"""Ghost: someone buried long ago, in a torn shroud that frays into nothing. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Deep hood over a hollow face, narrow bound body, bare thin arms out of torn sleeves, no legs: tatters that trail behind. The joints of the legs carry cloth."""
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import two
import upright
from motion import K, bump, smooth
from shape import Model, color, mix, ring
from two import Gait, Hang, Rig, Style, act
from upright import rod, sheet

CLOTH, PALE, DEEP, INNER, FADE = color(146, 158, 168), color(182, 191, 196), color(100, 112, 124), color(50, 57, 66), color(82, 97, 105)
CORD, FLESH, BONE, SHADE, PIT, NAIL = color(112, 106, 94), color(126, 134, 136), color(158, 164, 160), color(66, 74, 82), color(20, 23, 28), color(74, 78, 80)

J = two.fingers(upright.joints(tall=1.75, arms=1.10, wide=.94), (.026, -.075))
for s, k in (('.L', 1), ('.R', -1)): J['Thigh' + s] = 'Hips', np.array([k * .085, .86, .012]); J['Shin' + s] = 'Thigh' + s, np.array([k * .108, .590, -.010]); J['Foot' + s] = 'Shin' + s, np.array([k * .104, .360, -.070])
J['Rag'] = 'Hips', np.array([0, .860, -.080]); J['Rag2'] = 'Rag', np.array([0, .570, -.125]); J['Rag3'] = 'Rag2', np.array([0, .330, -.215])
for s in ('.L', '.R'): a, b = (np.array(J[q + s][1]) for q in ('Forearm', 'Hand')); J['Sleeve' + s] = 'Forearm' + s, a * .72 + b * .28 + [0, 0, -.030]
J['Veil'] = 'Head', np.array([0, 1.640, -.125]); J['Veil2'] = 'Veil', np.array([0, 1.400, -.175])
at = {k: np.array(x, float) for k, (_, x) in J.items()}


class Drift(Rig):
    """No feet: nothing is planted, and Hang drives the joints of the legs."""
    def __init__(self, J, **more): super().__init__(J, .1, .05, **more); self.legs = {}; self.leg = .79; self.lips = np.array([0, .030, .090])
    def legged(self, *_): pass


R = Drift(J, palm=1.05, flat=.03)
m = Model(41)
ripple = lambda c: math.sin(c[0] * 38 + c[1] * 13 + 1) + math.sin(c[2] * 31 - c[1] * 19)


def cloth(low=.62, end=.16, tone=1., inner=None):
    """Pale where light falls, fading out below. inner(c): middle that the inside turns to."""
    def paint(c, n, i):
        if inner is not None and n @ (c - inner(c)) < 0: return INNER, 0
        rgb = PALE if n[1] > .30 or ripple(c) > 1.0 else DEEP if n[1] < -.45 or ripple(c) < -1.25 else CLOTH; q = min(1, max(0, (low - c[1]) / (low - end)))
        return (rgb * (1 - q) + FADE * q) * tone, 0
    return paint


axis = lambda c: np.array([0, c[1], -.03 - max(0, .8 - c[1]) * .16])

# --- body, bound tight
TRUNK = [((-.105, .800), (.075, .800), .112), ((-.108, .905), (.080, .900), .124), ((-.088, 1.010), (.076, 1.000), .106), ((-.098, 1.150), (.094, 1.130), .124), ((-.112, 1.290), (.092, 1.270), .146), ((-.098, 1.400), (.062, 1.385), .146), ((-.062, 1.480), (.034, 1.460), .070)]
m.shell('Body', [ring(*q) for q in TRUNK], [{'Hips': 1}, {'Hips': 1}, {'Hips': .4, 'Spine': .6}, {'Spine': .3, 'Chest': .7}, {'Chest': 1}, {'Chest': 1}, {'Chest': .7, 'Neck': .3}], cloth(), rough=.007, caps=(-.03, 0))

# skirt: a ring of cloth from the waist, its hem torn
n = 12; A = np.arange(n) / n * 2 * math.pi


def part(t, names, q):
    """Weights round the skirt: left, right and rear joint of one level, q against Hips."""
    x, z = math.sin(t), math.cos(t); L, B, F = max(0, x) + .5 * max(0, z), max(0, -z) * 1.2, max(0, -x) + .5 * max(0, z); all_ = L + B + F
    return {k: v for k, v in {'Hips': 1 - q, names[0]: q * L / all_, names[1]: q * F / all_, names[2]: q * B / all_}.items() if v > 1e-6}


one, two_, three = ('Thigh.L', 'Thigh.R', 'Rag'), ('Shin.L', 'Shin.R', 'Rag2'), ('Foot.L', 'Foot.R', 'Rag3')
hem = np.array([.52, .40, .50, .36, .47, .34, .44, .30, .47, .39, .51, .43])
rows = [[(x * math.sin(t), y, z * math.cos(t) + o) for t in A] for x, y, z, o in ((.112, 1.005, .090, -.008), (.142, .860, .116, -.016))]
rows.append([(.158 * math.sin(t) * (1 + .10 * (-1) ** i), .690, .124 * math.cos(t) * (1 + .10 * (-1) ** i) - .034) for i, t in enumerate(A)])
rows.append([(.150 * math.sin(t) * (1 + .10 * (-1) ** i), y, .112 * math.cos(t) - .034 - (.69 - y) * .30) for i, (t, y) in enumerate(zip(A, hem))])
low = lambda t: {k: v for q, x in ((part(t, one, 1), .45), (part(t, two_, 1), .55)) for k, v in ((a, b * x) for a, b in q.items())}
sheet(m, 'Skirt', rows, [[{'Hips': .8, 'Spine': .2}] * n, [part(t, one, .35) for t in A], [part(t, one, .9) for t in A], [low(t) for t in A]], cloth(inner=axis), (.006, .006, .005, .0025), loop=True, rough=.006)

# tatters: long strips out from under the skirt, to nothing. angle, half width, lowest point, sweep back, sway
for t, w, y1, back, dx in ((.55, .050, .17, .15, .02), (-.75, .046, .26, .14, -.03), (1.55, .052, .24, .22, .03), (-1.65, .054, .13, .26, -.01), (2.45, .055, .10, .32, .02), (-2.60, .050, .20, .30, -.03), (3.14, .060, .05, .42, .02), (.0, .040, .30, .12, .01)):
    x, z = math.sin(t), math.cos(t); b = np.array([x, 0, z]); grid, W = [], []
    for f, width, names in ((0, .9, one), (.28, 1.05, one), (.56, .85, two_), (.80, .55, three), (1, .10, three)):
        y = .74 + (y1 - .74) * f; c = np.array([.122 * x + dx * f, y, .092 * z - .036 - back * f ** 1.7]) + b * .018 * math.sin(f * 7 + t); g = b * .016 * width; way = two.unit([dx, y1 - .74, -1.7 * back * f ** .7]); a = -two.unit(np.cross(way, b))
        grid.append([c - a * w * width, c + g - way * .012 * f, c + a * w * width * (.9 if f < 1 else .6)]); side = names[0 if x > .25 else 1 if x < -.25 else 2] if z < .9 else names[0]
        if f == 0: W.append([part(t, one, .7)] * 3)
        else: W.append([{side: 1.}] * 3 if abs(x) > .25 and abs(x) < .98 or z < -.9 else [part(t, names, 1)] * 3)
    if abs(x) < .98: W[3] = W[4] = [{('Foot.L' if x > .25 else 'Foot.R' if x < -.25 else 'Rag3') if z < .9 else 'Foot.L': 1.}] * 3
    sheet(m, 'Tatters' if t in (3.14, .55, -.75) else 'Tatters aside' if t in (2.45, -1.65) else 'Tatters between', grid, W, cloth(.66, .20, .95), (.004, .004, .0035, .0025, .0015), rough=.0012)

# cords round waist and breast, and two bands of the shroud across
def belt(name, rings, weights, paint, thick=.006): sheet(m, name, [[(x * math.sin(t), y - tilt * math.cos(t) + tip * math.sin(t), z * math.cos(t) + o) for t in np.arange(8) / 8 * 2 * math.pi] for x, y, z, o, tilt, tip in rings], weights, paint, thick, loop=True)


belt('Cords', ((.120, 1.024, .096, -.006, .012, .010), (.122, 1.000, .100, -.006, .012, .010)), {'Hips': .4, 'Spine': .6}, lambda c, n, i: (CORD if n[1] < .3 else CORD * 1.25, 0))
belt('Cords', ((.150, 1.226, .108, -.006, .010, -.050), (.153, 1.186, .109, -.006, .010, -.052)), {'Chest': 1}, lambda c, n, i: (DEEP * 1.1 if n[1] < .3 else CLOTH, 0), .007)
for x, long in ((.030, .20), (.052, .15)): m.shell('Knots', rod([(x, 1.010, .102), (x + .004, 1.010 - long * .5, .122), (x + .012, 1.010 - long, .116)], [.009, .007, .004], 4), [{'Hips': .4, 'Spine': .6}, {'Hips': 1}, {'Hips': .7, 'Thigh.L': .3}], lambda c, n, i: (CORD, 0))

# --- head: a dead face, sunk into the hood
H0 = np.array([0, 1.54, 0])
HEAD = [[(0, .038, .104), (.022, .037, .096), (.044, .036, .060), (.046, .038, .010), (0, .040, -.050)], [(0, .062, .104), (.024, .060, .094), (.056, .062, .060), (.062, .066, .008), (0, .070, -.074)], [(0, .086, .098), (.018, .082, .086), (.064, .086, .062), (.066, .092, .006), (0, .096, -.084)],
        [(0, .108, .096), (.016, .106, .066), (.050, .108, .058), (.064, .116, .004), (0, .120, -.088)], [(0, .124, .094), (.017, .125, .070), (.052, .128, .062), (.064, .134, .002), (0, .138, -.086)], [(0, .136, .108), (.024, .142, .104), (.056, .146, .074), (.062, .150, .000), (0, .156, -.082)], [(0, .176, .088), (.024, .178, .080), (.042, .180, .054), (.046, .184, .000), (0, .188, -.064)], [(0, .200, .040), (.014, .201, .034), (.024, .202, .018), (.026, .203, -.008), (0, .204, -.036)]]


def face(c, n, i):
    x, y, z = abs(c[0]), c[1] - H0[1], c[2]
    if z > .05 and i in (2, 3, 4) and .008 < x < .052 and (i == 3 or n[1] < .2 and i == 4 or n[1] > .2 and i == 2): return PIT, 0
    if z > .08 and i == 2 and x < .010: return PIT * 1.6, 0
    return (BONE * .80 if i in (1, 5) and z > .05 and n[1] > -.2 else SHADE if n[1] < -.3 or z < .02 or i == 0 else FLESH * .72), 0


m.shell('Face', [H0 + np.array(q + [(-x, y, z) for x, y, z in q[-2:0:-1]]) for q in HEAD], {'Head': 1}, face, rough=.0012, hold=(3, 4), caps=(-.004, .003))
JAW = [[(0, -.018, .092), (.018, -.015, .084), (.026, .000, .048), (0, .010, .012)], [(0, .008, .106), (.024, .010, .094), (.040, .016, .052), (0, .022, .000)], [(0, .036, .100), (.023, .036, .090), (.044, .034, .056), (0, .036, -.006)]]
m.shell('Jaw', [H0 + np.array(q + [(-x, y, z) for x, y, z in q[-2:0:-1]]) for q in JAW], {'Jaw': 1}, lambda c, n, i: (PIT if n[1] > .7 else SHADE if n[1] < -.3 else FLESH * .74, 0), rough=.001)
m.shell('Neck', rod([(0, 1.420, -.020), (0, 1.500, -.006), (0, 1.580, .004)], [.044, .034, .040], 6), [{'Chest': .5, 'Neck': .5}, {'Neck': 1}, {'Head': 1}], lambda c, n, i: (SHADE, 0))

# hood: arches from one cheek over the crown to the other, from the brow to the nape
ARCH = ((-.92, 0), (-1.05, .30), (-.94, .68), (-.52, .94), (0, 1.02), (.52, .94), (.94, .68), (1.05, .30), (.92, 0))
rows = []
for w, z0, y0, z1, y1 in ((.092, .086, 1.470, .122, 1.768), (.114, .040, 1.450, .092, 1.806), (.124, -.026, 1.440, -.010, 1.808), (.112, -.086, 1.440, -.108, 1.728), (.066, -.128, 1.450, -.142, 1.610)): rows.append([(w * x, y0 + (y1 - y0) * h, z0 + (z1 - z0) * h) for x, h in ARCH])
sheet(m, 'Hood', rows, [[{'Head': 1.} if 0 < j < 8 else {'Head': .5, 'Neck': .5} for j in range(9)] for _ in range(5)], cloth(inner=lambda c: np.array([0, 1.61, 0])), (.004, .006, .007, .007, .005), rough=.005)
# mantle over the shoulders
n = 10; a = np.arange(n) / n * 2 * math.pi; low = np.array([1.235, 1.31, 1.295, 1.34, 1.27, 1.19, 1.30, 1.325, 1.28, 1.30])
rows = [[(.078 * math.sin(t), 1.500 - .020 * math.cos(t), .074 * math.cos(t) - .012) for t in a], [(.150 * math.sin(t), 1.452 - .034 * math.cos(t), .098 * math.cos(t) - .020) for t in a], [((.212 + .008 * math.sin(3 * t)) * math.sin(t), y + .024 * abs(math.sin(t)), (.114 if math.cos(t) > 0 else .136) * math.cos(t) - .014) for t, y in zip(a, low)]]
sheet(m, 'Mantle', rows, [[{'Neck': .6, 'Chest': .4}] * n, [{'Chest': 1.}] * n, [{'Chest': 1.} if abs(math.sin(t)) < .7 else {'Chest': .55, 'UpperArm.' + 'RL'[math.sin(t) > 0]: .45} for t in a]], cloth(inner=lambda c: np.array([0, c[1] - .05, -.01])), (.007, .007, .003), loop=True, rough=.005)
# tail of the hood
for dx, w, y1 in ((-.034, .046, 1.16), (.036, .040, 1.26)):
    grid = [[(dx * f + (j - 1) * w * q, y + (.012 if j == 1 else 0), z - (.012 if j == 1 else 0)) for j in range(3)] for f, q, y, z in ((.5, .9, 1.66, -.122), (1, 1.1, 1.50, -.162), (1.2, .95, 1.36, -.186), (1.4, .12, y1, -.196))]
    sheet(m, 'Veil' if dx < 0 else 'Short veil', grid, [[{'Head': 1.}] * 3, [{'Veil': 1.}] * 3, [{'Veil': .4, 'Veil2': .6}] * 3, [{'Veil2': 1.}] * 3], cloth(), (.004, .004, .003, .0015), rough=.004)

# --- arms: torn sleeves, thin bare forearms, long fingers
for s, k in (('.L', 1), ('.R', -1)):
    a, b, c = (at[q + s] for q in ('UpperArm', 'Forearm', 'Hand')); e = lambda p, x, y, z: p + np.array([k * x, y, z]); t = lambda p, q, f, x=0, z=0: p + (q - p) * f + np.array([k * x, 0, z]); U, F, H = 'UpperArm' + s, 'Forearm' + s, 'Hand' + s
    m.shell('Sleeves', rod([e(a, -.075, .000, -.002), e(a, -.008, .010, 0), t(a, b, .40, .004), t(a, b, .90, .003, -.004), t(b, c, .10, .004, -.006), t(b, c, .42 if k > 0 else .30, .003, -.012)], [(.050, .050), (.057, .050), (.046, .042), (.044, .040), (.048, .042), (.060, .048)], 6),
        [{'Chest': 1}, {'Chest': .4, U: .6}, {U: 1}, mix(U, F, .35), mix(U, F, .7), {F: 1}], lambda c, n, i: (INNER if i == 4 and n[1] < -.75 else PALE if n[1] > .3 or i % 2 else DEEP if n[1] < -.5 or ripple(c) < -1.1 else CLOTH, 0), rough=.005, caps=(0, -.045))
    p = at['Sleeve' + s]; grid = [[p + [k * (j - 1) * w * .3, y, (j - 1) * w - z] for j in range(3)] for w, y, z in ((.040, .025, .006), (.050, -.060, .016), (.036, -.150, .030), (.006, -.250 if k > 0 else -.200, .050))]
    sheet(m, 'Sleeve rags', grid, [[{F: 1.}] * 3, [{'Sleeve' + s: 1.}] * 3, [{'Sleeve' + s: 1.}] * 3, [{'Sleeve' + s: 1.}] * 3], cloth(.86, .74), (.004, .0035, .003, .0015), rough=.003)
    m.shell('Arms', rod([t(b, c, .12), t(b, c, .45, .002), t(b, c, .80), t(b, c, .97), e(c, 0, -.016, 0)], [.024, .023, .016, .015, (.013, .019)], 5), [{F: 1}, {F: 1}, {F: 1}, mix(F, H, .5), {H: 1}], lambda c, n, i: (BONE if n[1] > .2 or n[2] > .6 else FLESH if n[2] > -.5 else SHADE * 1.2, 0), rough=.0014)
    p = c + R.palm['LR'[k < 0]]; o = lambda out, up, z: p + np.array([k * out, up, z]); pale = lambda c, n, i: (BONE if n @ [k, 0, 0] > .3 else FLESH, 0)
    m.shell('Hands', rod([o(-.018, .080, 0), o(-.008, .048, .001), o(.004, .012, .001), o(.006, .002, .001)], [(.018, .012), (.031, .012), (.036, .010), (.033, .008)], 5), {H: 1}, pale, rough=.0012)
    for z, long in ((.027, .92), (.009, 1.), (-.010, .96), (-.028, .78)):
        path = [o(.006, .014, z), o(.017, .012 - .046 * long, z * 1.15), o(.014, .012 - .088 * long, z * 1.25), o(.000, .012 - .126 * long, z * 1.3)]
        m.shell('Fingers', rod(path, [.0092, .0082, .0070, .0020], 3), {'Fingers' + s: 1}, lambda c, n, i: (NAIL if i == 2 else BONE if n @ [k, 0, 0] > .2 else FLESH, 0), rough=.0004)
    m.shell('Thumbs', rod([o(-.018, .052, .016), o(-.018, .024, .040), o(-.020, -.008, .050), o(-.026, -.040, .050)], [.0095, .0090, .0070, .0020], 3), {H: 1}, lambda c, n, i: (NAIL if i == 2 else FLESH, 0), rough=.0004)

# --- how it moves. Nothing touches the ground, so every clip is made of keys.
AIR = .17  # hips above their place of rest, in legs
none = Gait(stride=1., frames=30)
s = Style(R, walk=none, run=none, low=-AIR, back=0., lean=(5, 0, 0), stoop=(17, 0, 0), look=(-6, 0, 5), hands=((.15, -.76, .34), (.17, -.86, .20)), elbows=((.6, 0, -1), (.6, 0, -1)), feet=((0, 0), (0, 0)), more=dict(openL=(8,), openR=(12,)), slow=1.1, wind=.42, blow=.10)
hover = lambda y=.030, x=.020: [('hips', (x, 0, 0), 1, 0), ('hips', (0, y, 0), 1, .12), ('chest', (1.6, 0, 1.2), 1, .30), ('handL', (.02, .035, .02), 1, .35), ('handR', (.02, .035, .02), 1, .55)]


def standing(T=4.4):
    """Hangs in the air, rises and sinks, the head turns late and slowly."""
    k = [(0, dict(head=(0, 0, 0), chest=(0, 0, 0))), (.12 * T, dict(head=(0, 0, 0))), (.34 * T, dict(head=(-2, 30, -8), chest=(0, 8, 0))), (.48 * T, dict(head=(-2, 28, -8), chest=(0, 8, 0))), (.76 * T, dict(head=(4, -20, 4), chest=(2, -6, 0))), (T, dict(head=(0, 0, 0), chest=(0, 0, 0)))]
    return act(s, k, loop=True, waves=hover())


def eating(T=4.2):
    """Bends over the ground with both hands spread above it and draws something up into the hood."""
    down = dict(hips=(0, -.30, -.16), lean=(34, 0, 0), chest=(50, 0, 0), head=(34, 0, 0), handL=(.10, -.78, .50), handR=(.08, -.80, .52), openL=(34,), openR=(34,), jaw=(6,)); up = dict(hips=(0, -.20, -.12), lean=(24, 0, 0), chest=(30, 0, 0), head=(4, 0, 0), handL=(-.06, -.28, .50), handR=(-.06, -.30, .50), openL=(4,), openR=(4,), jaw=(24,))
    return act(s, [(0, down), (.18 * T, down), (.46 * T, up), (.70 * T, up | dict(head=(-6, 0, 0), jaw=(16,))), (T, down)], loop=True, shake=[('handL', (0, .02, .02), 2.6, 0, .30 * T), ('handR', (0, .02, .02), 2.9, 0, .30 * T)], waves=[('hips', (.012, .014, 0), 1, 0)])


def going(speed, T, q, amp): return act(s, [(0, q), (T, q)], loop=True, waves=[(c, np.array(v) * amp, r, p) for c, v, r, p in hover()] + [('lean', (0, 3, 3), 1, .1), ('chest', (0, 5, 0), 1, .4)], stride=round(speed * T, 4), speed=speed)


def leaping():
    """One long sweep: dips, then the cloth streams behind it."""
    return dict_air(act(s, [(.16, dict(hips=(0, -.16, -.10), lean=(4, 0, 0), chest=(12, 0, 0), handL=(.24, -.66, -.20), handR=(.24, -.66, -.20))), (.36, dict(hips=(0, .26, .12), lean=(40, 0, 0), chest=(38, 0, 0), head=(14, 0, 0), handL=(.40, -.30, -.70), handR=(.40, -.30, -.70))), (.54, dict(hips=(0, .20, .10), lean=(34, 0, 0), chest=(30, 0, 0))), (.80, dict(hips=(0, -.06, 0), lean=(-4, 0, 0), chest=(-4, 0, 0), handL=(.30, -.60, .34), handR=(.30, -.60, .34))), (1.2, {})]), .20, .66)


def dict_air(entry, a, b): f, n, l, x = entry; return f, n, l, x | dict(air=[a, b])


def touch(w=.46, b=.10):
    """Draws the right hand back beside the hood, the left one shows the way; then the whole body slides in behind the open palm."""
    h = round((w + b) * 30) / 30; w = h - b
    return act(s, [(w * .85, dict(hips=(-.04, .06, -.22), lean=(-8, -16, 0), chest=(-8, -40, -4), head=(2, -4, 0), handR=(.44, .10, -.36), elbowR=(1, -.2, -.6), openR=(20,), handL=(.06, -.26, .76), elbowL=(1, -.4, 0))), (w, dict(hips=(-.04, .06, -.24), chest=(-8, -42, -4))),
                   (h, dict(hips=(.02, -.04, .34), lean=(26, 14, 0), chest=(30, 34, 0), head=(2, 8, 0), handR=(-.22, .02, .98), elbowR=(1, -.4, 0), wristR=(-46, 0, 0), openR=(44,), handL=(.34, -.50, -.50), elbowL=(1, 0, -.6), jaw=(18,))), (h + .16, dict(hips=(.02, -.04, .36), chest=(30, 36, 0), handR=(-.22, 0, .98), wristR=(-46, 0, 0), openR=(48,), jaw=(14,))),
                   (h + .46, dict(hips=(0, 0, .08), lean=(6, 0, 0), chest=(6, 4, 0), handR=(.12, -.60, .50), wristR=(0, 0, 0))), (h + .86, {})], hits=[h], by='Cast.R')


def casting(T=2.4):
    q = dict(hips=(0, .02, 0), lean=(4, 0, 0), chest=(6, 0, 0), head=(2, 0, 0), handL=(.24, -.02, .78), handR=(.24, -.02, .78), elbowL=(1, -.6, -.3), elbowR=(1, -.6, -.3), wristL=(-30, 0, 0), wristR=(-30, 0, 0), openL=(34,), openR=(34,), jaw=(8,)); return act(s, [(0, q), (T, q)], loop=True, waves=hover(.022, .010))


def hurt(): return act(s, [(.10, dict(hips=(-.06, .04, -.24), lean=(-16, -14, 6), chest=(-24, -34, -10), head=(-20, -26, -14), handL=(.42, -.10, .56), handR=(.70, -.24, .10), openL=(40,), openR=(40,), jaw=(24,))), (.28, dict(hips=(-.04, -.06, -.18), lean=(6, -8, 0), chest=(20, -14, -4), head=(14, -8, -6), handL=(.18, -.40, .40), jaw=(8,))), (.70, {})])


HEAP = dict(hips=(0, s.down(.205), -.12), lean=(26, 10, 4), chest=(94, 20, 6), head=(88, 40, 16), jaw=(12,), handL=(.42, -.08, .56), handR=(.56, -.06, .10), elbowL=(1, .2, 0), elbowR=(1, .2, .3), openL=(24,), openR=(30,), wristL=(0, 0, 0))


def falling():
    """What held the cloth up goes out of it: the body sinks straight down, folds over and lies as a heap of rags."""
    return act(s, [(.14, dict(hips=(0, .08, -.06), lean=(-8, 0, 0), chest=(-16, 0, 0), head=(-26, 0, 0), jaw=(28,), handL=(.40, -.40, .34), handR=(.40, -.44, .30))), (.62, dict(hips=(0, s.down(.50), -.12), lean=(16, 4, 0), chest=(38, 8, 2), head=(52, 14, 8), handL=(.44, -.40, .40), handR=(.48, -.40, .10))),
                   (1.02, HEAP | dict(hips=(0, s.down(.23), -.12))), (1.20, dict(chest=(91, 20, 6))), (1.50, HEAP)])


def rising():
    """The rags draw together and are lifted, breast first; hood and arms follow."""
    return act(s, [(0, HEAP), (.16, HEAP), (.64, dict(hips=(0, s.down(.40), -.20), lean=(40, 4, 0), chest=(46, 6, 2), head=(56, 14, 8), handL=(.44, -.44, .24), handR=(.46, -.44, .10), openL=(0,), openR=(0,))), (1.15, dict(hips=(0, .06, -.04), lean=(-6, 0, 0), chest=(-6, 0, 0), head=(30, 4, 4), handL=(.24, -.92, .0), handR=(.24, -.92, .0), jaw=(10,))), (1.50, dict(hips=(0, .03, 0), head=(-6, 0, 0))), (1.90, {})])


def wail(w=.60, b=.14, hold=1.6):
    """Folds in and sinks, then the head flies back, the arms fall open and it cries out for as long as one likes."""
    h = round((w + b) * 30) / 30; e = h + hold; cry = dict(hips=(0, .14, -.02), lean=(-10, 0, 0), chest=(-34, 0, 0), head=(-66, 0, -5), jaw=(38,), handL=(.72, -.46, .06), handR=(.74, -.44, .04), elbowL=(.6, -.2, -1), elbowR=(.6, -.2, -1), wristL=(-20, 0, 0), wristR=(-20, 0, 0), openL=(46,), openR=(46,))
    return act(s, [(h - b, dict(hips=(0, -.20, -.04), lean=(18, 0, 0), chest=(32, 0, 0), head=(34, 0, 0), handL=(-.14, -.34, .36), handR=(-.14, -.36, .34), elbowL=(1, -.4, 0), elbowR=(1, -.4, 0), openL=(-8,), openR=(-8,))), (h, cry), (e, cry), (e + .45, dict(hips=(0, -.03, 0), chest=(6, 0, 0), head=(12, 0, 0), jaw=(6,), handL=(.26, -.74, .26), handR=(.26, -.78, .20))), (e + .95, {})],
               hits=[h], by='Mouth', hold=[h, e], waves=[('head', (2.5, 7, 2), 1, 0), ('chest', (2, 0, 2.5), 1, .2), ('hips', (.015, .025, 0), 1, 0), ('handL', (.02, .04, .03), 2, 0), ('handR', (.02, .04, .03), 2, .3)], shake=[('jaw', (3.,), 7, h, e), ('head', (1.4, 0, 1.4), 7, h, e)])


def passing():
    """Lays itself flat ahead and makes itself thin, arms and hood in one line; the middle third fits through a wall."""
    thin = dict(hips=(0, .12, 0), lean=(70, 0, 0), chest=(66, 0, 0), head=(44, 0, 0), handL=(-.36, .20, .93), handR=(-.36, .14, .94), elbowL=(1, -.2, 0), elbowR=(1, -.2, 0), openL=(-6,), openR=(-6,), wristL=(-8, 0, 0), wristR=(-8, 0, 0))
    return act(s, [(.14, dict(hips=(0, -.06, -.12), lean=(-4, 0, 0), chest=(4, 0, 0), handL=(.04, -.36, .40), handR=(.04, -.38, .38))), (.38, thin), (.64, thin), (1.03, {})])


table = {'Standing': standing(), 'Eating': eating(), 'Walking': going(1.1, 2.0, dict(hips=(0, .02, 0), lean=(12, 0, 0), chest=(10, 0, 0), head=(2, 0, 0), handL=(.14, -.72, .40), handR=(.20, -.86, .00)), 1.),
         'Running': going(3.6, 1.2, dict(hips=(0, .04, .02), lean=(38, 0, 0), chest=(34, 0, 0), head=(12, 0, 0), handL=(.10, -.18, .88), handR=(.30, -.60, -.56), elbowL=(1, -.4, 0), openL=(26,), jaw=(8,)), .8),
         'Leaping': leaping(), 'Striking': touch(), 'Casting': casting(), 'Hurt': hurt(), 'Falling': falling(), 'Rising': rising(), 'Wail': wail(), 'Pass': passing()}


def flutter(p, name, t, T):
    """A slow wave runs down the cloth, quicker in a run. Zero where a clip begins and ends."""
    loop, more = table[name][2:]; q = 1. if loop else 0. if name in ('Falling', 'Rising') else .8 * bump(t, 0, T)
    if 'hold' in more: a, b = more['hold']; q = .8 * smooth(t / a) * smooth((T - t) / (T - b)); t, T = t - a, b - a
    rounds = {'Standing': 2, 'Eating': 2, 'Walking': 2, 'Running': 3, 'Casting': 1, 'Wail': 3}.get(name, 1); w = math.tau * rounds * t / T
    for i, (j, a) in enumerate((('Thigh.L', 3), ('Shin.L', 7), ('Foot.L', 9), ('Thigh.R', 3), ('Shin.R', 7), ('Foot.R', 9), ('Rag', 3), ('Rag2', 8), ('Rag3', 9), ('Veil', 3), ('Veil2', 8))):
        c = (i % 3) * .9 + (i // 3) * 1.3; p.turns[j] = (a * q * (math.sin(w - c) + math.sin(c)), .4 * a * q * (math.sin(w - c - .8) + math.sin(c + .8)), .6 * a * q * (math.sin(w - c - 1.6) + math.sin(c + 1.6)))


def floor(j, tip, out, high=.05, more=None):
    """Cloth that reaches the ground lies down on it at its full length, rather towards out (in the frame of the hips)."""
    up = J[j][0]; L = np.linalg.norm(np.array(tip) - at[j]); out = np.array(out, float)
    def push(W, P, x):
        if more: x = more(W, P, x)
        root = P[up] + two.unit_turn(W[up]) @ (at[j] - at[up])
        room = smooth((L * 1.05 + high - root[1]) / L)
        if x[1] >= high and room == 0: return x
        d = (x - root) / L + W['Hips'] @ out * 1.6 * room; d[1] = 0; dy = np.clip(max(high, x[1] - .15 * L * room) - root[1], -L, L); return root + two.unit(d) * math.sqrt(L * L - dy * dy) + [0, dy, 0]
    return push


hangs = []
def cloth_joint(j, tip, out, stiff, weight, drag, wind, most, **more): hangs.append(Hang(j, tip, stiff=stiff, weight=weight, drag=drag, wind=wind, most=most, push=floor(j, tip, out, **more)))


for t, k in (('.L', 1), ('.R', -1)):
    cloth_joint('Thigh' + t, at['Shin' + t], (k * .7, 0, -.6), 95, .5, 9, .55, 110); cloth_joint('Shin' + t, at['Foot' + t], (k * .2, 0, -1), 60, .4, 7, .7, 140, high=.07); cloth_joint('Foot' + t, at['Foot' + t] + [0, -.17, -.09], (-k, 0, -.2), 45, .3, 6, .8, 150, high=.085)
    cloth_joint('Sleeve' + t, at['Sleeve' + t] + [0, -.22, -.04], (k, 0, 0), 45, 1., 5, .6, 110, high=.03)
cloth_joint('Rag', at['Rag2'], (.1, 0, -1), 85, .5, 9, .55, 110); cloth_joint('Rag2', at['Rag3'], (.6, 0, -.8), 55, .4, 7, .7, 140, high=.075); cloth_joint('Rag3', at['Rag3'] + [0, -.24, -.16], (-1, 0, -.3), 40, .3, 6, .8, 150, high=.10)
cloth_joint('Veil', at['Veil2'], (.3, 0, 1), 60, 1., 7, .6, 100, more=two.ball(R, 'Chest', (0, 1.36, .0), .165)); cloth_joint('Veil2', at['Veil2'] + [0, -.22, -.02], (1, 0, .4), 45, 1., 6, .6, 90, more=two.ball(R, 'Chest', (0, 1.26, .0), .150))
L, Rr = (at['Hand' + q] + R.palm[q[1]] for q in ('.L', '.R'))
two.build(HERE, 'ghost', m, s, table, {'Cast.L': ('Hand.L', L), 'Cast.R': ('Hand.R', Rr), 'Mouth': ('Head', (0, 1.578, .104)), 'Back': ('Chest', (0, 1.30, -.12)), 'HeadTop': ('Head', (0, 1.88, .02))},
          dict(height=1.75, shoulder=1.40, radius=.26, mass=20), hangs=hangs, also=flutter)
