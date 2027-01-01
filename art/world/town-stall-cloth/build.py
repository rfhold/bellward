"""A stall with cloth, potions and charms."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "town-parts"))
from town import *

t = Thing('town-stall-cloth', colors)
stall(t, ('Purple', 'Cream', 'Blue'))
goods = []
for i in range(7):
    x, z = -1.05+(i % 4)*.27+(.13 if i > 3 else 0), 1.09+(.18 if i > 3 else 0)
    goods.append(tube([(x, -.62, z), (x, .06, z)], [.115, .115], ('Red', 'Blue', 'Straw', 'Green', 'Purple', 'Cream', 'Pale')[i], 8, cap='Cream'))
for i in range(6):
    x, y = .32+(i % 3)*.3, -.5+(i//3)*.3
    m = ('Apple', 'glow rune', 'Leek', 'Purple', 'Straw', 'Blue')[i]
    goods += [Solid.loft([[vec(x+math.cos(k*math.tau/7)*r, y+math.sin(k*math.tau/7)*r, z) for k in range(7)] for r, z in ((.06, .99), (.1, 1.06), (.09, 1.15), (.035, 1.21), (.035, 1.27))], m, cap1='End')]
goods = [g.moved(0, -.58, 0) for g in goods]
for i in range(5):
    x = -1.15+i*.56
    m = ('Blue', 'Red', 'Straw', 'Purple', 'Green')[i]
    goods += drape(R, x, -.4, 2.06, .46, .74-.1*(i % 2), m, 'Cream', 1, .04, .04, None)
t.add('full/goods', goods)
t.save()
