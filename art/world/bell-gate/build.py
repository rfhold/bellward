"""The gate of First Bell. One walks through along Y. Outside is -Y."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "bell-parts"))
from bell import *

t = Thing('bell-gate', colors)
towers, tops = [], []
for s in (-1, 1):
    x0, x1 = sorted((s*2.1, s*4.7))
    towers += course(x0-.12, x1+.12, 0, -.17, 3.3, .55, 1.2, m=('Joint', 'Dark', 'Stone'))
    towers += tower(R, ((x0+x1)/2, 0), ((x1-x0)/2, 1.5), .38, 9, .469, .95, ('Stone', 'Lit', 'Stone', 'Joint'))
    tops += [b for k in range(3) for b in course(x0-.1, x1+.1, (k-1)*1.1, 4.6, 1.04, .2, .95, shift=.6 if k % 2 else 0., m=('Lit', 'Stone', 'Lit'))]
    tops += [b for y in (-1.45, 1.45) for b in merlons(x0-.1, x1+.1, y, 4.8, .36, 3, .55)]
t.add('full/towers', towers); t.add('full/tops', tops)
arch = []
for y in (-.95, .95):
    for k in range(9):
        a0, a1 = math.pi*k/9, math.pi*(k+1)/9
        pass
    arch += voussoirs(R, 2.12, 2.75, y, .6, 2.5, 9, ('Stone', 'Lit'), .62, .1)
arch += course(-2.2, 2.2, 0, 4.2, 2.4, .4, 1.1) + [b for k in range(2) for b in course(-1.98, 1.98, (k-.5)*1.3, 4.6, 1.24, .19, .95, shift=.6 if k % 2 else 0., m=('Lit', 'Stone', 'Lit'))] + merlons(-1.95, 1.95, 1.15, 4.79, .34, 5) + [b for s in (-1, 1) for b in merlons(*sorted((s*.72, s*1.95)), -1.15, 4.79, .34, 2)]
# The bell of the town over the way in, under a little roof of blue shingles.
shrine = [Solid.box((.26, .4, .95), 'Lit', (s*.56, -1.2, 4.3)) for s in (-1, 1)]+[Solid.box((1.5, .56, .14), 'Stone', (0, -1.2, 4.2))]
for s in (-1, 1):
    a, b = vec(s*.84, -1.58, 5.18), vec(s*.84, -.82, 5.18); c, d = vec(0, -1.58, 5.56), vec(0, -.82, 5.56)
    shrine += planks(R, (a, b, c, d), 'Beam', .8, .05, (s*.4, 0, .9))+shingles(R, tuple(p+vec(s*.03, 0, .05) for p in (a, b, c, d)), 'Blue', 3, .26, .05)
shrine += [beam((0, -1.62, 5.63), (0, -.78, 5.63), .1, .1, 'Gilt')]
t.add('full/shrine', shrine); t.add('full/bell', [s.moved(0, -1.2, 0) for s in bellmark(0, 0, 4.48, 1.15)]+[beam((-.5, -1.2, 5.1), (.5, -1.2, 5.1), .09, .1, 'Beam')])
t.add('full/arch', arch)
# Drawn up: what keeps people in or out is the Wardens' word.
t.add('full/grate', [Solid.box((.09, .09, 1.25), 'Iron', (-1.6+i*.4, 0, 2.95)) for i in range(9)] + [beam((-1.8, 0, z), (1.8, 0, z), .08, .08, 'Iron') for z in (3.2, 3.8)])
t.add('full/banners', [p for x in (-3.4, 3.4) for p in banner(x, -1.62, 4.1, .9, 2.1)])
t.add('full/moss', moss(R, [(s*R.uniform(2.3, 4.6), -1.62, .4, .3) for s in (-1, 1) for _ in range(3)])); t.add('full/turf', tufts(R, [(s*R.uniform(2.2, 4.8), q*1.75) for s in (-1, 1) for q in (-1, 1) for _ in range(3)]))
t.add('full/arms', [beam((x, -1.45, 2.88), (x, -1.82, 2.88), .06, .07, 'Iron') for x in (-2.35, 2.35)])
t.add('full/lamps', [p for x in (-2.35, 2.35) for y in (-1.75,) for p in lantern(x, y, 2.2, 1.1)])
t.save()
