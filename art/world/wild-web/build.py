"""Two dead saplings with a web between them and something wrapped in it."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'wild-parts'))
from wild import *

t = Thing('wild-web', colors)
wood = [tube([(-1.45, 0, -.2), (-1.5, .06, 1.2), (-1.28, 0, 2.5), (-.75, -.05, 3.35), (-.2, 0, 3.6)], [.17, .13, .1, .06, 0], 'Grey', 7),
        tube([(1.4, 0, -.2), (1.52, -.05, 1.3), (1.38, 0, 2.4), (1.62, .1, 3.3)], [.19, .14, .09, 0], 'Grey', 7),
        tube([(-1.5, .06, 1.7), (-1.95, .25, 2.3), (-2.05, .2, 2.75)], [.06, .04, 0], 'Pale', 5),
        tube([(1.45, 0, 2.1), (.95, .05, 2.75), (.7, 0, 3.2)], [.07, .045, 0], 'Pale', 5)]
hub = vec(.08, 0, 1.72)
ends = [(-1.44, 1.0), (-1.4, 1.95), (-1.05, 2.9), (.0, 3.42), (.86, 2.82), (1.38, 2.2), (1.44, 1.2), (.9, .12), (-.1, .02), (-1.0, .1)]
ends = [vec(x, 0, z) for x, z in ends]
silk = [tube([hub, e], [.011, .016], 'Silk', 3) for e in ends]
for k, f in enumerate((.2, .38, .56, .74, .9)):
    for i, e in enumerate(ends):
        if (i*7 + k*3) % 11 == 0:
            continue
        a, b = hub.lerp(e, f), hub.lerp(ends[(i+1) % len(ends)], f)
        mid = a.lerp(b, .5).lerp(hub, .07)
        silk.append(tube([a, mid, b], [.009, .009, .009], 'Web', 3))
prey = [lump(R, (.34, .3, .86), 13, 'Silk').painted(shade(R, ('Husk', 'Silk', 'Silk'))).moved(-.62, -.13, 1.32),
        lump(R, (.24, .24, .5), 11, 'Silk').painted(shade(R, ('Husk', 'Silk', 'Silk'))).moved(.74, -.1, 2.1)]
t.add('full/wood', wood)
t.add('full/silk', silk)
t.add('full/prey', prey)
t.save()
