"""Troll: a back like a ledge of rock, arms down to the ground, a tree for a club. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py"""
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import heavy
import two
import upright
from heavy import Rig, rock
from shape import Model, color, mix, ring
from two import AXIS, Gait, Style, act
from upright import rod, sheet

STONE, PALE, DEEP, WARM = color(128, 137, 133), color(139, 148, 142), color(82, 89, 92), color(131, 131, 122)  # his skin: clearly off the floor of the cave, but below the face
FELT = color(66, 54, 47)
FACE, GLOW, CHEEK, NOSE, SHADOW, FLESH = color(130, 139, 136), color(152, 162, 157), color(108, 117, 117), color(118, 122, 120), color(52, 57, 62), color(112, 88, 82)   # the skin of his arms; only the ridges are lighter
ICE, FROST, MOSS, LICHEN = color(168, 189, 196), color(204, 214, 216), color(98, 107, 55), color(134, 134, 78)
FUR, RUB, ROPE = color(86, 56, 42), color(112, 74, 52), color(134, 116, 82)
WOOD, BARK, CUT = color(116, 101, 82), color(82, 71, 60), color(164, 142, 106)
NAIL, TUSK, EYE, PIT = color(70, 72, 70), color(226, 214, 180), color(250, 214, 120), color(30, 26, 28)

Q = 3.3; HQ = 4.1; HALF = .44                                        # size of hands and feet; from a palm to the middle of the block of ice
J = upright.joints(tall=4.05, legs=.74, arms=1.72, wide=1.90, head=.86); H, S = J['Hips'][1][1], J['UpperArm.L'][1][1]; D = S - H
for n, x in (('Neck', (0, S + .14, .10)), ('Head', (0, S + .46, .66)), ('Jaw', (0, S + .41, .80))): J[n] = J[n][0], np.array(x)   # the head hangs ahead of the breast
J = heavy.between_palms(two.fingers(two.toes(J, .088 * Q, .018 * Q), (.022 * HQ, -.046 * HQ)))
G = 2.22                                                              # size of the head
for s, k in (('.L', 1), ('.R', -1)):                                  # shoulder blades carry the arms; the long ears swing
    J['Shoulder' + s] = 'Chest', np.array([k * .24, S + .02, -.10]); J['UpperArm' + s] = 'Shoulder' + s, J['UpperArm' + s][1]; J['Ear' + s] = 'Head', J['Head'][1] + np.array([k * .125, .040, .020]) * G
J['Beard'] = 'Jaw', J['Head'][1] + np.array([0, -.150, .180]) * G; J['Belly'] = 'Spine', np.array([0, H + .10, .02]); J['Mane'] = 'Spine', np.array([.04, S - .16, -.60])
J = {n: J[n] for n in sorted(J, key=lambda n: (n.startswith(('Palms', 'Fingers', 'Toes')), not n.startswith(('Shoulder', 'Hips', 'Spine', 'Chest', 'Neck', 'Head'))))}   # each after the one that carries it
R = Rig(J, tip=.156 * Q, heel=.047 * Q, palm=1.43, flat=.10); at = R.at; also = heavy.follow(R, HALF, (2.02, .20)); R.lips = np.array([0, -.10, .42])
m = Model(77); r = m.rng; o = at['Head']


def hide(c, n, i):
    t = math.sin(c[0] * 7 + c[1] * 5 + 1.1) + math.sin(c[1] * 9 - c[2] * 8)
    return (DEEP if n[1] < -.62 else PALE if n[1] > .55 or t > 1.35 else WARM if t < -1.35 else DEEP * 1.25 if -.12 < t < .10 else STONE), 1



def pelt(c, n, i):
    """Trunk and neck: fur on the back from the neck to the waist, with a torn edge to the skin of the flanks."""
    edge = .10 * math.sin(c[0] * 9 + 1)   # a slow wave: quick ones make a chessboard of the corners
    return (FELT * (1 + .22 * math.sin(c[0] * 19 + c[1] * 11)), 1) if n[2] * .8 + n[1] * -.75 < -.30 and c[1] > H + .50 + edge else hide(c, n, i)


def furred(c, n, i):
    """Arms: the round of the shoulder is furred, from there on skin."""
    return (FELT * (1 + .2 * math.sin(c[0] * 19 + c[1] * 11)), 1) if i < 4 and n[1] > .15 + .25 * math.sin(c[2] * 15) else hide(c, n, i)


def crag(up=lambda n: n[1] * .77 - n[2] * .64, moss=0.):
    """Stone that carries frost and moss on what lies uppermost while it stands."""
    def paint(c, n, i):
        t = math.sin(c[0] * 5.3 + 1) + math.sin(c[1] * 6.1 + c[2] * 4.3)
        if up(n) > .80: return (MOSS if t + moss > .55 else LICHEN if t + moss > .20 else FROST if t < -.45 else PALE), 0
        return (DEEP if up(n) < -.1 else ICE if up(n) > .45 and t < -.2 else STONE * 1.06 if t > 0 else STONE * .90), 0
    return paint


# --- trunk: narrow hips under a breast like a barrel
OUT = ((0, 0), (.05, .40), (.18, .78), (.38, .98), (.60, 1), (.82, .78), (.95, .40), (1, 0))
y = lambda f: H + f * D
TRUNK = [((-.27, H - .16), (.25, H - .20), .36), ((-.33, H + .04), (.33, H - .02), .44), ((-.36, y(.24)), (.44, y(.18)), .47), ((-.44, y(.45)), (.53, y(.37)), .56), ((-.56, y(.66)), (.55, y(.58)), .70), ((-.70, y(.86)), (.48, y(.78)), .86), ((-.72, S + .12), (.36, S - .06), .86), ((-.50, S + .36), (.24, S + .16), .56)]
def loose(rings, rows):
    """The front of the trunk hangs on the belly, its upper corners go along with the shoulder blades."""
    out = []
    for i, (q, w) in enumerate(zip(rings, rows)):
        q = np.array(q); mid, deep, wide = (q[:, 2].max() + q[:, 2].min()) / 2, np.ptp(q[:, 2]) / 2, abs(q[:, 0]).max(); row = []
        for x, _, z in q:
            b = (0, .30, .75, .80, .40, 0, 0, 0)[i] * two.smooth(((z - mid) / deep - .05) / .8); a = (0, 0, 0, 0, .10, .40, .45, .25)[i] * two.smooth((abs(x) / wide - .25) / .6)
            one = {n: f * (1 - a - b) for n, f in w.items()} | ({'Belly': b} if b > .01 else {}) | ({'Shoulder' + ('.L' if x > 0 else '.R'): a} if a > .01 else {}); total = sum(one.values()); row.append({n: f / total for n, f in one.items()})
        out.append(row)
    return out


RINGS = [ring(*q, OUT) for q in TRUNK]
m.shell('Trunk', RINGS, loose(RINGS, [{'Hips': 1}, {'Hips': .9, 'Spine': .1}, {'Hips': .4, 'Spine': .6}, {'Spine': .8, 'Chest': .2}, {'Spine': .3, 'Chest': .7}, {'Chest': 1}, {'Chest': 1}, {'Chest': 1}]), pelt, rough=.016, caps=(.01, .03))
m.shell('Neck', rod([(0, S + .02, -.16), (0, S + .24, .14), (0, S + .40, .40), (0, S + .50, .62)], [(.46, .54), (.38, .42), (.29, .31), (.20, .22)], 8), [{'Chest': 1}, {'Chest': .5, 'Neck': .5}, {'Neck': .5, 'Head': .5}, {'Head': 1}], pelt, rough=.010)

# --- a mane that grows from the brow down the spine: few broad locks, white with frost on top, brown at the root
C = {'Chest': 1}; X = (1, 0, 0)
MANE, RIME, ROOT = color(82, 67, 56), color(146, 127, 106), color(62, 51, 44)   # the root only a little darker: black gaps between light ends look like plates


def trail(weight, way):
    """Hair down the back: it grows from the breast and hangs on a joint of its own, which comes after every move of the back."""
    if way[1] > -.5 or 'Chest' not in weight or len(weight) > 1 and 'Spine' not in weight and 'Neck' not in weight: return weight
    return [weight, weight, {'Chest': .55, 'Mane': .45}, {'Chest': .15, 'Mane': .85}, {'Mane': 1}]


def lock(name, p, way, out, wide, long, thick, weight, tone=MANE, tip=RIME, bend=.10, lean=0.):
    """A heavy lock: it leaves the skin at p, lies on it, swings off it toward its one torn point."""
    if wide > .09:      # a broad one is a bundle of strands: only the stone skin may look like slabs
        d = two.unit(way); u = two.unit(np.array(out, float) - d * (np.array(out, float) @ d)); w = np.cross(u, d); n = 2 if wide < .14 else 3 if wide < .28 else 4
        for q in range(n):
            x = (q - (n - 1) / 2) / n * 2; f = (1., .70, .88, .60)[(q + int(wide * 1000)) % 4]; lock(name, np.array(p, float) + w * wide * x + u * .02 * (q % 2), d + w * .16 * x, out, min(.088, wide / n * 1.25), long * f, thick * .75, weight, tone * (1, .86, 1.1)[q % 3], tip, bend * .3 * f, lean + x * .5)
        return
    d = two.unit(way); u = two.unit(np.array(out, float) - d * (np.array(out, float) @ d)); w = np.cross(u, d); p = np.array(p, float); side = lean * wide
    def cut(f, x, t):
        q = p + d * long * f + u * bend * f * f + w * side * f * f; e = w * wide * x
        return np.array([q + e, q + e * .45 + u * thick * t, q - e * .35 + u * thick * t * .8, q - e, q - u * thick * .9])
    end = p + d * long + u * bend + w * side
    m.shell(name, [cut(-.16, .55, .2), cut(.14, 1, 1), cut(.48, .92, 1.1), cut(.78, .52, .8), np.array([end])], trail(weight, d), lambda c, n, i: ((tone if i < 2 else tone * .5 + tip * .5 if i < 3 else tip) if n @ u > .05 else ROOT, 0), rough=.016)


def clump(name, p, way, out, wide, long, thick, weights, tone=1., heavy_=.45, lean=0., torn=(0, .5, -.1, .8, .1), root=None):
    """A matted clump: thick and broad, it lies on the one below and is drawn down by its own weight; its end is torn into two or three uneven corners. wide: half of it."""
    c, d = np.array(p, float), two.unit(way); rows = []; n = 6
    for i in range(n):
        u = np.array(out, float); u = two.unit(u - d * (u @ d)); w = np.cross(u, d); a = wide * (.66, 1, 1.04, .90, .66, .34)[i]; h = thick * (.5, 1, 1.05, .95, .70, .35)[i]
        rows.append(np.array([c + w * a * x + u * h * y + d * (torn[q] * wide * .55 if i == n - 1 and q < 5 else 0) for q, (x, y) in enumerate(((-1, -.1), (-.58, .72), (.08, 1), (.62, .66), (1, -.1), (.5, -.6), (-.5, -.6)))]))
        d = two.unit(d * (1 - heavy_ * .5) + np.array([lean, -1, 0]) * heavy_ * .5); c = c + d * long / (n - 1)
    m.shell(name, rows, weights, lambda c, n_, i: (((ROOT * 1.15 if root is None else root) if i == 0 else MANE * (.80 if i < 2 else 1) * tone if i < 3 else (MANE * .5 + RIME * .5) * tone if i < 4 else RIME * tone) if n_ @ np.array(out, float) > -.1 else ROOT, 0), rough=.10 * wide, caps=(.0, .02))


NK, ON = {'Neck': .5, 'Chest': .5}, [C, C, {'Chest': .65, 'Mane': .35}, {'Chest': .25, 'Mane': .75}, {'Mane': 1}, {'Mane': 1}]
LOW = [{'Chest': .6, 'Spine': .4}, {'Chest': .5, 'Spine': .2, 'Mane': .3}, {'Spine': .3, 'Mane': .7}, {'Mane': 1}, {'Mane': 1}, {'Mane': 1}]
for p, way, out, wide, long, thick, w, tone, lean in (      # from the waist up: each lies on those before it
        ((-.02, S - .50, -.66), (-.05, -1, .10), (0, .1, -1), .36, .74, .13, LOW, .84, -.10),
        ((-.52, S - .18, -.56), (-.10, -1, .05), (-.45, .1, -1), .30, .78, .14, LOW, .96, -.12),
        ((.50, S - .24, -.54), (.10, -1, .05), (.45, .1, -1), .34, .96, .15, LOW, .90, .12),
        ((.30, S + .28, -.56), (.10, -1, -.16), (.25, .35, -1), .40, 1.02, .17, ON, 1.06, .06),
        ((-.34, S + .30, -.54), (-.10, -1, -.18), (-.25, .35, -1), .44, .80, .18, ON, .96, -.08),
        ((.02, S + .44, -.34), (.04, -.75, -.9), (0, .8, -1), .30, .92, .16, ON, 1.10, .02),
        ((-.20, S + .46, .10), (-.55, -.45, -.8), (-.5, 1, -.2), .22, .60, .12, NK, .92, -.3),
        ((.22, S + .46, .06), (.55, -.45, -.8), (.5, 1, -.2), .24, .70, .12, NK, 1.02, .3),
        ((.0, S + .60, .30), (.03, -.15, -1), (0, 1, -.1), .20, .64, .11, NK, 1.08, .0)):
    clump('Mane', p, way, out, wide, long, thick, w, tone, lean=lean)

# --- head: low and broad, a brow like a lintel, a long nose
HEAD = [[(0, -.075, .205), (.045, -.077, .200), (.090, -.078, .175), (.128, -.076, .120), (.140, -.070, .050), (.132, -.060, -.020), (.090, -.050, -.085), (0, -.045, -.105)],
        [(0, -.020, .208), (.040, -.020, .204), (.094, -.022, .184), (.142, -.026, .122), (.152, -.022, .050), (.144, -.012, -.025), (.098, -.004, -.100), (0, .000, -.122)],
        [(0, .018, .194), (.034, .014, .186), (.080, .008, .174), (.130, .014, .124), (.146, .020, .050), (.138, .026, -.026), (.096, .032, -.100), (0, .038, -.124)],
        [(0, .036, .186), (.030, .030, .164), (.074, .026, .154), (.120, .034, .120), (.138, .042, .050), (.132, .048, -.026), (.092, .054, -.098), (0, .060, -.120)],
        [(0, .050, .192), (.030, .056, .160), (.074, .060, .148), (.120, .062, .116), (.136, .064, .050), (.130, .070, -.026), (.090, .076, -.094), (0, .080, -.114)],
        [(0, .070, .204), (.036, .078, .212), (.086, .084, .202), (.132, .084, .152), (.140, .084, .054), (.128, .090, -.024), (.086, .096, -.084), (0, .100, -.102)],
        [(0, .112, .170), (.034, .112, .168), (.072, .112, .148), (.100, .112, .104), (.106, .116, .040), (.096, .120, -.022), (.066, .122, -.066), (0, .124, -.080)]]
full = lambda q: np.array(q + [(-x, y, z) for x, y, z in q[-2:0:-1]]) * G + o


def face(c, n, i):
    x, z = abs(c[0]) / G, (c[2] - o[2]) / G
    if z > .09 and i in (3, 4) and .018 < x < .125: return PIT * (1.2 if i == 3 else 1.6), 0      # the sockets, and the brow's shadow over them
    if z > .09 and i == 2 and .018 < x < .11: return SHADOW, 1
    if z > .04 and i == 1 and x > .05: return GLOW, 1                     # cheekbones
    return (DEEP if n[1] < -.4 else CHEEK * .82 if n[1] > .5 and z < .12 and i > 4 else CHEEK if z > .05 and i == 0 or z < .02 else FACE), 1


m.shell('Face', [full(q) for q in HEAD], {'Head': 1}, face, rough=.005, hold=(0, 3, 4), caps=(-.01, .008))
m.shell('Nose', [np.array([(x0, y1, z1), (x0 + w, y0, z0), (x0 + w * .8, y2, z2), (x0 - w * .8, y2, z2), (x0 - w, y0, z0)]) * G + o for x0, y1, z1, w, y0, z0, y2, z2 in ((0, .066, .212, .024, .052, .190, .036, .170), (.004, .026, .262, .032, .010, .222, -.004, .184), (.002, -.026, .296, .046, -.044, .246, -.056, .196), (.000, -.064, .288, .030, -.074, .250, -.072, .205))], {'Head': 1},
        lambda c, n, i: (SHADOW if n[1] < -.4 else FLESH if i > 1 else GLOW if n[1] > .35 else NOSE, 1), rough=.003, caps=(0, .006))
for k in (1, -1):
    mid = o + np.array([k * .076, .0440, .1500]) * G; u = two.unit([k * .80, .04, -.42]); v = np.array([0, 1, 0.]); w = np.cross(u, v) * k
    m.shell('Eyes', [np.array([mid + (u * a * q + v * b * q + w * d) * G * 1.15 for a, b in ((-.018, -.001), (-.005, .0070), (.011, .0072), (.019, .002), (.008, -.0066), (-.008, -.0064))]) for q, d in ((1, -.006), (.92, .006), (.40, .0095))], {'Head': 1}, lambda c, n, i: (PIT if i > 1 or n[2] > .75 else EYE, 0), caps=(0, .0005))
    e = lambda x, y, z: o + np.array([k * x, y, z]) * G     # long ears that hang
    m.shell('Ears', [np.array([e(.118, .070, .030), e(.124, .040, .050), e(.122, -.006, .030), e(.112, .030, -.010)]), np.array([e(.225, .086, .020), e(.232, .030, .044), e(.222, -.034, .022), e(.212, .026, -.008)]), np.array([e(.330, .050, .012), e(.336, .006, .028), e(.324, -.046, .012), e(.318, .004, -.006)]), np.array([e(.425, -.050, -.010)])], [{'Head': .8, 'Ear' + ('.L' if k > 0 else '.R'): .2}, {'Head': .15, 'Ear' + ('.L' if k > 0 else '.R'): .85}, {'Ear' + ('.L' if k > 0 else '.R'): 1}, {'Ear' + ('.L' if k > 0 else '.R'): 1}], lambda c, n, i: (FLESH * .9 if i == 2 else SHADOW * 1.3 if n[2] > .5 else CHEEK, 1), rough=.003)
rock(m, 'Lintel', o + np.array([.002, .100, .158]) * G, (0, .66, .74), X, .275, .084, .046, {'Head': 1}, lambda c, n, i: ((FACE * .5 + GLOW * .5) if n[1] > .2 else PIT * 1.6 if n[1] < -.2 else FACE, 1), n=8, rough=.14, tip=.74)
JAW = [[(0, -.196, .176), (.056, -.190, .166), (.108, -.172, .122), (.130, -.146, .066), (.128, -.120, .008), (0, -.118, -.020)], [(0, -.140, .240), (.070, -.136, .222), (.126, -.124, .162), (.152, -.110, .090), (.150, -.098, .006), (0, -.094, -.034)], [(0, -.080, .232), (.060, -.080, .218), (.112, -.084, .168), (.138, -.086, .096), (.138, -.084, .010), (0, -.080, -.034)]]
m.shell('Jaw', [full(q) for q in JAW], {'Jaw': 1}, lambda c, n, i: (PIT * 1.4 if n[1] > .8 else SHADOW if n[1] < -.4 else FACE if i else CHEEK, 1), rough=.005)
for x, h in ((.078, .100), (-.084, .078)):
    m.shell('Teeth', [(np.array([(x - .018, -.100, .206), (x + .018, -.100, .202), (x, -.100, .176)])) * G + o, np.array([(x - .013, -.090 + h * .6, .216), (x + .013, -.090 + h * .6, .213), (x, -.090 + h * .6, .194)]) * G + o, np.array([(x * 1.03, -.090 + h, .210)]) * G + o], {'Jaw': 1}, lambda c, n, i: (TUSK * (.85 if i == 0 else 1), 0))
for x, y0, z, long, w in ((-.094, -.152, .156, .08, .020), (-.038, -.168, .192, .24, .026), (.020, -.170, .198, .13, .022), (.078, -.155, .170, .17, .022)):   # old ice in the beard
    p = np.array([x, y0, z]); m.shell('Beard', [np.array([p + [w * f * math.sin(t), -long * d, w * .8 * f * math.cos(t) - .02 * d] for t in np.arange(5) / 5 * 2 * math.pi]) * G + o for f, d in ((1.05, -.12), (1, .15), (.62, .62))] + [np.array([p + [.004, -long, -.03]]) * G + o], [{'Jaw': 1}, {'Jaw': .7, 'Beard': .3}, {'Beard': 1}, {'Beard': 1}], lambda c, n, i: ((ICE if n[2] > .2 else ICE * .82) * [.94, .97, .95], 0), rough=.004)

# --- limbs
for s, k in (('.L', 1), ('.R', -1)):
    a, b, c = (at[q + s] for q in ('UpperArm', 'Forearm', 'Hand')); e = lambda p, x, y, z: p + np.array([k * x, y, z]); t = lambda p, q, f, x=0, z=0: p + (q - p) * f + np.array([k * x, 0, z])
    B = 'Shoulder' + s; U, F, Ha = 'UpperArm' + s, 'Forearm' + s, 'Hand' + s
    big = 1.14 if k > 0 else .98
    m.shell('Arms', rod([e(a, -.52, .10, -.06), e(a, -.26, .17, -.05), e(a, .02, .10, -.03), e(a, .15, -.16, 0), t(a, b, .38, .03), t(a, b, .72, .005, .004), t(a, b, 1.0, 0, -.010), t(b, c, .24, .015), t(b, c, .55, .012), t(b, c, .90), e(c, 0, -.050, 0)],
        [(.32 * big, .30 * big), (.46 * big, .44 * big), (.50 * big, .48 * big), (.42 * big, .41 * big), (.30, .28), (.200, .185), (.190, .175), (.285, .260), (.300, .270), (.205, .190), (.100, .120)], 9),
        [{'Chest': .4, B: .6}, {'Chest': .1, B: .75, U: .15}, {B: .45, U: .55}, {B: .1, U: .9}, {U: 1}, mix(U, F, .15), mix(U, F, .5), mix(U, F, .95), {F: 1}, mix(F, Ha, .25), {Ha: 1}], furred, rough=.014)
    # the shoulder is one heavy mass that hangs over the arm; only its hem is torn, in a few uneven lobes
    ball = e(a, .02, .06, -.03); ax = two.unit(np.array(b) - a); out_ = two.unit(np.array([k, 0, 0]) - ax * (k * ax[0])); fore_ = np.cross(out_, ax) * (1 if np.cross(out_, ax)[2] > 0 else -1); L_ = np.linalg.norm(np.array(b) - a)
    HEM = (.52, .34, .46, .30, .16, .08, .05, .08, .22, .58, .40, .70) if k > 0 else (.66, .42, .30, .44, .18, .08, .05, .08, .26, .46, .62, .38); LOBE = (1.05, .95, 1.06, 1, 1.07, 1.07, 1.07, 1.07, 1.05, 1.07, .97, 1.06)   # from his side to the front, the breast, the back
    rows = []
    for n_, (go, x_) in enumerate(((16, 0), (48, 0), (84, 0), (90, .45), (90, 1), (90, .86))):   # the last ring closes it just inside the hem; light paint there, because the build darkens what lies under the hanging arm, and that showed black as the arm went up
        row = []
        for q in range(12):
            f = q / 12 * 2 * math.pi; q_ = out_ * math.cos(f) + fore_ * math.sin(f); down = HEM[q] * x_ * L_; g = math.radians(go)
            rad = np.interp(down / L_, (0, .30, .72), (.52 * big, .42, .31)) * (1 + (LOBE[q] - 1) * (0, .6, 1, 1.2, 1.3, 0)[n_]) * (1, 1.05, 1.15, 1.18, 1.07, .62)[n_]
            row.append(ball + (-ax * math.cos(g) + q_ * math.sin(g)) * rad + ax * down)
        rows.append(np.array(row))
    m.shell('Mane', rows, [{B: .7, 'Chest': .3}, {B: .7, U: .3}, {B: .35, U: .65}, {B: .1, U: .9}, {U: 1}, {U: 1}], lambda c, n, i: (MANE * 2.1 if i > 3 else ROOT if n[1] < -.35 else (MANE if i < 2 else MANE * .5 + RIME * .5 if i < 3 else RIME) * (.93 + .10 * math.sin(c[2] * 9 + k)), 0), rough=.020, caps=(.03, 0))
    for side_, fw, up_, long, wide, tone in ((.30, .16, .96, .74, .25, .86), (.62, -.20, .78, .88, .29, 1.04), (.20, -.36, .88, .70, .24, .94)):   # matted clumps lie over it and hang down the arm, each over the last
        v_ = two.unit(out_ * side_ + fore_ * fw - ax * up_); clump('Mane', ball + v_ * .36 * big, out_ * .9 + fore_ * fw + ax * .45 + v_ * .75, v_, wide, long, .10, [{B: .8, 'Chest': .2}, {B: 1}, {B: .9, U: .1}, {B: .8, U: .2}, {B: .65, U: .35}, {B: .5, U: .5}], tone, heavy_=.62, lean=.10 * k, root=MANE * .9)   # they stay with the shoulder blade: on the arm they turned inside out as it went up
    for f, long, wide, tone in ((.16, .56, .15, .92), (.50, .40, .12, 1.05)):       # two clumps hang from the forearm
        clump('Cuffs', t(b, c, f, .15, -.15), (k * .30, -1, -.30), (k * .8, 0, -.7), wide, long, .08, {F: 1}, tone)
    heavy.hand(m, R, s, k, HQ, hide, NAIL, thick=.92)
    a, b, c = (at[q + s] for q in ('Thigh', 'Shin', 'Foot')); Th, Sh, Fo = 'Thigh' + s, 'Shin' + s, 'Foot' + s
    m.shell('Legs', rod([e(a, -.05, .08, -.01), e(a, -.01, -.14, 0), t(a, b, .52, .01, .010), t(a, b, .88, 0, .016), t(a, b, 1.06, 0, .018), t(b, c, .34, .006, -.018), t(b, c, .70, 0, -.010), t(b, c, .96), e(c, 0, -.060, .008)],
        [(.22, .20), (.290, .27), (.265, .24), (.215, .200), (.208, .192), (.235, .210), (.195, .175), (.168, .155), (.165, .142)], 8),
        [{'Hips': 1}, {'Hips': .4, Th: .6}, {Th: 1}, mix(Th, Sh, .25), mix(Th, Sh, .6), {Sh: 1}, {Sh: 1}, mix(Sh, Fo, .4), {Fo: 1}], hide, rough=.012)
    rock(m, 'Knees', t(b, c, .10, .02, .185), (k * .25, .15, .95), X, .13, .15, .06, {Sh: 1}, lambda c, n, i: (PALE if n[1] > 0 else DEEP, 0), n=6)
    heavy.foot(m, R, s, k, Q, hide, NAIL, wide=1.35)

# --- a torn hide round the hips, tied with rope
n = 14; a = np.arange(n) / n * 2 * math.pi; low = H + np.array([-.62, -.48, -.58, -.44, -.60, -.42, -.48, -.40, -.46, -.42, -.58, -.46, -.60, -.50])
rows = [[(x * math.sin(t), y0 - .04 * math.cos(t), (z if math.cos(t) > 0 else zb) * math.cos(t)) for t in a] for x, y0, z, zb in ((.530, H + .10, .415, .395), (.600, H - .16, .430, .420))]
rows.append([(.660 * math.sin(t), y0, (.455 if math.cos(t) > 0 else .430) * math.cos(t)) for t, y0 in zip(a, low)])
part = lambda t, q: {'Hips': 1 - q * abs(math.sin(t)) ** .5, 'Thigh.' + 'RL'[math.sin(t) > 0]: q * abs(math.sin(t)) ** .5} if abs(math.sin(t)) > .01 else {'Hips': 1.}
sheet(m, 'Hide', rows, [[{'Hips': 1.}] * n, [part(t, .40) for t in a], [part(t, .74) for t in a]], lambda c, n, i: (FUR * .7 if n[1] < -.6 else RUB if math.sin(c[0] * 15 + c[2] * 12) > .3 else FUR, 0), (.018, .016, .010), loop=True, rough=.014)
belt = [[(.555 * math.sin(t), y0 - .04 * math.cos(t), (.445 if math.cos(t) > 0 else .425) * math.cos(t)) for t in np.arange(12) / 12 * 2 * math.pi] for y0 in (H + .10, H + .02)]
sheet(m, 'Rope', belt, {'Hips': 1}, lambda c, n, i: (ROPE if (int(math.atan2(c[0], c[2]) * 2.2 + 9)) % 2 else ROPE * .78, 0), .020, loop=True)

# --- club: a young tree, torn out, with the stumps of its roots
p = at['Hand.R'] + R.palm['R']; ux = np.array([1., 0, 0]); up = np.cross(AXIS, ux); GAP = -.205; n = 8; a = np.arange(n) / n * 2 * math.pi
seg = [(-.62, .060, .0, .004), (-.54, .062, 0, 0), (.20, .054, 0, 0), (.46, .076, .010, .010), (.78, .098, .022, .020), (1.08, .122, .012, .034), (1.36, .138, -.012, .024), (1.60, .160, -.018, .010), (1.78, .192, .0, .0), (1.92, .182, .012, -.006), (2.02, .110, .010, .004)]
KNOT = {(4, 5): 1.5, (5, 2): 1.55, (7, 6): 1.35, (8, 0): 1.42, (8, 3): 1.5, (8, 5): 1.38, (9, 1): 1.35, (9, 6): 1.45}
m.shell('Club', [np.array([p + AXIS * z + ux * (math.sin(t) * (q := rad * (KNOT.get((i, j)) or (r.uniform(.90, 1.08) if i > 2 else 1))) + x) + up * (math.cos(t) * q + y0) for j, t in enumerate(a)]) for i, (z, rad, x, y0) in enumerate(seg)], {'Hand.R': 1},
        lambda c, n, i: (CUT if i == 0 or i > 9 else WOOD * 1.12 if i == 1 else ICE if i > 6 and n[2] < -.75 else BARK if math.sin(c[0] * 31 + c[1] * 23 + c[2] * 17) > .1 else WOOD, 0), rough=.002)
for z, t, long in ((.92, 2.2, .24), (1.30, 5.2, .20), (1.16, .6, .13)):   # stumps of branches
    d = ux * math.sin(t) + up * math.cos(t); q = p + AXIS * z + up * .025; m.shell('Stumps', rod([q + d * .04, q + d * .15, q + d * (.12 + long * .6) + AXIS * long * .45], [.046, .036, .024], 5), {'Hand.R': 1}, lambda c, n, i: (CUT if i > 1 else BARK, 0), rough=.002)

R.guard(m, .27, ('Club', 'Stumps'))

# --- how it moves: patient and heavy. The hips lead, the breast comes after them, head and arms last; every step takes his whole weight
TRAIL = (.66, .03, -.74)                                   # the club drags behind
s = Style(R, low=.17, back=.10, lean=(12, 0, 0), stoop=(43, 0, 0), look=(8, 0, 0), hands=((.40, -.86, -.02), (.20, -.92, .10)), elbows=((1, .15, -.5), (1, .05, -.6)), feet=((.12, .10), (.12, -.10)), toe=(8, 10), knees=((.45, 0, 1), (.45, 0, 1)),
          more=dict(aimR=(*TRAIL, 1), openL=(14,)), slow=1.85, wind=.84, blow=.12, alert=.50, breath=1.5, leap=.13, late=dict(hips=-.04, lean=-.02, chest=.03, head=.09, jaw=.04, handL=.07, elbowL=.07, openL=.10, handR=.03, aimR=.05),
          walk=Gait(stride=1.18, frames=44, duty=(.66, .66), lift=(.11, .11), heel=(30, 30), back=(40, 40), land=(-14, -14), low=.115, bob=0, tilt=0, lean=3, chest=3, nod=0, narrow=.75, swing=(.30, .09), rise=.07, lag=.10, also=two.weight(sway=.115, drop=.055, rise=.030, surge=.022, roll=8, twist=11, turn=12, nod=7, shrug=9, arms=.06)),
          run=Gait(stride=2.05, frames=27, duty=(13 / 27, 13 / 27), off=14 / 27, lift=(.18, .18), heel=(38, 38), back=(56, 56), land=(-6, -6), drop=.06, low=.17, bob=-.022, tilt=0, lean=7, chest=6, nod=0, look=-3, narrow=.7, hands=((.22, -.80, .28), (.28, -.82, .10)), swing=(.50, .18), rise=.18, lag=.10, also=two.weight(sway=.075, drop=.045, rise=.012, surge=.02, roll=8, twist=15, turn=16, nod=9, shrug=10, arms=.08)),
          cast=dict(aimR=(.30, .55, 1, 1), openL=(40,), handR=(.16, -.42, .74), handL=(.10, -.30, .80)))
charge = Gait(stride=3.10, frames=18, duty=(6 / 18, 6 / 18), lift=(.26, .26), heel=(46, 46), back=(74, 74), land=(-4, -4), drop=.07, low=.21, bob=-.045, tilt=0, lean=16, chest=18, nod=0, look=4, narrow=.6, hands=((.12, -.42, .62), (.34, -.74, -.10)), swing=(.30, .16), rise=.14, elbows=((1, .1, -.4), (1, .1, -.7)), also=two.weight(sway=.045, drop=.03, rise=.01, surge=.03, roll=7, twist=17, turn=13, nod=9, shrug=9, arms=.06, late=.07))
ASIDE = (.95, .10, .30)


def waits():
    """Stands and waits: two slow breaths, his weight goes from one leg to the other, he lets the club fall back into his hand, snorts, and is never at rest as a whole."""
    T = 4.0 * s.slow ** .5; at = lambda u, **q: (u * T, q); still = dict(hips=(0, 0, 0), lean=(0, 0, 0), chest=(0, 0, 0), head=(0, 0, 0))
    return act(s, [at(0, **still, handL=s.hands[0], handR=s.hands[1], aimR=(*TRAIL, 1), openL=(14,), toeL=(0, 0), toeR=(0, 0), jaw=(0,), shrugL=(0, 0), shrugR=(0, 0)),
                   at(.10, hips=(.02, -.012, 0)), at(.14, lean=(0, 1, .5)), at(.20, hips=(.085, -.030, .010), head=(0, 1, -1)), at(.24, lean=(0, 5, 3.4), chest=(1, 3, -1)), at(.27, toeR=(9, 0), shrugL=(-5, 0), shrugR=(5, -3)), at(.31, chest=(2, 7, -3.4), head=(1, -4, 1)), at(.35, handR=(.25, -.88, .06), head=(2, -7, 2)),
                   at(.40, hips=(.092, -.036, .012), openL=(38,), toeR=(9, 0)), at(.44, lean=(0, 5.4, 3.6), chest=(1, 7, -3), jaw=(0,)), at(.47, hips=(.05, -.016, 0), jaw=(13,), head=(-5, -4, 1)), at(.51, jaw=(3,), head=(6, 0, 0), toeR=(0, 0)), at(.56, lean=(0, -1, -.6), chest=(-1, 1, .6), openL=(4,)),
                   at(.60, hips=(-.070, -.026, .006), jaw=(0,), handR=(.19, -.80, .15), aimR=(.62, .19, -.70, 1)), at(.635, aimR=(*TRAIL, 1), handR=(.20, -.93, .10)), at(.66, lean=(0, -5, -3.0), chest=(3, -5, 2.6), head=(2, 3, -1), shrugR=(-5, 2), shrugL=(6, 0), toeL=(6, 0)), at(.72, handL=(.34, -.83, .06), chest=(1, -6, 3), head=(0, 6, -2)),
                   at(.80, hips=(-.074, -.030, .004), head=(0, 5, -2), toeL=(6, 0)), at(.86, lean=(0, -4, -2), chest=(1, -3, 1.6), toeL=(0, 0)), at(.91, hips=(-.02, -.010, 0)), (T, still | dict(handL=s.hands[0], handR=s.hands[1], openL=(14,), shrugL=(0, 0), shrugR=(0, 0)))],
               loop=True, waves=[('chest', (-2.6, 0, 0), 2, 0), ('head', (1.5, 0, 0), 2, .04), ('hips', (0, .008, 0), 2, .06), ('shrugL', (5, 2), 2, .05), ('shrugR', (5, 2), 2, .07)])


def roar(hold=1.3):
    """Draws in air: breast and shoulders swell and lean back, the head sinks between them. Then the head is thrust far ahead and low, jaw wide open, and stays there while he roars. Both arms go out low and back, never up: a raised arm is a blow. The club drags behind him. Then the air is gone: he hangs, and gathers himself."""
    k = s.slow ** .7; a = .6; b = a + .2; e = b + hold; back = dict(elbowL=(1, .2, -.7), elbowR=(1, .2, -.7), aimR=(*TRAIL, 1))
    held = dict(hips=(0, -.17, .27), lean=(24, 0, 0), chest=(20, 0, 0), head=(-44, 0, 0), jaw=(42,), handL=(.62, -.74, -.40), openL=(54,), handR=(.62, -.76, -.36), toeR=(14, 0), shrugL=(-4, -14), shrugR=(-4, -14), **back); peak = dict(hips=(0, -.19, .30), chest=(23, 0, 0), head=(-48, 0, 0), jaw=(48,))
    return act(s, [(a * .25, dict(hips=(0, -.02, -.05), lean=(-5, 0, 0), chest=(-10, 0, 0), head=(8, 0, 0), shrugL=(8, 0), shrugR=(8, 0), handL=(.56, -.74, -.06), openL=(30,), handR=(.46, -.80, -.04), **back)), (a * .60, dict(hips=(0, .01, -.13), lean=(-12, 0, 0), chest=(-22, 0, 0), head=(20, 0, 0), jaw=(3,), handL=(.60, -.76, -.14), handR=(.56, -.78, -.12), shrugL=(18, -4), shrugR=(18, -4))), (a * .95, dict(hips=(0, .02, -.16), lean=(-14, 0, 0), chest=(-27, 0, 0), head=(26, 0, 0), jaw=(0,), handL=(.62, -.74, -.18), openL=(40,), handR=(.60, -.76, -.16), shrugL=(22, -6), shrugR=(22, -6))),
                   (b - .03, dict(hips=(0, -.12, .18))), (b, held), (b + .20, held | peak), (b + .42, dict(hips=(0, -.17, .28), chest=(20, 0, 0), head=(-44, 0, 0))), (e - .30, dict(hips=(0, -.18, .28), chest=(21, 0, 0), head=(-44, 0, 0), jaw=(40,))), (e, held | peak),
                   (e + .30 * k, dict(hips=(0, -.13, .05), lean=(7, 0, 0), chest=(13, 0, 0), head=(12, 0, 0), jaw=(12,), handL=(.48, -.84, .06), openL=(24,), handR=(.34, -.88, .10), toeR=(0, 0), shrugL=(-6, 4), shrugR=(-6, 4))), (e + .46 * k, dict(hips=(0, -.06, 0), chest=(4, 0, 0), head=(5, 0, 0), jaw=(7,))), (e + .72 * k, {})],
               [('L', a - .06, b, .10, .24, .08), ('L', e + .20 * k, e + .44 * k, 0, 0, .05)], hold=[round(b + .2, 4), e], waves=[('hips', (0, .004, .008), 2, 0), ('chest', (1.2, 0, 1.6), 3, .1), ('head', (2.0, 5, 2.6), 5, .2), ('jaw', (4,), 6, 0), ('handL', (.012, .020, .012), 3, .1), ('handR', (.012, .018, .012), 3, .3)])


def stone(hold=2.0):
    """Goes down on its shins behind both arms and draws in the head: a boulder with moss on it. Then it breathes again, and pushes itself up one leg at a time."""
    k = s.slow ** .7; b = .8; e = b + hold; held = dict(hips=(0, -.44, -.10), lean=(54, 0, 0), chest=(42, 0, 0), head=(24, 0, 0), handL=(-.10, -.5, .4), elbowL=(1, .25, -.5), spotL=(.06, .12, 1.02, 1), openL=(0,), handR=(-.1, -.5, .4), elbowR=(1, .25, -.5), spotR=(.26, .15, 1.06, 1), aimR=(-1, .03, .22, 1), toeR=(34, 0), toeL=(28, 0), kneeL=(1, 0, .8), kneeR=(1, 0, .8), jaw=(0,))
    return act(s, [(.30, dict(hips=(0, .03, -.03), lean=(-4, 0, 0), chest=(-13, 0, 0), head=(-9, 0, 0), jaw=(12,), handL=(.52, -.50, .44), openL=(44,), handR=(.54, -.52, .38), aimR=(.7, .10, .7, 1))), (.58, dict(aimR=(.05, .25, 1, 1))), (b - .05, dict(hips=(0, -.46, -.08), jaw=(0,))), (b, held), (e, held), (e + .22 * k, dict(hips=(.03, -.40, -.12), head=(14, 0, 0), aimR=(0, .25, 1, 1))),
                   (e + .52 * k, dict(hips=(.05, -.17, -.06), lean=(12, 4, 0), chest=(20, 6, 0), head=(10, 0, 0), handL=(.22, -.86, .34), handR=(.36, -.84, .30), aimR=(.8, .10, .5, 1), toeR=(4, 0), toeL=(0, 0))), (e + .76 * k, dict(hips=(-.01, -.02, 0), chest=(-5, -2, 0), head=(-5, 0, 0), jaw=(8,))), (e + 1.05 * k, {})],
               hold=[b, e], waves=[('chest', (.5, 0, 0), 1, 0)])


# where the palm stands beside the middle as the club lands, and how far the club points outward: so the shaft, too, meets whoever dodges to either side
SIDE, SKEW = .025, .155
def club(ahead=.98, up=.60, stay=.26, wait=0., end=None):
    """One arm. He gives way onto the left leg, then the hips swing over the right one and draw breast, arm and club after them: out to the side, round, over the shoulder, a moment of rest on top. Hips first, club last it comes down.
    Then it sits in the ground: he pulls once in vain, heaves it out with his back and reels after it. That is when to hit him."""
    w, h, k = heavy.times(s, None, None); b = h - w; w0, w, h = w, w + wait, h + wait; t = h + stay * k; spot = lambda x, y, z, q: dict(spotR=(x, y, z, q)); aim = (SKEW, -.32, 1)
    more = [(w0 + wait * .45, dict(hips=(-.06, .035, -.13), chest=(-27, -41, -14), head=(0, 32, 0), jaw=(26,), handR=(.42, .72, -.26), shrugR=(12, 0), shrugL=(8, 0))), (w0 + wait * .8, dict(hips=(-.05, .0, -.11), chest=(-22, -39, -12), jaw=(8,), handR=(.44, .62, -.24), shrugR=(2, 0), shrugL=(0, 0)))] if wait else []   # a second breath on top: this is the late one
    keys = [(w0 * .20, dict(hips=(.075, -.11, .03), lean=(5, 6, 3), chest=(7, 9, -2), head=(3, -4, 0), handR=(.34, -.84, .16), aimR=(.8, .02, -.5, 1), shrugR=(-8, 6))),
            (w0 * .42, dict(hips=(-.07, -.10, -.03), lean=(4, -13, -4), chest=(4, -20, -6), head=(0, 16, 0), handR=(.80, -.42, -.18), elbowR=(1, -.1, -.5), aimR=(1, .04, -.35, 1), handL=(.10, -.42, .62), elbowL=(1, -.2, -.5), openL=(24,))),
            (w0 * .64, dict(hips=(-.11, -.06, -.08), lean=(0, -17, -4), chest=(-4, -39, -11), head=(2, 30, 0), handR=(.88, .14, -.24), elbowR=(1, 0, -.2), aimR=(1, .55, -.55, 1), handL=(.10, -.14, .78), openL=(40,))),
            (w0 * .86, dict(hips=(-.09, .0, -.13), lean=(-7, -16, -2), chest=(-19, -38, -13), head=(8, 30, 0), jaw=(16,), handR=(.46, .60, -.18), elbowR=(1, 0, .4), aimR=(.35, .35, -1, 1), handL=(.16, -.06, .76), toeL=(14, 0))),
            (w, dict(hips=(-.05, .0, -.10), lean=(-7, -12, 0), chest=(-21, -38, -12), head=(8, 30, 0), handR=(.44, .60, -.24), aimR=(.30, .16, -1, 1), **spot(.22, 2.1, .5, 0))),
            (h - b * .42, dict(hips=(.02, -.10, .10), lean=(8, 4, 0), chest=(4, -14, 0), head=(6, 10, 0), handR=(.24, .58, .40), aimR=(.14, 1, .25, 1))),
            (h, dict(hips=(.03, -.27, .17), lean=(22, 8, 0), chest=(40, 16, 4), head=(-8, 2, 0), jaw=(24,), handR=(-.10, -.35, .80), elbowR=(1, -.1, -.2), aimR=(*aim, 1), toeR=(26, 0), handL=(.56, -.40, -.34), elbowL=(1, .1, -.5), **spot(SIDE, up, ahead, 1))),
            (h + .08 * k, dict(hips=(.03, -.33, .19), lean=(25, 10, 0), chest=(47, 20, 5), head=(-2, 2, 0), aimR=(*aim, 1), toeR=(30, 0), handL=(.66, -.22, -.44), **spot(SIDE, up - .02, ahead + .01, 1))),
            (h + .20 * k, dict(hips=(.03, -.28, .15), lean=(22, 8, 0), chest=(40, 14, 3), head=(-16, 6, 0), jaw=(6,), handL=(.52, -.56, -.16), **spot(SIDE, up, ahead, 1))),
            (t, dict(aimR=(*aim, 1), toeR=(26, 0), **spot(SIDE, up, ahead, 1))), (t + .10 * k, dict(hips=(.01, -.21, .06), lean=(15, 4, 0), chest=(29, 6, 0), head=(-20, 8, 0), aimR=(SKEW, -.26, 1, 1), shrugR=(10, 0), **spot(SIDE, up + .03, ahead - .01, 1))),
            (t + .20 * k, dict(hips=(.02, -.27, .10), lean=(19, 6, 0), chest=(35, 10, 0), head=(-12, 10, 0), aimR=(*aim, 1), jaw=(3,), handL=(.38, -.74, .04), shrugR=(-4, 6), **spot(SIDE, up, ahead, 1))), (t + .27 * k, dict(hips=(.01, -.26, .06), aimR=(*aim, 1), toeR=(22, 0), **spot(SIDE, up, ahead - .01, 1))),
            (t + .44 * k, dict(hips=(-.06, -.09, -.11), lean=(3, -8, 0), chest=(5, -14, -3), head=(-3, 4, 0), jaw=(14,), handR=(.34, -.50, .44), elbowR=(1, -.1, -.6), aimR=(.55, .22, .85, 1), toeR=(2, 0), handL=(.46, -.60, .30), shrugR=(8, -4), **spot(.34, up + .22, ahead * .7, 0))),
            (t + .62 * k, dict(hips=(-.07, -.07, -.05), lean=(5, -7, -2), chest=(9, -15, -4), head=(5, 6, 0), jaw=(4,), handR=(.44, -.84, .12), aimR=(1, .04, -.05, 1))), (t + .80 * k, dict(hips=(-.02, -.05, .01), chest=(4, -3, -1), head=(4, 0, 0), jaw=(0,))), (t + 1.02 * k, {})]
    if more: keys = [q for q in keys if q[0] < w0] + more + [q for q in keys if q[0] >= w - 1e-6]
    if end: keys[-1] = end, keys[-1][1]
    return act(s, keys, [('L', w - .04, h - .01, .02, .24, .08), ('L', t + .34 * k, t + .62 * k, 0, 0, .07)], hits=[h], by='Cast.R')


def slam():
    """Both fists. He drops low over them first, then the whole body goes up on its toes; it falls behind the fists, springs back once and hangs over them. The left arm pushes him up, the club comes last."""
    e = heavy.fists(s, HALF, aim=ASIDE, ahead=1.98, deep=.62, stay=.28, tall=True)
    return two.layer(s, e, hips=((.12, (0, -.10, .03)), (.26, (0, -.15, .02)), (.50, (0, .0, 0)), (.967, (0, 0, 0)), (1.10, (0, .06, .02)), (1.26, (0, .035, 0)), (1.44, (0, .03, 0)), (1.75, (-.05, -.05, -.05)), (2.10, (-.07, -.04, -.04)), (2.45, (.02, -.02, 0))), chest=((.12, (12, 0, 0)), (.28, (20, 0, 0)), (.54, (2, 0, 0)), (.967, (0, 0, 0)), (1.13, (-7, 0, 2)), (1.30, (-3, 0, 0)), (1.50, (0, 0, 0)), (1.85, (4, -13, -4)), (2.15, (-4, -9, -2)), (2.45, (2, 3, 0))),
                 head=((.16, (14, 0, 0)), (.34, (12, 0, 0)), (.60, (-10, 0, 0)), (.967, (0, 0, 0)), (1.16, (4, 0, 0)), (1.36, (-10, 0, 0)), (1.60, (8, 0, 0)), (1.95, (-6, 8, 0)), (2.30, (4, 2, 0))), shrugL=((.30, (-6, 10)), (.70, (12, 0)), (.967, (0, 0)), (1.12, (14, 4)), (1.34, (4, 0)), (1.70, (12, 8)), (2.05, (-6, 0))), shrugR=((.30, (-6, 10)), (.70, (12, 0)), (.967, (0, 0)), (1.12, (14, 4)), (1.34, (4, 0)), (1.85, (12, 0)), (2.25, (-8, 4))),
                 jaw=((1.30, (6,)), (1.9, (12,)), (2.3, (2,))))


def boulder():
    """The block is heavy: he takes hold, strains once in vain, tears it loose with his back and staggers under it; the throw starts in the hips and drags him after it."""
    e = heavy.higher(heavy.boulder(s, HALF, .46, ahead=1.0, aim=ASIDE), lambda t: .11 * two.smooth(t / .5) * (1 - two.smooth((t - 1.2) / .6)))
    return two.layer(s, e, hips=((.30, (.06, .02, 0)), (.62, (0, -.02, 0)), (.84, (0, .09, -.03)), (.98, (0, .015, .02)), (1.22, (.03, .07, -.05)), (1.48, (-.07, -.05, -.02)), (1.72, (.05, .01, .03)), (1.94, (.01, -.04, -.03)), (2.14, (.02, -.02, .07)), (2.233, (0, 0, 0)), (2.42, (0, -.03, .03)), (2.72, (-.05, -.05, .04)), (3.05, (-.05, -.03, -.03)), (3.45, (.02, -.01, 0))),
                 lean=((.84, (-9, 0, 0)), (.98, (0, 0, 0)), (1.25, (-4, 4, 3)), (1.50, (2, -5, -4)), (1.74, (-2, 4, 3)), (2.0, (-3, 0, 0)), (2.14, (8, 0, 0)), (2.233, (0, 0, 0)), (2.5, (4, -6, 0)), (2.8, (2, -8, -2)), (3.2, (0, -3, 0))),
                 chest=((.40, (6, 8, 0)), (.66, (3, 0, 0)), (.86, (-8, 0, 0)), (1.0, (0, 0, 0)), (1.28, (-5, 0, -3)), (1.54, (5, 0, 4)), (1.78, (-3, 0, -3)), (2.02, (-7, 0, 0)), (2.15, (-9, 0, 0)), (2.233, (0, 0, 0)), (2.48, (11, -6, 0)), (2.80, (9, -12, -3)), (3.15, (-4, -5, 0)), (3.5, (2, 0, 0))),
                 head=((.90, (-12, 0, 0)), (1.04, (-3, 0, 0)), (1.35, (-6, 6, 0)), (1.60, (5, -6, 0)), (1.84, (-4, 3, 0)), (2.12, (-8, 0, 0)), (2.233, (0, 0, 0)), (2.52, (14, 0, 0)), (2.9, (-4, 6, 0)), (3.3, (4, 0, 0))), jaw=((.88, (16,)), (1.02, (4,)), (1.4, (0,)), (2.7, (10,)), (3.1, (3,))))


def hurt():
    """Like a blow against a rock: the head goes, the shoulder, last the arms; the feet only give a little. Then he lowers the brow."""
    k = s.slow ** .6
    return act(s, [(.07 * k, dict(hips=(-.03, -.06, -.07), lean=(-5, -8, 0), chest=(-11, -19, -8), head=(-16, -26, -12), jaw=(26,), shrugL=(12, 8), shrugR=(4, -6))), (.13 * k, dict(hips=(-.05, -.13, -.11), handL=(.42, -.46, .44), elbowL=(1, -.4, -.4), openL=(50,), handR=(.62, -.64, .16), elbowR=(1, .2, -.6), aimR=(.9, .12, -.4, 1))),
                   (.25 * k, dict(hips=(-.03, -.15, -.10), lean=(6, -4, 0), chest=(15, -8, -3), head=(20, 4, 4), handL=(.20, -.62, .38), handR=(.40, -.80, .18), jaw=(8,), shrugL=(-4, 6), shrugR=(-4, 6))), (.40 * k, dict(hips=(0, -.03, 0), chest=(3, 2, 0), head=(5, 3, 0), jaw=(3,))), (.56 * k, {})], [('R', .02 * k, .15 * k, .03, -.14, .05), ('R', .30 * k, .50 * k, 0, 0, .05)])


LIES = s.down(.16) + 0.2811   # height of the hips at which breast and brow touch the ground; the floor of finish would take the pinned forearms for feet and lift him


def dead():
    """Lies heavy on breast and brow, rolled a little onto one shoulder, the face to his left and up; forearms, hands and club rest on the ground. Flat on his belly the jutting head would prop up all of him."""
    up = s.base
    return two.lying(s) | dict(hips=(0, LIES, .31), lean=(86.4, 6, 20.2), chest=(85.8 - up['chest'][0], 16.4, -4.2), head=(-17.4 - up['head'][0], 56.4, 39.7), handL=(.5, -.2, .6), handR=(.5, -.2, -.3), spotL=(.545, .075, 1.529, 1), spotR=(.543, .09, .497, 1), aimR=(-.635, -.02, 1, 1), elbowL=(1, .8, 0), elbowR=(1, -.47, 0))


LIFT = {'Falling': {0: 0, 34: 0.0, 36: 0.022, 38: 0.101, 40: 0.208, 42: 0.259, 44: 0.21, 46: 0.103, 48: 0.022, 50: 0.0}, 'Rising': {0: 0.0, 2: 0.003, 4: 0.048, 6: 0.189, 8: 0.403, 10: 0.591, 12: 0.678, 14: 0.659, 16: 0.599, 18: 0.55, 20: 0.489, 22: 0.389, 24: 0.3, 26: 0.26, 28: 0.229, 30: 0.184, 32: 0.144, 34: 0.115, 36: 0.087, 38: 0.054, 40: 0.022, 42: 0.004, 44: 0.0}}   # picture: metres that keep face, knees and arms out of the ground while the floor of finish is off


def borne(name, entry):
    """The same clip, carried by LIFT."""
    fn, n, loop, more = entry; at_ = sorted(LIFT[name]); up = [LIFT[name][i] for i in at_]
    def f(st, t, T):
        p = fn(st, t, T); p.move = p.move + np.array([0, np.interp(t * 30, at_, up), 0]); return p
    return f, n, loop, more


def falling():
    """A tree that is cut: he stands a moment longer, one knee goes, then the other; he sits on his shins and sways, slowly begins to tip, and then it all comes down at once. Arms and mane land last."""
    k = s.slow ** .7; q = dead(); up = s.base
    return act(s, [(.09 * k, dict(hips=(-.03, -.05, -.10), lean=(-6, -6, -2), chest=(-15, -14, -6), head=(-20, -14, -8), jaw=(24,), handL=(.50, -.56, .30), openL=(46,), handR=(.46, -.68, .20), toeL=(0, 0), toeR=(0, 0), footL=(0, 0, 0), footR=(0, 0, 0), kneeL=up['kneeL'], kneeR=up['kneeR'])),
                   (.22 * k, dict(hips=(.06, s.down(.80), .02), lean=(4, -8, -7), chest=(8, -8, -8), head=(4, -4, -10), toeR=(44, 0), toeL=(10, 0))), (.38 * k, dict(hips=(.05, s.down(.58), .22), lean=(6, -3, 5), chest=(10, 0, 6), head=(26, 4, 8), jaw=(10,), handL=(.40, -.82, .02), handR=(.40, -.82, -.02), elbowL=(1, .2, -.5), elbowR=(1, .2, -.5), toeL=(56, 0), toeR=(60, 0), kneeL=(.4, -.3, 1), kneeR=(.5, -.3, 1))),
                   (.56 * k, dict(hips=(-.02, s.down(.54), .25), lean=(6, 3, 0), chest=(8, 5, -3), head=(14, 8, -4), jaw=(16,), handL=(.34, -.86, .04), handR=(.36, -.84, -.06), toeL=(58, 0), toeR=(62, 0), footL=(0, 0, 0), footR=(0, 0, 0))), (.70 * k, dict(hips=(.02, s.down(.50), .30), lean=(18, 4, 4), chest=(22, 6, 5), head=(20, 14, 14), footL=(.02, 0, -.10), footR=(.02, 0, -.08))),
                   (.92 * k, q | dict(chest=(88 - up['chest'][0], 12, 0), head=(4 - up['head'][0], 50, 34), spotL=(.56, .22, 1.50, 1), spotR=(.58, .26, .52, 1), toeL=(100, 8), toeR=(108, 12))), (1.00 * k, dict(hips=(0, LIES + .035, .31), chest=(80 - up['chest'][0], 15, -3), head=(-24 - up['head'][0], 56, 40))), (1.10 * k, dict(hips=(0, LIES + .004, .31), chest=(86.5 - up['chest'][0], 16.4, -4.2), spotL=(.545, .12, 1.529, 1), spotR=(.543, .15, .50, 1))), (1.30 * k, q)], floor=lambda t: two.smooth((t / k - .12) / .24) if t < .70 * k else 1e-9)


def risen():
    """Gets up from where he lies; LIFT carries him until he stands on his feet."""
    fn, n, loop, more = two.rising(s, q=dead()); k = s.slow ** .7
    def f(st, t, T):
        p = fn(st, t, T); p.floor = 1e-9 if t < .9 * k else p.floor; return p
    return f, n, loop, more


# --- for the fight: how he waits, goes about his foe, feints, and the two blows that come out of a string
LOW = dict(handR=(.22, -.66, .44), elbowR=(1, .05, -.6), aimR=(-.55, .30, .78, 1), handL=(.44, -.58, .46), elbowL=(1, .1, -.5), openL=(30,))   # club across the body, the left hand in front
CROUCH = dict(hips=(0, -.10, -.03), lean=(4, 0, 0), chest=(8, 0, 0), head=(-6, 0, 0)) | LOW


def ready(T=3.):
    """Wide and low, the club across him. He shifts from foot to foot and weighs the club; the head stays on his foe."""
    return act(s, [(0, CROUCH), (.14 * T, dict(hips=(.05, -.11, -.02))), (.22 * T, dict(hips=(.085, -.130, 0), lean=(4, 3, 3), toeR=(7, 0))), (.27 * T, dict(chest=(9, 5, -3), head=(-6, -7, 0), handL=(.50, -.52, .44))), (.34 * T, dict(hips=(.088, -.120, 0), handR=(.24, -.60, .46), aimR=(-.50, .42, .76, 1), toeR=(7, 0))), (.42 * T, dict(toeR=(0, 0), handR=(.22, -.68, .43), aimR=(-.56, .26, .78, 1), openL=(44,))),
                   (.60 * T, dict(hips=(-.05, -.105, -.03))), (.70 * T, dict(hips=(-.080, -.128, -.02), lean=(5, -3, -3), toeL=(7, 0))), (.76 * T, dict(chest=(7, -5, 3), head=(-5, 6, 0), handL=(.40, -.60, .48), openL=(24,))), (.86 * T, dict(toeL=(0, 0), hips=(-.05, -.115, -.03))), (T, CROUCH | dict(toeL=(0, 0), toeR=(0, 0)))], loop=True, waves=[('chest', (-2.2, 0, 0), 2, 0), ('shrugL', (5, 2), 2, .05), ('shrugR', (5, 2), 2, .07)])


def beside(to, T=1.4):
    """Step and close. The weight sinks into the standing leg, pushes off, and lands; the club stays low on the far side. to: 1 to his left, -1 to his right. The feet never cross."""
    a, b = (.04, .44), (.52, .92); k = to; far = dict(handR=(.34, -.76, .16), aimR=(.75, .06, .62, 1), handL=(.50, -.56, .40)) if to > 0 else dict(handR=(.06, -.70, .46), aimR=(-.80, .12, .56, 1), handL=(.56, -.60, .28)); base = CROUCH | far
    body = act(s, [(0, base | dict(hips=(-.075 * k, -.15, -.03), lean=(5, 4 * k, -3 * k), chest=(10, -4 * k, 2 * k))), (.20 * T, dict(hips=(-.02 * k, -.105, -.03), lean=(4, 7 * k, -6 * k), chest=(7, -6 * k, 5 * k), head=(-5, -1 * k, 2 * k))), (.40 * T, dict(hips=(.085 * k, -.120, -.02))), (.50 * T, dict(hips=(.110 * k, -.185, -.02), lean=(6, 3 * k, 4 * k), head=(-7, 0, -2 * k))), (.58 * T, dict(chest=(13, -2 * k, -4 * k), head=(-3, 0, 0))),
                   (.76 * T, dict(hips=(.03 * k, -.095, -.03), lean=(4, 2 * k, 2 * k), chest=(7, -2 * k, -2 * k), head=(-7, 0, 0))), (.94 * T, dict(hips=(-.06 * k, -.14, -.03))), (T, base | dict(hips=(-.075 * k, -.15, -.03), lean=(5, 4 * k, -3 * k), chest=(10, -4 * k, 2 * k)))], loop=True, waves=[('handL', (.02, .03, 0), 1, .2), ('shrugL', (5, 0), 2, .1), ('shrugR', (5, 0), 2, .15), ('handR', (0, .025, .02), 2, .3)])
    return two.paces(s, body, (a, b) if to > 0 else (b, a), way=(.95 * k, 0), lift=(.10, .10), land=(-4, -4), off=(16, 16), high=(24, 24))


def backward(T=1.3):
    """Short steps back: toes first, the heel comes down last and takes the weight; the breast stays over his feet and the club between him and the foe."""
    one = lambda k: (dict(hips=(.085 * k, -.155, .0), lean=(8, -5 * k, 4 * k), chest=(12, 5 * k, -3 * k), head=(-9, 0, 0)), dict(hips=(.095 * k, -.100, -.01), lean=(7, 0, 4 * k), chest=(8, 0, -3 * k), head=(-7, 0, 0)))
    a, b = one(1); c, d = one(-1); base = CROUCH | LOW
    body = act(s, [(0, base | a), (.14 * T, dict(chest=(14, 4, -4))), (.30 * T, b), (.44 * T, dict(hips=(.0, -.115, -.03))), (.5 * T, c), (.64 * T, dict(chest=(14, -4, 4))), (.80 * T, d), (.94 * T, dict(hips=(.0, -.115, -.03))), (T, base | a)], loop=True, waves=[('handR', (0, .03, .03), 2, .1), ('handL', (0, .03, .02), 2, .2), ('shrugL', (5, 0), 2, .1), ('shrugR', (5, 0), 2, .1)])
    return two.paces(s, body, ((.56, .94), (.06, .44)), way=(0, -.85), lift=(.10, .10), land=(20, 20), off=(-8, -8), high=(6, 6))


def turning(T=.8):
    """A quarter turn to his left: the near foot goes round, the weight falls on it, the other one follows. Head first, the club comes along last."""
    base = CROUCH | dict(hips=(-.06, -.13, -.03), lean=(5, 6, -2), chest=(9, 4, 0), head=(-5, 16, 0))
    body = act(s, [(0, base), (.28 * T, dict(hips=(.0, -.095, -.03), lean=(4, 10, -3), chest=(7, 9, 0), head=(-5, 20, 0))), (.48 * T, dict(hips=(.085, -.155, -.02), lean=(6, 4, 3), chest=(12, 2, -2))), (.62 * T, dict(handR=(.26, -.72, .40), aimR=(-.25, .22, .9, 1), head=(-4, 12, 0))), (.78 * T, dict(hips=(.03, -.10, -.03), lean=(4, 2, 2), chest=(7, 2, -1))), (T, base)], loop=True)
    return two.paces(s, body, ((.04, .46), (.52, .94)), turn=90, lift=(.10, .10), land=(-3, -3), off=(18, 18), high=(24, 24))


def dodge(T=.45):
    """One push back off the front foot; the breast comes after the hips, both knees give as he lands."""
    return act(s, [(0, CROUCH), (.09, dict(hips=(0, -.19, .05), lean=(10, 0, 0), chest=(14, 0, 0))), (.20, dict(hips=(0, -.02, -.16), lean=(14, 0, 0), chest=(16, 0, 0), head=(-14, 0, 0), handL=(.52, -.30, .52), handR=(.20, -.44, .60), toeL=(30, 0))), (.32, dict(hips=(0, -.20, -.14), lean=(6, 0, 0), chest=(22, 0, 0), head=(-10, 0, 0), toeL=(0, 0))), (T, CROUCH)], [('R', .07, .29, .05, -.16, .13), ('L', .12, .34, .05, .0, .11), ('R', .34, .45, 0, 0, .03)])


def feint(T=.7):
    """The front foot stamps and the club jerks up to the shoulder, never higher; the weight stays behind, and at once he is back."""
    return act(s, [(0, CROUCH), (.10, dict(hips=(-.05, -.07, -.06), lean=(3, -7, 0), chest=(2, -14, -5), head=(-2, 12, 0))), (.22, dict(hips=(-.03, -.16, -.03), lean=(6, -9, 0), chest=(3, -22, -7), head=(0, 18, 0), jaw=(18,), handR=(.60, -.02, .06), elbowR=(1, 0, -.1), aimR=(.55, .80, -.25, 1), handL=(.20, -.40, .68))), (.30, dict(chest=(6, -20, -6), handR=(.58, -.06, .08))), (.46, dict(hips=(0, -.13, -.09), lean=(3, 0, 0), chest=(8, -4, 0), head=(-6, 4, 0), jaw=(2,), **LOW)), (T, CROUCH)], [('L', .05, .21, .0, .20, .13), ('L', .36, .58, 0, 0, .06)])


def backhand(h=.75, T=2., ahead=.995, up=.93):
    """For whoever stands behind him. The game whirls him round; he looks first, over his right shoulder, then coils over the club on the far side of his body, and it comes round at half height with the back of the hand ahead. It carries him on; he hangs over the front leg with the club beside him, ready for the next one."""
    spot = lambda x, y, z, q: dict(spotR=(x, y, z, q))
    return act(s, [(.10, dict(hips=(.03, -.08, -.02), head=(0, -34, 0), chest=(2, -4, 0), lean=(2, -3, 0))), (.20, dict(hips=(.06, -.12, -.03), lean=(3, 2, 2), chest=(5, 8, 2), head=(2, -66, -4), jaw=(12,), handR=(-.02, -.60, .50), elbowR=(1, .1, -.3), aimR=(-.6, .0, .7, 1), handL=(.30, -.50, .54))),
                   (.42, dict(hips=(.08, -.16, -.05), lean=(6, 9, 3), chest=(10, 34, 4), head=(2, -52, -3), handR=(-.34, -.30, .52), elbowR=(1, .35, .1), aimR=(-1, .10, -.10, 1), handL=(.52, -.44, .20), openL=(36,), shrugR=(4, 12))), (.57, dict(hips=(.07, -.17, -.04), lean=(6, 11, 3), chest=(11, 40, 4), head=(2, -42, -2), handR=(-.38, -.26, .46), aimR=(-.95, .12, -.35, 1), **spot(-.2, up, .4, 0))), (.66, dict(hips=(0, -.13, .06), lean=(6, -4, 0), chest=(8, 20, 0), head=(4, -14, 0))),
                   (h, dict(hips=(-.06, -.17, .19), lean=(12, -10, -2), chest=(19, -4, -4), head=(-4, 4, 0), jaw=(24,), handR=(.10, -.16, .92), elbowR=(1, .25, -.1), aimR=(.12, -.06, 1, 1), handL=(.66, -.30, -.10), **spot(.10, up, ahead, 1))), (h + .08, dict(hips=(-.09, -.19, .18), lean=(11, -18, -3), chest=(18, -28, -7), head=(0, 18, 0), handR=(.74, -.22, .50), elbowR=(1, .1, -.3), aimR=(.85, -.02, .55, 1), toeL=(16, 0), **spot(.5, up, ahead * .7, 0))),
                   (h + .18, dict(hips=(-.11, -.20, .11), lean=(10, -22, -4), chest=(15, -42, -9), head=(8, 30, 0), handR=(.92, -.40, .06), aimR=(.95, -.14, -.35, 1), handL=(.44, -.42, .36), jaw=(10,), toeL=(22, 0))), (h + .34, dict(hips=(-.11, -.24, .09), lean=(14, -18, -3), chest=(23, -36, -6), head=(12, 26, 0), handR=(.72, -.76, .0), aimR=(.85, -.28, -.45, 1), handL=(.30, -.72, .34), toeL=(20, 0))),
                   (h + .54, dict(hips=(-.10, -.20, .07), lean=(12, -16, -3), chest=(17, -32, -5), head=(4, 24, 0), jaw=(16,), shrugL=(8, 0), shrugR=(8, 0))), (h + .72, dict(hips=(-.09, -.21, .05), lean=(12, -13, -2), chest=(21, -26, -4), head=(10, 18, 0), jaw=(4,), shrugL=(-4, 4), shrugR=(-4, 4), toeL=(12, 0))), (h + .96, dict(hips=(-.03, -.07, 0), lean=(4, -4, 0), chest=(4, -8, -1), head=(0, 5, 0), handR=(.32, -.86, .06), aimR=(.75, .0, -.6, 1), toeL=(0, 0))), (T, {})],
               [('R', .10, .36, .05, .06, .11), ('L', .34, .62, .02, -.06, .12), ('R', .60, h - .01, .04, .26, .07), ('R', h + .74, h + 1.02, 0, 0, .07), ('L', h + .88, h + 1.14, 0, 0, .05)], hits=[h], by='Cast.R')


strike = club()
table = two.clips(s, strike) | {'Standing': waits(), 'Hurt': hurt(), 'Falling': borne('Falling', falling()), 'Rising': borne('Rising', risen()), 'ThrowIce': boulder(), 'Slam': slam(), 'Roar': roar(), 'StoneSkin': stone()} | {'Backhand': two.rest(backhand(), .75), 'LateStriking': club(wait=1.25 - 29 / 30, end=3.2), 'Ready': ready(), 'SideStep': beside(1), 'SideStepRight': beside(-1), 'BackStep': backward(), 'Turning': turning(), 'Dodge': dodge(), 'Feint': feint()}
table['Eating'] = heavy.higher(table['Eating'], .14)
fn, n, loop, more = two.going(s, charge); table['Charge'] = fn, n, loop, more | dict(by='Brow')


def rush(T=52 / 30, rounds=4.25):
    """Drops at once: the near foot pushes off, shoulder and brow go low ahead, the free hand strikes the ground and shoves, the club trails. From the first picture on his feet keep pace with the 10 m a second of the rules."""
    go = two.going(s, charge)[0]; long = charge.frames / 30; n = round(T * 30) + 1; rest = two.full(s, dict(handL=s.hands[0], handR=s.hands[1], aimR=(*TRAIL, 1), openL=(14,)))
    def f(st, t, T_):
        x = 1 + (t / T - 1) * rounds; g = go(s, (x % 1. if abs(x - 1) > 1e-6 else 0.) * long, long); w = two.smooth(min(1, t / .13)); q = {c: rest.q[c] * (1 - w) + g.q[c] * w for c in g.q}
        k = lambda *row: two.K(t, *row); low = k((0, 0), (.16, 1), (.42, .9), (.95, .25), (T, 0)); push = k((.04, 0), (.13, 1), (.30, 1), (.42, 0))
        q['hips'] = q['hips'] + np.array([0, -.16, .06]) * low; q['lean'] = q['lean'] + np.array([13, -9, 0]) * low; q['chest'] = q['chest'] + np.array([12, -17, -5]) * low; q['head'] = q['head'] + np.array([8, 10, 0]) * low
        ahead = k((0, .95), (.13, 1.25), (.32, .10), (.5, -.1)); q['spotL'] = np.array([.34, .05, ahead, push]); q['jaw'] = np.array([k((0, 0), (.2, 4), (.5, 20), (1.2, 14), (T, g.q['jaw'][0]))])
        return two.Pose(q, s.rig)
    return f, n, False, {}


table['ChargeStart'] = rush()


def flat_back(W, P, x):
    """The mane lies on his back: it may swing off it, never into it."""
    root = P['Spine'] + W['Spine'] @ (at['Mane'] - at['Spine']); d = W['Spine'].T @ (x - root); return root + W['Spine'] @ np.array([d[0], d[1], min(d[2], .04)])


def off_ground(W, P, x):
    """The ice in the beard lies down on the ground, it does not go into it."""
    return np.array([x[0], max(x[1], .04), x[2]])


HANGS = [two.Hang('Beard', tuple(o + np.array([0, -.400, .150]) * G), stiff=90, weight=.8, drag=6, wind=.5, most=85, push=off_ground), two.Hang('Belly', (0, H + .26, .62), stiff=230, weight=0, drag=9, wind=0, most=12), two.Hang('Mane', (.04, S - .95, -.66), stiff=120, weight=.5, drag=9, wind=.22, most=24, push=flat_back)] + [two.Hang('Ear' + q, tuple(o + np.array([k * .40, -.04, -.005]) * G), stiff=170, weight=.25, drag=7, wind=.5, most=42, push=off_ground) for q, k in (('.L', 1), ('.R', -1))]
print('GRIP twirls', heavy.twirls(s, table))
W, P = R.world(*R.solve(table['Standing'][0](s, 0., 1.))); tops = {n: max((P[j] + W[j] @ (v - at[j]))[1] for q in x for v, w in zip(q['v'], q['w']) for j in [max(w, key=w.get)]) for n, x in m.parts.items()}; print('GRIP heights', {k: round(float(tops[k]), 2) for k in ('Trunk', 'Mane', 'Face', 'Arms')})
L, Rr = (at['Hand' + q] + R.palm[q[1]] for q in ('.L', '.R')); MID = tuple(at['Palms'] + [HALF, 0, 0])
heavy.build(HERE, 'troll', m, s, table, {'Cast.L': ('Hand.L', L), 'Cast.R': ('Hand.R', Rr), 'Mouth': ('Head', tuple(o + np.array([0, -.08, .23]) * G)), 'Back': ('Chest', (0, S + .10, -.62)), 'HeadTop': ('Head', tuple(o + np.array([0, .30, .05]) * G)), 'Brow': ('Head', tuple(o + np.array([0, .09, .23]) * G)), 'Hands': ('Palms', MID), 'Crash': ('Palms', MID)},
            dict(height=3.4, shoulder=2.6, radius=.85, mass=900), bare=('Club', 'Stumps'), held=('Club', 'Stumps', 'Beard', 'Cuffs'), also=also, hangs=HANGS)
