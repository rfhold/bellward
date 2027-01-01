"""Ghost: a woman who drowned and does not know it, in a torn shroud whose long train drifts away to one side and thins out to nothing. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Wet hair round a hollow face, narrow shoulders under a mantle, sleeves that hang below the hands, no legs. The joints of the legs carry cloth."""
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
from two import Gait, Hang, Rig, Style, act, key
from upright import rod, sheet

CLOTH, PALE, DEEP, INNER, FADE = color(134, 148, 156), color(168, 178, 182), color(92, 106, 116), color(44, 51, 60), color(48, 62, 72)
CORD, FLESH, BONE, SHADE, PIT, NAIL = color(112, 106, 94), color(150, 158, 154), color(196, 200, 188), color(66, 74, 82), color(20, 23, 28), color(74, 78, 80)

J = two.fingers(upright.joints(tall=1.75, arms=1.10, wide=.94), (.026, -.075))
for s, k in (('.L', 1), ('.R', -1)): J['Thigh' + s] = 'Hips', np.array([k * .085, .86, .012]); J['Shin' + s] = 'Thigh' + s, np.array([k * .108, .590, -.010]); J['Foot' + s] = 'Shin' + s, np.array([k * .104, .360, -.070])
J['Rag'] = 'Hips', np.array([0, .860, -.060]); J['Rag2'] = 'Rag', np.array([.020, .560, -.060]); J['Rag3'] = 'Rag2', np.array([.130, .330, -.080]); J['Rag4'] = 'Rag3', np.array([.390, .228, -.150])
for s in ('.L', '.R'): a, b = (np.array(J[q + s][1]) for q in ('Forearm', 'Hand')); J['Sleeve' + s] = 'Forearm' + s, a * .72 + b * .28 + [0, 0, -.030]
J['Veil'] = 'Head', np.array([0, 1.600, -.110]); J['Veil2'] = 'Veil', np.array([0, 1.340, -.225])
for s, k in (('.L', 1), ('.R', -1)): J['Hair' + s] = 'Head', np.array([k * .080, 1.610, .055])
at = {k: np.array(x, float) for k, (_, x) in J.items()}


class Drift(Rig):
    """No feet: nothing is planted, and Hang drives the joints of the legs."""
    def __init__(self, J, **more): super().__init__(J, .1, .05, **more); self.legs = {}; self.leg = .79; self.lips = np.array([0, .030, .090])
    def legged(self, *_): pass


R = Drift(J, palm=1.05, flat=.03)
m = Model(41)
ripple = lambda c: math.sin(c[0] * 38 + c[1] * 13 + 1) + math.sin(c[2] * 31 - c[1] * 19)


def cloth(low=.86, end=.22, tone=1., inner=None):
    """Pale where light falls, fading out below. inner(c): middle that the inside turns to."""
    def paint(c, n, i):
        if inner is not None and n @ (c - inner(c)) < 0: return INNER, 0
        rgb = PALE if n[1] > .30 or ripple(c) > 1.0 else DEEP if n[1] < -.45 or ripple(c) < -1.25 else CLOTH; q = min(1, max(0, (low - c[1]) / (low - end)))
        return (rgb * (1 - q) + FADE * q) * tone, 0
    return paint


axis = lambda c: np.array([0, c[1], -.03 - max(0, .8 - c[1]) * .16])

# --- body: starved, under a wet gown
TRUNK = [((-.098, .800), (.070, .800), .104), ((-.102, .905), (.074, .900), .116), ((-.080, 1.010), (.066, 1.000), .092), ((-.096, 1.150), (.086, 1.130), .112), ((-.118, 1.290), (.088, 1.270), .142), ((-.110, 1.400), (.056, 1.385), .150), ((-.066, 1.480), (.030, 1.460), .062)]
m.shell('Body', [ring(*q) for q in TRUNK], [{'Hips': 1}, {'Hips': 1}, {'Hips': .4, 'Spine': .6}, {'Spine': .3, 'Chest': .7}, {'Chest': 1}, {'Chest': 1}, {'Chest': .7, 'Neck': .3}], cloth(tone=.86), rough=.006, caps=(-.03, 0))

n = 14; A = np.arange(n) / n * 2 * math.pi


def part(t, names, q):
    """Weights round the skirt: left, right and rear joint of one level, q against Hips."""
    x, z = math.sin(t), math.cos(t); L, B, F = max(0, x) + .5 * max(0, z), max(0, -z) * 1.2, max(0, -x) + .5 * max(0, z); all_ = L + B + F
    return {k: v for k, v in {'Hips': 1 - q, names[0]: q * L / all_, names[1]: q * F / all_, names[2]: q * B / all_}.items() if v > 1e-6}


one, two_, three = ('Thigh.L', 'Thigh.R', 'Rag'), ('Shin.L', 'Shin.R', 'Rag2'), ('Foot.L', 'Foot.R', 'Rag3')
hem = np.array([.34, .24, .37, .21, .33, .19, .34, .25, .39, .22, .37, .20, .35, .23])
rows = [[(x * math.sin(t), y, z * math.cos(t) + o) for t in A] for x, y, z, o in ((.104, 1.010, .080, -.008), (.146, .870, .114, -.014))]
rows.append([(.172 * math.sin(t) * (1 + .09 * (-1) ** i), .670, .134 * math.cos(t) * (1 + .09 * (-1) ** i) - .022) for i, t in enumerate(A)])
rows.append([(.160 * math.sin(t) * (1 + .12 * (-1) ** i) + .022, .470, .122 * math.cos(t) * (1 + .10 * (-1) ** i) - .026) for i, t in enumerate(A)])
rows.append([(.122 * math.sin(t) + .070 + (.34 - y) * .30, y, .088 * math.cos(t) - .036) for t, y in zip(A, hem)])
blend = lambda t, *q: {k: sum(p.get(k, 0) for p in got) for got in [[{k: v * x for k, v in part(t, names, 1).items()} for names, x in q]] for k in {k for p in got for k in p}}
sheet(m, 'Skirt', rows, [[{'Hips': .8, 'Spine': .2}] * n, [part(t, one, .35) for t in A], [part(t, one, .9) for t in A], [blend(t, (one, .4), (two_, .6)) for t in A], [blend(t, (two_, .7), (three, .3)) for t in A]], cloth(.60, .10, inner=axis), (.006, .006, .005, .004, .0025), loop=True, rough=.006, alike=True)

# the train: one long torn end that drifts away to his left and behind him, to nothing
C = np.array([(.000, .760, -.040), (.012, .560, -.045), (.062, .400, -.058), (.170, .300, -.085), (.310, .245, -.125), (.470, .215, -.180), (.640, .205, -.250), (.850, .220, -.340)])
WIDE, THICK = (.095, .125, .150, .158, .140, .104, .060, .003), (.120, .120, .102, .080, .058, .038, .018, .002)
TRAIN = [{'Hips': .3, 'Rag': .7}, {'Rag': .5, 'Rag2': .5}, {'Rag2': 1.}, {'Rag2': .4, 'Rag3': .6}, {'Rag3': 1.}, {'Rag3': .3, 'Rag4': .7}, {'Rag4': 1.}, {'Rag4': 1.}]
def along(P, i): d = two.unit(P[min(i + 1, len(P) - 1)] - P[max(i - 1, 0)]); a = two.unit(np.array([0, 0, 1.]) - d * d[2]); return d, a, np.cross(d, a)
RAGS = ((0, 0), (0, 0), (.10, -.12), (-.30, .22), (.34, -.34), (-.38, .30), (.30, -.45), (0, 0))   # how far each edge is torn in or hangs out
grid = []
for i, (c, w, h) in enumerate(zip(C, WIDE, THICK)): d, a, o = along(C, i); grid.append([c + a * w * math.cos(q) * (1 + (RAGS[i][0] if math.cos(q) > .1 else RAGS[i][1] if math.cos(q) < -.1 else 0)) + o * h * math.sin(q) for j, q in enumerate(np.arange(8) / 8 * math.tau)])
m.shell('Train', grid, TRAIN, cloth(.42, .02, 1.0), rough=.004, hold=(7,))
# where a strip on his left ends along the train, how far beside its middle, and how far above it: one torn hem, not a fork
ALONG = {1.35: (5.9, .125, .030), 2.35: (5.0, -.175, .015)}
def beside(u, off, lift): i = min(int(u), 6); f = u - i; q = {}; [q.__setitem__(j, q.get(j, 0) + v * w) for w, part_ in ((1 - f, TRAIN[i]), (f, TRAIN[i + 1])) for j, v in part_.items()]; return C[i] * (1 - f) + C[i + 1] * f + [0, lift, off], q
# torn strips beside it, from the edge of the skirt; all drift the same way. angle, half width, lowest point, sweep back, sway, bone chain
for t, w, y1, back, dx, side in ((.30, .064, .250, .03, .15, 'L'), (-.55, .056, .170, .04, .20, 'R'), (1.35, .070, .240, .12, .30, 'L'), (-1.45, .056, .230, .10, .10, 'R'), (2.35, .074, .200, .24, .50, 'L'), (-2.60, .064, .180, .26, .24, 'R')):
    x, z = math.sin(t), math.cos(t); b = np.array([x, 0, z]); grid, W = [], []; chain = [n_ + '.' + side for n_ in ('Thigh', 'Shin', 'Foot')]
    P = np.array([np.array([.138 * x + dx * f ** 1.9, .66 + (y1 - .66) * (1 - (1 - f) ** 1.35), .104 * z - .026 - back * f ** 1.7]) for f in (0, .27, .53, .78, 1)])
    B, own = [b] * 5, [{chain[0]: .7, 'Hips': .3}, {chain[0]: .5, chain[1]: .5}, {chain[1]: 1.}, {chain[2]: 1.}, {chain[2]: 1.}]
    if t in ALONG:
        end, off, lift = ALONG[t]
        for i, f in enumerate((0, .27, .53, .78, 1)):
            q, share = min(1, f / .5), beside(.8 + (end - .8) * f, off * min(1, .55 + .6 * f), lift); q = q * q * (3 - 2 * q); P[i] = P[i] * (1 - q) + share[0] * q; B[i] = two.unit(b * (1 - q) + np.array([.25, 1, 0]) * q)
            if i: own[i] = {j: v for j, v in {chain[0]: .5 * (1 - q), **{j: v * (1 - .5 * (1 - q)) for j, v in share[1].items()}}.items() if v > 1e-6}
    for i, (c, width) in enumerate(zip(P, (.95, 1.05, .80, .48, .05))):
        b = B[i]; d = two.unit(P[min(i + 1, 4)] - P[max(i - 1, 0)]); a = -two.unit(np.cross(d, b)); g = np.cross(a, d) * .014 * width; grid.append([c - a * w * width, c + g, c + a * w * width * .85])
        W.append([own[i]] * 3)
    sheet(m, 'Tatters' if t in (.30, -2.60) else 'Tatters aside' if t in (1.35, -1.45) else 'Tatters between', grid, W, cloth(.50, .08, .95), (.004, .004, .0035, .0025, .0012), rough=.0012, alike=True)

# --- shroud: laid over the bent back, down behind it in torn strips
cols = np.array([-1, -.68, -.34, 0, .34, .68, 1.]); rows, W = [], []
for i, (y, w, z, bow, ws) in enumerate(((1.425, .205, -.060, .085, {'Chest': 1.}), (1.300, .262, -.090, .105, {'Chest': 1.}), (1.120, .242, -.108, .100, {'Chest': .7, 'Spine': .3}), (.900, .214, -.128, .090, {'Hips': .5, 'Rag': .5}), (.660, .186, -.168, .080, {'Rag': 1.}))):
    rows.append([(w * a, y - .030 * abs(a) * (i < 2), z - bow * (1 - a * a) - (.014 if j % 2 else 0)) for j, a in enumerate(cols)]); W.append([ws] * 7)
rows.append([(.160 * a + dx, y, -.250 - .05 * (1 - a * a) - (.42 - y) * .15) for a, y, dx in zip(cols, (.56, .34, .50, .22, .46, .29, .60), (-.02, -.03, 0, .01, .02, .04, .02))]); W.append([{'Rag2': 1.}] * 7)
sheet(m, 'Shroud', rows, W, cloth(.95, .20, .80, inner=lambda c: np.array([c[0], c[1], .0])), (.007, .007, .006, .005, .004, .002), rough=.006, alike=True)
# over the shoulders and the breast, knotted there
n = 12; a = np.arange(n) / n * 2 * math.pi; low = np.array([1.20, 1.28, 1.17, 1.23, 1.15, 1.20, 1.10, 1.19, 1.14, 1.25, 1.18, 1.26])
rows = [[(.070 * math.sin(t), 1.495 - .030 * math.cos(t), .064 * math.cos(t) - .016) for t in a], [(.158 * math.sin(t), 1.470 - .050 * math.cos(t), (.090 if math.cos(t) > 0 else .118) * math.cos(t) - .024) for t in a], [(.246 * math.sin(t), 1.400 - .040 * math.cos(t), (.110 if math.cos(t) > 0 else .150) * math.cos(t) - .026) for t in a],
        [((.250 + .014 * math.sin(3 * t)) * math.sin(t), y, (.122 if math.cos(t) > 0 else .165) * math.cos(t) - .024) for t, y in zip(a, low)]]
def arm(t, q):
    """The mantle follows an arm the more, the further out it lies; with a step between two corners it would turn over at the shoulder."""
    f = q * abs(math.sin(t)) ** 1.5; return {'Chest': 1 - f, 'UpperArm.' + 'RL'[math.sin(t) > 0]: f} if f > .02 * q else {'Chest': 1.}



sheet(m, 'Mantle', rows, [[{'Neck': .5, 'Chest': .5}] * n, [{'Chest': 1.}] * n, [arm(t, .20) for t in a], [arm(t, .35) for t in a]], cloth(tone=.86, inner=lambda c: np.array([0, c[1] - .05, -.01])), (.007, .008, .007, .003), loop=True, rough=.005, alike=True)
for x0, x1, y1 in ((.020, .060, .98), (-.010, -.035, 1.07)): sheet(m, 'Ends', [[(x0 + (x1 - x0) * f + q * w, 1.330 - (1.330 - y1) * f, .112 + .012 * math.sin(f * 5) - (.006 if q else 0)) for q in (-1, 0, 1)] for f, w in ((0, .022), (.45, .034), (1, .008))], [[{'Chest': 1.}] * 3, [{'Chest': .8, 'Spine': .2}] * 3, [{'Spine': 1.}] * 3], cloth(), (.005, .004, .002), rough=.003)

# --- head: what is left of a face, mostly hollow
H0 = np.array([0, 1.54, 0])
HEAD = [[(0, .044, .096), (.020, .043, .088), (.040, .040, .056), (.043, .040, .010), (0, .040, -.050)], [(0, .064, .102), (.022, .062, .090), (.050, .064, .058), (.060, .068, .008), (0, .070, -.074)], [(0, .086, .096), (.016, .080, .080), (.060, .078, .060), (.065, .090, .006), (0, .096, -.084)],
        [(0, .108, .094), (.014, .106, .052), (.050, .108, .042), (.063, .116, .004), (0, .120, -.088)], [(0, .128, .092), (.015, .132, .066), (.052, .134, .056), (.063, .140, .002), (0, .140, -.086)], [(0, .142, .106), (.024, .149, .101), (.055, .152, .070), (.061, .156, .000), (0, .160, -.082)], [(0, .178, .088), (.024, .180, .080), (.042, .182, .054), (.046, .185, .000), (0, .188, -.064)], [(0, .200, .040), (.014, .201, .034), (.024, .202, .018), (.026, .203, -.008), (0, .204, -.036)]]


def face(c, n, i):
    x, y, z = abs(c[0]), c[1] - H0[1], c[2]
    if z > .035 and i in (2, 3, 4) and .006 < x < .056 and (i == 3 or n[1] < .3 and i == 4 or i == 2): return PIT, 0
    if i == 0 and z > .03 or z > .08 and i == 2 and x < .010: return PIT * 1.4, 0
    return (BONE if i in (1, 5, 6) and z > .04 and n[1] > -.3 else SHADE if n[1] < -.3 or z < .02 else FLESH), 0


m.shell('Face', [H0 + np.array(q + [(-x, y, z) for x, y, z in q[-2:0:-1]]) for q in HEAD], {'Head': 1}, face, rough=.0012, hold=(3, 4), caps=(-.004, .003))
JAW = [[(0, -.040, .084), (.014, -.037, .078), (.021, -.018, .046), (0, .010, .012)], [(0, -.012, .100), (.020, -.010, .090), (.036, .004, .050), (0, .022, .000)], [(0, .018, .094), (.020, .020, .084), (.041, .030, .052), (0, .036, -.006)]]
m.shell('Jaw', [H0 + np.array(q + [(-x, y, z) for x, y, z in q[-2:0:-1]]) for q in JAW], {'Jaw': 1}, lambda c, n, i: (PIT if n[1] > .6 else SHADE if n[1] < -.3 else FLESH * .9, 0), rough=.001)
m.shell('Neck', rod([(0, 1.420, -.026), (0, 1.500, -.010), (0, 1.580, .002)], [.040, .028, .034], 6), [{'Chest': .5, 'Neck': .5}, {'Neck': 1}, {'Head': 1}], lambda c, n, i: (SHADE, 0))

# --- hair: long and wet, parted, and never at rest
HAIR, WET, DARK = color(33, 41, 43), color(48, 59, 60), color(20, 25, 28)
strands = lambda c, n, i: (DARK if n[1] < -.4 or math.sin(c[0] * 95 + c[1] * 9) < -.65 else WET if n[1] > .45 or math.sin(c[0] * 70 - c[1] * 11 + 1) > .7 else HAIR, 0)
ARCH = ((-1.02, 0), (-1.06, .36), (-.86, .74), (-.44, .97), (0, 1.0), (.44, .97), (.86, .74), (1.06, .36), (1.02, 0))
rows = [[(w * x, y0 + (y1 - y0) * h, z0 + (z1 - z0) * h) for x, h in ARCH] for w, z0, y0, z1, y1 in ((.066, .066, 1.610, .092, 1.728), (.076, .030, 1.590, .052, 1.764), (.080, -.026, 1.575, -.020, 1.766), (.074, -.076, 1.570, -.082, 1.724), (.050, -.096, 1.560, -.106, 1.640))]
sheet(m, 'Hair', rows, [[{'Head': 1.}] * 9] * 5, strands, (.004, .006, .007, .007, .005), rough=.004)


def lock(name, path, widths, weights, thick=.007, rough=.005):
    """A flat strand along a path, thicker in the middle."""
    P = np.array(path, float); grid = []
    for i, c in enumerate(P):
        d = two.unit(P[min(i + 1, len(P) - 1)] - P[max(i - 1, 0)]); o = two.unit((c - [0, c[1], -.01]) * [1, 0, 1] + [0, 0, 1e-6]); o = two.unit(o - d * (o @ d)); a = np.cross(o, d); grid.append([c - a * widths[i], c + o * .014, c + a * widths[i]])
    grid = [r[::-1] for r in grid]; sheet(m, name, grid, [[w] * 3 for w in weights], strands, tuple(thick * f for f in (1, 1, .9, .7, .5, .25)[:len(P)]), rough=rough)


hd, v1, v12, v2 = {'Head': 1.}, {'Veil': 1.}, {'Veil': .4, 'Veil2': .6}, {'Veil2': 1.}
for q, end, wave, w in ((0, .86, .03, .060), (32, .98, .05, .052), (-34, .90, -.06, .054), (56, 1.16, .0, .050), (-54, 1.10, .0, .050)):
    r = math.radians(q); x, z = math.sin(r), -math.cos(r); lock('Locks' if q in (0, 56, -54) else 'Locks between', [(.040 * x, 1.755, .040 * z), (.090 * x, 1.660, .100 * z - .006), (.105 * x, 1.505, .125 * z - .034), (.110 * x + wave * .6, 1.340, .100 * z - .138), (.095 * x + wave * .2, 1.160 + (end - .95) * .4, .070 * z - .190), (.070 * x + wave * 1.1, end, .050 * z - .225)], (w * .7, w, w, w * .95, w * .7, .008), [hd, hd, v1, v12, v2, v2])
for k, end, w in ((1, .93, .058), (-1, 1.02, .054)):
    H = {'Hair' + ('.L' if k > 0 else '.R'): 1.}; lock('Side locks', [(k * .030, 1.758, .040), (k * .076, 1.680, .048), (k * .080, 1.560, .062), (k * .112, 1.420, .126), (k * .100, 1.220, .152), (k * .118, end, .150)], (w * .6, w, w, w, w * .75, .006), [hd, hd, H, H, H, H])
lock('Side locks', [(-.006, 1.752, .070), (-.034, 1.700, .108), (-.050, 1.620, .112), (-.046, 1.530, .118), (-.066, 1.430, .130)], (.014, .022, .022, .018, .004), [hd, hd, hd, {'Head': .5, 'Hair.R': .5}, {'Hair.R': 1.}], thick=.004, rough=.002)

for k, end in ((1, 1.10), (-1, 1.17)):   # over the shoulders
    H = {'Hair' + ('.L' if k > 0 else '.R'): 1.}; lock('Shoulder locks', [(k * .036, 1.752, .000), (k * .092, 1.660, .004), (k * .118, 1.540, .012), (k * .190, 1.452, .040), (k * .218, 1.310, .096), (k * .205, end, .118)], (.030, .046, .054, .056, .044, .006), [hd, hd, {'Head': .5, **{q: .5 * v for q, v in H.items()}}, H, H, H])

# --- arms: thin, out of wide wet sleeves that hang far below the hands
for s, k in (('.L', 1), ('.R', -1)):
    a, b, c = (at[q + s] for q in ('UpperArm', 'Forearm', 'Hand')); e = lambda p, x, y, z: p + np.array([k * x, y, z]); t = lambda p, q, f, x=0, z=0: p + (q - p) * f + np.array([k * x, 0, z]); U, F, H = 'UpperArm' + s, 'Forearm' + s, 'Hand' + s
    m.shell('Sleeves', rod([e(a, -.075, .000, -.002), e(a, -.008, .010, 0), t(a, b, .40, .004), t(a, b, .90, .003, -.004), t(b, c, .16, .004, -.010)], [(.050, .050), (.058, .050), (.046, .042), (.048, .044), (.058, .050)], 6),
        [{'Chest': 1}, {'Chest': .4, U: .6}, {U: 1}, mix(U, F, .35), mix(U, F, .75)], lambda c, n, i: ((PALE if n[1] > .3 or i % 2 else DEEP if n[1] < -.5 or ripple(c) < -1.1 else CLOTH) * .84, 0), rough=.005)
    q = np.arange(8) / 8 * 2 * math.pi; mid = t(b, c, .4)
    sheet(m, 'Cuffs', [[t(b, c, f + (.05 * (-1) ** i if last else 0), rx * math.sin(u), rz * math.cos(u) - o) for i, u in enumerate(q)][::k] for f, rx, rz, o, last in ((.06, .050, .052, .008, 0), (.50, .060, .080, .020, 0), (1.00 if k > 0 else .93, .066, .104, .034, 1))], [[mix(U, F, .75)] * 8, [{F: 1.}] * 8, [{F: 1.}] * 8], cloth(1.15, .55, .84, inner=lambda c_, mid=mid: np.array([mid[0], c_[1], mid[2] - .02])), (.005, .005, .0025), loop=True, rough=.004)
    p = at['Sleeve' + s]; long = 1. if k > 0 else .84
    grid = [[p + [k * (.012 + (.010 if j % 2 else 0)), y * long * (1 + dy * (j % 2)), (j - 2) * w * .5 - z] for j in range(5)] for w, y, z, dy in ((.075, .045, .004, 0), (.098, -.090, .022, 0), (.092, -.230, .046, 0), (.070, -.370, .080, .08), (.034, -.500, .115, -.20))]
    sheet(m, 'Sleeve rags', [r[::k] for r in grid], [[{F: 1.}] * 5] + [[{'Sleeve' + s: 1.}] * 5] * 4, cloth(.95, .30, .84), (.005, .005, .004, .003, .0015), rough=.004)
    m.shell('Arms', rod([t(b, c, .12), t(b, c, .45, .002), t(b, c, .80), t(b, c, .97), e(c, 0, -.016, 0)], [.022, .021, .014, .013, (.012, .018)], 5), [{F: 1}, {F: 1}, {F: 1}, mix(F, H, .5), {H: 1}], lambda c, n, i: (BONE if n[1] > .2 or n[2] > .6 else FLESH if n[2] > -.5 else SHADE * 1.2, 0), rough=.0014)
    p = c + R.palm['LR'[k < 0]]; o = lambda out, up, z: p + np.array([k * out, up, z]); pale = lambda c, n, i: (BONE if n @ [k, 0, 0] > .3 else FLESH, 0)
    m.shell('Hands', rod([o(-.018, .080, 0), o(-.008, .048, .001), o(.004, .012, .001), o(.006, .002, .001)], [(.018, .012), (.031, .012), (.037, .010), (.034, .008)], 5), {H: 1}, pale, rough=.0012)
    for z, long in ((.027, 1.10), (.009, 1.22), (-.010, 1.16), (-.028, .94)):
        path = [o(.006, .014, z), o(.018, .012 - .046 * long, z * 1.2), o(.014, .012 - .088 * long, z * 1.35), o(-.004, .012 - .126 * long, z * 1.45)]
        m.shell('Fingers', rod(path, [.0092, .0082, .0070, .0018], 3), {'Fingers' + s: 1}, lambda c, n, i: (NAIL if i == 2 else BONE if n @ [k, 0, 0] > .2 else FLESH, 0), rough=.0004)
    m.shell('Thumbs', rod([o(-.018, .052, .016), o(-.018, .024, .040), o(-.020, -.008, .052), o(-.026, -.044, .054)], [.0095, .0090, .0070, .0020], 3), {H: 1}, lambda c, n, i: (NAIL if i == 2 else FLESH, 0), rough=.0004)

# --- how it moves. Nothing touches the ground, so every clip is made of keys.
AIR = .17  # hips above their place of rest, in legs
none = Gait(stride=1., frames=30)
s = Style(R, walk=none, run=none, low=-AIR, back=0., lean=(2, 0, 0), stoop=(8, 0, 2), look=(13, 0, 9), hands=((.05, -.93, .16), (.06, -.95, .08)), elbows=((.6, 0, -1), (.6, 0, -1)), feet=((0, 0), (0, 0)), more=dict(openL=(8,), openR=(10,), jaw=(4,)), slow=1.1, wind=.42, blow=.10)
HIT = (-.696, 1.829, 1.352)  # palm at the blow, in legs
W = lambda **q: key(s, **q)


def standing(T=6.4):
    """Hangs upright from its nape as from a line and sinks a little; the head falls to one side. Something is heard: the face is there at once. A hand looks for the throat, finds nothing and drifts away."""
    q = W(hips=(0, 0, 0), lean=(2, 0, 0), chest=(8, 0, 2), head=(13, 0, 9), handL=(.05, -.93, .16), handR=(.06, -.95, .08), jaw=(4,), openR=(10,))
    return act(s, [(0, q), (1.7, W(hips=(.03, -.08, -.03), lean=(3, 2, 0), chest=(14, 5, 5), head=(26, 8, 20), handL=(.04, -.96, .14))), (2.55, W(head=(28, 9, 22), jaw=(2,))), (2.72, W(head=(-10, 30, -10), jaw=(18,))), (2.95, W(hips=(.02, -.03, .02), chest=(9, 12, 0), handR=(.07, -.93, .16))), (3.9, W(head=(-7, 27, -8), jaw=(12,), chest=(7, 12, -1))),
                   (4.55, W(handR=(-.16, -.34, .34), openR=(26,), head=(10, 14, 2), chest=(9, 4, 0))), (4.95, W(handR=(-.15, -.31, .32), openR=(8,), head=(14, 4, 7), hips=(-.02, .03, .01))), (5.75, W(handR=(.08, -.88, .22), openR=(14,), jaw=(5,))), (T, q)], loop=True, waves=[('hips', (.018, .022, .012), 2, .1), ('chest', (1.6, 0, 1.4), 2, .3), ('handL', (.015, .01, .02), 2, .45)])


def eating(T=4.8):
    """Lies in the air over the dead with both hands in the breast of it and draws a breath out; that is held before the face and drunk, and it bends down again at once."""
    down = W(hips=(0, -.36, -.18), lean=(44, 0, 0), chest=(88, 4, 0), head=(62, -4, 6), handL=(.08, -.88, .42), handR=(.10, -.90, .38), openL=(30,), openR=(34,), jaw=(8,)); cup = dict(handL=(-.08, -.32, .50), handR=(-.08, -.35, .49), openL=(4,), openR=(4,), elbowL=(1, -.4, -.2), elbowR=(1, -.4, -.2))
    return act(s, [(0, down), (.8, W(hips=(0, -.40, -.18), chest=(93, -5, 3), head=(70, -10, 12))), (1.15, W(chest=(84, 0, 0), handL=(.10, -.80, .46), handR=(.09, -.82, .44))), (1.9, cup | W(hips=(0, -.22, -.14), lean=(32, 0, 0), chest=(64, 0, 0), head=(58, 0, -4), jaw=(14,))), (2.35, W(head=(26, 0, -6), jaw=(34,), chest=(56, 0, 0))), (2.9, cup | W(head=(8, 0, -4), jaw=(22,), hips=(0, -.16, -.12))), (3.2, W(head=(4, 0, 0), jaw=(2,), lean=(28, 0, 0), chest=(52, 0, 0))),
                   (4.0, W(head=(48, 0, 8), jaw=(10,), openL=(24,), openR=(28,))), (T, down)], loop=True, shake=[('handL', (0, .02, .02), 2.6, .1, 1.1), ('handR', (0, .02, .02), 2.9, .1, 1.1), ('head', (2, 0, 2), 6, 2.3, 2.95)], waves=[('hips', (.012, .016, 0), 2, 0)])


def drifting(T=2.4, speed=1.1):
    """No steps: one hand feels ahead, for a moment it hangs back, and then it is nearer; body and head swing after it and it runs out."""
    q = W(hips=(.02, -.04, -.10), lean=(2, 0, 0), chest=(9, -4, 3), head=(18, -6, 10), handL=(.06, -.93, .16), handR=(.08, -.95, .00), jaw=(4,), openL=(8,))
    return act(s, [(0, q), (.62, W(hips=(.01, .03, -.28), lean=(6, 7, 2), chest=(8, 14, 0), head=(4, 14, -6), handL=(.08, -.52, .66), openL=(30,), jaw=(12,))), (.80, W(hips=(0, .04, -.30), chest=(7, 15, 0))), (1.06, W(hips=(-.01, .05, .24), lean=(18, 2, 0), chest=(20, 4, -2), head=(-4, 4, -8), handL=(.08, -.62, .50), handR=(.12, -.84, -.30))), (1.34, W(hips=(-.02, -.02, .30), lean=(6, -4, 0), chest=(20, -9, 3), head=(14, -12, 4), handR=(.10, -.88, -.24))), (1.8, W(hips=(0, -.07, .14), chest=(15, -8, 4), head=(24, -12, 13), handL=(.06, -.90, .24), openL=(6,), jaw=(3,), handR=(.08, -.94, .02))), (T, q)],
               loop=True, waves=[('hips', (.012, .012, 0), 2, 0), ('handR', (.01, .02, .02), 2, .3)], stride=round(speed * T, 4), speed=speed)


def hunting(T=1.6, speed=3.6):
    """Lies on the air, one arm far ahead and the other forgotten behind it; the body rolls slowly round the line of the reaching hand, and once in a round it snatches."""
    q = W(hips=(0, .02, -.04), lean=(44, 0, -4), chest=(64, 8, 7), head=(30, 0, 12), handL=(.06, -.16, .90), handR=(.34, -.52, -.62), elbowL=(1, -.4, 0), openL=(14,), jaw=(8,))
    return act(s, [(0, q), (.62, W(hips=(.04, .10, .0), lean=(38, -6, 5), chest=(56, -10, -8), head=(36, -8, -6), handL=(.14, -.34, .74), openL=(4,), handR=(.28, -.36, -.72))), (.80, W(chest=(55, -14, -9), handL=(.16, -.38, .70), jaw=(4,))), (.93, W(hips=(0, .04, .16), lean=(52, 6, -4), chest=(68, 18, 6), head=(-8, 4, -10), handL=(-.02, -.02, .99), openL=(44,), jaw=(26,))), (1.12, W(handL=(.0, -.08, .97), openL=(-4,), head=(-2, 4, -6), hips=(0, .0, .14))), (T, q)],
               loop=True, waves=[('hips', (.015, .012, 0), 1, .2)], stride=round(speed * T, 4), speed=speed)


def leaping():
    """Sinks together like cloth in water, is drawn up by the nape with everything streaming below it, and at the end the arms arrive after the body and fall."""
    return act(s, [(.17, W(hips=(0, -.24, -.12), lean=(10, 0, 0), chest=(64, 0, 0), head=(66, 0, 8), handL=(.02, -.72, .24), handR=(.04, -.76, .20))), (.35, W(hips=(0, .28, .14), lean=(46, 0, 0), chest=(62, 4, 0), head=(24, 6, -6), handL=(.30, -.52, -.68), handR=(.34, -.48, -.70), jaw=(16,))), (.58, W(hips=(0, .24, .12), lean=(26, 0, 0), chest=(48, 0, 0), head=(34, 0, 0), handL=(.42, -.10, -.66), handR=(.46, -.04, -.66))),
                   (.82, W(hips=(0, -.12, .02), lean=(2, 0, 0), chest=(28, 0, 0), head=(52, 0, 10), handL=(.44, .02, .50), handR=(.46, -.04, .46), jaw=(6,))), (1.2, {})], air=[.20, .66])


def touch(w=.46, b=.10):
    """Sinks and gathers, rises over its foe with the hand far above the head, waits there, and falls on them with the whole body behind the open palm. The hand closes and takes something along."""
    h = round((w + b) * 30) / 30; w = h - b; x, y, z = HIT
    return act(s, [(.15, W(hips=(-.02, -.12, -.14), lean=(14, 0, 0), chest=(56, -14, 0), head=(50, -8, 10), handR=(.24, -.88, -.18), handL=(.08, -.60, .46))), (w * .82, W(hips=(-.06, .18, -.22), lean=(-6, -14, 0), chest=(10, -42, -8), head=(-12, -14, -16), handR=(.44, .50, -.20), elbowR=(1, .1, -.5), openR=(26,), handL=(.08, -.30, .76), elbowL=(1, -.4, 0), jaw=(10,))), (w, W(hips=(-.06, .20, -.25), chest=(8, -45, -9), handR=(.42, .54, -.24), spotR=(.2, y + .5, .1, 0))),
                   (h, W(hips=(.10, .0, .36), lean=(34, 14, 0), chest=(54, 36, 4), head=(18, 10, 0), handR=(-.24, .06, .97), elbowR=(1, -.4, 0), spotR=(x, y, z, 1), wristR=(-46, 0, 0), openR=(44,), handL=(.36, -.44, -.50), elbowL=(1, 0, -.6), jaw=(30,))), (h + .10, W(hips=(.10, -.10, .40), chest=(66, 42, 4), spotR=(x - .02, y - .30, z - .06, 1), openR=(-8,), jaw=(20,))),
                   (h + .30, W(hips=(.05, -.16, .22), lean=(18, 4, 0), chest=(60, 20, 4), head=(48, 12, 12), handR=(-.10, -.60, .62), spotR=(x + .3, y - .8, z - .5, 0), wristR=(0, 0, 0), jaw=(6,))), (h + .56, W(hips=(0, -.06, .02), chest=(46, 2, 0), head=(50, 2, 12), handL=(.30, -.70, -.10))), (h + .86, {})], hits=[h], by='Cast.R')


def casting(T=2.4):
    """Both hands hold something under water that wants to rise: they are drawn down, the head sinks between the arms, and all of it is torn up again with an open mouth."""
    q = W(hips=(0, .02, 0), lean=(2, 0, 0), chest=(8, 0, 0), head=(14, 0, 4), handL=(.24, -.02, .78), handR=(.24, -.02, .78), elbowL=(1, -.6, -.3), elbowR=(1, -.6, -.3), wristL=(-30, 0, 0), wristR=(-30, 0, 0), openL=(34,), openR=(34,), jaw=(8,))
    return act(s, [(0, q), (.85, W(hips=(0, -.10, -.06), chest=(18, 4, 3), head=(34, 6, 12), handL=(.20, -.20, .74), handR=(.18, -.14, .78), openL=(12,), openR=(12,), jaw=(3,))), (1.15, W(hips=(0, -.11, -.06), chest=(20, 5, 3))), (1.36, W(hips=(0, .10, .02), chest=(2, -4, -2), head=(-10, -4, -8), handL=(.30, .10, .78), handR=(.30, .06, .80), openL=(46,), openR=(46,), jaw=(30,))), (1.75, W(head=(-6, -4, -4), jaw=(24,))), (T, q)], loop=True, shake=[('handL', (.012, .016, 0), 7, .1, 1.2), ('handR', (.014, .012, 0), 8, .1, 1.2)])


def hurt():
    """Struck in the middle like cloth: the belly goes first and hands, head and hair stay where they were; then the face is thrown up, and it sags back into its place."""
    return act(s, [(.07, W(hips=(-.06, .03, -.40), lean=(-14, -6, 4), chest=(54, -12, -6), head=(50, -6, -8), handL=(.12, -.16, .92), handR=(.20, -.26, .88), openL=(40,), openR=(40,), jaw=(8,))), (.22, W(hips=(-.05, .06, -.34), lean=(-10, -10, 4), chest=(14, -28, -12), head=(-24, -26, -18), handL=(.40, -.20, .62), handR=(.56, -.20, .40), jaw=(34,))), (.44, W(hips=(-.02, -.08, -.10), lean=(8, -4, 0), chest=(46, -8, -2), head=(48, -6, 2), handL=(.22, -.56, .44), jaw=(8,))), (.70, {})])


HEAP = W(hips=(0, s.down(.275), -.12), lean=(31, 10, 4), chest=(111, 20, 6), head=(82, 40, 21), jaw=(12,), handL=(.42, -.08, .56), handR=(.56, -.06, .10), elbowL=(1, .2, 0), elbowR=(1, .2, .3), openL=(24,), openR=(30,), wristL=(0, 0, 0))


def falling():
    """The line is cut: the face goes up, the body sinks away below it and the arms stay above as in water; breast, head and last the hands come to rest on the ground."""
    return act(s, [(.12, W(hips=(0, .07, -.05), lean=(-2, 0, 0), chest=(12, 0, 0), head=(-22, 0, -8), jaw=(32,), handL=(.34, -.50, .30), handR=(.36, -.56, .24))), (.24, W(hips=(0, .06, -.06), chest=(10, 0, 0))), (.55, W(hips=(0, s.down(.58), -.12), lean=(12, 4, 0), chest=(42, 8, 2), head=(6, 10, -14), handL=(.52, .34, .20), handR=(.56, .40, .04), elbowL=(1, .1, 0), elbowR=(1, .1, .2))), (.86, W(hips=(0, s.down(.29), -.14), lean=(24, 8, 3), chest=(88, 16, 5), head=(48, 26, 4), handL=(.56, .36, .34), handR=(.66, .34, .02), jaw=(20,))),
                   (1.06, HEAP | W(chest=(116, 20, 6), head=(70, 36, 16), handL=(.50, .16, .50), handR=(.62, .18, .06))), (1.22, HEAP), (1.5, HEAP)])


def rising():
    """Drawn up by the nape: the back comes first, arms and head hang from it like wet cloth; when it hangs in the air again the head comes up last, all at once."""
    return act(s, [(0, HEAP), (.22, HEAP), (.42, W(hips=(0, s.down(.50), -.16), chest=(112, 14, 5), handL=(.40, -.36, .50), handR=(.50, -.36, .16))), (.66, W(hips=(0, s.down(.80), -.16), lean=(46, 6, 2), chest=(108, 10, 4), head=(118, 20, 14), handL=(.18, -.78, .36), handR=(.20, -.80, .26), openL=(0,), openR=(0,), elbowL=(1, 0, -.6), elbowR=(1, 0, -.6))), (1.08, W(hips=(0, -.02, -.10), lean=(18, 2, 0), chest=(76, 4, 2), head=(96, 6, 16), handL=(.12, -.98, .10), handR=(.14, -.98, .04))), (1.34, W(hips=(0, .10, -.02), lean=(3, 0, 0), chest=(22, 0, 2), head=(62, 2, 16), jaw=(2,))), (1.47, W(head=(8, -6, -12), jaw=(26,))), (1.62, W(head=(10, -6, -8), jaw=(20,), hips=(0, .06, 0))), (1.90, {})])


CRY = (-.012, 0., -.124)  # brings the mouth to its place, in legs


def wail(w=.60, b=.14, hold=1.6):
    """Folds round its belly and sinks, slower and slower; then the breast is torn open, the arms are flung down and back and the face opens towards the foe. The cry comes in two waves with a sob between."""
    h = round((w + b) * 30) / 30; e = h + hold; m = (h + e) / 2; arms = dict(handL=(.66, -.62, -.22), handR=(.70, -.60, -.24), elbowL=(.6, -.2, -1), elbowR=(.6, -.2, -1), wristL=(-20, 0, 0), wristR=(-20, 0, 0), openL=(46,), openR=(46,)); o = np.array(CRY)
    cry = arms | W(hips=tuple(o + (0, .14, -.02)), lean=(-10, 0, 0), chest=(-12, 0, 0), head=(-38, 0, -8), jaw=(46,))
    return act(s, [(.26, W(hips=(0, -.22, -.05), lean=(20, 0, 0), chest=(66, 0, 0), head=(64, 0, 8), handL=(-.14, -.48, .34), handR=(-.14, -.52, .32), elbowL=(1, -.4, 0), elbowR=(1, -.4, 0), openL=(-8,), openR=(-8,), jaw=(0,))), (h - b, W(hips=(0, -.30, -.06), lean=(24, 0, 0), chest=(78, 0, 0), head=(74, 0, 4), handL=(-.16, -.46, .34), handR=(-.16, -.50, .32), openL=(-8,), openR=(-8,), jaw=(0,))), (h, cry),
                   (m - .12, W(hips=tuple(o + (.01, .12, -.10)), chest=(-3, 8, 4), head=(-24, 14, 12), jaw=(30,), handL=(.58, -.70, -.10), handR=(.60, -.70, -.12))), (m + .10, W(chest=(-13, 4, 0), head=(-42, 6, -10), jaw=(48,))), (e, cry), (e + .28, W(hips=(0, -.18, 0), lean=(12, 0, 0), chest=(60, 0, 2), head=(68, 6, 16), jaw=(8,), handL=(.20, -.90, .12), handR=(.22, -.92, .06), openL=(6,), openR=(6,), wristL=(0, 0, 0), wristR=(0, 0, 0))), (e + .95, {})],
               hits=[h], by='Mouth', hold=[h, e], waves=[('hips', (.012, .016, 0), 2, 0), ('handL', (.02, .04, .03), 2, 0), ('handR', (.02, .04, .03), 2, .3)], shake=[('jaw', (4.,), 7, h, e), ('head', (1.6, 0, 1.6), 7, h, e), ('chest', (.8, 0, .8), 7, h, e)])


THIN = W(hips=(0, .12, 0), lean=(75, 0, 0), chest=(83, 0, 0), head=(50, 0, 0), handL=(-.36, .20, .93), handR=(-.36, .14, .94), elbowL=(1, -.2, 0), elbowR=(1, -.2, 0), openL=(-6,), openR=(-6,), wristL=(-8, 0, 0), wristR=(-8, 0, 0), jaw=(0,))


def passing():
    """Draws the arms to the breast, is a thin line ahead with both hands in front, and hangs again before the arms have followed; the middle third fits through a wall."""
    return act(s, [(.15, W(hips=(0, -.08, -.18), lean=(2, 0, 0), chest=(54, 0, 0), head=(48, 0, 0), handL=(-.10, -.34, .40), handR=(-.10, -.38, .38), jaw=(14,))), (.38, THIN), (.64, THIN), (.84, W(hips=(0, -.06, .06), lean=(24, 0, 0), chest=(66, 0, 0), head=(66, 0, 10), handL=(.16, -.30, .80), handR=(.20, -.40, .74))), (1.03, {})])


def haunting(gone=.50, h=1.20, T=2.05):
    """Wrings itself out to a thin strand and is gone. Behind its foe the strand grows, over their head, both arms go up and stay there for a breath; then the hand comes down and the rest of it after the hand."""
    x, y, z = HIT; strand = W(hips=(0, -.36, 0), lean=(0, 0, 0), chest=(70, 0, 0), head=(96, 0, 0), handL=(-.16, -.86, .14), handR=(-.16, -.88, .10), openL=(-8,), openR=(-8,), jaw=(0,))
    return act(s, [(.16, W(hips=(0, .08, -.06), lean=(-2, 0, 0), chest=(18, 0, 0), head=(8, 0, -14), jaw=(20,), handL=(.12, -.50, .56), handR=(.14, -.56, .52))), (.34, W(hips=(0, -.16, -.04), chest=(58, 30, 0), head=(70, 20, 0), handL=(-.16, -.62, .34), handR=(-.16, -.66, .30), jaw=(4,))), (gone, strand), (gone + .06, strand), (.86, W(hips=(0, .22, -.12), lean=(0, 0, 0), chest=(16, -6, 0), head=(40, 0, 10), handL=(.40, .50, .30), handR=(.42, .56, .22), elbowL=(1, .1, -.4), elbowR=(1, .1, -.5), openL=(30,), openR=(30,), jaw=(8,))),
                   (.98, W(hips=(-.02, .38, -.20), lean=(-8, -4, 0), chest=(-4, -14, -3), head=(4, 0, 6), handL=(.36, .88, .12), handR=(.34, .92, -.04), openL=(46,), openR=(46,), jaw=(24,))), (1.10, W(hips=(-.03, .40, -.24), chest=(-8, -20, -4), handR=(.32, .92, -.16), spotR=(.2, y + .9, .1, 0))),
                   (h, W(hips=(.10, .0, .36), lean=(34, 14, 0), chest=(54, 36, 4), head=(18, 10, 0), handR=(-.24, .06, .97), elbowR=(1, -.4, 0), spotR=(x, y, z, 1), wristR=(-46, 0, 0), openR=(50,), handL=(.40, .30, .30), jaw=(40,))), (h + .12, W(hips=(.10, -.16, .38), chest=(74, 42, 4), spotR=(x - .02, y - .55, z - .10, 1), openR=(-8,), handL=(.40, -.20, .30), jaw=(24,))),
                   (h + .38, W(hips=(.04, -.24, .16), lean=(16, 6, 0), chest=(72, 18, 4), head=(70, 12, 14), handR=(-.04, -.80, .44), spotR=(x + .3, y - 1.1, z - .6, 0), wristR=(0, 0, 0), handL=(.22, -.70, .10), jaw=(6,))), (T, {})], hits=[h], by='Cast.R')


table = {'Standing': standing(), 'Eating': eating(), 'Walking': drifting(), 'Running': hunting(), 'Leaping': leaping(), 'Striking': touch(), 'Casting': casting(), 'Hurt': hurt(), 'Falling': falling(), 'Rising': rising(), 'Wail': wail(), 'Pass': passing(), 'Dash': haunting()}


CLIP = ['']   # the clip whose cloth is being worked out
STREAM = {'Shin.L': (.10, -.05), 'Foot.L': (.17, -.13), 'Shin.R': (-.06, -.08), 'Foot.R': (-.14, -.02), 'Rag2': (.02, -.03), 'Rag3': (.07, -.10), 'Rag4': (-.05, -.16)}   # passing through: how far each piece lies beside and below the line behind him


def flutter(p, name, t, T):
    """A slow wave runs down the cloth, quicker in a run. Zero where a clip begins and ends."""
    CLIP[0] = name
    loop, more = table[name][2:]; q = 1. if loop else 0. if name in ('Falling', 'Rising') else .8 * bump(t, 0, T)
    if 'hold' in more: a, b = more['hold']; q = .8 * smooth(t / a) * smooth((T - t) / (T - b)); t, T = t - a, b - a
    calm = .3 if name == 'Eating' else 1.; rounds = {'Standing': 3, 'Eating': 2, 'Walking': 1, 'Running': 2, 'Casting': 1, 'Wail': 2}.get(name, 1); w = math.tau * rounds * t / T
    for i, (j, a) in enumerate((('Thigh.L', 3), ('Shin.L', 7), ('Foot.L', 9), ('Thigh.R', 3), ('Shin.R', 7), ('Foot.R', 9), ('Rag', 3), ('Rag2', 6), ('Rag3', 8), ('Rag4', 11), ('Veil', 3), ('Veil2', 8))):
        c = (i % 3) * .9 + (i // 3) * 1.3; x, y, z = (.15 * calm, calm, .12 * calm) if j in ('Rag3', 'Rag4') else (1., .4, .6); p.turns[j] = (x * a * q * (math.sin(w - c) + math.sin(c)), y * a * q * (math.sin(w - c - .8) + math.sin(c + .8)), z * a * q * (math.sin(w - c - 1.6) + math.sin(c + 1.6)))


ASKEW = {'Thigh.L': 0.105, 'Shin.L': 0.28, 'Foot.L': 0.56, 'Thigh.R': 0, 'Shin.R': 0, 'Foot.R': 0.105, 'Rag': 0, 'Rag2': 0, 'Rag3': 0, 'Rag4': 0}   # how far the cloth of a joint is cut to the left of it
def floor(j, tip, out, high=.05, more=None, slant=1.):
    """Cloth that reaches the ground lies down on it at its full length, rather towards out (in the frame of the hips). slant: how steep it may hang, so that the train bends softly and not in one knee."""
    up = J[j][0]; L = np.linalg.norm(np.array(tip) - at[j]); out = np.array(out, float)
    def push(W, P, x):
        if more: x = more(W, P, x)
        root = P[up] + two.unit_turn(W[up]) @ (at[j] - at[up])
        room = smooth((L * 1.05 + high - root[1]) / L)
        if j in ASKEW:   # flying flat, train and strips stream behind him; elsewhere they drift to his left
            U = two.unit_turn(W['Hips']); flat = smooth((.85 - U[1, 1]) / .45) * smooth((P['Hips'][1] - .40) / .30); d = two.unit(x - root); x = root + two.unit(d - U[:, 0] * flat * (.7 * (U[:, 0] @ d) + ASKEW[j])) * L
        if j in STREAM and CLIP[0] == 'Pass':   # the train is drawn after him and never whips up over him
            U = two.unit_turn(W['Hips']); late = {'Rag3': .25, 'Rag4': .45, 'Foot.L': .25, 'Foot.R': .25}.get(j, 0.); flat = smooth((.75 - late - U[1, 1]) / .75); a, b = STREAM[j]; d = two.unit(x - root); d = d + 2.0 * flat * two.unit(np.array([a, b, -1.])); d[1] = min(d[1], .02 * np.linalg.norm(d)); x = root + two.unit(d) * L
        steep = (root[1] - x[1]) / L - slant
        if steep > 0: d = x - root + W['Hips'] @ out * steep * 6 * L; d[1] = 0; x = root + two.unit(d) * math.sqrt(1 - slant * slant) * L - [0, slant * L, 0]
        if x[1] >= high and room == 0: return x
        d = (x - root) / L + W['Hips'] @ out * 1.6 * room; d[1] = 0; dy = np.clip(max(high, x[1] - .15 * L * room) - root[1], -L, L); return root + two.unit(d) * math.sqrt(L * L - dy * dy) + [0, dy, 0]
    return push


def behind(z):
    """push for the hair at the back: below the shoulders the tip stays behind the breast, over the head and beside the arms it is free."""
    def push(W, P, x):
        U = two.unit_turn(W['Chest']); q = U.T @ (x - P['Chest']) + at['Chest']; q[2] = min(q[2], z + 3 * max(0, q[1] - 1.43) + 3 * max(0, abs(q[0]) - .26)); return P['Chest'] + U @ (q - at['Chest'])
    return push


hangs = []
def cloth_joint(j, tip, out, stiff, weight, drag, wind, most, **more): hangs.append(Hang(j, tip, stiff=stiff, weight=weight, drag=drag, wind=wind, most=most, push=floor(j, tip, out, **more)))


for t, k in (('.L', 1), ('.R', -1)):
    cloth_joint('Thigh' + t, at['Shin' + t], (.6, 0, -.4 + .3 * k), 95, .5, 11, .55, 80, high=.17); cloth_joint('Shin' + t, at['Foot' + t], (.8, 0, -.6), 60, .4, 9, .7, 75, high=.17); cloth_joint('Foot' + t, at['Foot' + t] + [0, -.17, -.09], (1, 0, -.2), 45, .3, 9, .8, 70, high=.15)
    cloth_joint('Sleeve' + t, at['Sleeve' + t] + [0, -.46 * (1 if k > 0 else .84), -.10], (k, 0, 0), 32, .8, 11, .6, 62, high=.06)
cloth_joint('Rag', at['Rag2'], (.1, 0, -1), 85, .5, 11, .55, 80, high=.17); cloth_joint('Rag2', at['Rag3'], (.8, 0, -.4), 60, .25, 8, .7, 75, high=.19, slant=.93); cloth_joint('Rag3', at['Rag4'], (1, 0, -.3), 48, .12, 7, .8, 70, high=.20); cloth_joint('Rag4', at['Rag4'] + [.44, -.02, -.18], (1, 0, -.4), 34, .04, 6, .8, 70, high=.17)
cloth_joint('Veil', at['Veil2'], (.3, 0, 1), 60, 1.2, 16, .6, 95, high=.17, more=behind(-.225)); cloth_joint('Veil2', at['Veil2'] + [0, -.46, -.02], (1, 0, .4), 45, 1.2, 14, .6, 85, high=.12, more=behind(-.25))
for t, k in (('.L', 1), ('.R', -1)): cloth_joint('Hair' + t, at['Hair' + t] + [k * .04, -.54, .11], (k, 0, .4), 40, 1., 13, .6, 95, high=.10, more=two.ball(R, 'Chest', (0, 1.33, -.01), .150))
L, Rr = (at['Hand' + q] + R.palm[q[1]] for q in ('.L', '.R'))
two.build(HERE, 'ghost', m, s, table, {'Cast.L': ('Hand.L', L), 'Cast.R': ('Hand.R', Rr), 'Mouth': ('Head', (0, 1.578, .104)), 'Back': ('Chest', (0, 1.30, -.12)), 'HeadTop': ('Head', (0, 1.88, .02))},
          dict(height=1.75, shoulder=1.40, radius=.26, mass=20), hangs=hangs, also=flutter)
