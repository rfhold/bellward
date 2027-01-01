"""A stall with bread, cheese, fruit and fish."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "town-parts"))
from town import *

t = Thing('town-stall-food', colors)
stall(t, ('Green', 'Cream'))
goods = crate(-1., -.25, .99) + crate(-.42, -.25, .99) + crate(.2, -.28, .99, .56)
goods += heap(-1., -.25, 1.05, .34, .24, .15, 'Apple') + heap(-.42, -.25, 1.05, .32, .22, .13, 'Leek') + heap(.2, -.28, 1.05, .34, .2, .2, 'Bread', 8)
goods.append(disc((.8, -.3, .99), .22, .16, 'Cheese', 'Z', 9)); goods.append(disc((.84, -.24, 1.15), .16, .12, 'Straw', 'Z', 8))
goods = [g.moved(0, -.58, 0) for g in goods]
for i in range(5):
    x = -1.05+i*.5
    goods.append(tube([(x, -.38, 2.0), (x+.02, -.4, 1.84), (x, -.4, 1.58), (x, -.4, 1.43)], [.02, .07, .05, 0], 'Fish' if i % 2 else 'Leek', 6))
goods += [lump(R, (.6, .5, .62), 11, 'Straw').moved(1.75, -.75, .28), lump(R, (.55, .5, .5), 11, 'Rope').moved(1.8, -.1, .22)]
goods += [lump(R, (.13, .13, .13), 8, 'Apple').moved(1.75+math.cos(a)*.13, -.75+math.sin(a)*.12, .6) for a in (0, 1.6, 3.1, 4.7)]
t.add('full/goods', goods)
t.save()
