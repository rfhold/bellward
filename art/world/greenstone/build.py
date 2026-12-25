"""Greenstone: smooth rounded humps with wide facets."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from rock import *

R = random.Random(3)
COL = {'Greenstone': (92, 114, 94), 'Greenstone light': (118, 140, 114), 'Greenstone dark': (66, 86, 74), 'Greenstone fresh': (158, 178, 142)}
paint = shade(R, ('Greenstone dark', 'Greenstone', 'Greenstone light'), .55)


def hump(x, y, z, a, b, c, turn, seed, n=26):
    """Ellipsoid worn into wide facets of unequal size."""
    r = random.Random(seed); s = Solid.box((a * 2.1, b * 2.1, c * 2.1), 'rock', (0, 0, -c * 1.05))
    for i in range(n):
        h = 1 - 2 * (i + .5) / n; t = i * 2.39996 + r.uniform(-.35, .35); h = max(-1, min(1, h + r.uniform(-.07, .07))); q = math.sqrt(1 - h * h)
        m = vec(math.cos(t) * q / a, math.sin(t) * q / b, h / c); s = s.clip(m, r.uniform(.93, 1.03), 'rock')
    for i in range(5):   # wear the sharpest corners
        p = max(s.points(), key=lambda p: (p.x / a) ** 2 + (p.y / b) ** 2 + (p.z / c) ** 2)
        m = vec(p.x / a / a, p.y / b / b, p.z / c / c); s = s.clip(m, m.dot(p) * .90, 'rock')
    return s.turned(Matrix.Rotation(rad(turn), 3, 'Z')).moved(x, y, z)


full = [hump(-.16, .20, .26, .86, .52, .88, 24, 1), hump(.50, -.10, .14, .54, .42, .62, -28, 2, 22), hump(-.26, -.46, .06, .58, .36, .44, 8, 5, 20)]
full = [s.clip(-UP, .10, 'Greenstone dark') for s in full]
tree = (vec(1, -.25, .12), .24, (vec(.12, 1, .2), -.14, 3, (vec(-.12, .16, 1), .62, 1, 4)), 2)
moves = {1: (-.02, .04, 0), 2: (.07, -.02, -4), 3: (-.03, -.06, 3), 4: (-.05, .03, 6)}
rubble = [hump(-.26, .14, .01, .44, .36, .19, 20, 11, 16), hump(.34, -.02, .0, .34, .28, .16, -30, 12, 14), hump(-.12, -.40, .0, .28, .22, .14, 10, 13, 14), hump(.62, .30, .02, .16, .13, .11, 0, 14, 10), hump(-.70, -.22, .02, .18, .14, .12, 50, 15, 10), hump(.42, -.46, .01, .15, .12, .10, 80, 16, 10)]
rubble[0] = rubble[0].clip(vec(.5, -.3, 1), .10, 'Greenstone fresh'); rubble[1] = rubble[1].clip(vec(-.4, .3, 1), .02, 'Greenstone fresh')
rock('greenstone', COL, full, tree, moves, rubble, paint, 'Greenstone fresh', .08)
