"""Milky quartz: blunt six-sided points leaning out of a low base."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from rock import *

R = random.Random(8)
COL = {'Quartz': (190, 188, 186), 'Quartz light': (218, 215, 208), 'Quartz dark': (154, 153, 160), 'Quartz base': (128, 122, 120), 'Quartz base dark': (100, 96, 98), 'Quartz fresh': (238, 228, 210)}
paint = shade(R, ('Quartz dark', 'Quartz', 'Quartz light'), .5)


def point(x, y, a, lean, r, long, seed, start=-.25):
    """Six uneven sides; three broad and three small end faces, tip broken off."""
    k = random.Random(seed); s = Solid.box((r * 4, r * 4, long - start), 'rock', (0, 0, start))
    turn = k.uniform(0, 1)
    for i in range(6):
        n = ring(turn + i * math.tau / 6, 1, .05); s = s.clip(n, r * k.uniform(.80, 1.08), 'rock')
    for i in range(6):
        n = ring(turn + i * math.tau / 6, 1, .82 + .1 * (i % 2)).normalized()
        s = s.clip(n, n.z * long - r * (.16 if i % 2 else .36) * k.uniform(.4, 1.3), 'rock')
    n = vec(k.uniform(-.4, .4), k.uniform(-.4, .4), 1).normalized(); s = s.clip(n, s.reach(n) - r * .22, 'rock')
    return s.turned(Matrix.Rotation(rad(a), 4, 'Z') @ Matrix.Rotation(rad(lean), 4, 'Y')).moved(x, y, 0)


def stone(s): return s.painted(lambda P, m: 'Quartz base' if R.random() < .6 else 'Quartz base dark')


full = [stone(block(random.Random(2), (1.22, .98, .44), 13).moved(-.04, .04, -.14)), stone(block(random.Random(4), (.66, .56, .32), 11).moved(.46, -.36, -.12)),
        point(-.06, .10, 100, 8, .29, 1.40, 1), point(.18, .0, -8, 34, .24, 1.16, 2), point(-.22, .02, 186, 36, .25, 1.12, 3), point(.06, -.16, -72, 38, .23, 1.00, 4),
        point(.16, .28, 52, 32, .20, 1.06, 5), point(-.26, .26, 128, 38, .18, .90, 6), point(-.22, -.18, -128, 50, .18, .92, 7), point(.28, -.24, -36, 58, .16, .92, 8),
        point(-.02, .20, 60, 16, .17, 1.16, 9), point(-.54, -.28, -150, 20, .11, .46, 10)]
full = [s.clip(-UP, .10, 'Quartz base dark') for s in full]
tree = (vec(.35, 1, .1), -.02, (vec(1, -.2, 0), .02, 3, 4), (vec(1, -.25, .1), .06, 1, 2))
moves = {1: (-.03, .03, 2), 2: (.05, .03, -3), 3: (-.05, -.04, -3), 4: (.05, -.05, 4)}
rubble = [stone(block(random.Random(12), (1.05, .80, .26), 12).moved(0, .04, -.10))]
for i, (x, y, a, r, l) in enumerate(((-.42, -.28, 200, .10, .42), (.40, -.32, -20, .11, .46), (.56, .20, 70, .08, .34), (-.60, .18, 130, .09, .34), (.02, -.50, 10, .07, .30))):
    rubble.append(point(0, 0, 0, 86, r, l, 20 + i, 0).turned(Matrix.Rotation(rad(a), 3, 'Z')).moved(x, y, r * .55))
for i, (x, y, a, r, l) in enumerate(((-.16, .10, 150, .15, .20), (.18, .14, 20, .13, .19), (.06, -.14, -80, .12, .18))): rubble.append(point(x, y, a, 24, r, .40, 30 + i).clip(vec(.2, .1, 1), l, 'Quartz fresh'))
rock('quartz', COL, full, tree, moves, rubble, paint, 'Quartz fresh', .07)
