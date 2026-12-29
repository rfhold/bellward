"""The gate of First Bell. One walks through along Y. Outside is -Y."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "bell-parts"))
from bell import *

t = Thing('bell-gate', colors)
towers, tops = [], []
for s in (-1, 1):
    x0, x1 = sorted((s*2.1, s*4.7))
    towers += course(x0-.12, x1+.12, 0, -.17, 3.3, .55, 1.2, m=('Joint', 'Dark', 'Stone'))
    towers += masonry(x0, x1, 0, .38, 4.6, 3., .47)
    tops += course(x0-.1, x1+.1, 0, 4.6, 3.3, .2, 1.3, m=('Lit', 'Stone'))
    tops += [b for y in (-1.45, 1.45) for b in merlons(x0-.1, x1+.1, y, 4.8, .36, 3, .55)]
t.add('full/towers', towers); t.add('full/tops', tops)
arch = []
for y in (-.95, .95):
    for k in range(9):
        a0, a1 = math.pi*k/9, math.pi*(k+1)/9
        ring = [vec(math.cos(a)*r, y+d, 2.5+math.sin(a)*r*.62) for d in (-.3, .3) for a, r in ((a0, 2.12), (a1, 2.12), (a1, 2.75), (a0, 2.75))]
        arch.append(Solid.mesh(ring, [(0, 1, 2, 3), (7, 6, 5, 4), (4, 5, 1, 0), (5, 6, 2, 1), (6, 7, 3, 2), (7, 4, 0, 3)], 'Lit' if k % 2 else 'Stone'))
arch += course(-2.2, 2.2, 0, 4.2, 2.4, .4, 1.1) + course(-2.3, 2.3, 0, 4.6, 2.6, .2, 1.3, m=('Lit', 'Stone')) + merlons(-2.1, 2.1, -1.15, 4.8, .34, 5) + merlons(-2.1, 2.1, 1.15, 4.8, .34, 5)
t.add('full/arch', arch)
# Drawn up: what keeps people in or out is the Wardens' word.
t.add('full/grate', [Solid.box((.09, .09, 1.25), 'Iron', (-1.6+i*.4, 0, 2.95)) for i in range(9)] + [beam((-1.8, 0, z), (1.8, 0, z), .08, .08, 'Iron') for z in (3.2, 3.8)])
t.add('full/banners', [p for x in (-3.4, 3.4) for p in banner(x, -1.62, 4.1, .9, 2.1)])
t.add('full/lamps', [p for x in (-2.35, 2.35) for y in (-1.75,) for p in lantern(x, y, 2.2, 1.1)])
t.save()
