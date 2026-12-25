"""Flax: thin stalks, narrow leaves, small blue flowers."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *
R = random.Random(23)
t = Thing('flax', {'leaf flax': (116, 142, 98), 'leaf flax dark': (84, 112, 84), 'leaf flower': (104, 136, 206), 'leaf flower light': (146, 172, 226), 'leaf seed': (174, 148, 88), 'Flax stub': (146, 144, 92), 'Flax cut': (212, 200, 146)})
stalks, leaves, flowers, stubs = [], [], [], []


def flower(at, n, r, m):
    """Open cup of five petals with a notch between them."""
    n = n.normalized(); u = n.orthogonal().normalized(); v = n.cross(u); a = R.uniform(0, 6)
    rim = [at + (u * math.cos(a + k * math.tau / 5) + v * math.sin(a + k * math.tau / 5)) * r + n * r * .45 for k in range(5)]
    return Solid([f for k in range(5) for f in (([rim[k], rim[(k + 1) % 5], at + n * r * .12], m), ([rim[(k + 1) % 5], rim[k], at - n * r * .25], m))])


for i in range(19):
    q = .40 * math.sqrt((i + .5) / 19); a = i * 2.39996 + R.uniform(-.3, .3); base = ring(a, q); base.x *= 1.15
    lean = base * .42 + vec(R.uniform(-.05, .05), R.uniform(-.05, .05), 0); top = base + lean + UP * (R.uniform(.52, .68) - .25 * q)
    stalks.append(tube([base - UP * .06, top], [.011, 0], 'leaf flax' if i % 3 else 'leaf flax dark', 3, a))
    if i % 7 != 6: flowers.append(flower(top, UP * 1.2 + lean + vec(0, -.25, 0), R.uniform(.044, .056), 'leaf flower' if i % 3 else 'leaf flower light'))
    else: flowers.append(tube([top - UP * .02, top + UP * .015, top + UP * .04], [0, .018, 0], 'leaf seed', 4))
    for h in ((.30, .55) if i % 3 else (.42,)):
        b = a + R.uniform(-2, 2); leaves.append(blade(base.lerp(top, h + R.uniform(-.08, .08)), ring(b, 1, 1.1), UP - ring(b), .19, .034, 'leaf flax dark' if i % 2 else 'leaf flax'))
    h = R.uniform(.05, .11); stubs.append(tube([base - UP * .06, base + lean * .1 + UP * h], [.012, .011], 'Flax stub', 3, a, 'Flax cut'))
t.add('full/stalks', stalks, .001); t.add('full/leaves', leaves, .001); t.add('full/flowers', flowers, .001)
t.add('picked/stubs', stubs, .001)
t.add('picked/fallen', [blade((x, y, .02), ring(a), UP, .22, .035, 'leaf flax dark') for x, y, a in ((.1, .1, 1), (-.2, -.1, 3), (.22, -.2, 5), (-.05, .28, .2))], .001)
t.save()
