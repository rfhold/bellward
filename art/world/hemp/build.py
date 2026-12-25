"""Hemp: a stand of tall stalks with finger leaves."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *
R = random.Random(14)
t = Thing('hemp', {'leaf hemp': (92, 126, 66), 'leaf hemp light': (124, 154, 82), 'leaf hemp dark': (64, 96, 58), 'leaf stalk': (128, 134, 78), 'Hemp stub': (134, 130, 78), 'Hemp cut': (214, 204, 150)})
SPOTS = [(.02, .10), (.31, .10), (-.27, .18), (.17, -.23), (-.20, -.20), (.10, .38)]
stalks, leaves, stubs = [], [], []


def hand(at, a, lift, size, m, n=5):
    """Fingers spread from the end of a leaf stem."""
    out = (ring(a) + UP * lift).normalized(); up = (UP - ring(a) * lift).normalized()
    for k in range(n):
        f = (k - (n - 1) / 2) * rad(148) / (n - 1); long = size * (1 - .34 * abs(f) / 1.3)
        leaves.append(blade(at + out * .02, out * math.cos(f) + up.cross(out) * math.sin(f) - UP * .10 * abs(f), up, long, size * .25, m))


for i, (x, y) in enumerate(SPOTS):
    high = R.uniform(1.36, 1.58) - .55 * math.hypot(x, y); lean = vec(x, y, 0) * .34 + vec(R.uniform(-.05, .05), R.uniform(-.05, .05), 0)
    base = vec(x, y, 0); top = base + lean + UP * high
    stalks.append(tube([base - UP * .08, top], [.021, .011], 'leaf stalk', 3, R.random()))
    a = i * 2.4 + R.uniform(-.4, .4)
    for k in range(3):   # young leaves still upright round the tip
        d = ring(a + k * math.tau / 3, 1, 1.5); leaves.append(blade(top - UP * .03, d, UP - ring(a + k * math.tau / 3), R.uniform(.20, .28), .075, 'leaf hemp light'))
    hand(base.lerp(top, R.uniform(.80, .88)), a + .5, .28, R.uniform(.34, .40), 'leaf hemp light' if i % 2 else 'leaf hemp')
    hand(base.lerp(top, R.uniform(.50, .66)), a + 3.4, .10, R.uniform(.40, .46), 'leaf hemp dark' if i % 3 else 'leaf hemp')
    h = R.uniform(.12, .24); s = tube([base - UP * .08, base + lean * .15 + UP * (h + .05)], [.026, .024], 'Hemp stub', 5)
    stubs.append(s.clip(vec(R.uniform(-.7, .7), R.uniform(-.7, .7), 1), h, 'Hemp cut') or s)
t.add('full/stalks', stalks, .001); t.add('full/leaves', leaves, .001)
t.add('picked/stubs', stubs, .001)
leaves = []
for x, y, a in ((.26, -.06, .4), (-.24, .02, 2.6)): hand(vec(x, y, .035), a, .02, .22, 'leaf hemp dark', 4)
t.add('picked/fallen', leaves, .001)
t.save()
