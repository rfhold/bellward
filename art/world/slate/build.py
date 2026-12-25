"""Dark slate: a pack of thin leaning plates with broken tops."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from rock import *

R = random.Random(5)
COL = {'Slate': (76, 83, 98), 'Slate light': (102, 110, 124), 'Slate dark': (54, 59, 73), 'Slate fresh': (178, 184, 190)}
paint = shade(R, ('Slate dark', 'Slate', 'Slate light'), .6)


def plate(x, y, wide, thick, high, a=0., seed=0, lean=16, tops=None):
    """Upright plate in the XZ plane, leaning back (+Y)."""
    r = random.Random(seed); s = Solid.box((wide, thick, high + .3), 'rock', (0, 0, -.3))
    for n, d in tops or ((r.uniform(.25, .6), .97), (-r.uniform(.5, 1.3), .90), (r.uniform(1.4, 2.4), .88)):
        m = vec(n, r.uniform(-.25, .25), 1).normalized(); s = s.clip(m, s.reach(m) - (1.02 - d) * high, 'rock')
    for side in (-1, 1):
        m = vec(side, 0, r.uniform(.0, .22)); s = s.clip(m, wide / 2 * r.uniform(.90, 1) + m.z * high * .3, 'rock')
        m = vec(side, r.choice((-1, 1)) * 1.4, .1).normalized(); s = s.clip(m, s.reach(m) - thick * r.uniform(.2, .5), 'rock')
    m = vec(r.uniform(-.2, .2), -1, .9).normalized(); s = s.clip(m, s.reach(m) - .035, 'Slate light')
    turn = Matrix.Rotation(rad(a), 4, 'Z') @ Matrix.Rotation(rad(-lean), 4, 'X')
    return s.turned(turn).moved(x, y, 0).clip(-UP, .10, 'Slate dark')


full = [plate(.02, -.50, .86, .13, .46, 4, 1, 20), plate(-.16, -.31, 1.22, .15, .86, -2, 2, 18), plate(.14, -.12, 1.36, .13, 1.16, 2, 3, 17),
        plate(-.06, .06, 1.50, .17, 1.46, -1, 4, 16), plate(.20, .25, 1.18, .14, 1.12, 3, 6, 15), plate(-.18, .42, 1.06, .14, .80, -3, 8, 13), plate(.16, .57, .70, .12, .44, 5, 9, 10),
        plate(.70, -.40, .42, .10, .34, 38, 10, 34), plate(-.74, -.22, .40, .11, .42, -30, 12, 26)]
lean = vec(0, 1, .30)
tree = (lean, .02, (vec(1, 0, .15), .05, 3, 4), (vec(1, .1, .35), .12, 1, 2))
moves = {1: (-.03, .04, 2), 2: (.05, .03, -3), 3: (-.05, -.04, 4), 4: (.05, -.06, -4)}


def fallen(x, y, wide, long, thick, a, tilt, seed):
    s = plate(0, 0, wide, thick, long, 0, seed, 0).moved(0, 0, -long * .45)
    return s.turned(Matrix.Rotation(rad(a), 4, 'Z') @ Matrix.Rotation(rad(90 - tilt), 4, 'X')).moved(x, y, .05)


rubble = [fallen(-.30, .10, .62, .66, .09, 20, 7, 31), fallen(.34, .22, .54, .60, .08, -35, -6, 32), fallen(.12, -.36, .66, .50, .09, 75, 8, 33), fallen(-.62, -.30, .30, .34, .06, -10, 10, 34), fallen(.72, -.24, .28, .36, .06, 50, -9, 35),
          plate(-.10, .40, .62, .11, .17, 3, 36, 14), plate(.10, .02, .74, .11, .16, -2, 37, 16), plate(-.02, .56, .40, .09, .12, 4, 38, 12)]
rock('slate', COL, full, tree, moves, rubble, paint, 'Slate fresh', .08)
