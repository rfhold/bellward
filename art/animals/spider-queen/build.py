"""Spider Queen. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
The mother of the hunting spiders, drawn at their size and made BIG times as large at the end: the same amber eyes, but old and dark: dried blood and rust above, nearly black below, grey hair and torn pale edges on her back; an abdomen swollen with eggs that press through its skin, a crown of thorns, and first legs that end in blades."""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path[:0] = [str(HERE), str(HERE.parent / '_kit')]
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

import claws
import many
import moves
import shape
import upright
from shape import color, ring, tube

BIG = 2.4
UMBER, WINE, MAROON, RUST, COPPER = color(46, 33, 37), color(78, 40, 43), color(96, 49, 46), color(120, 62, 50), color(142, 80, 62)
BONE, CREAM, BAND = color(206, 192, 164), color(160, 144, 120), color(146, 126, 104)
HOAR = color(150, 130, 116)   # old hair and the torn edges of her shell: the light line that lifts her off a dark floor
CHITIN, GUM, EYE, GLINT = color(34, 26, 31), color(84, 32, 36), color(254, 172, 52), color(254, 238, 178)
SKIN, YOLK = color(92, 48, 46), color(118, 68, 60)


class Model(shape.Model):
    def join(self, *a, **k):
        out = super().join(*a, **k)
        for p in out.values(): p['v'] = p['v'] * BIG
        return out

    def on(self, part, o, d):
        """Where a ray meets a part, and the way out of the skin there."""
        v, f = [], []
        for s in self.parts[part]: f += (s['f'] + len(v)).tolist(); v += s['v'].tolist()
        p, n, *_ = BVHTree.FromPolygons(v, f).ray_cast(Vector(o), Vector(d)); return np.array(p), np.array(n)


J = {'Hips': (None, (0, .37, .12)), 'Abdomen': ('Hips', (0, .395, .015)), 'Abdomen2': ('Abdomen', (0, .44, -.30)), 'Head': ('Hips', (0, .41, .285)), 'Crown': ('Head', (0, .600, .309)), 'Palps': ('Head', (0, .37, .37))}
for s, x in (('.L', 1), ('.R', -1)): J |= {'Fang' + s: ('Head', (x * .058, .290, .530))}
TOES = ((.50, 1.12), (.97, .50), (.97, -.18), (.74, -.86))
LEGS = many.legs(J, [((.125, .345, .305), TOES[0], (.34, 1.02), (.78, .60)), ((.140, .335, .225), TOES[1], (.34, .760), (.76, .300)), ((.140, .335, .150), TOES[2], (.34, .720), (.76, .285)), ((.130, .335, .075), TOES[3], (.36, .790), (.77, .340))])

m = Model(41)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)
SHIELD = ((0, 0), (.02, .25), (.17, .80), (.36, 1), (.52, .90), (.80, .52), (1, 0))


def carapace(c, n, i):
    if c[1] < .385: return UMBER, 0
    return (WINE if abs(c[0]) < .036 and n[1] > .4 else COPPER if n[1] > .72 else RUST), 1


m.shell('Body', [ring(a, b, w, SHIELD) for a, b, w in (((.030, .440), (.035, .330), .066), ((.060, .496), (.075, .285), .160), ((.135, .548), (.140, .255), .238), ((.215, .566), (.215, .248), .256), ((.290, .552), (.285, .255), .216), ((.340, .524), (.330, .280), .146))], {'Hips': 1}, carapace, rough=.004, caps=(.004, 0))

# --- the face of the spider, and a crown of thorns behind it
BIGGER, MID = 1.30, np.array([0, .385, .335])   # her head against the spider's


def own(p):
    return MID + (np.asarray(p, float) - MID) * BIGGER


def row(a, b, w, form):
    (za, ya), (zb, yb) = ((own((0, q[1], q[0]))[2], own((0, q[1], q[0]))[1]) for q in (a, b)); return ring((za, ya), (zb, yb), w * BIGGER, form)


BROW = ((0, 0), (.03, .34), (.22, 1), (.60, .92), (.92, .55), (1, 0))
m.shell('Head', [row(a, b, w, BROW) for a, b, w in (((.270, .535), (.27, .33), .125), ((.335, .590), (.345, .315), .164), ((.410, .586), (.420, .325), .160), ((.462, .526), (.470, .345), .124))], {'Head': 1},
        lambda c, n, i: (UMBER, 0) if c[1] < .37 else ((RUST if n[1] > .6 and i < 2 else UMBER), 1), rough=.002, caps=(0, .008))
for x, y, z, r in ((.052, .512, .468, .052), (.126, .560, .414, .041), (.022, .590, .430, .022), (.126, .466, .446, .023), (.088, .604, .384, .018)):
    d = np.array([x * (.5 if r > .035 else 1.2), .060 if y < .53 else .085, .10]); d /= np.linalg.norm(d); o = own([x, y, z]); r *= BIGGER * 1.08
    m.shell('Eyes', tube([o - d * r * .5, o + d * r * .30, o + d * r * .85], (r, r * .74), 6, up=(0, 1, 0)), {'Head': 1}, flat(EYE), mirror=True)
    if r > .030: g = o + d * r * .62 + np.array([-.25, .50, 0]) * r; m.shell('Glint', tube([g - d * r * .2, g + d * r * .42], (r * .24,), 4, up=(0, 1, 0)), {'Head': 1}, flat(GLINT), mirror=True)
for x, z, long, aside, back, r in ((.006, .318, .250, .05, .55, .034), (.066, .312, .330, .42, .42, .038), (-.070, .310, .290, -.48, .50, .037), (.124, .300, .210, .95, .30, .031), (-.128, .302, .120, -.90, .35, .034)):   # the last one is broken off
    o = own([x, .555 - abs(x) * .35, z]); d = np.array([aside, 1, -back]); d /= np.linalg.norm(d); e = np.array([aside * .2, -.1, .42]); broken = long < .15
    path = [o - d * .04, o + d * long * .34, o + d * long * .70 + e * long * .12, o + d * long + e * long * .34]
    m.shell('Crown', tube(path, (r, r * .86, r * .50, r * .58)[:3] + ((r * .62,) if broken else ()), 5, not broken, (0, 0, 1)), {'Crown': 1}, lambda c, n, i: ((UMBER, UMBER, WINE, CREAM)[min(i, 3)], 0), rough=.002)

m.shell('Jaws', tube([(.070, .420, .430), (.082, .400, .520), (.080, .340, .580), (.062, .256, .572)], (.070, .088, .080, .052), 6, False, (0, 1, .4)), {'Head': 1}, lambda c, n, i: ((UMBER, WINE, UMBER)[min(i, 2)], 1), rough=.002, mirror=True)
m.shell('Fangs', tube([(.058, .298, .546), (.058, .226, .600), (.048, .146, .590), (.026, .078, .530)], (.036, .033, .021), 5, up=(0, 0, 1)), {'Fang.L': 1}, lambda c, n, i: ((GUM, CHITIN, BONE)[min(i, 2)], 0), mirror=True)
palp = [(.096, .345, .380), (.158, .440, .495), (.186, .442, .560), (.214, .300, .690), (.202, .200, .738), (.184, .100, .752)]
m.shell('Palps', tube(palp, (.033, .042, .046, .040, .050), 5, up=(0, 1, 0)), {'Palps': 1}, lambda c, n, i: ((RUST, WINE, UMBER, UMBER, UMBER)[i], 1), rough=.002, mirror=True)

# --- the abdomen: a thin waist, then a bag carried high, so full that eggs press through the skin
EGG = ((0, 0), (.02, .26), (.10, .60), (.26, .88), (.47, 1), (.70, .90), (.90, .52), (1, 0))
BAG = ((.030, .440, .030, .350, .045), (-.040, .505, -.035, .330, .110), (-.100, .600, -.080, .262, .215), (-.180, .690, -.155, .200, .335), (-.285, .742, -.255, .160, .425), (-.400, .750, -.380, .150, .452), (-.510, .702, -.500, .180, .415), (-.595, .610, -.590, .250, .310), (-.645, .510, -.640, .335, .170))   # lies within the circle of the rules, 1.4 m
m.shell('Abdomen', [ring((a, b), (c, d), w, EGG) for a, b, c, d, w in BAG], {'Abdomen': 1}, lambda c, n, i: ((UMBER if n[1] < -.3 else WINE if n[1] < .25 else MAROON) * (1.04, .96)[i % 2], 1), rough=.006, caps=(0, .014))


def skin(z, a):
    """Point of the abdomen at z, a degrees from its ridge to the left, and the way out there."""
    top, low = np.interp(-z, [-q[0] for q in BAG], [q[1] for q in BAG]), np.interp(-z, [-q[2] for q in BAG], [q[3] for q in BAG]); a = np.radians(a); d = np.array([np.sin(a), np.cos(a), 0]); return m.on('Abdomen', np.array([0, (top + low) / 2, z]) + d, -d)


def dome(z, a, r, high):
    """An egg under the skin: a low round hill, pale where it is stretched."""
    p, n = skin(z, a); u = np.cross(n, (0, 0, 1.)); u /= np.linalg.norm(u); v = np.cross(n, u); t = np.arange(7) / 7 * 2 * np.pi + z * 40
    rows = [np.array([p + (u * np.cos(q) * 1.0 + v * np.sin(q) * 1.14) * r * k + n * h * high for q in t]) for k, h in ((1.06, -.45), (.90, .30), (.52, .84))] + [np.array([p + n * high])]
    m.shell('Eggs', rows, {'Abdomen': 1}, lambda c, n, i: ((SKIN, YOLK * .88, YOLK)[min(i, 2)], 1), rough=.003)


for q in ((-.25, 58, .070, .034), (-.33, 74, .128, .066), (-.30, -46, .112, .058), (-.395, -66, .066, .032), (-.43, 34, .060, .028), (-.47, -92, .130, .068), (-.475, 14, .104, .056), (-.535, 66, .076, .036), (-.545, -34, .118, .060), (-.595, -4, .056, .026), (-.28, -104, .060, .028), (-.50, 108, .108, .054)): dome(*q)   # large and small, some side by side


def plate(z, a, wide, long, tip, turn=0.):
    """A torn piece of the old dark shell that the swelling has burst; its rear edge stands off."""
    rows = []
    for k, (f, w, up) in enumerate(((0, .55, .004), (.34, 1, .020), (.72, .86, .030), (1, .34, .040))):
        row = []
        for x in (-1, -.45, .1, .6, 1):
            p, n = skin(z - long * f * (1 - .16 * abs(x)) - tip * (x + .2) * f * .12, a + turn * f + np.degrees(x * wide * w / .40)); row.append(p + n * (up if abs(x) < 1 else .002))
        rows.append(row)
    upright.sheet(m, 'Plates', rows, {'Abdomen': 1}, lambda c, n, i: (HOAR if i == 2 and n[1] > -.2 else UMBER * (1 if n[1] > .2 else .8), 0), .007, rough=.004)


for q in ((-.105, 2, .15, .12, .5), (-.195, -8, .20, .14, -.6, -6), (-.295, 12, .19, .12, .7, 8), (-.385, -6, .15, .11, -.8, -4)): plate(*q)
m.shell('Spinners', tube([(.034, .245, -.560), (.044, .205, -.610), (.030, .182, -.645)], (.040, .030), 5, up=(0, 1, 0)), {'Abdomen': 1}, flat(WINE, 1), mirror=True)
for z, a, size in ((-.13, 82, .13), (-.13, -78, .13), (-.22, 104, .14), (-.22, -106, .13), (-.38, -116, .10), (-.57, 78, .13), (-.61, -30, .09)):
    p, out = skin(z, a); many.tuft(m, 'Locks', p - out * .010, np.array([0, -.12, -.90]) * size + out * size * .40, out, size * 1.1, 'Abdomen', RUST * (1.05 if abs(a) < 90 else .84))   # never pale: from behind they looked like the teeth of a grinning mouth

# --- legs: those of the spider, heavier
femur = lambda c, n, i: ((UMBER, RUST, COPPER, UMBER)[i] * (.70 if n[1] < -.5 else 1), 1)
# one narrow dull band below the knee, on the blades and the last pair only
tibia = lambda c, n, i: ((UMBER, BAND if banded(c) else UMBER, UMBER * 1.15, CHITIN)[i], 1)
banded = lambda c: c[2] < -.20 or c[2] > .40 and c[1] > .55
foot = lambda c, n, i: ((CHITIN * 1.2, CHITIN * 1.2, CHITIN, CHITIN)[i], 1 if i < 3 else 0)
ROWS = (('Femora', ((-.05, .040, 0), (.24, .080, .008), (.66, .082, .018), (.84, .070, .014), (1.0, .060, 0)), .020, .034), ('Tibiae', ((-.10, .042, 0), (.05, .072, 0), (.15, .070, .010), (.62, .060, .020), (.97, .044, 0)), .050, .026), ('Feet', ((-.12, .032, 0), (.14, .044, .008), (.42, .040, .012), (.80, .030, 0)), 0, -.012))
HAIR = ((0, .46, 20, .14, HOAR * .80), (0, .64, -40, .13, RUST), (1, .74, 22, .12, UMBER * 1.15))


class Behind:
    """Takes the shells of legs 1 to 3 as those of legs 2 to 4."""
    rng = m.rng
    name = staticmethod(lambda b: b[:-3] + str(int(b[-3]) + 1) + b[-2:])
    def shell(self, part, rings, weights, *a, **k): m.shell('Thighs' if 'Coxa2.L' in weights else part, rings, {self.name(b): x for b, x in weights.items()}, *a, **k)
    def add(self, part, v, f, w, *a): m.add(part, v, f, [{self.name(b): x for b, x in q.items()} for q in w], *a)


many.limbs(Behind(), {f'{k}{i}.L': J[f'{k}{i + 1}.L'] for k in ('Coxa', 'Knee', 'Foot') for i in (1, 2, 3)}, TOES[1:], ROWS, (femur, tibia, foot), (1.04, .98, 1.14), n=7, hair=HAIR)

blade = lambda c, n, i: ((UMBER, CHITIN, CHITIN, UMBER * 1.3, BONE)[i], 0)
FORE = (('Arms', ((-.05, .046, 0), (.22, .096, .008), (.62, .098, .020), (.84, .080, .012), (1.0, .066, 0)), .010, .036), ('Shins', ((-.09, .048, 0), (.04, .084, 0), (.14, .083, .012), (.62, .070, .024), (.98, .054, 0)), .050, .034))
pts = [np.array(J[f'{b}1.L'][1]) for b in ('Coxa', 'Knee', 'Foot')] + [np.array([TOES[0][0], 0, TOES[0][1]])]
for j, (part, row, long, bow) in enumerate(FORE):
    a, b = pts[j], pts[j + 1]; d = (b - a) / np.linalg.norm(b - a); u = np.array([0, 1, 0]) - d * d[1]; u /= np.linalg.norm(u); line = lambda t: a + (b - a) * t + u * bow * np.sin(np.pi * min(1, max(0, t)))
    rings = tube([line(q[0]) for q in row], [q[1] for q in row], 7, False, (0, 1, 0), .88)
    for r, q in zip(rings, row): many.hem(r, d, q[2], .05, 1, j)
    many.hem(rings[-1], d, long, .10, .3, 1); m.shell(part, rings, {f'{("Coxa", "Knee")[j]}1.L': 1}, (femur, tibia)[j], rough=.0022, mirror=True, caps=(0, -.01))
a, b = pts[2:]; d = (b - a) / np.linalg.norm(b - a); u = np.array([0, 1, 0]) - d * d[1]; u /= np.linalg.norm(u)
path = [a + (b - a) * t + u * w for t, w in ((-.10, 0), (.06, .020), (.28, .060), (.56, .074), (.82, .044), (1, 0))]
m.shell('Blades', tube(path, (.040, .078, .112, .096, .052), 6, True, (0, 1, 0), .34), {'Foot1.L': 1}, blade, rough=.0015, mirror=True, hold=(5,))

for part in m.parts.values():   # the rear half of the abdomen pumps and comes later than the front
    for piece in part:
        w = []
        for v, q in zip(piece['v'], piece['w']):
            u = (lambda x: x * x * (3 - 2 * x))(min(1., max(0., (-v[2] - .17) / .28))) * q.get('Abdomen', 0); q = dict(q)
            if u > .01: q['Abdomen'] -= u; q['Abdomen2'] = u; q = {k: x for k, x in q.items() if x > 1e-6}
            w.append(q)
        piece['w'] = w
J = {k: (up, tuple(np.array(at) * BIG)) for k, (up, at) in J.items()}
for leg in LEGS.values(): leg.toe = leg.toe * BIG
at = lambda *p: tuple(round(q * BIG, 4) for q in p); T0 = TOES[0]
rig = many.Rig(J, LEGS)
anchors = {'Cast.L': ('Foot1.L', at(T0[0], .02, T0[1])), 'Cast.R': ('Foot1.R', at(-T0[0], .02, T0[1])), 'Blade.L': ('Foot1.L', at(T0[0], .02, T0[1])), 'Blade.R': ('Foot1.R', at(-T0[0], .02, T0[1])), 'Mouth': ('Head', at(0, .17, .56)), 'Spinner': ('Abdomen2', at(0, .182, -.645)), 'Back': ('Hips', at(0, .53, .16)), 'HeadTop': ('Head', at(0, .57, .37)), 'Belly': ('Hips', at(0, .25, .16))}
style = many.Style(1.32, walk=(1.70, 26, .60, .20, (.06, .08, -.06, .04)), run=(2.5, 14, .40, .26, (.10, .16, -.14, .08)), climb=(1.5, 38, .62, .20), rise=3., fall=.6)
moves.RIG, moves.ANCHORS = rig, anchors
claws.build(HERE, 'spider-queen', m, rig, moves.clips, style, anchors, dict(height=1.75, shoulder=1.32, radius=1.4, mass=700), held=('Fangs',))
