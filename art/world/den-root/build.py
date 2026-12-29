"""A hollow under the roots of a great fallen tree."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "wild-parts"))
from wild import *

t = Thing('den-root', colors)
earth = []
for x, y, z, a, b, c in ((-2.75, .2, .75, 2.3, 4., 2.9), (2.75, .2, .7, 2.3, 4., 2.7), (0, 2.75, 1.1, 5., 2., 3.6), (-3.9, .9, .3, 1.8, 2.6, 1.6), (3.95, .8, .3, 1.8, 2.7, 1.5)):
    earth.append(lump(R, (a, b, c), 15, 'Soil').painted(lambda P, m: R.choice(('Soil', 'Clod', 'Moss', 'Moss'))).moved(x, y, z))
roof = [lump(R, (5.6, 3.8, 1.7), 17, 'Soil').painted(lambda P, m: 'Moss' if sum(p.z for p in P)/len(P) > .25 else R.choice(('Soil', 'Clod'))).moved(0, .6, 3.45)]
# The trunk lies away to the back right, its root plate stands over the door.
trunk = [tube([(.1, .4, 4.55), (1.5, 2.3, 3.9), (3.2, 4.3, 2.4), (4.5, 5.9, 1.)], [1.15, .92, .76, .62], lambda i, k: 'Moss' if k in (2, 3) else ('Bark', 'Knot')[k % 2], 9, cap='Sap'),
         lump(R, (2.9, 1.9, 2.9), 16, 'Soil').painted(lambda P, m: R.choice(('Soil', 'Soil', 'Clod', 'Knot'))).moved(0, .1, 4.5)]
root = []
for i in range(13):
    a = i*math.tau/13+.12
    r = R.uniform(1.7, 2.7)
    x, z = math.cos(a), math.sin(a)
    low = max(4.35+z*r, 2.62) if abs(x*r) < 1.75 else 4.35+z*r
    root.append(tube([(x*.4, -.6, 4.4+z*.4), (x*r*.6, -1.15-R.uniform(0, .3), 4.4+z*r*.62), (x*r*1.05, -1.35-R.uniform(-.2, .5), low)], [.42, .22, .03], ('Knot', 'Bark')[i % 2], 6))
for s in (-1, 1):
    # Two old roots frame the door down to the ground.
    root.append(tube([(s*.9, -.9, 4.3), (s*2., -1.75, 3.1), (s*1.92, -2.05, 1.4), (s*2.4, -2.5, -.2)], [.42, .34, .27, .15], 'Bark', 7))
    root.append(tube([(s*1.5, -1.2, 3.5), (s*2.8, -1.9, 2.1), (s*3.4, -2.3, -.15)], [.27, .2, .08], 'Knot', 6))
hair = [tube([(x, -1.62, 3.05), (x+.05, -1.72, 3.05-h)], [.05, 0], 'Knot', 4) for x, h in ((-1.05, .5), (-.55, .8), (-.1, .42), (.4, .7), (.95, .55))]
floor = [Solid.box((3.5, 3.4, .05), 'Deep', (0, .1, -.02)), Solid.box((3.6, .1, 3.), 'Deep', (0, 1.72, 0))]
t.add('full/earth', earth); t.add('full/roof', roof); t.add('full/trunk', trunk); t.add('full/root', root); t.add('full/hair', hair); t.add('full/floor', floor)
t.save()
