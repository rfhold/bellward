"""A stall with blades, shields and an anvil."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "town-parts"))
from town import *

t = Thing('town-stall-arms', colors)
stall(t, ('Red', 'Straw'))
goods = []
for i in range(4):
    x = -1.1+i*.32
    goods += [Solid.box((.07, .62, .025), 'Bright', (x, -.32, 1.)), Solid.box((.24, .05, .05), 'Brass', (x, .02, .995)), Solid.box((.05, .2, .045), 'Beam', (x, .14, .995))]
for x, z, m in ((-.9, .4, 'Blue'), (0, .42, 'Green'), (.9, .4, 'Cream')):
    goods += [p.moved(0, .58, 0) for p in (disc((x, -1.42, z), .36, .07, 'Bright', n=10), disc((x, -1.45, z), .28, .03, m, n=10), disc((x, -1.5, z), .1, .06, 'Brass', n=6))]
goods.append(Solid.loft([[vec(.7+a*w, -.3+b*d, z) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for w, d, z in ((.18, .13, .99), (.1, .08, 1.08), (.12, .09, 1.14), (.3, .12, 1.2), (.32, .13, 1.32))], 'Iron', cap1='Bright'))
goods = [g.moved(0, -.58, 0) for g in goods]
barrel = [Solid.loft([[vec(1.85+math.cos(k*math.tau/9)*r, -.2+math.sin(k*math.tau/9)*r, z) for k in range(9)] for r, z in ((.27, 0), (.33, .35), (.28, .74))], 'Oak', cap1='Deep')]
for i in range(4):
    x, y = 1.75+i*.07, -.28+.09*(i % 2)
    barrel += [tube([(x, y, .4), (x+(i-1.5)*.12, y-.05, 1.6+.1*i)], [.028, .026], 'End', 5), tube([(x+(i-1.5)*.12, y-.05, 1.58+.1*i), (x+(i-1.5)*.15, y-.06, 1.9+.1*i)], [.06, 0], 'Bright', 4)]
t.add('full/goods', goods); t.add('full/barrel', barrel)
t.save()
