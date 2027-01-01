"""Giant hunting spider. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
A swollen dark abdomen with broken bands along its back, forelegs like hooks that it holds up while it waits, and a face full of amber eyes over pale jaws: the brightest place is the one that bites. It freezes, then darts."""
import pathlib
import sys
from math import cos, pi, radians, sin, tanh, tau

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import finish
import many
import motion
from motion import K, bump, smooth
from shape import Model, color, ring, tube

UMBER, WINE, MAROON, RUST, COPPER = color(66, 42, 42), color(98, 50, 46), color(126, 62, 48), color(176, 90, 54), color(214, 126, 72)
BONE, CREAM = color(240, 220, 180), color(224, 196, 150)
BAND = color(222, 176, 122)
CHITIN, GUM, EYE, GLINT = color(40, 28, 32), color(150, 50, 44), color(254, 172, 52), color(254, 238, 178)

J = {'Hips': (None, (0, .37, .12)), 'Abdomen': ('Hips', (0, .395, .015)), 'Head': ('Hips', (0, .41, .285)), 'Palps': ('Head', (0, .37, .37))}
for s, m in (('.L', 1), ('.R', -1)): J |= {'Fang' + s: ('Head', (m * .050, .290, .530))}
TOES = ((.60, .90), (.97, .42), (.95, -.24), (.76, -.80))
PAIRS = [((.125, .340, .300), TOES[0], (.36, .80), (.76, .34)), ((.140, .340, .225), TOES[1], (.34, .735), (.76, .30)), ((.140, .340, .150), TOES[2], (.34, .70), (.76, .285)), ((.130, .340, .075), TOES[3], (.34, .76), (.77, .33))]
LEGS = many.legs(J, PAIRS)

Model.tones = (.95, .98, 1., 1.03)                           # broad calm planes
m = Model(7)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)
mix_rgb = lambda a, b, t: a * (1 - t) + b * t

# --- a shield of copper with a dark keel down the middle
SHIELD = ((0, 0), (.02, .25), (.17, .80), (.36, 1), (.52, .90), (.80, .52), (1, 0))


def carapace(c, n, i):
    if c[1] < .385: return UMBER, 0
    return (WINE if abs(c[0]) < .036 and n[1] > .4 else COPPER if n[1] > .72 else RUST), 1


m.shell('Body', [ring(a, b, w, SHIELD) for a, b, w in (((.030, .440), (.035, .330), .066), ((.060, .496), (.075, .285), .150), ((.135, .540), (.140, .255), .214), ((.215, .556), (.215, .248), .232), ((.290, .546), (.285, .255), .200), ((.340, .522), (.330, .280), .140))], {'Hips': 1}, carapace, rough=.003, caps=(.004, 0))

# --- the face: a dark mask, eight eyes, and pale jaws under it
BROW = ((0, 0), (.03, .34), (.22, 1), (.60, .92), (.92, .55), (1, 0))
m.shell('Head', [ring(a, b, w, BROW) for a, b, w in (((.270, .525), (.27, .33), .115), ((.335, .575), (.345, .315), .146), ((.400, .572), (.410, .325), .142), ((.446, .520), (.452, .345), .112))], {'Head': 1},
        lambda c, n, i: (UMBER, 0) if c[1] < .37 else ((RUST if n[1] > .6 and i < 2 else UMBER), 1), rough=.002, caps=(0, .008))
for x, y, z, r in ((.047, .506, .452, .046), (.112, .548, .404, .036), (.020, .572, .420, .020), (.114, .462, .436, .020)):  # two large ones to the front, two on the corners, a row of small ones
    d = np.array([x * (.5 if r > .035 else 1.2), .060 if y < .53 else .085, .10]); d /= np.linalg.norm(d); o = np.array([x, y, z])
    m.shell('Eyes', tube([o - d * r * .5, o + d * r * .30, o + d * r * .85], (r, r * .74), 6, up=(0, 1, 0)), {'Head': 1}, flat(EYE), mirror=True)
    if r > .02: g = o + d * r * .62 + np.array([-.25, .50, 0]) * r; m.shell('Glint', tube([g - d * r * .2, g + d * r * .42], (r * .24,), 4, up=(0, 1, 0)), {'Head': 1}, flat(GLINT), mirror=True)
m.shell('Jaws', tube([(.052, .420, .405), (.060, .398, .478), (.062, .345, .534), (.054, .278, .550)], (.052, .066, .062, .043), 6, False, (0, 1, .4)), {'Head': 1}, lambda c, n, i: ((CREAM * .86, BONE, CREAM)[min(i, 2)], 1), rough=.002, mirror=True)
m.shell('Fangs', tube([(.050, .296, .536), (.050, .232, .584), (.042, .160, .574), (.024, .096, .520)], (.031, .028, .018), 4, up=(0, 0, 1)), {'Fang.L': 1}, lambda c, n, i: ((GUM, BONE, BONE, CHITIN)[min(i, 3)], 0), mirror=True)
palp = [(.090, .345, .375), (.145, .430, .485), (.170, .432, .540), (.196, .300, .665), (.186, .205, .712), (.170, .110, .728)]
m.shell('Palps', tube(palp, (.030, .038, .042, .036, .046), 5, up=(0, 1, 0)), {'Palps': 1}, lambda c, n, i: ((RUST, RUST, UMBER, CREAM, UMBER)[i], 1), rough=.002, mirror=True)

# --- the abdomen: rust flanks, and down the back a dark jagged stripe that breaks into bands
EGG = ((0, 0), (.02, .26), (.10, .60), (.26, .88), (.47, 1), (.70, .90), (.90, .52), (1, 0))
BAG = ((.030, .440, .030, .350, .040), (-.030, .575, -.015, .280, .165), (-.120, .695, -.095, .240, .250), (-.230, .770, -.200, .226, .300), (-.345, .788, -.315, .236, .316), (-.455, .748, -.420, .266, .288), (-.540, .655, -.510, .306, .218), (-.592, .530, -.575, .345, .120))
bag = [ring((a, b), (c, d), w, EGG) for a, b, c, d, w in BAG]


def pelt(c, n, i):
    if n[1] < -.30: return UMBER, 1
    if n[1] < .28: return WINE * (1.05, .95)[i % 2], 1
    return mix_rgb(MAROON, RUST, .45) * (1.03, .97)[i % 2], 1


m.shell('Abdomen', bag, {'Abdomen': 1}, pelt, rough=.003, caps=(0, .012))
roof = [t for p, q in zip(bag, bag[1:]) for k in range(len(p)) for t in ((p[k], p[k - 1], q[k]), (p[k - 1], q[k - 1], q[k]))]


def over(x, z, up):
    """The skin of the abdomen at x, z, and a little more."""
    best = 0.
    for a, b, c in roof:
        d = (b[0] - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (b[2] - a[2])
        if abs(d) < 1e-9: continue
        u = ((x - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (z - a[2])) / d; v = ((b[0] - a[0]) * (z - a[2]) - (x - a[0]) * (b[2] - a[2])) / d
        if u >= -1e-6 and v >= -1e-6 and u + v <= 1 + 1e-6: best = max(best, a[1] + u * (b[1] - a[1]) + v * (c[1] - a[1]))
    assert best, (x, z)
    return np.array([x, best + up, z])


def decal(part, rows, up, rgb):
    """Rows of (x, z) with the same number of points, laid on the abdomen; every row goes from left to right, the next one lies behind it."""
    n = len(rows[0]); v = [over(x, z, up) for row in rows for x, z in row]; f = [t for i in range(len(rows) - 1) for k in range(n - 1) for a in (i * n + k,) for t in ((a, a + 1, a + n + 1), (a, a + n + 1, a + n))]
    f = [t for t in f if np.linalg.norm(np.cross(v[t[1]] - v[t[0]], v[t[2]] - v[t[0]])) > 1e-9]; f = [t if np.cross(v[t[1]] - v[t[0]], v[t[2]] - v[t[0]])[1] > 0 else t[::-1] for t in f]
    m.add(part, v, f, [{'Abdomen': 1}] * len(v), [(0, 2)] * len(f), lambda c, n, i: (rgb, 0))


def band(z, w, thick, back, part='Bands', rgb=UMBER * .80, odd=1):
    """A dark band across the back: its middle points forward, its ends lie behind and run out in points, its rear edge is torn."""
    q = np.array([1, .78, .52, .26, 0, -.26, -.52, -.78, -1]); tear = np.array([0, .75, .35, 1.1, .55, 1.0, .45, .65, 0])[::odd]
    decal(part, [[(w * x, z - back * abs(x) ** 1.4) for x in q], [(w * x * .985, z - back * abs(x) ** 1.4 - thick * e - .001) for x, e in zip(q, tear)]], .010, rgb)


for i, (z, w, thick, back) in enumerate(((-.085, .125, .050, .030), (-.165, .195, .064, .050), (-.255, .245, .070, .062), (-.345, .245, .066, .062), (-.428, .195, .052, .050), (-.492, .115, .036, .030))): band(z, w, thick, back, odd=1 if i % 2 else -1)
decal('Bands', [[(x + w, z), (x, z), (x - w, z)] for z, w, x in ((-.075, .012, 0), (-.120, .040, .004), (-.160, .022, -.003), (-.205, .050, .003), (-.250, .024, 0), (-.300, .052, -.004), (-.342, .024, .003), (-.388, .044, 0), (-.426, .020, -.002), (-.468, .030, .002), (-.505, .008, 0))], .013, UMBER * .74)
m.shell('Spinners', tube([(.028, .400, -.555), (.034, .385, -.605), (.022, .372, -.640)], (.028, .021), 4, up=(0, 1, 0)), {'Abdomen': 1}, flat(MAROON, 1), mirror=True)


def shag(z, a, long, rgb):
    """A broad lock that stands off the abdomen at the angle a from its ridge."""
    at = [-q[0] for q in BAG]; top, low, wide = (np.interp(-z, at, [q[k] for q in BAG]) for k in (1, 3, 4)); a = radians(a); out = np.array([sin(a), cos(a), 0])
    many.tuft(m, 'Locks', np.array([wide * sin(a) * .93, (top + low) / 2 + (top - low) / 2 * cos(a) * .93, z]), np.array([0, -.10, -.90]) * long + out * long * .42, out, long * 1.15, 'Abdomen', rgb)


for z, a, long in ((-.10, 72, .11), (-.18, 96, .12), (-.27, 78, .13), (-.35, 100, .13), (-.42, 72, .13), (-.47, 98, .12), (-.50, 46, .12), (-.53, 76, .11), (-.545, 18, .11)): shag(z, a, long, RUST * (1.06 if a < 80 else .84))

# --- legs: rust to a dark knee, a pale band, a dark hook
femur = lambda c, n, i: ((UMBER, RUST, COPPER, UMBER)[i] * (.70 if n[1] < -.5 else 1), 1)
tibia = lambda c, n, i: ((UMBER, BAND, MAROON, UMBER)[i], 1)
foot = lambda c, n, i: ((UMBER, UMBER, UMBER, CHITIN)[i], 1 if i < 3 else 0)
ROWS = (('Femora', ((-.05, .036, 0), (.24, .068, .008), (.66, .072, .016), (.84, .062, .012), (1.0, .056, 0)), .020, .034), ('Tibiae', ((-.10, .038, 0), (.05, .064, 0), (.26, .058, .012), (.62, .056, .018), (.97, .042, 0)), .050, .024), ('Feet', ((-.12, .030, 0), (.14, .041, .008), (.42, .037, .010), (.80, .028, 0)), 0, -.012))
HAIR = ((0, .46, 20, .13, COPPER * .92), (0, .62, -40, .12, RUST), (1, .74, 22, .12, UMBER * 1.15))
many.limbs(m, J, TOES, ROWS, (femur, tibia, foot), (1.34, 1.04, 1., 1.14), hair=HAIR)


# --- clips. Those of many.py on the stance of a hunter: the forelegs hang in the air like hooks, and they come down only to feel, to walk and to kill
def poise(p, h, left, right):
    """The forelegs, up by so much of their way."""
    for leg, k, w in (('L1', 1, left), ('R1', -1, right)):
        if w: f = p.feet.setdefault(leg, {}); f['y'] = f.get('y', 0) + .98 * h * w; f['z'] = f.get('z', 0) + .02 * h * w; f['x'] = f.get('x', 0) - k * .20 * h * w; f['fold'] = f.get('fold', 0) - 16 * w
    w = (left + right) / 2; p.add(Hips=(-7 * w, 0), Abdomen=(5 * w, 0), Head=(4 * w, 0)); p.move += [0, .02 * h * w, -.05 * h * w]


ORDER = [q[0] for q in many.each()]
REST = dict(at=(0, 0, 0), hips=(0, 0, 0), abd=(0, 0, 0), head=(0, 0, 0), palps=(0, 0, 0), fangs=(0, 0), up=(1, 1))


def shape(s, r, legs, feet):
    """One pose from its rows. at: way of the body in heights of the back; palps: (down, to the side, apart); up: how far the forelegs hang in the air; legs: {leg: (share, forward, lift, knee, foot)} in the air, feet: {leg: {x, z, y..}} on the ground."""
    p = many.Pose(); h = s.size; p.move += [h * v for v in r['at']]
    p.add(Hips=tuple(r['hips']), Abdomen=tuple(r['abd']), Head=tuple(r['head']), Palps=tuple(r['palps']), Fang_L=(r['fangs'][0], 0), Fang_R=(r['fangs'][1], 0))
    for leg, m, i, g in many.each(): p.feet[leg] = dict(feet.get(leg, {}))
    poise(p, h, *r['up'])
    for leg, (share, *way) in legs.items():
        if share > 1e-4: p.limp[leg] = (min(1., share), tuple(way)); p.feet[leg]['y'] = max(p.feet[leg].get('y', 0), .001 * h)
    return p


def play(keys, T, steps=(), shake=(), loop=False):
    """A clip from key poses [(seconds, {row: value})]; a key names only the rows it sets. Leg names are rows too. steps: (leg, from, to, out, ahead, lift): the foot goes there, counted from its stance. shake: (row, size, times a second, from, to)."""
    rows = {}
    for c in {c for _, k in keys for c in k}:
        row = [(t, tuple(k[c])) for t, k in keys if c in k]; rest = REST.get(c); rest = rest or (0., *row[0][1][1:])
        if row[0][0] > 0: row.insert(0, (0., rest))
        if row[-1][0] < T - 1e-6: row.append((T, row[0][1] if loop else rest if c in REST else (0., *row[-1][1][1:])))
        rows[c] = row
    def fn(s, t, _):
        r = dict(REST) | {c: np.array(motion.KK(t, *row), float) for c, row in rows.items()}; h = s.size; feet = {}
        for c, size, hz, a, b in shake: r[c] = np.array(r[c], float) + np.array(size, float) * sin(tau * hz * (t - a)) * bump(t, a, b)
        for leg, m, i, g in many.each():
            x = z = y = fold = 0.
            for w, a, b, out, ahead, lift in steps:
                if w != leg or t <= a: continue
                u = min(1., (t - a) / (b - a)); q = smooth(u); x += (out - x) * q; z += (ahead - z) * q
                if u < 1: y = lift * sin(pi * u); fold = -14 * sin(pi * u)
            feet[leg] = dict(x=m * h * x, z=h * z, y=h * y, fold=fold)
        return shape(s, {c: v for c, v in r.items() if c in REST}, {c: tuple(v) for c, v in r.items() if c not in REST}, feet)
    return many.stand(fn)


def pinned(keys, time, joint, point, place):
    """The same keys with the body moved in the one at that time so that a point of a joint is exactly at a place."""
    n = next(i for i, (t, _) in enumerate(keys) if abs(t - time) < 1e-6); s = many.Style(.55); R, move = rig.solve(play(keys, keys[-1][0])(s, time, 0)); rig.short.clear(); W, P = rig.world(R, move)
    at = keys[n][1]['at']; miss = np.array(place) - P[joint] - W[joint] @ (np.array(point) - rig.at[joint]); return [(t, k | dict(at=tuple(np.array(at) + miss / s.size)) if i == n else k) for i, (t, k) in enumerate(keys)]


def gait(S, frames, spans, lift, rows, up, wall=None):
    """A round of S heights. spans: {leg: [(lands, leaves)]}, a foot stands with its middle under its place. up: rows of the forelegs, 0 where they walk."""
    def fn(s, t, T):
        u = t / T; h = s.size; r = dict(REST, up=(0, 0)) | {c: np.array(motion.ring_of(u, *row)) for c, row in rows.items()}; feet = {}
        for leg, m, i, g in many.each():
            sp = [(a, b, S * (b - a) / 2 + AHEAD[i]) for a, b in spans[leg]]; z, y, w, n = motion.tread(u, S, sp, lift[i]); q = 0. if w is None else sin(pi * w)
            feet[leg] = dict(x=-m * h * (.10, .03, .03, .08)[i] * q, y=h * y if w is None else max(h * y, 1e-5), z=h * z, fold=-14 * q, lean=(8, 4, -3, -8)[i] * q)
        return shape(s, r, {}, feet)
    return fn


AHEAD = (.12, .08, -.06, -.02)


def waiting():
    """Stone still, all weight on the hind legs. Then everything at once: it has turned and stands lower; a foreleg feels its way down to the ground, drums, and is drawn back as if it had burnt itself."""
    a, b = dict(at=(0, 0, 0), hips=(0, 0, 0), abd=(0, 0, 0), head=(0, 0, 0)), dict(at=(-.05, -.12, .10), hips=(5, -15, -2), abd=(9, 12, 0), head=(3, -11, 0), palps=(-8, 0, 0))
    drum = [(3.10 + .09 * n, dict(up=(1, .0 if n % 2 == 0 else .16))) for n in range(7)]
    keys = [(0, a), (1.30, a), (1.36, a | dict(at=(.03, -.06, -.02), hips=(-2, 14, 3), abd=(18, -10, 0))), (1.42, dict(at=(.06, .05, -.02), hips=(-6, 22, 2), abd=(2, -18, 0), head=(-4, 16, 0), up=(1.15, 1.05))), (2.30, dict(at=(.06, .05, -.02), hips=(-6, 22, 2), abd=(3, -17, 0), head=(-4, 16, 0), up=(1.15, 1.05))), (2.36, dict(at=(0, -.10, .04), hips=(3, 0, 0), abd=(20, 4, 0))), (2.43, b | dict(up=(1.0, .9))), (2.90, b | dict(up=(1.0, .5)))] + drum + [
            (3.74, b | dict(up=(1, 0))), (4.10, b | dict(up=(1, 0))), (4.16, dict(at=(.0, .08, -.22), hips=(-12, -4, 0), abd=(-6, 4, 0), head=(-6, 0, 0), palps=(-26, 0, 0), up=(1.25, 1.3), fangs=(-26, -26))), (4.90, dict(at=(.0, .06, -.20), hips=(-11, -4, 0), abd=(-3, 4, 0), head=(-6, 0, 0), palps=(-22, 0, 0), up=(1.2, 1.25), fangs=(-20, -20))), (5.20, a | dict(up=(1, 1), fangs=(0, 0), palps=(0, 0, 0))), (6.4, a)]
    return play(keys, 6.4, [('L2', 1.34, 1.44, .03, .12, .16), ('R3', 1.35, 1.45, .05, -.12, .16), ('R4', 1.38, 1.47, .0, -.08, .14), ('R2', 2.34, 2.43, .06, .16, .16), ('L3', 2.35, 2.45, .02, .10, .16), ('L2', 2.38, 2.48, .02, -.06, .14), ('R3', 4.13, 4.23, 0, 0, .14), ('L3', 4.14, 4.25, 0, 0, .14), ('R2', 5.0, 5.12, 0, 0, .10), ('L2', 5.06, 5.18, 0, 0, .10), ('R4', 5.12, 5.24, 0, 0, .10)],
                [('abd', (1.6, 0, 0), .8, 0, 6.4)], loop=True)


STALK, DART = (3.273, 30), (6.545, 18)


def stalking():
    """The feet stand and the body glides on over them; then a flurry, all eight go one after the other within a third of a second, and it glides again. One time from the right hind leg, the next time from the left."""
    first = dict(R4=0, L3=1, R2=2, L4=2.5, R3=3.5, L1=4, L2=5, R1=6); second = dict(L4=0, R3=.8, L2=1.6, R4=2.4, L3=3.4, R1=4, R2=5, L1=6); sp = {}
    for leg in ORDER: a, b = .02 + first[leg] * .030, .50 + second[leg] * .034; sp[leg] = [(a + .15, b), (b + .15, a + 1)]
    return gait(STALK[0], STALK[1], sp, (.40, .26, .24, .20), dict(
        at=[(.04, (.03, -.12, -.10)), (.17, (.06, .06, .08)), (.32, (.05, -.02, .10)), (.48, (0, -.10, -.08)), (.54, (-.04, -.14, -.10)), (.68, (-.07, .07, .09)), (.84, (-.04, -.02, .11)), (.97, (0, -.10, -.08))],
        hips=[(.05, (3, 7, 2)), (.20, (-5, 11, 3)), (.42, (1, 3, 0)), (.55, (4, -8, -2)), (.70, (-6, -13, -4)), (.92, (1, -3, 0))], abd=[(.10, (12, -12, 4)), (.26, (0, -14, 5)), (.45, (5, -2, 0)), (.60, (14, 13, -5)), (.77, (-1, 15, -5)), (.95, (5, 2, 0))],
        head=[(.05, (0, -6, 0)), (.3, (3, -8, 0)), (.55, (0, 7, 0)), (.8, (3, 10, 0))], palps=[(.1, (-14, 0, 5)), (.35, (2, 0, -4)), (.6, (-14, 0, 5)), (.85, (2, 0, -4))]), None)


def darting():
    """A flat gallop: the four hind legs throw it, it hangs stretched over the ground, the four in front catch it and the abdomen whips over. The second bound is the longer one."""
    sp = dict(L4=[(.00, .15), (.47, .61)], R4=[(-.03, .125), (.50, .65)], L3=[(.04, .195), (.53, .69)], R3=[(.02, .17), (.56, .71)], L2=[(.21, .36), (.77, .92)], R2=[(.24, .40), (.73, .885)], L1=[(.26, .41), (.80, .95)], R1=[(.285, .435), (.785, .925)])
    return gait(DART[0], DART[1], sp, (.55, .36, .32, .28), dict(
        at=[(.03, (0, -.20, -.10)), (.17, (.02, .04, .08)), (.24, (.02, .06, .10)), (.33, (0, -.16, .04)), (.46, (-.02, -.08, -.10)), (.55, (0, -.22, -.08)), (.70, (-.03, .12, .12)), (.76, (-.02, .13, .10)), (.86, (0, -.18, .02)), (.96, (.02, -.12, -.10))],
        hips=[(.03, (6, 4, 2)), (.15, (-11, 4, 2)), (.26, (-2, 0, 0)), (.36, (9, -4, -2)), (.52, (6, -5, -3)), (.66, (-15, -5, -3)), (.77, (-3, 0, 0)), (.88, (11, 4, 2))], abd=[(.09, (-10, -5, 3)), (.22, (-16, -4, 0)), (.38, (22, 4, 0)), (.50, (14, 5, 0)), (.60, (-12, 6, -3)), (.73, (-20, 4, 0)), (.91, (26, -4, 0))],
        head=[(.05, (-5, 0, 0)), (.17, (6, 0, 0)), (.36, (-10, 0, 0)), (.55, (-5, 0, 0)), (.67, (8, 0, 0)), (.88, (-11, 0, 0))], palps=[(0, (-24, 0, 0)), (.5, (-30, 0, 0))], fangs=[(0, (-16, -16)), (.7, (-34, -34))]), None)


BITE, SPIN = (0, .0643, .7666), (0, .9484, .5477)   # mouth and spinner at the hit; what trails behind brings the spinner to (0, .9726, .5206), where the rules have it


def biting():
    """It draws all legs in until it is a knot, trembling. Then it is over the prey, the first four legs shut round it like a cage, and the fangs go in from above; twice it wrenches and drags its own weight backwards."""
    h = 15 / 30; cage = lambda q, w=0.: dict(L1=(q, 6 + w, 2, 14, 34), R1=(q, 6 - w, 2, 14, 34), L2=(q, 26 + w, 8, 12, 30), R2=(q, 26 - w, 8, 12, 30)); wide = lambda q: dict(L1=(q, 34, 52, 26, 14), R1=(q, 30, 56, 22, 14), L2=(q, 16, 46, 26, 16), R2=(q, 18, 42, 28, 16))
    keys = [(.10, dict(at=(0, .06, -.10), hips=(-6, 0, 0), abd=(10, 0, 0))), (.24, dict(at=(.02, -.34, -.42), hips=(-9, 7, 3), abd=(26, -8, 0), head=(-6, -6, 0), palps=(-20, 0, 0), fangs=(-20, -20), up=(.75, .75)) | wide(0)), (.34, dict(at=(.02, -.40, -.50), hips=(-15, 8, 4), abd=(32, -9, 0), head=(-4, -7, 0), palps=(-40, 0, 0), fangs=(-66, -62), up=(.5, .5)) | wide(.55)), (.42, dict(at=(0, .16, -.02), hips=(-24, 0, 0), abd=(-8, 0, 0), palps=(-46, 0, 0), fangs=(-78, -76), up=(0, 0)) | wide(1)),
            (h, dict(at=(0, .10, .55), hips=(12, -2, 0), abd=(-34, 0, 0), head=(12, 0, 0), palps=(-18, 0, 0), fangs=(-24, -24)) | cage(1)), (.5667, dict(at=(0, .02, .60), hips=(16, -2, 0), abd=(-20, 0, 0), head=(16, 0, 0), palps=(-14, 0, 0), fangs=(-12, -12)) | cage(1)), (.66, dict(at=(-.05, -.12, .30), hips=(3, 14, -7), abd=(20, -10, 0), head=(6, 10, 6), fangs=(-16, -16)) | cage(1, 8)), (.75, dict(at=(-.02, -.04, .36), hips=(8, 2, 0), abd=(6, 0, 0), head=(10, 0, 0)) | cage(1)), (.85, dict(at=(.05, -.14, .10), hips=(1, -15, 7), abd=(22, 12, 0), head=(4, -10, -6), fangs=(-20, -20), palps=(-10, 0, 0)) | cage(.9, -8)),
            (.97, dict(at=(.02, .06, -.06), hips=(-8, -4, 1), abd=(2, 4, 0), head=(-4, -4, 0), fangs=(-30, -30), up=(.8, .8)) | cage(0)), (34 / 30, {})]
    keys = pinned(keys, h, 'Head', (0, .20, .55), BITE)
    return play(keys, 34 / 30, [('L4', .08, .18, .0, .16, .12), ('R4', .10, .21, .0, .16, .12), ('L3', .13, .23, -.06, .06, .12), ('R3', .12, .22, -.06, .06, .12), ('L2', .10, .20, -.10, -.10, .10), ('R2', .12, .22, -.10, -.10, .10), ('L3', .40, .52, .08, .46, .22), ('R3', .41, .53, .08, .42, .22), ('L4', .46, .60, .06, .34, .16), ('R4', .47, .62, .06, .30, .16), ('L4', .66, .76, .04, .14, .10), ('R4', .70, .80, .04, .12, .10), ('L3', .76, .87, .04, .16, .12), ('R3', .80, .91, .04, .14, .12), ('L4', .88, .99, 0, 0, .10), ('R4', .92, 1.03, 0, 0, .10), ('L2', .86, 1.0, 0, 0, .10), ('R2', .88, 1.02, 0, 0, .10), ('L3', .96, 1.08, 0, 0, .10), ('R3', .98, 1.10, 0, 0, .10)], [('at', (.012, 0, 0), 16, .22, .42), ('abd', (0, 3, 0), 16, .22, .42)])


def flinching():
    """Struck, it shoots straight up on stiff legs and comes down turned aside, flat, all forelegs over its head; it creeps back backwards."""
    guard = lambda q: dict(L1=(q, 40, 62, 10, 2), R1=(q, 30, 54, 16, 8), L2=(q, 14, 58, 16, 8))
    return play([(.0667, dict(at=(-.10, .52, -.20), hips=(-24, -10, 16), abd=(34, 12, 0), head=(-8, -8, 0), palps=(-40, 0, 0), fangs=(-60, -60)) | guard(.9)), (.1333, dict(at=(-.22, .44, -.34), hips=(-22, -24, 20), abd=(10, 18, 0), head=(-8, -14, 0)) | guard(1)), (.2333, dict(at=(-.26, -.34, -.40), hips=(2, -30, 6), abd=(-16, 16, 0), head=(4, -12, 0), fangs=(-50, -50), up=(1.2, 1.2)) | guard(1)), (.42, dict(at=(-.20, -.30, -.34), hips=(-2, -24, 3), abd=(16, 10, 0), head=(0, -4, 0), palps=(-20, 0, 0), up=(1.3, 1.3)) | guard(.6)), (.60, dict(at=(-.04, .03, -.08), hips=(-4, -5, 0), abd=(2, 2, 0), fangs=(-10, -10), up=(1.05, 1.05)) | guard(0)), (.7333, {})], 22 / 30,
                [(leg, .02 + .006 * n, .20 + .008 * n, (.18 if leg[0] == 'R' else -.18), -.26, .44) for n, leg in enumerate(('L2', 'R2', 'L3', 'R3', 'L4', 'R4'))] + [(leg, .42 + .03 * n, .52 + .03 * n, 0, 0, .12) for n, leg in enumerate(('R4', 'L3', 'R2', 'L4', 'R3', 'L2'))])


def dying(s, t, T):
    """It does not fall at once. It runs in half a circle on legs that no longer obey, buckles on the left, gets up once more; then it goes over. The legs close slowly, and long after that one of them opens again."""
    go = 1.10; end = 2.60
    if t < go:
        x = t / go; k = lambda *a: K(x, *a); p = many.stand(lambda s_, a, b: many.falling(s_, 0., 1.))(s, 0, 1); h = s.size; w = 1 - smooth((x - .82) / .18)
        p.move += [h * k((0, 0), (.10, -.16), (.36, -.34), (.55, -.10), (.72, -.26), (1, 0)), h * k((0, 0), (.06, .24), (.16, -.06), (.36, -.34), (.50, .04), (.66, -.38), (.80, -.26), (1, 0)), h * k((0, 0), (.10, -.22), (.5, .04), (.8, -.10), (1, 0))]
        p.add(Hips=(k((0, 0), (.08, -20), (.30, 6), (.5, -6), (.68, 8), (1, 0)), k((0, 0), (.12, 20), (.34, 48), (.54, 34), (.74, 52), (1, 0)), k((0, 0), (.10, 14), (.34, 20), (.50, -6), (.68, 24), (1, 0))), Abdomen=(k((0, 0), (.10, 30), (.34, -22), (.5, 10), (.68, -20), (1, 0)), k((0, 0), (.2, -24), (.5, -10), (.75, -22), (1, 0))), Head=(k((0, 0), (.1, -12), (.6, 10), (1, 0)), 0), Palps=(-30 * bump(x, 0, .9), 0), Fang_L=(-50 * bump(x, 0, .8), 0), Fang_R=(-50 * bump(x, 0, .8), 0))
        for leg, m, i, g in many.each():
            f = p.feet[leg]; n = i * .11 + .05 * g; st = abs(sin(pi * (x * 4.2 + n))) ** 1.5 * bump(x, .04, .96); f['y'] = f.get('y', 0) + h * (.26 if m > 0 else .16) * st + 1e-6; f['z'] = f.get('z', 0) - m * h * .30 * bump(x, .10, .98) * (1 if i < 2 else .6); f['x'] = f.get('x', 0) + h * (-.16 + .10 * (m > 0)) * bump(x, .1, .98)
        poise(p, s.size, 1 - smooth(x / .12), 1 - smooth(x / .10)); return p
    x = min(1., (t - go) / (end - go)); x = K(x, (0, 0), (.30, .40), (.52, .60), (.80, .80), (1, 1)); p = many.stand(many.falling)(s, x, 1.)
    late = bump(t, 2.72, 3.0)
    if late > 0: a, way = p.limp['R2']; p.limp['R2'] = (a, tuple(v + d * late for v, d in zip(way, (6, 34, 40, 34)))); p.add(Abdomen=(5 * late, 0))
    return p


DEATH = 91


def righting(s, t, T):
    """It lies like dead, and kicks all at once; the first swing is too weak, the second throws it over."""
    x = t / T; w = K(x, (0, 0), (.14, .02), (.26, .30), (.36, .20), (.46, .30), (.60, .60), (.72, .74), (1, 1)); p = many.stand(many.rising)(s, w, 1.); h = s.size
    p.move += [h * .10 * sin(tau * 2 * x) * bump(x, .16, .48), 0, 0]; p.add(Hips=(0, 0, 14 * sin(tau * 3.2 * (x - .16)) * bump(x, .16, .46)), Abdomen=(12 * bump(x, .58, .76) - 9 * bump(x, .74, .92), 0)); return p


def feeding():
    """The prey hangs between forelegs and feelers. It turns it, a little at a time, with long pauses, and suddenly backs off with it as if somebody had come."""
    hold = lambda a=0., b=0.: dict(L1=(1, 6 + a, -6 + b, 12, 38), R1=(1, 4 - a, -4 - b, 10, 40)); low = dict(at=(0, -.16, .12), hips=(10, 0, 0), abd=(-2, 0, 0), head=(9, 0, 0), palps=(-24, 0, 0), fangs=(-44, -20), up=(0, 0)); back = dict(at=(.05, -.04, -.30), hips=(-5, 12, 2), abd=(12, -9, 0), head=(2, -8, 0))
    keys = [(0, low | hold()), (.50, low | hold(3) | dict(fangs=(-20, -46))), (.62, hold(-10, 7) | dict(palps=(-34, 0, 9), head=(4, 0, 7))), (1.0, low | hold(-8, 5) | dict(fangs=(-44, -18), palps=(-22, 0, -3))), (1.12, hold(10, -7) | dict(palps=(-34, 0, -9), head=(4, 0, -7))), (1.70, low | hold(8, -5) | dict(fangs=(-18, -44))), (1.86, dict(at=(0, -.22, .16), hips=(15, 0, 0), head=(14, 0, 0), fangs=(-12, -12)) | hold()), (2.10, low | hold() | dict(fangs=(-44, -44))), (2.60, low | hold(3)), (2.68, back | hold(4, 12) | dict(palps=(-12, 0, 0), fangs=(-30, -30))), (3.70, back | hold(4, 10)), (3.95, low | hold(0, 4)), (4.6, low | hold())]
    return play(keys, 4.6, [('L4', 2.62, 2.72, .02, -.22, .14), ('R4', 2.63, 2.74, .02, -.20, .14), ('L3', 2.64, 2.75, .02, -.18, .14), ('R3', 2.66, 2.76, .02, -.22, .14), ('L2', 2.68, 2.79, 0, -.16, .14), ('R2', 2.67, 2.78, 0, -.16, .14)] + [(leg, 3.72 + .05 * n, 3.86 + .05 * n, 0, 0, .12) for n, leg in enumerate(('L2', 'R3', 'L4', 'R2', 'L3', 'R4'))], [('abd', (2, 0, 0), 1.3, 0, 4.6)], loop=True)


def threatening():
    """Rears up with four legs spread and the fangs open, and stamps."""
    wide = lambda a: dict(L1=(1, 24, 48 + a, 26, 12), R1=(1, 20, 52 - a, 24, 14), L2=(1, 6, 44 - a, 26, 16), R2=(1, 8, 40 + a, 28, 16)); q = dict(at=(0, .16, -.30), hips=(-30, 0, 0), abd=(20, 0, 0), head=(0, 0, 0), palps=(-34, 0, 0), fangs=(-66, -66), up=(0, 0))
    return play([(0, q | wide(0)), (.75, q | wide(3)), (.83, dict(at=(0, .02, -.10), hips=(-22, 5, 0), abd=(-4, 0, 0), fangs=(-30, -30)) | wide(-10)), (.95, q | wide(6) | dict(hips=(-34, 3, 0))), (1.05, dict(at=(0, .03, -.12), hips=(-22, -4, 0), abd=(-3, 0, 0), fangs=(-30, -30)) | wide(-8)), (1.18, q | wide(4) | dict(hips=(-33, 0, 0))), (2.0, q | wide(0))], 2.0, (), [('at', (.012, 0, 0), 11, 1.2, 2.0)], loop=True)


def springing():
    """A hop out of the stand: down, a jerk, up with trailing legs, and it lands on all eight, wide and flat."""
    trail = lambda q: dict(L1=(q, 28, 14, 10, 4), R1=(q, 26, 18, 10, 4), L2=(q, 6, 12, 14, 8), R2=(q, 8, 10, 14, 8), L3=(q, -22, 14, 20, 14), R3=(q, -20, 10, 20, 14), L4=(q, -34, 4, 40, 30), R4=(q, -32, 6, 40, 30))
    return play([(.20, dict(at=(0, -.42, -.18), hips=(-7, 0, 0), abd=(22, 0, 0), up=(.4, .4)) | trail(0)), (.2667, dict(at=(0, -.10, .0), hips=(-20, 0, 0), abd=(-6, 0, 0), up=(.2, .2)) | trail(0)), (.3667, dict(at=(0, .66, .16), hips=(-14, 0, 0), abd=(-24, 0, 0), palps=(-26, 0, 0)) | trail(1)), (.4667, dict(at=(0, .72, .20), hips=(3, 0, 0), abd=(4, 0, 0)) | trail(.9)), (.60, dict(at=(0, .06, .10), hips=(8, 0, 0), abd=(24, 0, 0), up=(0, 0)) | trail(0)), (.70, dict(at=(0, -.46, .06), hips=(-2, 0, 0), abd=(-26, 0, 0), up=(0, 0))), (.86, dict(at=(0, .06, -.04), hips=(-4, 0, 0), abd=(8, 0, 0), up=(.9, .9))), (1.0, {})], 1.0,
                [(leg, .2667, .6333, .16, .06, .02) for leg in ORDER] + [(leg, .72 + .02 * n, .84 + .02 * n, 0, 0, .14) for n, leg in enumerate(ORDER)])


def spinning():
    """It turns its back on nobody: head to the ground, the abdomen whips over the back and past the eyes, the hind legs throw the silk after it, and it nods back."""
    h = 18 / 30; throw = lambda q, a: dict(L4=(q, *a), R4=(q, *a), L3=(q * .0, -10, 20, 20, 10))
    keys = [(.16, dict(at=(0, .10, .10), hips=(-14, 0, 0), abd=(-26, 0, 0), up=(.6, .6)) | throw(0, (-10, 30, 6, -30))), (.36, dict(at=(0, -.12, -.30), hips=(20, 0, 0), abd=(30, 0, 0), head=(-14, 0, 0), palps=(-20, 0, 0), up=(0, 0)) | throw(1, (-10, 30, 6, -30))), (.47, dict(at=(0, .06, -.20), hips=(30, 0, 0), abd=(52, 0, 0), head=(-20, 0, 0), up=(0, 0)) | throw(1, (0, 40, 10, -20))), (h, dict(at=(0, .16, .20), hips=(38, 0, 0), abd=(100, 0, 0), head=(-20, 0, 0), up=(0, 0)) | throw(1, (30, 66, 16, -4))),
            (.70, dict(at=(0, .12, .22), hips=(36, 0, 0), abd=(104, 0, 0), head=(-22, 0, 0), up=(0, 0)) | throw(1, (36, 58, 6, 6))), (.86, dict(at=(0, .0, .02), hips=(14, 0, 0), abd=(40, 0, 0), up=(.2, .2)) | throw(.6, (0, 40, 20, 0))), (1.02, dict(at=(0, -.10, -.08), hips=(-6, 0, 0), abd=(-14, 0, 0), up=(.9, .9)) | throw(0, (0, 40, 20, 0))), (1.3, {})]
    return play(pinned(keys, h, 'Abdomen', (0, .352, -.585), SPIN), 1.3, [('L1', .10, .28, .10, .06, .02), ('R1', .12, .30, .10, .02, .02), ('L4', .90, 1.06, 0, 0, .06), ('R4', .92, 1.08, 0, 0, .06), ('L1', .92, 1.1, 0, 0, .02), ('R1', .92, 1.1, 0, 0, .02)], [('abd', (3, 0, 0), 14, .20, .44)])


def climbing(s, t, T):
    """Hand over hand and without hurry: two pulls, a stop, two pulls. The abdomen hangs and swings after."""
    from rig import rx
    p = many.Pose(); u = t / T; h = s.size; S = CLIMB[0]; first = dict(L1=0, R4=.8, R2=1.8, L3=2.6, R1=4, L4=4.8, L2=5.8, R3=6.6); r = {c: np.array(motion.ring_of(u, *row)) for c, row in dict(at=[(.05, (.10, 1.22, 0)), (.22, (.02, 1.40, 0)), (.38, (-.10, 1.26, 0)), (.55, (-.02, 1.20, 0)), (.75, (-.10, 1.38, 0)), (.92, (.08, 1.30, 0))], hips=[(.08, (-90, 0, 11)), (.38, (-86, 0, -10)), (.58, (-91, 0, -4)), (.80, (-87, 0, -12)), (.95, (-91, 0, 6))], abd=[(.12, (-4, 0, -12)), (.30, (-16, 0, 6)), (.50, (-4, 0, 10)), (.72, (-3, 0, 3)), (.88, (-16, 0, 11))], head=[(.1, (-6, 0, -8)), (.45, (-14, 0, 8)), (.85, (-8, 0, 4))]).items()}
    p.add(Hips=tuple(r['hips']), Abdomen=tuple(r['abd']), Head=tuple(r['head']), Palps=(-6, 0, 9 * sin(tau * 2 * u))); p.move += [h * r['at'][0], h * r['at'][1], -h * .10 / .55]; p.ground = (rx(-90), np.array([0, h * (1.30 + .37 / .55), h * s.wall]))
    for leg, m, i, g in many.each():
        a = first[leg] * .056; b = a + .50 + (.05 if g else -.04); sp = [(a + .17, b, S * (b - a - .17) / 2), (b + .17, a + 1, S * (a + 1 - b - .17) / 2)]; z, y, w, n = motion.tread(u, S, sp, .24); q = 0. if w is None else sin(pi * w)
        p.feet[leg] = dict(x=m * h * (-.95, -.62, -.42, -.36)[i], y=max(h * y, 1e-6), z=h * (z + (.16, .10, 0, .30)[i]), fold=-14 * q)
    return p


CLIMB = (3.2, 48)


def dropping(s, t, T):
    """It comes down with all legs spread, lies flat for a moment as if it had burst, and jerks round with the forelegs up."""
    p = many.drop(s, min(t, s.fall), T) if t <= s.fall else None; h = s.size
    if p is not None: k = lambda *a: K(t, *a); p.add(Abdomen=(12 * sin(tau * 3 * t) * bump(t, 0, s.fall), 0), Hips=(0, 10 * (1 - t / s.fall), 0)); return p
    return LANDED(s, t, T)


def landed():
    e = .35; flat_ = dict(at=(0, -.52, .02), hips=(0, 0, 0), abd=(-22, 0, 0), head=(4, 0, 0), palps=(-26, 0, 0), fangs=(-44, -44), up=(0, 0))
    return play([(0, dict(at=(0, 0, 0), hips=(-4, 0, 0), abd=(17, 0, 0), head=(-7, 0, 0), palps=(-34, 0, 0), fangs=(-44, -44), up=(0, 0))), (e, dict(at=(0, 0, 0), hips=(-4, 0, 0), abd=(17, 0, 0), head=(-7, 0, 0), palps=(-34, 0, 0), fangs=(-44, -44), up=(0, 0))), (.41, flat_), (.60, flat_ | dict(abd=(4, 0, 0), at=(0, -.46, .02))), (.70, flat_ | dict(at=(0, -.40, 0), abd=(-4, 0, 0))), (.78, dict(at=(.02, .10, -.14), hips=(-10, 20, 2), abd=(18, -14, 0), head=(-4, 14, 0), fangs=(-60, -60), up=(1.2, 1.1))), (1.06, dict(at=(.02, .08, -.12), hips=(-9, 18, 2), abd=(4, -12, 0), head=(-4, 12, 0), fangs=(-30, -30), up=(1.15, 1.1))), (1.4, {})], 1.4,
                [(leg, .72 + .01 * n, .82 + .01 * n, .02, (-.10 if leg[0] == 'L' else .10), .16) for n, leg in enumerate(('L2', 'R2', 'L3', 'R3', 'L4', 'R4'))] + [(leg, 1.10 + .02 * n, 1.22 + .02 * n, 0, 0, .10) for n, leg in enumerate(('L2', 'R3', 'L4', 'R2', 'L3', 'R4'))])


LEAVES, LANDS = .60, .86


def leaping(s, t, T):
    """The forelegs go up and the body sinks far down on the hind legs. Then it is in the air, all legs spread and the fangs ahead, and bites as it comes down."""
    p = many.Pose(); h = s.size; k = lambda *a: K(t, *a); e = LANDS; wait = sin(tau * 13 * t) * bump(t, .28, .58); up = k((0, 0), (.06, 0), (.34, 1), (.54, 1), (LEAVES, .8), (.68, 0), (T, 0)); air = k((0, 0), (LEAVES - .02, 0), (.68, 1), (.78, 1), (e, 0), (T, 0)); on = k((0, 0), (.64, 0), (e, 1), (1.06, 1), (1.34, 0), (T, 0))
    p.move += [.012 * h * wait, h * k((0, 0), (.24, -.16), (.50, -.44), (.55, -.42), (LEAVES, .16), (.72, .92), (e, .12), (.94, -.10), (1.06, -.08), (1.32, .04), (T, 0)), h * k((0, 0), (.50, -.46), (LEAVES, .10), (.72, .30), (e, .58), (1.04, .50), (1.36, -.03), (T, 0))]
    p.add(Hips=(k((0, 0), (.30, -22), (.50, -30), (LEAVES, -26), (.73, -6), (e, 7), (1.0, 3), (1.3, -3), (T, 0)), 0, 2 * wait), Abdomen=(k((0, 0), (.50, 20), (LEAVES, 6), (.73, -26), (e, -34), (.98, 8), (1.2, -4), (T, 0)), 0, 3 * wait), Head=(k((0, 0), (.50, 6), (.73, -14), (e, 2), (1.05, 2), (T, 0)), 0),
          Palps=(k((0, 0), (.50, -34), (.73, -46), (e, -18), (1.1, -14), (T, 0)), 0), Fang_L=(k((0, 0), (.50, -40), (.73, -76), (.82, -62), (e, -24), (1.1, -20), (T, 0)), 0), Fang_R=(k((0, 0), (.48, -36), (.73, -72), (.82, -60), (e, -24), (1.1, -20), (T, 0)), 0))
    for leg, m, i, g in many.each():
        spread = ((34, 46, 8, 4), (14, 44, 6, 4), (-16, 42, 8, 6), (-34, 34, 10, 8))[i]; hook = (28, 62, 18, 10)
        share = max(up, air) if i == 0 else air; w = up / (up + air) if up + air else 0.
        p.limp[leg] = (share, tuple(a * (1 - w) + b * w for a, b in zip(spread, hook)) if i == 0 else spread)
        reach = (.62, .44, .30, .20)[i]; step = bump(t, 1.06 + .03 * i + .02 * g, 1.28 + .03 * i + .02 * g); back = k((0, 0), (.66, 0), (e - .02, 1), (1.06 + .03 * i, 1), (1.28 + .03 * i, 0), (T, 0))
        p.feet[leg] = dict(z=h * reach * back, y=h * (.16 * step + .001 * (share > 0 or on > 0 and t < e)))
    return p


def lagging(fn, loop):
    """The full abdomen comes after the body."""
    def height(s, t, T): p = fn(s, min(T, max(0., t)), T); return p.move[1] + .35 * sin(radians(p.turns.get('Hips', (0, 0, 0))[0]))
    def go(s, t, T):
        p = fn(s, t, T); d = .04; up = (height(s, t - .04 - d, T) - 2 * height(s, t - .04, T) + height(s, t - .04 + d, T)) / d ** 2; p.add(Abdomen=(7 * tanh(up / 12) * min(1., t / .10, (T - t) / .10), 0)); return p
    return go if not loop else fn


def poised(fn, start, end):
    """The clip leaves the raised forelegs and comes back to them."""
    def go(s, t, T):
        p = fn(s, t, T); w = max((1 - smooth(t / .14)) * start, (1 - smooth((T - t) / .20)) * end); poise(p, s.size, w, w); return p
    return go


def clips(s):
    go = lambda q: dict(stride=round(q[0] * s.size, 4), speed=round(q[0] * s.size * 30 / q[1], 3)); c = many.clips(s)
    own = dict(Standing=(waiting(), 193, True, {}), Eating=(feeding(), 139, True, {}), Casting=(threatening(), 61, True, {}), Walking=(stalking(), STALK[1] + 1, True, go(STALK)), Running=(darting(), DART[1] + 1, True, go(DART)), Climb=(climbing, CLIMB[1] + 1, True, go(CLIMB) | dict(wall=c['Climb'][3]['wall'])),
               Leaping=(springing(), *c['Leaping'][1:]), Striking=(biting(), *c['Striking'][1:]), Web=(spinning(), *c['Web'][1:]), Hurt=(flinching(), 23, False, {}), Falling=(dying, DEATH + 1, False, {}), Rising=(righting, *c['Rising'][1:]), Drop=(dropping, *c['Drop'][1:]))
    out = {k: (lagging(fn, loop) if k not in ('Falling', 'Rising', 'Drop') else fn, n, loop, more) for k, (fn, n, loop, more) in own.items()}; fn = many.stand(leaping)
    out['Rising'] = (poised(righting, 0, 1), *own['Rising'][1:]); out['Pounce'] = (poised(lagging(fn, False), 1, 1), 46, False, dict(hits=[LANDS], by='Mouth', air=[LEAVES, LANDS])); return out


rig = many.Rig(J, LEGS); LANDED = landed()
anchors = {'Cast.L': ('Foot1.L', (TOES[0][0], .02, TOES[0][1])), 'Cast.R': ('Foot1.R', (-TOES[0][0], .02, TOES[0][1])), 'Mouth': ('Head', (0, .20, .55)), 'Spinner': ('Abdomen', (0, .352, -.585)), 'Back': ('Hips', (0, .52, .16)), 'HeadTop': ('Head', (0, .56, .36)), 'Belly': ('Hips', (0, .25, .16))}
finish.build(HERE, 'spider', m, rig, clips, many.Style(.55), anchors, dict(height=.72, shoulder=.55, radius=.60, mass=60), held=('Fangs', 'Glint', 'Bands'))
