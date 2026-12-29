"""The hollow stump of a giant tree that goblins live in."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "wild-parts"))
from wild import *

t = Thing('den-bole', colors)
staves, inner, root = [], [], []
n = 13
for i in range(n):
    # Staves all round but for the door in front.
    a = -math.pi/2 + .62 + (math.tau-1.24)*i/(n-1)
    r = 2.32 + R.uniform(-.08, .1)
    high = 3.7 + .8*math.sin(a*1.5+.6) + R.uniform(-.5, .6)
    if i in (0, n-1): high = 3.3
    x, y = math.cos(a), math.sin(a)
    staves.append(tube([(x*(r+.42), y*(r+.42), -.25), (x*(r+.06), y*(r+.06), .9), (x*r*.95, y*r*.95, high*.7), (x*r*.93, y*r*.93, high)],
                       [.86, .72, .66, .2], lambda j, k, i=i: 'Moss' if (i+k) % 7 == 0 and j == 0 else ('Bark', 'Bark', 'Knot')[(i+k) % 3], 7, turn=a, cap='Sap'))
    if i % 2 == 0 and i not in (0, n-1):
        q = R.uniform(1.15, 1.9)
        root.append(tube([(x*2.6, y*2.6, .62), (x*(2.7+q*.45), y*(2.7+q*.45), .26), (x*(2.7+q), y*(2.7+q)+.25, -.12)], [.4, .26, .06], 'Bark', 6))
for s in (-1, 1):
    root.append(tube([(s*1.7, -2.2, .7), (s*2.15, -2.95, .28), (s*2.7, -3.55, -.12)], [.42, .27, .07], 'Knot', 6))
arch = [tube([(-1.62, -2.1, 2.75), (-.7, -2.3, 3.2), (.5, -2.3, 3.28), (1.62, -2.1, 2.8)], [.42, .4, .38, .4], 'Bark', 7, cap='Sap'),
        tube([(-1.5, -2.02, 3.3), (-.3, -2.12, 3.78), (1.45, -2.02, 3.35)], [.36, .42, .32], 'Moss', 7, cap='Sap')]
shelf = []
for a, z, s in ((-.35, 1.5, .55), (-.2, 2.05, .4), (3.5, 1.2, .5), (3.3, 1.75, .62), (3.62, 2.3, .36)):
    x, y = math.cos(a)*2.72, math.sin(a)*2.72
    shelf.append(Solid.loft([[vec(x+math.cos(k*math.tau/8)*s*f, y+math.sin(k*math.tau/8)*s*f, z+h) for k in range(8)] for h, f in ((0, .7), (.07, 1), (.15, .66))], 'Fungus', cap1='Cap'))
rags = []
for i in range(6):
    x = -1.1+i*.44
    rags.append(Solid.box((.3, .04, R.uniform(.45, .85)), ('Rust', 'Ochre', 'Woad')[i % 3], (x, -2.72, 2.2+.1*(i % 2))))
lamp = [tube([(1.95, -2.75, 2.75), (1.95, -3.2, 2.85)], [.05, .04], 'Iron', 5), Solid.box((.26, .26, .36), 'Flame', (1.95, -3.16, 2.36)), Solid.box((.34, .34, .07), 'Iron', (1.95, -3.16, 2.74)), Solid.box((.34, .34, .06), 'Iron', (1.95, -3.16, 2.28))]
floor = [Solid.loft([[vec(math.cos(k*math.tau/12)*2.2, math.sin(k*math.tau/12)*2.2, z) for k in range(12)] for z in (-.03, .03)], 'Deep')]
floor.append(Solid.box((3., .1, 2.4), 'Deep', (0, 1.6, 0)))
# Rotten wood closes the hollow above.
floor.append(Solid.loft([[vec(math.cos(k*math.tau/12)*2.1, math.sin(k*math.tau/12)*2.1, z) for k in range(12)] for z in (2.72, 2.86)], 'Knot', cap1='Soil'))
t.add('full/staves', staves); t.add('full/root', root); t.add('full/arch', arch); t.add('full/shelf', shelf)
t.add('full/rags', rags); t.add('full/lamp', lamp); t.add('full/floor', floor)
t.save()
