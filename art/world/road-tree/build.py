"""The wish tree: an old trunk with ribbons and small lanterns that travellers tie to it."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "road-parts"))
from road import *

t = Thing('road-tree', colors)
t.add('full/trunk', [tube([(0, 0, -.2), (.05, .02, .7), (-.08, .05, 1.7), (.05, .1, 2.6)], [.62, .42, .36, .24], 'Bark', 9)]+[tube([(math.cos(a)*.3, math.sin(a)*.3, .28), (math.cos(a)*.75, math.sin(a)*.75, .05), (math.cos(a)*1.1, math.sin(a)*1.1, -.12)], [.2, .13, .05], 'Knot', 6) for a in (.3, 1.6, 2.9, 4., 5.3)])
tips = [(-1.35, -.35, 3.1), (1.4, -.3, 3.25), (-.6, .6, 3.8), (.7, .5, 3.95), (.1, -.85, 3.3)]
t.add('full/limbs', [tube([(0, .05, 2.2), (x*.5, y*.5, z-.55), (x, y, z)], [.2, .13, .06], 'Bark', 6) for x, y, z in tips])
leaves = []
for x, y, z in tips:
    for k in range(6):
        a, q = k*math.tau/5+R.uniform(-.4, .4), .0 if k == 5 else R.uniform(.38, .6)
        d = R.uniform(.55, .8)
        leaves.append(lump(R, (d, d*.95, d*.7), 7, R.choice(('Leaf', 'Leaf2', 'Leaf3')), (.7, 1.05)).turned(Matrix.Rotation(R.uniform(-.5, .5), 4, 'X')).moved(x+math.cos(a)*q, y+math.sin(a)*q, z+R.uniform(-.12, .3)+(.35 if k == 5 else 0)))
t.add('full/leaves', leaves)
rib = []
for i, (x, y, z) in enumerate(((-1.1, -.42, 2.75), (-.75, -.3, 2.6), (.6, -.34, 2.62), (1.15, -.4, 2.85), (.05, -.72, 2.85), (.35, -.62, 2.75))):
    h = .8+.12*(i % 3)
    rib.append(sheet(lambda u, v: vec(x+(u-.5)*.1+.05*math.sin(v*5+i), y-.04*math.sin(v*6+i), z-h*v), 1, 5, lambda a, b: tone(('Red', 'Cream', 'Blue', 'Straw', 'Purple', 'Green')[i], (1.1, .95)[b % 2]), .015))
t.add('full/turf', tufts(R, [(math.cos(a)*.95, math.sin(a)*.95) for a in (.9, 2.2, 3.5, 4.7)])+moss(R, [(.3, .25, .3, .3), (-.38, -.1, .5, .24)]))
t.add('full/ribbons', rib+wound((.0, .03, 1.12), (-.02, .035, 1.32), .43, 'Red', 2, .1)+wound((-.03, .04, 1.36), (-.04, .04, 1.44), .41, 'Cream', 1, .07))
t.add('full/lamps', [q for x, y, z in ((-.95, -.45, 1.75), (.9, -.45, 1.9)) for q in [Solid.box((.02, .02, .8), 'Rope', (x, y, z+.2))]+lantern(x, y, z-.15, .7)])
t.add('full/gifts', [tube([(-.35, -1., 0), (-.35, -1., .14), (-.35, -1., .2)], [.1, .16, .14], 'Brass', 8), lump(R, (.14, .14, .13), 9, 'Apple').moved(-.35, -1., .24), Solid.box((.3, .2, .12), 'Oak', (.35, -1.02, 0))])
t.save()
