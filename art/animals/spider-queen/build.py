"""Spider Queen. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Drawn at the size of the spider and made BIG times as large at the end: low heavy abdomen with pale marks, first legs that end in blades, old scars, broken bristles."""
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
from shape import color, ring, tube

BIG = 2.4
COAL, DARK, BROWN, GREY = color(48, 41, 37), color(64, 53, 45), color(84, 69, 56), color(106, 94, 78)
PALE, UNDER, SCAR = color(164, 148, 118), color(56, 47, 41), color(150, 122, 104)
CHITIN, EDGE, RED, EYE, BLIND = color(36, 30, 28), color(112, 98, 80), color(82, 43, 32), color(17, 14, 15), color(128, 120, 106)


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


J = {'Hips': (None, (0, .37, .12)), 'Abdomen': ('Hips', (0, .395, .015)), 'Head': ('Hips', (0, .41, .285)), 'Palps': ('Head', (0, .37, .37))}
for s, x in (('.L', 1), ('.R', -1)): J |= {'Fang' + s: ('Head', (x * .058, .290, .530))}
TOES = ((.50, 1.12), (.97, .50), (.97, -.18), (.74, -.86))
LEGS = many.legs(J, [((.120, .340, .305), TOES[0], (.36, .860), (.80, .470)), ((.134, .335, .225), TOES[1], (.33, .680), (.76, .285)), ((.134, .335, .150), TOES[2], (.33, .645), (.76, .270)), ((.124, .335, .075), TOES[3], (.32, .730), (.77, .320))])

m = Model(41)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)
SHIELD = ((0, 0), (.02, .25), (.17, .80), (.36, 1), (.52, .90), (.80, .52), (1, 0))


def carapace(c, n, i):
    if c[1] < .385: return UNDER, 0
    if n[1] > .5 and abs(c[0]) < .036: return COAL, 1
    return (BROWN if n[1] > .72 and i in (2, 3) else DARK), 1


m.shell('Body', [ring(a, b, w, SHIELD) for a, b, w in (((.030, .435), (.035, .320), .066), ((.060, .490), (.075, .280), .146), ((.135, .528), (.140, .250), .206), ((.215, .530), (.215, .245), .220), ((.290, .512), (.285, .255), .188), ((.335, .496), (.330, .280), .134))], {'Hips': 1}, carapace, rough=.004, caps=(.004, 0))
BROW = ((0, 0), (.03, .34), (.22, 1), (.60, .92), (.92, .55), (1, 0))
m.shell('Head', [ring(a, b, w, BROW) for a, b, w in (((.270, .508), (.27, .33), .112), ((.335, .548), (.345, .310), .132), ((.400, .542), (.405, .320), .126), ((.440, .494), (.440, .340), .102))], {'Head': 1},
        lambda c, n, i: (UNDER, 0) if c[1] < .37 else (GREY if n[2] > .5 else GREY * .85 if n[1] > .7 and abs(c[0]) > .036 else DARK, 1), rough=.002, caps=(0, .008))
for x, y, z, r in ((.034, .470, .450, .0205), (.080, .520, .404, .0165), (.018, .430, .454, .011), (.056, .434, .444, .011), (.070, .484, .440, .009)):
    for side in (1, -1):
        d = np.array([side * x * (.6 if r > .017 else 1.6), .02 if y < .5 else .05, .10]); d /= np.linalg.norm(d); o = np.array([side * x, y, z]); m.shell('Eyes', tube([o - d * r * .5, o + d * r * .75], (r,), 5, up=(0, 1, 0)), {'Head': 1}, flat(BLIND if side < 0 and r > .02 else EYE))

m.shell('Jaws', tube([(.058, .420, .405), (.067, .400, .478), (.070, .345, .534), (.060, .272, .556)], (.052, .064, .062, .046), 6, False, (0, 1, .4)), {'Head': 1}, lambda c, n, i: ((DARK, BROWN, COAL)[min(i, 2)], 1), rough=.002, mirror=True)
m.shell('Fangs', tube([(.058, .298, .536), (.056, .232, .580), (.048, .164, .574), (.030, .100, .528)], (.032, .030, .019), 5, up=(0, 0, 1)), {'Fang.L': 1}, lambda c, n, i: (RED if i == 0 else CHITIN, 0), mirror=True)
rings = tube([(.090, .345, .375), (.146, .425, .480), (.168, .425, .528), (.190, .300, .650), (.180, .205, .700), (.168, .110, .720)], (.030, .036, .038, .034, .038), 5, up=(0, 1, 0)); many.hem(rings[3], (0, -.7, .6), .02, .10, .5)
m.shell('Palps', rings, {'Palps': 1}, lambda c, n, i: ((DARK, BROWN, DARK, GREY, COAL)[i], 1), rough=.002, mirror=True)

EGG = ((0, 0), (.02, .24), (.10, .58), (.26, .88), (.47, 1), (.70, .90), (.90, .52), (1, 0))
FRONT = ((.030, .428, .030, .350, .035, 0), (-.035, .545, -.020, .255, .166, 0), (-.135, .638, -.115, .172, .262, .012), (-.255, .676, -.220, .128, .312, 0))
REAR = ((-.195, .632, -.170, .154, .272, 0), (-.335, .672, -.300, .120, .310, .016), (-.450, .632, -.415, .134, .280, .020), (-.555, .552, -.520, .176, .212, .018), (-.640, .458, -.615, .245, .118, .006))


def pelt(part, rows, long, pale, coal):
    """One coat of hair on the abdomen. pale, coal: for each ring from which to which share of the half width the mark goes."""
    rings = [many.hem(ring((z0, y0), (z1, y1), w, EGG), (0, -.12, -1), q, .02, 1) for z0, y0, z1, y1, w, q in rows]
    if long: many.hem(rings[-1], (0, -.14, -1), long, .025, .5)
    def paint(c, n, i):
        x = abs(c[0]) / ((rows[i][4] + rows[min(i + 1, len(rows) - 1)][4]) / 2); up = n[1] > -.05
        if n[1] < -.35: return UNDER, 1
        if up and any(a <= x < b for a, b in pale.get(i, ())): return PALE * (.96, .88)[i % 2], 1
        if up and any(a <= x < b for a, b in coal.get(i, ())): return COAL, 1
        return (BROWN if n[1] > .15 else DARK) * (1.04, .95)[i % 2], 1
    m.shell(part, rings, {'Abdomen': 1}, paint, rough=.005, caps=(0, -.03 if long else .012), hold=(0,))


pelt('Abdomen', FRONT, .036, {1: ((.24, .9),), 2: ((.24, .62),)}, {1: ((0, .24),), 2: ((0, .24),)})
pelt('Pelt', REAR, 0, {1: ((.24, .9),), 2: ((.24, .62),), 3: ((0, .62),)}, {1: ((0, .24),), 2: ((0, .24),)})
m.shell('Spinners', tube([(.030, .356, -.60), (.038, .352, -.672), (.026, .356, -.712)], (.030, .025), 5, up=(0, 1, 0)), {'Abdomen': 1}, flat(GREY * .8, 1), mirror=True)


def abdomen(z, a):
    """Point on the abdomen at z, a degrees from the back to the left."""
    a = np.radians(a); d = np.array([np.sin(a), np.cos(a), 0]); return m.on('Abdomen' if z > -.24 else 'Pelt', np.array([0, .40, z]) + d, -d)


for z, a, size in ((-.09, 50, .10), (-.14, 94, .10), (-.19, 28, .11), (-.23, 70, .12), (-.28, 106, .11), (-.33, 46, .12), (-.37, 86, .12), (-.42, 20, .10), (-.45, 62, .11), (-.49, 102, .10), (-.53, 38, .09), (-.57, 80, .09)):
    p, out = abdomen(z, a); many.tuft(m, 'Locks', p - out * .008, np.array([0, -.06, -.94]) * size + out * size * .34, out, size * .60, 'Abdomen', BROWN * (1.12, .90, 1.0)[round(a * 100) % 3])


def scar(part, rays, wide, bone):
    """A pale welt over the skin, along the points where the rays meet it."""
    hit = [m.on(part(o) if callable(part) else part, o, d) for o, d in rays]; k = len(hit); P = [p + n * wide * .10 for p, n in hit]
    m.shell('Scars', tube(P, [wide * w for w in np.interp(np.arange(k), [0, k / 2, k - 1], [.35, 1, .30])], 4, False, hit[0][1], 2.0), {bone: 1}, lambda c, n, i: (SCAR * (.94, 1.04)[i % 2], 0), rough=.001)


def slash(z0, a0, z1, a1, wide):
    rays = []
    for t in np.linspace(0, 1, 7): a = np.radians(a0 + (a1 - a0) * t); d = np.array([np.sin(a), np.cos(a), 0]); rays.append((np.array([0, .40, z0 + (z1 - z0) * t]) + d, -d))
    scar(lambda o: 'Abdomen' if o[2] > -.235 else 'Pelt', rays, wide, 'Abdomen')


slash(-.27, -66, -.50, -16, .013); slash(-.36, -74, -.56, -34, .011); slash(-.10, 30, -.21, 72, .011)
scar('Body', [((x, 1, z), (0, -1, 0)) for x, z in ((.150, .100), (.128, .150), (.112, .205), (.086, .262))], .011, 'Hips')
scar('Head', [((x, 1, z), (0, -1, 0)) for x, z in ((-.082, .335), (-.066, .372), (-.054, .408), (-.046, .432))], .009, 'Head')

femur = lambda c, n, i: ((COAL, DARK, BROWN, COAL)[i] * (.75 if n[1] < -.5 else 1), 1)
tibia = lambda c, n, i: ((COAL, DARK, GREY, COAL)[i], 1)
foot = lambda c, n, i: ((PALE * .8, DARK, COAL, CHITIN)[i], 1 if i < 3 else 0)
ROWS = (('Femora', ((-.05, .036, 0), (.26, .068, .008), (.70, .064, .018), (.84, .057, .016), (1.0, .050, 0)), .020, .026), ('Tibiae', ((-.10, .035, 0), (.03, .059, 0), (.26, .055, .018), (.60, .055, .022), (.97, .040, 0)), .055, .022), ('Feet', ((-.12, .027, 0), (.16, .038, .010), (.50, .034, .014), (.87, .026, 0)), 0, -.008))
HAIR = ((0, .50, 24, .115, BROWN * 1.08), (0, .42, -48, .10, BROWN), (1, .38, -26, .12, GREY * .9), (1, .62, 34, .115, BROWN), (2, .36, 6, .085, DARK))


class Behind:
    """Takes the shells of legs 1 to 3 as those of legs 2 to 4."""
    rng = m.rng
    name = staticmethod(lambda b: b[:-3] + str(int(b[-3]) + 1) + b[-2:])
    def shell(self, part, rings, weights, *a, **k): m.shell('Thighs' if 'Coxa2.L' in weights else part, rings, {self.name(b): x for b, x in weights.items()}, *a, **k)
    def add(self, part, v, f, w, *a): m.add(part, v, f, [{self.name(b): x for b, x in q.items()} for q in w], *a)


many.limbs(Behind(), {f'{k}{i}.L': J[f'{k}{i + 1}.L'] for k in ('Coxa', 'Knee', 'Foot') for i in (1, 2, 3)}, TOES[1:], ROWS, (femur, tibia, foot), (1.04, .98, 1.12), n=7, hair=HAIR)

blade = lambda c, n, i: ((COAL, EDGE * .55, EDGE * .72, EDGE * .95, PALE * .85)[i], 0)
FORE = (('Arms', ((-.05, .040, 0), (.22, .078, .008), (.62, .074, .018), (.84, .062, .010), (1.0, .055, 0)), .010, .030), ('Shins', ((-.09, .040, 0), (.04, .066, 0), (.28, .066, .018), (.62, .062, .020), (.98, .050, 0)), .050, .030))
pts = [np.array(J[f'{b}1.L'][1]) for b in ('Coxa', 'Knee', 'Foot')] + [np.array([TOES[0][0], 0, TOES[0][1]])]
for j, (part, row, long, bow) in enumerate(FORE):
    a, b = pts[j], pts[j + 1]; d = (b - a) / np.linalg.norm(b - a); u = np.array([0, 1, 0]) - d * d[1]; u /= np.linalg.norm(u); line = lambda t: a + (b - a) * t + u * bow * np.sin(np.pi * min(1, max(0, t)))
    rings = tube([line(q[0]) for q in row], [q[1] for q in row], 7, False, (0, 1, 0), .88)
    for r, q in zip(rings, row): many.hem(r, d, q[2], .05, 1, j)
    many.hem(rings[-1], d, long, .10, .3, 1); m.shell(part, rings, {f'{("Coxa", "Knee")[j]}1.L': 1}, (femur, tibia)[j], rough=.0022, mirror=True, caps=(0, -.01))
a, b = pts[2:]; d = (b - a) / np.linalg.norm(b - a); u = np.array([0, 1, 0]) - d * d[1]; u /= np.linalg.norm(u)
path = [a + (b - a) * t + u * w for t, w in ((-.10, 0), (.08, .012), (.30, .030), (.58, .034), (.82, .020), (1, 0))]
m.shell('Blades', tube(path, (.034, .058, .074, .062, .036), 6, True, (0, 1, 0), .40), {'Foot1.L': 1}, blade, rough=.0015, mirror=True, hold=(5,))


def bristle(part, o, d, way, long, r, bone, rgb=COAL):
    """A stiff hair, broken off blunt."""
    p, n = m.on(part, o, d); w = np.array(way, float); w = w / np.linalg.norm(w) * .85 + n * .55; w /= np.linalg.norm(w); m.shell('Bristles', tube([p - w * r, p + w * long], (r, r * .62), 3, False, (0, .3, 1)), {bone: 1}, flat(rgb), caps=(0, -.3 * r))


for z, a, long in ((-.12, 12, .08), (-.16, -38, .05), (-.29, 30, .10), (-.33, -30, .04), (-.38, 6, .08), (-.44, 48, .05), (-.52, 22, .07), (-.55, -24, .08), (-.42, -64, .09)):
    d = np.array([np.sin(np.radians(a)), np.cos(np.radians(a)), 0]); bristle('Abdomen' if z > -.235 else 'Pelt', np.array([0, .40, z]) + d, -d, (0, .1, -1), long, .010, 'Abdomen')
for i in range(1, 5):
    for s, x in (('.L', 1), ('.R', -1)):
        for j, t, long in ((0, .56, .10), (0, .78, .05), (1, .22, .11), (1, .50, .07)):
            k = (i * 3 + j * 5 + (x < 0) * 2 + round(t * 50)) % 4
            if k in (0, 3): continue
            a, b = (np.array(J[f'{q}{i}{s}'][1]) for q in (('Coxa', 'Knee'), ('Knee', 'Foot'))[j]); d = (b - a) / np.linalg.norm(b - a); u = np.array([0, 1, 0]) - d * d[1]; u /= np.linalg.norm(u); out = u + np.cross(d, u) * (-.5, .1, .6)[k]; out /= np.linalg.norm(out)
            bristle((('Thighs' if i == 3 else 'Femora', 'Tibiae') if i > 1 else ('Arms', 'Shins'))[j], a + (b - a) * t + out * .3, -out, d, long * (1, .6, .9)[k], .008, f'{("Coxa", "Knee")[j]}{i}{s}')

J = {k: (up, tuple(np.array(at) * BIG)) for k, (up, at) in J.items()}
for leg in LEGS.values(): leg.toe = leg.toe * BIG
at = lambda *p: tuple(round(q * BIG, 4) for q in p); T0 = TOES[0]
rig = many.Rig(J, LEGS)
anchors = {'Cast.L': ('Foot1.L', at(T0[0], .02, T0[1])), 'Cast.R': ('Foot1.R', at(-T0[0], .02, T0[1])), 'Blade.L': ('Foot1.L', at(T0[0], .02, T0[1])), 'Blade.R': ('Foot1.R', at(-T0[0], .02, T0[1])), 'Mouth': ('Head', at(0, .17, .56)), 'Spinner': ('Abdomen', at(0, .354, -.715)), 'Back': ('Hips', at(0, .53, .16)), 'HeadTop': ('Head', at(0, .57, .37)), 'Belly': ('Hips', at(0, .25, .16))}
style = many.Style(1.32, walk=(1.70, 26, .60, .20, (.06, .08, -.06, .04)), run=(2.5, 14, .40, .26, (.10, .16, -.14, .08)), climb=(1.5, 38, .62, .20), rise=3., fall=.6)
claws.build(HERE, 'spider-queen', m, rig, moves.clips, style, anchors, dict(height=1.75, shoulder=1.32, radius=1.4, mass=700), held=('Fangs',))
