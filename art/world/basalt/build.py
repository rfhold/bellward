"""Basalt: a group of six-sided columns, flat tops at unequal height."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from rock import *

R = random.Random(17)
COL = {'Basalt': (52, 50, 56), 'Basalt top': (92, 89, 93), 'Basalt dark': (36, 35, 41), 'Basalt side': (63, 60, 66), 'Basalt fresh': (124, 120, 124)}
STEP, GAP = .42, .012
LEAN = Quaternion((1, .5, 0), rad(-6))
seeds = {}
for q in range(-4, 5):
    for r in range(-4, 5): seeds[q, r] = vec((q + r / 2) * STEP + R.uniform(-.045, .045), r * STEP * .866 + R.uniform(-.045, .045), 0)
HIGH = {(0, 0): 1.16, (-1, 1): 1.42, (0, 1): 1.24, (-1, 0): .98, (1, 0): .82, (1, -1): .46, (0, -1): .70, (-1, 2): 1.00, (-2, 1): .76, (1, 1): .62, (-1, -1): .34, (2, -1): .26, (-2, 2): .54}


def column(key, high, low=-.3):
    """The cell round one seed, so that neighbours share a parallel joint."""
    c = seeds[key]; s = Solid.box((2, 2, high - low), 'rock', (c.x, c.y, low))
    for k, p in seeds.items():
        d = p - c
        if k == key or d.length > STEP * 1.9: continue
        n = d.normalized(); s = s.clip(n, n.dot((p + c) / 2) - GAP, 'rock')
    s = s.painted(lambda P, m: 'Basalt top' if all(p.z > high - .001 for p in P) else R.choice(('Basalt', 'Basalt', 'Basalt side', 'Basalt dark')))
    return s


def cap(s, seed):
    """Break one or two rim corners off the flat top."""
    r = random.Random(seed)
    for i in range(r.choice((0, 1, 1))):
        n = ring(r.uniform(0, 6.3), 1, 1.1).normalized(); s = s.clip(n, s.reach(n) - r.uniform(.05, .10), 'Basalt side')
    return s


full = [cap(column(k, h), i).turned(LEAN).moved(.12, -.10, 0).clip(-UP, .10, 'Basalt dark') for i, (k, h) in enumerate(HIGH.items())]
lying = column((0, 0), .30, -.30).moved(-seeds[0, 0]).turned(Matrix.Rotation(rad(25), 4, 'Z') @ Matrix.Rotation(rad(88), 4, 'Y')).moved(.62, -.62, .12)
full.append(lying.painted(lambda P, m: m))
tree = (vec(.45, 1, .12), .02, (vec(1, -.4, 0), .0, 3, 4), (vec(.1, .2, 1), .66, 1, 2))
moves = {1: (0, .02, 0), 2: (-.03, .03, 4), 3: (-.05, -.04, 2), 4: (.05, -.05, -3)}
rubble = [column(k, h).moved(.10, -.12, 0).clip(-UP, .10, 'Basalt dark') for k, h in {(0, 0): .16, (-1, 1): .20, (0, 1): .12, (-1, 0): .10, (1, 0): .07, (-1, 2): .08}.items()]
rubble = [s.painted(lambda P, m: 'Basalt fresh' if m == 'Basalt top' and i in (0, 3) else m) for i, s in enumerate(rubble)]
for x, y, a, l, k in ((.62, -.42, 30, .40, .55), (-.52, -.46, -35, .34, .50), (.66, .30, 80, .24, .45)):
    c = column((0, 0), l / 2, -l / 2).moved(-seeds[0, 0]).turned(Matrix.Diagonal((k, k, 1)))
    rubble.append(c.turned(Matrix.Rotation(rad(a), 4, 'Z') @ Matrix.Rotation(rad(90), 4, 'Y')).moved(x, y, .06))
rock('basalt', COL, full, tree, moves, rubble, lambda P, m: m, 'Basalt fresh', .06)
