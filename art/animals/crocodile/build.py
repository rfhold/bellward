"""Crocodile: an old heavy ambusher. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
A long narrow skull that runs to a V, teeth outside the shut jaw, a sandy hide with broken bands, a lean body slung low between bent legs, few large plates that break the outline, a tail as thick as the hips."""
import pathlib
import sys
from math import cos, sin

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import finish
import long
import motion
from motion import K, bump, smooth
from rig import Pose, quat, unquat
from shape import Model, color, mix, ring, tube

BACK, FLANK, LOW, NIGHT = color(126, 116, 82), color(156, 143, 102), color(196, 181, 134), color(62, 56, 42)
BAND, HORN, PALE, JAWS = color(80, 72, 52), color(142, 130, 98), color(212, 198, 156), color(190, 174, 128)
MOUTH, TEETH, CLAW, RIM, EYE = color(98, 52, 46), color(238, 228, 194), color(52, 46, 38), color(24, 22, 18), color(204, 172, 84)

J = {'Hips': (None, (0, .22, -.66)), 'Spine': ('Hips', (0, .22, -.32)), 'Chest': ('Spine', (0, .22, .06)), 'Neck': ('Chest', (0, .21, .44)), 'Neck2': ('Neck', (0, .20, .62)), 'Head': ('Neck2', (0, .20, .80)), 'Jaw': ('Head', (0, .150, .835)),
     'Tail': ('Hips', (0, .20, -.88)), 'Tail2': ('Tail', (0, .18, -1.18)), 'Tail3': ('Tail2', (0, .16, -1.48)), 'Tail4': ('Tail3', (0, .14, -1.78)), 'Tail5': ('Tail4', (0, .12, -2.08)), 'Tail6': ('Tail5', (0, .10, -2.36))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Upper' + s: ('Chest', (m * .190, .215, .380)), 'Fore' + s: ('Upper' + s, (m * .385, .290, .255)), 'ForeFoot' + s: ('Fore' + s, (m * .415, .052, .440)),
          'Thigh' + s: ('Hips', (m * .170, .230, -.655)), 'Shin' + s: ('Thigh' + s, (m * .400, .335, -.490)), 'Foot' + s: ('Shin' + s, (m * .455, .058, -.717))}
ENDS, FRONT, HIND = (-2.62, 1.385), (.419, .555), (.5075, -.555)
rig = long.Low(J, long.legs(FRONT, HIND)); skin = long.along(rig, ENDS)

m = Model(43); Model.tones = (.94, .98, 1., 1.04)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)

# --- body: shoulders and hips carry it, the belly hangs between them, the tail leaves the hips without a waist
TRUNK = ((0, 0), (.03, .40), (.16, .80), (.46, 1), (.78, .90), (.96, .60), (1, 0))
TAIL = ((0, 0), (.03, .40), (.24, .82), (.56, 1), (.82, .86), (.97, .46), (1, 0))
body = [(-2.44, .138, .040, .013, TAIL), (-2.16, .200, .034, .028, TAIL), (-1.84, .258, .028, .055, TAIL), (-1.52, .306, .026, .092, TAIL), (-1.20, .346, .026, .136, TAIL), (-.92, .378, .030, .180, TAIL),
        (-.66, .410, .040, .222, TRUNK), (-.38, .398, .036, .238, TRUNK), (-.06, .402, .030, .262, TRUNK), (.24, .420, .036, .252, TRUNK), (.46, .400, .054, .210, TRUNK), (.64, .356, .066, .174, TRUNK), (.80, .312, .076, .146, TRUNK)]
body = [q for a, b in zip(body, body[1:]) for q in (a, tuple((x + y) / 2 for x, y in zip(a[:4], b[:4])) + (b[4],))] + body[-1:]  # rings close enough for the bands
row = lambda z, k: float(np.interp(z, [q[0] for q in body], [q[k] for q in body]))


def hide(c, n, i):
    """Sand above, a pale line low along belly and tail. Dark bands across the back, broken and never alike on both sides."""
    z = c[2]; t = (c[1] - row(z, 2)) / (row(z, 1) - row(z, 2))
    if n[1] < -.45: return PALE * .92, 1
    if t < .30: return LOW, 1
    if i % 2 == 0 and z < .55 and (t > .58 or z < -.8) and (i // 2 + (c[0] > 0) * 2) % 5: return BAND * (1. if t > .62 else 1.25), 1
    return (BACK if t > .62 else FLANK), 1


m.shell('Body', [np.array([[0, .078, -2.62]])] + [ring((z, a), (z, b), w, out) for z, a, b, w, out in body], [skin(-2.62)] + [skin(q[0]) for q in body], hide, rough=.005, caps=(0, 0))
top = long.roof(m, 'Body')

# --- few large plates: two rows on each side, the inner one stands up like the teeth of a saw
plate = lambda c, n, i: ((HORN * 1.12 if n[2] < -.5 or n[1] > .93 else HORN * .90 if n[0] * c[0] < 0 else BAND * 1.1), 1)
def shield(x, z, wide, deep, high):
    """One plate on one side; x below 0 is the right."""
    k = len(m.parts.get('Plates', [])); long.scute(m, 'Plates', top, abs(x), z, wide, deep, high, skin, plate, sink=.016); two = m.parts['Plates']; del two[k + (x > 0)]


# rows of keeled plates from the neck to the hips: lengthwise, close together, but worn and broken, no two alike
for row_, (x, wide, z0, count, high) in enumerate(((.062, .100, .47, 11, .078), (.158, .090, .36, 9, .054))):
    for i in range(count):
        for side in (1, -1):
            a, b, c = m.rng.uniform(-1, 1, 3); worn = .45 if (i * 7 + row_ * 3 + (side > 0) * 4) % 9 == 0 else 1.
            shield(side * (x + .006 * a), z0 - .116 * i - .02 * (side < 0) + .010 * b, wide, .128, (high * (1 + .28 * c)) * worn)
for x, z, wide, deep, high in ((.050, .600, .084, .096, .050), (.120, .575, .070, .090, .038)): long.scute(m, 'Plates', top, x, z, wide, deep, high, skin, plate, sink=.014)
crest = lambda c, n, i: ((HORN * .92 if n[0] * c[0] >= 0 else BAND), 1)
for i, z in enumerate(np.arange(-.90, -1.62, -.118)):
    long.fin(m, 'Crest', top, float(np.interp(z, (-1.6, -.9), (.022, .076))), z, .130, .078 + .030 * (i % 3 == 1), .036, .012, skin, crest)
for i, z in enumerate(np.arange(-1.70, -2.52, -.116)): long.fin(m, 'Crest', top, 0., z, .124, .122 - .008 * i + .022 * (i % 3 == 0), .030, 0., skin, crest)

# --- skull: wide only at the hinge, then a long V; pinched behind a small knob with the nostrils; the edge of the jaw waves
SKULL = ((0, 0), (0, .56), (.24, .92), (.72, 1), (1, .94), (1, 0))
skull = [(.640, .322, .092, .126), (.735, .346, .100, .180), (.840, .334, .122, .194), (.930, .292, .138, .164), (1.010, .240, .126, .118), (1.090, .214, .112, .096), (1.180, .198, .122, .084), (1.265, .186, .128, .068), (1.340, .180, .110, .066), (1.405, .176, .134, .046), (1.455, .186, .118, .064), (1.505, .180, .112, .062), (1.535, .150, .118, .040)]


def face(c, n, i):
    if n[1] < -.8: return MOUTH * .8, 0
    if n[1] > .55: return (BACK * .96 if i < 4 else FLANK * .92 if i % 3 else BACK * .84), 1
    return (FLANK * .74 if c[1] > .19 else FLANK if c[1] > .165 else JAWS), 1


m.shell('Head', [ring((z, a), (z, b), w, SKULL) for z, a, b, w in skull], {'Head': 1}, face, rough=.0018)
JAW = ((0, 0), (0, .93), (.45, 1), (.92, .62), (1, 0))
jaw = [(.630, .130, .082, .140), (.710, .116, .042, .172), (.800, .124, .028, .194), (.900, .136, .030, .168), (1.000, .130, .038, .118), (1.090, .116, .044, .090), (1.180, .122, .048, .076), (1.265, .126, .052, .060), (1.340, .112, .054, .056), (1.405, .130, .052, .056), (1.455, .118, .058, .050), (1.510, .114, .078, .032)]
m.shell('Jaw', [ring((z, a), (z, b), w, JAW) for z, a, b, w in jaw], {'Jaw': 1}, lambda c, n, i: ((MOUTH * (.55 if c[2] < 1.0 else 1), 0) if n[1] > .8 else (PALE * .92 if n[1] < -.3 else JAWS * .92, 1)), rough=.0015)


def tooth(z, x, y, long_, r, bone):
    """long_ < 0 hangs down."""
    v = [np.array([x + r * .9 * sin(a), y - np.sign(long_) * .008, z + r * cos(a)]) for a in (0, 2.094, 4.189)] + [np.array([x + .004, y + long_, z - .006])]
    for k in (1, -1): m.add('Teeth', [q * [k, 1, 1] for q in v], [(0, 1, 2), (0, 1, 3), (1, 2, 3), (2, 0, 3)], [{bone: 1}] * 4, [(0, i) for i in range(4)], flat(TEETH))


edge = lambda rows, z, k: float(np.interp(z, [q[0] for q in rows], [q[k] for q in rows]))
for z, size, r in ((1.518, .036, .011), (1.484, .050, .012), (1.446, .044, .011), (1.366, .044, .012), (1.322, .064, .014), (1.276, .038, .011), (1.196, .036, .011), (1.146, .058, .014), (1.092, .062, .014), (1.030, .040, .013), (.968, .034, .012), (.906, .026, .011)): tooth(z, edge(skull, z, 3) * .98 + .003, edge(skull, z, 2) + .004, -size, r, 'Head')
for z, size, r in ((1.496, .036, .010), (1.342, .030, .010), (1.236, .050, .012), (1.168, .030, .010), (1.060, .044, .012), (.996, .032, .011), (.936, .026, .010)): tooth(z, edge(jaw, z, 3) * 1.02 + .010, edge(jaw, z, 1) - .004, size, r, 'Jaw')
tooth(1.405, .062, .122, .092, .016, 'Jaw')  # the large fourth one: outside, in the notch behind the knob

# a ledge of bone over each eye, the eye a cold slit below it, looking ahead and out
ledge = [((.026, .318, .770), (.120, .322, .770), (.150, .288, .775), (.036, .286, .775)), ((.040, .362, .872), (.106, .370, .872), (.150, .330, .876), (.050, .300, .876)), ((.050, .346, .944), (.098, .346, .952), (.132, .318, .956), (.058, .276, .946)), ((.056, .292, 1.020), (.084, .290, 1.026), (.098, .276, 1.020), (.062, .256, 1.010))]
m.shell('Humps', [np.array(q) for q in ledge], {'Head': 1}, lambda c, n, i: (BACK * (.92 if n[1] > .5 else .80), 1), mirror=True, caps=(0, .002))
m.shell('Lids', [np.array([(.138, .324, .902), (.112, .322, .986), (.112, .286, .990), (.146, .284, .910)]), np.array([(.152, .322, .906), (.124, .318, .992), (.124, .288, .996), (.158, .286, .914)])], {'Head': 1}, flat(RIM), mirror=True)
m.shell('Eyes', [np.array([(.150, .316, .918), (.124, .312, .984), (.127, .298, .984), (.155, .294, .926)]), np.array([(.157, .315, .920), (.131, .311, .986), (.133, .299, .986), (.160, .296, .928)])], {'Head': 1}, flat(EYE), mirror=True)
m.shell('Humps', [np.array([(x * .050, .176, 1.480 + z * .040) for x, z in ((-1, -.6), (-1, .5), (-.4, 1), (.4, 1), (1, .5), (1, -.6))]), np.array([(x * .036, .212, 1.472 + z * .026) for x, z in ((-1, -.6), (-1, .5), (-.4, 1), (.4, 1), (1, .5), (1, -.6))])], {'Head': 1}, lambda c, n, i: (BACK * .84, 1), caps=(0, .002))
m.shell('Nostrils', [[(.020 + a * .009, y, 1.478 + b * .012) for a, b in ((-1, 0), (0, 1), (1, 0), (0, -1))] for y in (.206, .2160)], {'Head': 1}, flat(RIM), mirror=True)
m.shell('Lids', [np.array([(.1475, .3175, .941), (.1395, .3165, .957), (.1415, .2965, .957), (.1495, .2970, .941)]), np.array([(.1505, .3170, .942), (.1425, .3160, .958), (.1445, .2970, .958), (.1525, .2975, .942)])], {'Head': 1}, flat(RIM), mirror=True)  # the slit of the pupil

# --- legs: thick, bent, elbows and knees nearly as high as the back


def leg(c, n, i):
    if n[1] < -.45: return LOW * .72, 1
    return (BACK if n[1] > .4 or i < 2 else BAND * 1.3 if i == 3 else FLANK * .92), 1


for path, radii, bones in (([(.120, .240, .390), (.285, .262, .325), (.388, .284, .255), (.402, .175, .345), (.414, .076, .432), (.418, .026, .462)], (.080, .104, .078, .070, .050, .046), ('Chest', 'Upper.L', 'Fore.L', 'ForeFoot.L')),
                           ([(.110, .250, -.660), (.285, .290, -.580), (.404, .328, -.490), (.430, .200, -.600), (.455, .080, -.706), (.472, .028, -.672)], (.098, .132, .090, .080, .052, .048), ('Hips', 'Thigh.L', 'Shin.L', 'Foot.L'))):
    a, b, c, d = bones; m.shell('Legs', tube(path, radii, 6, tip=False, up=(0, 1, 0)), [mix(a, b, .4), {b: 1}, mix(b, c, .5), {c: 1}, mix(c, d, .5), {d: 1}], leg, rough=.003, mirror=True)
foot = lambda c, n, i: ((BACK * .72 if n[1] > .3 else NIGHT), 1)
long.splay(m, (.415, .440), 30, [(-58, .092), (-28, .118), (0, .128), (28, .118), (57, .092)], .056, .058, .60, 'ForeFoot.L', foot, 3, CLAW)
long.splay(m, (.455, -.717), 28, [(-34, .138), (-10, .170), (14, .170), (41, .138)], .060, .062, .74, 'Foot.L', foot, 3, CLAW)

# --- how it moves: a dead weight that drags itself over the ground, and is terribly fast for a moment
style = long.Style(1.0, rig, ENDS)
LEGS = ('LF', 'RF', 'LH', 'RH')
# A row names the line from the end of the tail to the nose: tail end, its middle, tail root, hips, shoulders, head, nose. way: heading in degrees to the left, rise: metres, roll: degrees, at: trunk to the left and ahead.
REST = dict(way=(30, 20, 7, -3, 3, 1, 0), rise=(0,) * 7, roll=(0,) * 7, at=(0, 0), jaw=(0,), stand=(0,) * 4)
FEET = dict(LF=(0, .07), RF=(.01, -.06), LH=(0, -.05), RH=(.01, .06))  # out, ahead: no two legs lie alike


def put(s, r, feet, tuck=0., spread=0., floor=0.):
    """One pose from its rows."""
    p = Pose(); h = s.size; z = long.marks(s); z = (z[0], (z[0] + z[1]) / 2, *z[1:]); line = lambda c, k=1.: lambda x: k * K(x, *zip(z, r[c]))
    long.lay(s, p, line('way'), line('rise', h), line('roll'), h * r['at'][0], h * r['at'][1])
    for i, leg in enumerate(LEGS):
        m = 1 if leg[0] == 'L' else -1; f = dict(feet[leg]); p.feet[leg] = dict(f, x=m * h * f.get('x', 0), y=h * f.get('y', 0), z=h * f.get('z', 0), yaw=m * f.get('yaw', 0), stand=max(0., r['stand'][i]))
    long.tuck(s, p, tuck, spread); p.floor = floor; return long.gape(s, p, r['jaw'][0])


LATE = dict(way=(3, 2, 1, 0, 0, 0, 0), rise=(3, 2, 1, 0, 0, 0, 0), roll=(3, 2, 1, .5, 0, 0, 0))


def play(keys, T, steps=(), whip=.045, start=None, end=None, fly=None, more=None, aim=None):
    """A clip from key poses. A key names only the rows it sets. The tail reads them late, one part after the other. start, end: rows other than the rest.
    steps: (leg, from, to, out, ahead, lift). fly: (leaves, lands, height, how far fore and hind feet trail). more(p, s, t): tuck, spread and floor. aim: (time, joint, point, place): what has to be there at the hit."""
    start, end = REST | (start or {}), REST | (end or {}); full = {}
    for c in REST:
        row = [(t, k[c]) for t, k in keys if c in k]; last = T - whip * 3 if c in LATE else T
        if not row: row = [(0., start[c]), (T, end[c])]
        else:
            if row[0][0] > 0: row.insert(0, (0., start[c]))
            if row[-1][0] < last: row.append((last, end[c]))
        full[c] = row
    fix = np.zeros(3)

    def raw(s, t):
        r = {c: [K(t - whip * LATE[c][i] if c in LATE else t, *((x, v[i]) for x, v in q)) for i in range(len(q[0][1]))] for c, q in full.items()}; feet = {}
        for leg in LEGS:
            x, z = (0., 0.) if start.get('limp') else FEET[leg]; y = 0.; pitch = 0.
            if start.get('limp') and not end.get('limp'): x, z = FEET[leg]
            for w, a, b, out, ahead, lift in steps:
                if w != leg or t <= a: continue
                u = min(1, (t - a) / (b - a)); g = K(u, (0, 0), (1, 1)); x += (out - x) * g; z += (ahead - z) * g; y = lift * bump(u, 0, 1) ** .7 if u < 1 else 0.; pitch = 30 * bump(u, 0, .7) if u < 1 else 0.
            if fly:
                a, b, up, back = fly; e = leg[1] == 'H'; o = .03 * (leg[0] == 'R'); a += .03 * e + o * .5; b += .04 * e + o; m = lambda q: a + (b - a) * q
                y += up * K(t, (a, 0), (m(.45), 1), (b, 0)); z -= back[e] * K(t, (a, 0), (m(.42), 1), (m(.86), -.10), (b, 0)); pitch += K(t, (a - .10, 0), (a, 34), (m(.36), 88), (m(.80), 14), (b, 0))
            feet[leg] = dict(x=x, y=y, z=z, pitch=pitch)
        q = more(t) if more else {}
        if aim: g = K(t, (aim[0] - .16, 0), (aim[0], 1), (aim[0] + .22, 0)); r['at'] = [r['at'][0] + g * fix[0], r['at'][1] + g * fix[2]]; r['rise'] = [v + g * fix[1] * w for v, w in zip(r['rise'], aim[4])]
        return put(s, r, feet, **q)

    def fn(s, t, _):
        if aim and not fix.any():
            fix[0] = 1e-9
            for _ in range(6):
                i, w = divmod(aim[0] * 30, 1); (A, ma), (B, mb) = (s.rig.solve(raw(s, (i + x) / 30)) for x in (0, 1)); q = {}  # the game reads between two pictures
                for b in A: a, c = quat(A[b]), quat(B[b]); q[b] = unquat(a * (1 - w) + c * (w if a @ c > 0 else -w))
                W, P = s.rig.world(q, ma * (1 - w) + mb * w); fix[:] += np.array(aim[3]) - (P[aim[1]] + W[aim[1]] @ (np.array(aim[2]) - s.rig.at[aim[1]]))
            print('AIM', aim[1], aim[0], 'moved by', fix.round(3)); s.rig.short.clear()
        return raw(s, t)
    return fn


MOUTH_AT, TAIL_AT = ('Head', (0, .118, 1.33)), ('Tail6', (0, .078, -2.60))
FORE = (0, 0, 0, .1, .5, 1, 1.2)
SNAP, LASH, GRAB, LEAVES, SHUT = .50, .56, .74, .85, 1.50


def waiting():
    """A log. One long breath; then the head is somewhere else, at once, and it is a log again. The jaws come open by themselves and clap shut. Last the tail draws its end in."""
    T = 8.; keys = [(0, dict(way=(30, 20, 7, -3, 3, 1, 0))), (1.0, dict(rise=(0, 0, 0, .004, .020, .012, .008))), (2.1, dict(rise=(0,) * 7)),
        (2.30, dict(way=(30, 20, 7, -3, 3, 1, 0), roll=(0,) * 7, at=(0, 0))), (2.44, dict(way=(31, 21, 8, -5, 11, 25, 28), rise=(0, 0, 0, 0, .030, .055, .070), roll=(0, 0, 0, 0, 3, 7, 8), at=(.01, .02))), (2.75, dict(rise=(0, 0, 0, 0, .010, .012, .010), jaw=(0,))), (2.8, dict(way=(30, 20, 7, -4, 10, 22, 25))),
        (4.4, dict(way=(30, 20, 7, -4, 10, 22, 25), jaw=(26,), rise=(0, 0, 0, .004, .034, .070, .115), roll=(0, 0, 0, 0, 3, 6, 6))), (5.0, dict(jaw=(27,), rise=(0, 0, 0, .004, .034, .070, .115))), (5.10, dict(jaw=(0,), rise=(0, 0, 0, 0, .012, .012, .004))),
        (5.3, dict(way=(30, 20, 7, -4, 10, 22, 25), roll=(0,) * 7, at=(.01, .02), jaw=(0,), rise=(0, 0, 0, 0, .004, .006, .004))), (5.9, dict(way=(-6, 14, 9, -4, 4, 6, 5), rise=(.03, .02, 0, 0, 0, 0, 0))), (6.4, dict(way=(44, 2, 4, -3, 3, 1, 0), rise=(0,) * 7)), (7.4, dict(way=(30, 20, 7, -3, 3, 1, 0), at=(0, 0)))]
    return play(keys, T, whip=.08)


def round_of(S, rows, spans, lift, inward, peel, whip, stand, brief=2, peak=(None, None)):
    """A gait on a closed round. rows: (place, {row}), the tail reads them late by whip rounds for each part."""
    full = {c: [(u, k[c]) for u, k in rows if c in k] or [(0., REST[c])] for c in REST}

    def one(q, u, i): return motion.ring_of(u, *((x, (v[i],)) for x, v in q))[0]

    def fn(s, t, T):
        u = t / T; r = {c: [one(q, u - whip * LATE[c][i] if c in LATE else u, i) for i in range(len(q[0][1]))] for c, q in full.items()}; r['stand'] = stand; feet = {}
        for leg in LEGS:
            e = leg[1] == 'H'; z, y, w, i = motion.tread(u, S, spans[leg], lift[e], brief=brief, peak=peak[e]); a, b, _ = spans[leg][i]; f = 0.
            if w is None: f = peel[e][0] * smooth(((u - a) % 1 / (b - a) - .72) / .28); g = 0.
            else: f = K(w, (0, peel[e][0]), (.30, peel[e][1]), (.84, -6), (1, 0)); g = sin(3.14159 * min(1, w / .86)) ** 1.5
            feet[leg] = dict(x=inward[e] + .06 * g, y=y, z=z, pitch=f, yaw=-12 + 14 * g)
        return put(s, r, feet)
    return fn


CRAWL, BOUND = (1.22, 40), (2.30, 16)


def crawling():
    """The belly just off the ground. It throws one shoulder forward, stops short under its own weight, and throws the other; the left heave is the stronger one. The tail comes behind in one long slow curve."""
    rows = [(.02, dict(way=(-34, -30, -20, -19, 21, 9, 6), rise=(0, 0, .015, .050, .040, .045, .050), roll=(0, 0, 0, 4, -6, -3, -2), at=(.035, -.035))), (.16, dict(rise=(0, 0, .02, .075, .085, .085, .100), at=(.02, .03))), (.34, dict(way=(-30, -26, -16, -13, 15, 13, 14), rise=(0, 0, .015, .045, .035, .025, .015), at=(-.01, .045))),
            (.52, dict(way=(30, 27, 17, 16, -17, -8, -5), rise=(0, 0, .015, .045, .035, .045, .050), roll=(0, 0, 0, -4, 5, 3, 2), at=(-.03, -.03))), (.66, dict(rise=(0, 0, .015, .065, .065, .070, .080), at=(-.015, .02))), (.84, dict(way=(26, 24, 14, 12, -12, -12, -12), rise=(0, 0, .015, .040, .030, .025, .020), at=(.01, .035)))]
    spans = dict(LH=[(.00, .64, .40)], RF=[(.075, .68, .34)], RH=[(.50, 1.13, .38)], LF=[(.56, 1.18, .36)]); return round_of(CRAWL[0], rows, spans, (.095, .115), (-.03, -.06), ((24, 40), (16, 34)), .10, (.75, .75, .8, .8))


def bounding():
    """The gallop of a crocodile: both hind feet throw it, the back shoots out straight, the forefeet catch it and the hips fold up under it. The tail beats once to each side."""
    rows = [(.00, dict(way=(38, 26, 10, 7, -9, -5, -3), rise=(.05, .10, .17, .21, .15, .19, .22), roll=(0, 0, 0, 5, -3, -2, 0), at=(0, -.10))), (.24, dict(rise=(.10, .10, .12, .16, .27, .30, .33), at=(0, .03), jaw=(12,))), (.46, dict(way=(-38, -28, -12, -7, 9, 4, 2), rise=(.24, .20, .20, .22, .25, .24, .24), roll=(0, 0, 0, -5, 4, 2, 0), at=(0, .10))),
            (.66, dict(rise=(.26, .30, .30, .28, .13, .12, .12), at=(0, .02), jaw=(4,))), (.84, dict(rise=(.12, .24, .32, .32, .11, .11, .13), at=(0, -.09)))]
    spans = dict(RH=[(-.04, .25, .27)], LH=[(.02, .31, .31)], RF=[(.50, .76, .29)], LF=[(.57, .84, .33)]); return round_of(BOUND[0], rows, spans, (.17, .20), (-.12, -.13), ((34, 60), (40, 84)), .09, (1., 1., 1., 1.), brief=(2, 3), peak=(.55, .55))


def biting():
    """The whole animal is a bow: chest up on straight forelegs, hips turned against it, the open jaws far round to the left behind the shoulder. It lets go from the tail: hips, shoulders, skull come round one after the other, the jaws shut, and the weight throws it on past the middle."""
    e = SNAP; keys = [(.14, dict(way=(30, 14, 0, 5, -8, -14, -16), at=(0, -.05), jaw=(6,))), (.36, dict(way=(-60, -46, -24, -16, 30, 64, 74), rise=(.02, .04, .04, .05, .20, .33, .50), roll=(0, 0, 0, 6, 12, 22, 24), at=(-.07, -.21), jaw=(46,), stand=(.8, .8, .3, .3))), (.41, dict(way=(-52, -44, -26, -8, 30, 62, 74), jaw=(50,))),
        (e, dict(way=(40, 36, 20, 12, 4, -4, -3), rise=(0, .02, .05, .09, .07, .085, .09), roll=(0, 0, 0, -4, -8, -14, -14), at=(.05, .24), jaw=(3,), stand=(.5, .5, .5, .5))), (.60, dict(way=(62, 48, 24, 9, -16, -44, -50), rise=(0, 0, .02, .04, .02, .005, .0), roll=(0, 0, 0, -3, -7, -9, -9), at=(.03, .22), jaw=(1,))),
        (.80, dict(way=(-18, -8, 2, 3, -10, -28, -31), rise=(0, 0, 0, .01, .03, .055, .06), at=(0, .10), stand=(.3, .3, 0, 0))), (1.0, dict(rise=(0,) * 7))]
    return play(keys, 1.1, [('LF', .05, .20, .02, -.15, .05), ('LF', .40, .52, .04, .20, .07), ('RF', .42, .55, .02, .24, .07), ('RH', .20, .32, .04, .14, .04), ('RF', .74, .88, .01, -.06, .04), ('LF', .86, 1.0, 0, .07, .04), ('LH', .82, .96, 0, -.05, .04), ('RH', .90, 1.04, .01, .06, .04)], whip=.028, aim=(e, *MOUTH_AT, (.1044, .2265, 1.5753), FORE))


def lashing():
    """It looks back over its shoulder at what stands there, hips high, the tail wound far round to the other side. Then the hips go, the tail comes across flat with its tip last, and the swing drags the hind legs round with it."""
    e = LASH; keys = [(.18, dict(way=(52, 34, 12, 4, 0, 4, 6), rise=(0, .01, .03, .05, .02, .02, .02))), (.36, dict(way=(132, 104, 62, 30, -14, -46, -58), rise=(.10, .13, .13, .14, .03, .08, .13), roll=(0, 0, 0, 10, 4, -6, -8), at=(.05, .05), jaw=(20,), stand=(.3, .3, .9, .9))), (.42, dict(way=(126, 100, 60, 26, -14, -46, -58), jaw=(24,))),
        (.63, dict(way=(-104, -86, -52, -27, -6, 14, 22), rise=(.13, .13, .12, .14, .05, .09, .13), roll=(0, 0, 0, -14, -4, 5, 6), at=(-.06, -.02), jaw=(30,))), (.74, dict(way=(-118, -84, -46, -19, 4, 18, 24), rise=(.02, .03, .03, .05, .03, .06, .08), roll=(0, 0, 0, -4, 0, 2, 2), stand=(.2, .2, .3, .3))), (.98, dict(way=(-28, -24, -12, -6, 4, 10, 12), jaw=(4,), rise=(0,) * 7))]
    return play(keys, 1.3, [('RH', .16, .30, .10, .12, .05), ('LH', .22, .36, .02, -.12, .05), ('LH', .48, .62, .12, .10, .08), ('RH', .52, .68, .02, -.12, .08), ('LF', .24, .36, .04, .04, .04), ('LF', .46, .56, -.04, -.06, .05), ('RH', .92, 1.06, .01, .06, .05), ('LH', 1.02, 1.16, 0, -.05, .05), ('LF', 1.06, 1.2, 0, .07, .04)], whip=.030, aim=(e, *TAIL_AT, (-.3542, .2107, -2.443), (1.1, .7, .3, 0, 0, 0, 0)))


def whirling():
    """The death roll: one round about its own length, heaved rather than turned. The skull goes first, the trunk is torn after it, the tail comes last and slaps."""
    def fn(s, t, T):
        u = t / T; w = lambda at: sin(6.28319 * (u - at)); turned = lambda late: -360 * (u - late) + 30 * w(late + .12); r = dict(REST)
        r['way'] = (-46 + 40 * w(.30), -20 + 30 * w(.20), -4 + 16 * w(.10), 12 * w(0), -14 + 10 * w(.5), -30 + 12 * w(.55), -38 + 14 * w(.55)); r['rise'] = (.12 + .12 * w(.45), .05 + .05 * w(.35), .02, 0, .02, .05 + .05 * w(.75), .07 + .07 * w(.75))
        r['roll'] = tuple(turned(x) for x in (.20, .16, .11, .07, .035, 0, 0)); r['at'] = (.05 * w(.2), .03 * w(.6)); r['jaw'] = (8 + 3 * w(.2),); return put(s, r, {k: {} for k in LEGS}, tuck=1., spread=.14 + .12 * w(.1), floor=1.)
    return fn


def lunging():
    """It coils: hips forward, back bent, tail laid to one side, head low and still. The hind legs unload, it flies stretched and half turned on its side with the jaws wide, bites, drops on its chest and tears once."""
    e = GRAB; keys = [(.20, dict(way=(40, 26, 10, 6, -8, -6, -5), at=(0, -.10))), (.42, dict(way=(96, 70, 38, 24, -26, 2, 8), rise=(.01, .02, .06, .11, .015, .0, .01), roll=(0, 0, 0, 6, -4, 0, 0), at=(.02, -.27), jaw=(12,), stand=(.2, .2, .9, .9))), (.53, dict(way=(88, 66, 36, 18, -20, 2, 6), rise=(.02, .04, .09, .15, .10, .16, .26), at=(.02, -.10), jaw=(26,), stand=(1, 1, 1, 1))),
        (.66, dict(way=(-34, -26, -12, -6, 5, 2, 0), rise=(.24, .30, .33, .36, .48, .60, .72), roll=(0, 6, 14, 20, 26, 20, 16), at=(0, .25), jaw=(50,))), (e, dict(rise=(.34, .32, .28, .26, .34, .39, .37), roll=(0, 4, 8, 12, 14, 10, 8), at=(0, .12), jaw=(5,))), (.92, dict(way=(24, 12, 2, 6, -12, -30, -36), rise=(.16, .08, .03, .03, .01, .02, .03), roll=(0, 0, 0, 0, -4, -12, -14), at=(0, .05), jaw=(2,), stand=(.3, .3, .3, .3))),
        (1.06, dict(way=(-16, -8, 0, -4, 8, 24, 28), rise=(0, 0, 0, .01, .03, .07, .08), roll=(0, 0, 0, 0, 3, 8, 10), at=(0, .02))), (1.22, dict(rise=(0,) * 7, jaw=(1,)))]
    return play(keys, 1.4, [('LH', .12, .26, 0, .12, .05), ('RH', .20, .34, .01, .16, .05), ('LH', 1.0, 1.14, 0, -.05, .04), ('RH', 1.10, 1.24, .01, .06, .04)], whip=.030, fly=(.555, .88, .30, (.30, .36)), aim=(e, *MOUTH_AT, (0, .4552, 1.4274), FORE))


def surging():
    """The head sinks to the ground and lies still; only the tail draws a slow bow to one side and trembles at its end. Then it beats and the whole length shoots out, flat, twisting, jaws wide. They shut as it comes down on its chest."""
    go, e = LEAVES, SHUT; keys = [(.30, dict(way=(34, 26, 12, 5, -4, -6, -6), rise=(0, 0, .01, .04, 0, 0, 0), at=(0, -.10))), (.56, dict(way=(104, 72, 38, 14, -10, -6, -6), rise=(.02, .02, .04, .10, .01, 0, 0), at=(0, -.24), jaw=(7,), stand=(0, 0, 1, 1))), (.63, dict(way=(92, 72, 38, 14, -10, -6, -6))), (.70, dict(way=(108, 74, 40, 15, -10, -4, -4), rise=(.03, .03, .05, .12, .01, 0, 0), at=(0, -.27), jaw=(10,), stand=(.2, .2, 1, 1))),
        (.90, dict(way=(-78, -62, -34, -12, 6, 2, 0), rise=(.12, .16, .18, .22, .28, .35, .44), roll=(0, 0, 4, 10, 14, 10, 8), at=(0, .20), jaw=(30,), stand=(1, 1, 1, 1))), (1.08, dict(way=(58, 42, 20, 7, -5, -2, 0), rise=(.24, .24, .25, .28, .32, .37, .45), roll=(0, -4, -8, -12, -10, -6, -4), jaw=(50,))), (1.28, dict(way=(-46, -30, -14, -6, 4, 0, 0), rise=(.26, .24, .24, .25, .28, .33, .38), roll=(0, 0, 4, 8, 6, 4, 2), jaw=(54,))),
        (e - .06, dict(jaw=(48,))), (e, dict(way=(22, 14, 6, 2, 0, 0, 0), rise=(.18, .15, .12, .10, .07, .09, .10), roll=(0,) * 7, at=(0, .10), jaw=(3,))), (1.62, dict(way=(-12, -6, 0, 4, -8, -20, -24), rise=(.05, .03, .01, .01, 0, .01, .015), roll=(0, 0, 0, 0, -4, -10, -12), at=(0, .09), stand=(0, 0, 0, 0))), (1.78, dict(way=(16, 10, 4, -3, 7, 18, 21), rise=(0, 0, 0, 0, .02, .05, .06), roll=(0, 0, 0, 0, 3, 8, 9))), (2.0, dict(rise=(0,) * 7, at=(0, .02), jaw=(0,)))]
    return play(keys, 2.3, [('RH', .16, .32, .01, .16, .05), ('LH', .30, .46, 0, .10, .05), ('LH', 1.70, 1.86, 0, -.05, .04), ('RH', 1.84, 2.0, .01, .06, .04)], whip=.032, fly=(go - .02, e + .04, .26, (.26, .32)), more=lambda t: dict(tuck=K(t, (go, 0), (go + .14, 1), (e - .34, 1), (e - .10, 0))), aim=(e, *MOUTH_AT, (0, .2188, 1.4312), FORE))


def tearing():
    """Takes hold with the side of the jaws, sets its feet and hauls back with a twist of the whole neck, again, and it comes off. Then the nose goes up, two gulps, and a clap of the jaws."""
    T = 4.9; keys = [(0, {}), (.30, dict(way=(30, 20, 7, -4, 14, 34, 42), rise=(0, 0, 0, 0, .05, .08, .10), roll=(0, 0, 0, 0, 6, 16, 20), at=(0, -.04), jaw=(30,))), (.44, dict(way=(26, 18, 6, -3, 4, 6, 6), rise=(0, 0, 0, .01, .02, 0, 0), roll=(0, 0, 0, 0, 12, 30, 34), at=(0, .12), jaw=(8,))), (.90, dict(way=(18, 10, 2, 2, 0, 2, 4), at=(0, .09), rise=(0, 0, .01, .03, .02, .01, 0), roll=(0, 0, 0, 0, 10, 26, 30))),
        (1.12, dict(way=(-34, -18, -6, 11, -17, -42, -48), rise=(0, .01, .03, .08, .08, .11, .11), roll=(0, 0, 0, -4, -10, -28, -32), at=(0, -.12), stand=(.5, .5, .5, .5))), (1.34, dict(way=(0, 0, 0, 4, -6, -20, -26), rise=(0, 0, .01, .04, .03, .03, .02), at=(0, -.03), roll=(0, 0, 0, 0, -4, -10, -12))), (1.62, dict(way=(58, 40, 18, -12, 20, 48, 56), rise=(0, .01, .03, .09, .11, .17, .19), roll=(0, 0, 0, 5, 12, 32, 38), at=(0, -.20), stand=(.6, .6, .6, .6))),
        (1.80, dict(way=(50, 40, 18, -8, 12, 30, 34), rise=(0, 0, .01, .04, .06, .12, .14), jaw=(9,), roll=(0, 0, 0, 2, 5, 12, 14))), (2.20, dict(way=(30, 20, 7, -3, 3, 4, 4), rise=(0, 0, 0, 0, .13, .30, .62), roll=(0,) * 7, at=(0, -.10), jaw=(12,), stand=(.7, .7, 0, 0))), (2.34, dict(jaw=(32,), rise=(0, 0, 0, 0, .15, .35, .72))), (2.46, dict(jaw=(5,), rise=(0, 0, 0, 0, .13, .28, .58))), (2.84, dict(jaw=(6,), rise=(0, 0, 0, 0, .14, .31, .66))),
        (2.98, dict(jaw=(36,), rise=(0, 0, 0, 0, .16, .37, .76))), (3.10, dict(jaw=(3,), rise=(0, 0, 0, 0, .12, .25, .50), way=(30, 20, 7, -3, 3, 4, 4))), (3.40, dict(rise=(0, 0, 0, 0, .10, .21, .42), jaw=(2,), at=(0, -.06), stand=(.5, .5, 0, 0))), (3.90, dict(rise=(0,) * 7, way=(26, 14, 4, -3, 0, -10, -12), jaw=(3,))), (4.12, dict(jaw=(15,))), (4.20, dict(jaw=(0,)))]
    return play(keys, T, [('LF', .92, 1.06, .06, -.02, .04), ('RF', 1.36, 1.50, .06, -.16, .04), ('LF', 1.46, 1.60, .05, -.10, .04), ('RF', 3.5, 3.7, .01, -.06, .04), ('LF', 3.7, 3.9, 0, .07, .04)], whip=.05)


def threatening():
    """Swells up on stiff legs with the jaws wide and sways its open mouth from one side to the other; the tail stands bent behind it."""
    rows = [(0, dict(way=(58, 40, 16, -8, 14, 26, 30), rise=(.12, .06, .06, .09, .15, .20, .29), roll=(0, 0, 0, 2, 5, 10, 12), at=(.03, -.06), jaw=(34,))), (.30, dict(way=(50, 38, 16, -7, 12, 24, 27), rise=(.22, .10, .06, .10, .17, .23, .36), jaw=(42,))), (.44, dict(way=(-30, -10, 0, 6, -13, -28, -33), rise=(.10, .06, .06, .09, .13, .17, .24), roll=(0, 0, 0, -2, -5, -10, -12), at=(-.03, -.02), jaw=(38,))), (.80, dict(way=(-44, -26, -8, 6, -12, -26, -30), rise=(.20, .10, .06, .10, .16, .22, .34), jaw=(44,)))]
    full = {c: [(u, k[c]) for u, k in rows if c in k] for c in ('way', 'rise', 'roll', 'at', 'jaw')}
    def fn(s, t, T):
        u = t / T; r = dict(REST, stand=(.8, .8, .6, .6)); r |= {c: [motion.ring_of(u - .04 * (LATE[c][i] if c in LATE else 0), *((x, (v[i],)) for x, v in q))[0] for i in range(len(q[0][1]))] for c, q in full.items()}
        shiver = sin(6.28319 * 26 * u); r['rise'] = [v + .0025 * shiver * w for v, w in zip(r['rise'], (0, 0, 0, 1, 1, 0, 0))]; return put(s, r, {k: dict(x=FEET[k][0], z=FEET[k][1]) for k in LEGS})
    return fn


def leaping():
    """Folds the hips forward under itself, bounds, lands on the chest first and then lets the hips and the tail slap down."""
    keys = [(.20, dict(way=(46, 30, 12, 9, -10, -6, -4), rise=(0, 0, .04, .10, .02, .02, .03), at=(0, -.16), stand=(.3, .3, 1, 1))), (.33, dict(way=(10, 14, 8, 4, -5, -3, -2), rise=(.02, .06, .13, .19, .32, .42, .54), at=(0, .08), jaw=(14,), stand=(1, 1, 1, 1))), (.46, dict(way=(-30, -20, -8, -4, 4, 2, 2), rise=(.34, .36, .37, .37, .36, .38, .40), roll=(0, 0, 3, 8, 5, 2, 0), at=(0, .06))), (.61, dict(rise=(.40, .34, .26, .20, .06, .05, .05), roll=(0,) * 7, jaw=(3,), at=(0, 0))), (.72, dict(way=(24, 14, 4, 3, -5, -12, -14), rise=(.14, .06, .02, .02, 0, .01, .015), stand=(.2, .2, .3, .3))), (.84, dict(rise=(0, 0, 0, 0, .02, .035, .04))), (.90, dict(rise=(0,) * 7))]
    return play(keys, 1.1, whip=.03, fly=(.30, .60, .26, (.18, .26)))


def struck():
    """The skull is knocked aside and up, the trunk rolls after it, the tail flies the other way. It holds there a moment with its mouth open at the one who did it, then drops."""
    keys = [(.12, dict(way=(-24, -18, -8, -10, 26, 58, 66), rise=(.03, .03, .03, .06, .14, .26, .42), roll=(0, 4, 8, 12, 20, 34, 38), at=(.10, -.16), jaw=(36,), stand=(.6, .6, .3, .3))), (.24, dict(way=(-52, -34, -12, -9, 22, 48, 54), rise=(.06, .05, .03, .05, .12, .22, .36), roll=(0, 0, 4, 6, 12, 20, 22), at=(.09, -.17), jaw=(40,))), (.44, dict(way=(12, 6, 2, 3, -6, -16, -18), rise=(0, 0, 0, .01, .04, .06, .07), roll=(0, 0, 0, 0, -3, -6, -6), at=(.02, -.05), jaw=(16,), stand=(.2, .2, 0, 0))), (.58, dict(rise=(0,) * 7))]
    return play(keys, .7, [('RF', .06, .18, .08, -.14, .06), ('RF', .44, .58, .01, -.06, .05)], whip=.03)


LAIN = dict(way=(-34, -44, -30, -14, 14, 34, 40), rise=(0, 0, 0, 0, 0, -.03, -.05), roll=(-100, -126, -150, -166, -158, -140, -138), at=(0, 0), jaw=(20,), stand=(0,) * 4)


def dying():
    """It takes the blow, and does not know yet that it is dead: the jaws go up and snap at the air, the tail beats left and right. Then the forelegs give way, it goes over on its back, slowly at the last, and lies. The end of the tail curls once more."""
    keys = [(.14, dict(way=(-10, -8, -4, -8, 20, 46, 54), rise=(.02, .02, .02, .05, .12, .22, .36), roll=(0, 0, 0, 6, 12, 22, 26), at=(.06, -.12), jaw=(34,), stand=(.6, .6, .3, .3))), (.40, dict(way=(-86, -58, -26, 6, -14, -40, -48), rise=(.05, .05, .04, .06, .16, .32, .60), roll=(0, 0, 0, -6, -10, -16, -18), at=(-.03, -.10), jaw=(48,), stand=(.8, .8, .4, .4))), (.50, dict(jaw=(3,))),
        (.70, dict(way=(84, 58, 26, -8, 18, 34, 38), rise=(.04, .04, .04, .06, .10, .16, .26), roll=(0, 0, 0, 6, 10, 14, 14), jaw=(28,), at=(.03, -.05))), (1.00, dict(way=(-60, -46, -22, 3, -6, -10, -10), rise=(0, 0, 0, .02, .02, .03, .03), roll=(0, 0, 0, -12, -26, -34, -36), at=(-.02, 0), jaw=(14,))), (1.24, dict(roll=(-30, -44, -62, -78, -84, -80, -78), rise=(0, 0, .01, .02, .01, 0, 0), way=(18, 6, -4, -8, 6, 14, 16))),
        (1.46, dict(roll=(-90, -124, -152, -174, -164, -142, -138), jaw=(30,), way=(20, -14, -22, -14, 14, 34, 40))), (1.66, dict(roll=LAIN['roll'], jaw=(20,), rise=LAIN['rise'], way=(-20, -40, -30, -14, 14, 34, 40))), (1.95, dict(way=(-30, -42, -30, -14, 14, 34, 40), jaw=(20,))), (2.20, dict(way=(-88, -58, -32, -14, 14, 35, 41), jaw=(24,))), (2.62, dict(way=LAIN['way'], jaw=LAIN['jaw']))]
    return play(keys, 2.8, whip=.04, end=LAIN, more=lambda t: dict(floor=K(t, (.78, 0), (.90, 1)), tuck=K(t, (.92, 0), (1.06, 1)), spread=K(t, (.9, 0), (1.20, .10), (1.40, .30), (1.56, .62), (1.70, .42), (2.10, .42), (2.24, .62), (2.6, .5))))


def turning():
    """The tail is thrown to one side and tears the hips after it, the trunk goes over, the belly slaps down; it shakes its head and is a log again."""
    keys = [(0, LAIN), (.22, dict(way=(80, 40, 6, -8, 8, 20, 24), roll=(-104, -136, -158, -172, -164, -150, -148))), (.50, dict(way=(-70, -50, -26, -10, 16, 10, 6), roll=(-60, -60, -64, -84, -120, -126, -128), jaw=(8,), rise=(.10, .06, .02, .02, 0, 0, 0))), (.74, dict(way=(-20, -20, -10, 6, -10, -20, -24), roll=(-6, 0, 6, 8, -14, -40, -46), rise=(.12, .06, .03, .03, .04, .06, .08), jaw=(16,))), (.92, dict(roll=(0, 0, 0, -4, 7, 14, 16), rise=(0, 0, 0, 0, .02, .08, .13))),
        (1.12, dict(way=(40, 28, 10, -5, 12, 30, 36), roll=(0, 0, 0, 0, 5, 14, 16), rise=(0, 0, 0, 0, .05, .10, .13), jaw=(12,))), (1.28, dict(way=(24, 16, 5, 1, -8, -20, -24), roll=(0, 0, 0, 0, -4, -11, -13), rise=(0, 0, 0, 0, .04, .07, .09), jaw=(3,))), (1.46, dict(roll=(0,) * 7, rise=(0,) * 7))]
    return play(keys, 1.7, whip=.03, start=LAIN, more=lambda t: dict(floor=K(t, (.86, 1), (1.0, 0)), tuck=K(t, (.74, 1), (.88, 0)), spread=K(t, (0, .5), (.24, .1), (.5, .12), (.9, 0))))


SWIM = (2.6, 52)


def stroke(s, u, nose=1., power=1., roll=0., pitch=0.):
    """Two beats of the tail, the first one hard, the second softer, and then it glides, long and straight. Eyes and nostrils stay above the water, the head hardly moves."""
    a, q, m, hip, sh, hd, b = 0, 1, 2, 3, 4, 5, 6
    rows = [(.00, 20), (.15, -84), (.36, 72), (.56, -36), (.72, 10), (.88, 14)]; at = lambda late: motion.ring_of(u - late, *((x, (v,)) for x, v in rows))[0] * power
    p = Pose(); r = dict(REST); r['way'] = (at(.21), .84 * at(.14), .50 * at(.08), .24 * at(.03), -.17 * at(0), -.07 * at(0), -.03 * at(0)); r['rise'] = (-.03, -.04, -.035, -.02, .02, .135 * nose, .270 * nose); r['roll'] = (0, 0, 0, roll + .14 * at(.02), roll * .8 + .10 * at(0), 0, 0)
    r['at'] = (0, .05 * sin(6.28319 * (u - .12)))
    p = put(s, r, {k: {} for k in LEGS}, tuck=1., spread=.10 + .30 * max(0, sin(6.28319 * (u - .62)))); return p


def swimming(s, t, T): return stroke(s, t / T)


def diving(s, t, T):
    """The back humps, the tail comes up out of the water and slaps, and it slides down after its nose, half on its side."""
    v = t / T; down = K(v, (0, 0), (.16, 0), (.40, 1), (.64, .7), (.96, 0), (1, 0)); u = K(v, (0, 0), (.20, .10), (.55, .70), (1, 1)); p = stroke(s, u, 1 - K(v, (0, 0), (.24, 1.25), (.6, .9), (1, 0)), 1 + .3 * bump(v, .1, .9)); a = p.turns['Hips']; tail = bump(v, .10, .46)
    p.turns['Hips'] = (a[0] + 34 * down, a[1], a[2] + 26 * bump(v, .16, .90)); p.add(Chest=(12 * bump(v, .04, .40), 0), Neck=(12 * bump(v, .04, .40), 0), Tail=(-16 * tail, 0), Tail2=(-14 * tail, 0), Tail3=(-10 * tail, 0), Tail4=(8 * tail, 0))
    p.move[1] += .07 * bump(v, .02, .30) - 1.2 * K(v, (0, 0), (.16, 0), (.80, .97), (1, 1)); return p


def table(s):
    n = lambda T: round(T * 30) + 1; go = lambda g: dict(stride=g[0] * s.size, speed=round(g[0] * s.size / g[1] * 30, 3))
    return {'Standing': (waiting(), n(8.), True, {}), 'Eating': (tearing(), n(4.9), True, {}), 'Walking': (crawling(), CRAWL[1] + 1, True, go(CRAWL)), 'Running': (bounding(), BOUND[1] + 1, True, go(BOUND)), 'Leaping': (leaping(), n(1.1), False, dict(air=[.333, .6])),
            'Striking': (biting(), n(1.1), False, dict(hits=[SNAP], by='Mouth')), 'Casting': (threatening(), n(2.4), True, {}), 'Hurt': (struck(), n(.7), False, {}), 'Falling': (dying(), n(2.8), False, {}), 'Rising': (turning(), n(1.7), False, {}),
            'Roll': (whirling(), n(.9), True, {}), 'Sweep': (lashing(), n(1.3), False, dict(hits=[LASH], by='TailTip')), 'Lunge': (lunging(), n(1.4), False, dict(air=[.6, .867], hits=[GRAB], by='Mouth')), 'Swimming': (swimming, SWIM[1] + 1, True, go(SWIM) | dict(water=.42)), 'Dive': (diving, n(2.), False, dict(rise=-1.2, water=.42)),
            'Pounce': (surging(), n(2.3), False, dict(air=[LEAVES, SHUT], hits=[SHUT], by='Mouth'))}


anchors = {'Cast.L': ('Head', (.085, .135, 1.25)), 'Cast.R': ('Head', (-.085, .135, 1.25)), 'Mouth': ('Head', (0, .118, 1.33)), 'Back': ('Spine', (0, .45, -.10)), 'HeadTop': ('Head', (0, .56, .93)), 'TailTip': ('Tail6', (0, .078, -2.60))}
finish.build(HERE, 'crocodile', m, rig, table, style, anchors, dict(height=.50, shoulder=.45, radius=.55, mass=350), held=('Humps', 'Teeth', 'Lids', 'Nostrils', 'Legs', 'Feet', 'Claws'), bare=('Plates', 'Crest', 'Teeth'))
