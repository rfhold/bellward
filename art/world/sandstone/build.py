"""Red-brown sandstone: thick tilted beds, the soft middle one worn back under an overhang."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from rock import *

R = random.Random(11)
COL = {'Sandstone': (146, 88, 64), 'Sandstone light': (172, 112, 80), 'Sandstone dark': (106, 60, 47), 'Sandstone band': (178, 124, 92),
       'Sandstone soft': (88, 54, 46), 'Sandstone fresh': (214, 150, 108)}
TILT = Quaternion((.45, 1, 0), rad(17))


def bed(x, y, wide, deep, low, high, bands, seed, sides=7, top='Sandstone light', side='Sandstone'):
    """One bed: angular outline, worn edges, bands along the bedding."""
    r = random.Random(seed); s = Solid.box((wide, deep, high - low), side, (0, 0, low)); mid = (low + high) / 2
    for i in range(sides):
        a = (i + r.uniform(-.28, .28)) * math.tau / sides; n = ring(a, 1, r.uniform(-.16, .16))
        e = math.hypot(math.cos(a) * wide / 2, math.sin(a) * deep / 2)
        s = s.clip(n, e * r.uniform(.90, 1.06) + n.z * mid, side)
        if r.random() < .6: m = (n + UP * 1.2).normalized(); s = s.clip(m, s.reach(m) - r.uniform(.03, .10), side)
    s = s.painted(lambda P, m: top if all(p.z > high - .004 for p in P) else m)
    for z, name in bands: s = s.score(UP, z, lambda m, name=name: m if m == top else name)
    return s.moved(x, y, 0).turned(TILT)


full = [bed(.06, -.02, 1.66, 1.36, -.50, .34, [(-.06, 'Sandstone dark'), (.06, 'Sandstone'), (.24, 'Sandstone band')], 3, 8, 'Sandstone band'),
        bed(.02, .10, 1.28, 1.00, .30, .56, [], 4, 7, 'Sandstone soft', 'Sandstone soft'),
        bed(-.34, .06, .98, 1.12, .53, .98, [(.66, 'Sandstone dark'), (.75, 'Sandstone band'), (.88, 'Sandstone')], 6, 6),
        bed(.42, .16, .60, .92, .53, .84, [(.66, 'Sandstone dark'), (.75, 'Sandstone band')], 8, 5)]
full = [s.clip(-UP, .10, 'Sandstone dark') for s in full]
full.append(bed(0, 0, .60, .42, -.1, .22, [(.08, 'Sandstone band')], 9, 5).turned(Matrix.Rotation(1.1, 3, 'Z')).moved(.60, -.66, -.02).clip(-UP, .08, 'Sandstone dark'))
bedding = TILT @ UP
tree = (bedding, .545, (vec(1, .35, .1), .10, 1, 2), (vec(1, 0, -.29), -.165, 3, 4))
moves = {1: (-.02, .02, 0), 2: (.06, 0, -3), 3: (-.02, .03, 3), 4: (.07, -.03, -5)}
rubble = []
for x, y, w, d, h, a, s in ((-.34, .16, .86, .66, .15, 10, 21), (.42, .22, .62, .50, .12, 60, 22), (.10, -.42, .66, .46, .13, -20, 23), (-.62, -.34, .42, .34, .13, 40, 24), (.70, -.30, .38, .32, .13, 0, 25)):
    b = bed(0, 0, w, d, -.10, h, [(h * .45, 'Sandstone band')], s).turned(TILT.inverted()).turned(Quaternion((R.uniform(-1, 1), 1, 0), rad(5)))
    rubble.append(b.turned(Matrix.Rotation(rad(a), 3, 'Z')).moved(x, y, 0))
rock('sandstone', COL, full, tree, moves, rubble, lambda P, m: 'Sandstone' if m == 'rock' else m, 'Sandstone fresh', .08)
