"""Berry bush: dark uneven leaf masses with clusters of dark red berries."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *
R = random.Random(43)
t = Thing('berry-bush', {'leaf bush': (62, 94, 66), 'leaf bush light': (86, 120, 74), 'leaf bush dark': (42, 68, 56), 'leaf berry': (164, 34, 46), 'leaf berry light': (204, 62, 62), 'Bush wood': (104, 74, 56), 'Bush wood dark': (78, 56, 46)})
paint = shade(R, ('leaf bush dark', 'leaf bush dark', 'leaf bush'), .5)
MASS = [((-.10, .10, .47), (.84, .78, 1.12), 8), ((.34, -.08, .32), (.62, .60, .84), 6), ((-.34, -.22, .27), (.60, .56, .74), 6)]
bodies = [lump(random.Random(60 + i), s, n).moved(c) for i, (c, s, n) in enumerate(MASS)]
t.add('full/masses', [b.painted(paint).clip(-UP, .06, 'leaf bush dark') for b in bodies])


def surface(k, a, e):
    """Point on a mass and its outward direction."""
    c, s, _ = MASS[k]; d = vec(math.cos(a) * math.cos(e), math.sin(a) * math.cos(e), math.sin(e)); body = bodies[k]; far = 9
    for P, _ in body.faces:
        n = (P[1] - P[0]).cross(P[2] - P[0]).normalized(); q = n.dot(d)
        if abs(q) > 1e-6: u = n.dot(P[0] - Vector(c)) / q; far = min(far, u) if u > 0 else far
    return Vector(c) + d * far, d


CLUSTERS = [surface(*c) for c in ((0, -1.6, .75), (0, 2.4, .85), (1, -1.0, .70), (1, .6, .65), (2, -2.0, .75))]
leaves = []
for k, n in ((0, 20), (1, 12), (2, 12)):   # leaves lie on the mass like shingles, tips lifted
    for i in range(n):
        p, d = surface(k, i * 2.39996 + k, math.asin(.97 - 1.12 * (i + .5) / n) + R.uniform(-.1, .1))
        if any((p - c).length < .15 for c, _ in CLUSTERS): continue
        down = (vec(d.x, d.y, 0) - UP * .55 * (1 - d.z)); down = (down - d * down.dot(d)).normalized(); down = Quaternion(d, R.uniform(-.7, .7)) @ down
        leaves.append(blade(p - down * .13 + d * .012, down + d * R.uniform(.22, .42), d, R.uniform(.34, .41), R.uniform(.23, .28), R.choice(('leaf bush light', 'leaf bush', 'leaf bush', 'leaf bush dark')), .45, .18))
t.add('full/leaves', leaves, .001)
berries = []
for a, (p, d) in enumerate(CLUSTERS):
    u = d.cross(UP).normalized(); v = u.cross(d)
    for j in range(3):
        q = p + d * .085 + (u * math.cos(j * 2.1 + a) + v * math.sin(j * 2.1 + a)) * .062; r = R.uniform(.056, .066)
        X = [q + u * r, q - u * r, q + v * r, q - v * r, q + d * r, q - d * r]
        berries.append(Solid.mesh(X, [((0, 2, 4), 'leaf berry light'), ((2, 1, 4), 'leaf berry light'), ((1, 3, 4), 'leaf berry'), ((3, 0, 4), 'leaf berry'), ((2, 0, 5), 'leaf berry'), ((1, 2, 5), 'leaf berry'), ((3, 1, 5), 'leaf berry'), ((0, 3, 5), 'leaf berry')]))
t.add('full/berries', berries, .001)
wood, few = [], []
for i in range(11):
    a = i * 2.39996; r = .20 + .34 * (i % 3) / 2; h = R.uniform(.62, .86) - r * .45; knee = ring(a + .3, r * .45, h * .55); tip = ring(a, r + .08, h)
    wood.append(tube([ring(a, .05, -.08), knee, tip], [.026, .018, 0], 'Bush wood' if i % 2 else 'Bush wood dark', 3))
    side = ring(a + (1 if i % 2 else -1) * .9, r + .02, h * .82); wood.append(tube([knee - UP * .01, side], [.013, 0], 'Bush wood', 3))
    if i % 2: few.append(blade(tip.lerp(knee, .15), ring(a + .6, 1, .4), UP, .15, .085, 'leaf bush' if i % 3 else 'leaf bush dark'))
    if i % 3 == 0: few.append(blade(side.lerp(knee, .2), ring(a - .8, 1, .2), UP, .14, .08, 'leaf bush dark'))
t.add('picked/twigs', wood, .001); t.add('picked/leaves', few, .001)
t.save()
