"""A stall with open sacks of spice in bright heaps."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sand-parts"))
from sand import *

t = Thing('sand-stall-spice', colors)
stall(t, ('Ochre', 'Cream', 'Red', 'Cream'))
goods = []
for i, m in enumerate(('Red', 'Ochre', 'Leek', 'Bread', 'Straw')):
    x = -1.14+i*.57
    goods.append(Solid.loft([[vec(x+math.cos(k*math.tau/9)*r, -.86+math.sin(k*math.tau/9)*r, z) for k in range(9)] for r, z in ((.18, .99), (.24, 1.12), (.24, 1.22))], 'Rope', cap1='Rope'))
    goods.append(Solid.loft([[vec(x+math.cos(k*math.tau/9)*.21, -.86+math.sin(k*math.tau/9)*.21, 1.21) for k in range(9)], [vec(x, -.86, 1.42)]], m, cap0=m))
t.add('full/goods', goods)
t.add('full/sacks', [s for x, y, m in ((-1.95, -.7, 'Ochre'), (-1.9, .1, 'Red'), (1.95, -.4, 'Leek')) for s in (Solid.loft([[vec(x+math.cos(k*math.tau/9)*r, y+math.sin(k*math.tau/9)*r, z) for k in range(9)] for r, z in ((.26, 0), (.36, .2), (.33, .55))], 'Rope', cap1='Rope'), Solid.loft([[vec(x+math.cos(k*math.tau/9)*.29, y+math.sin(k*math.tau/9)*.29, .54) for k in range(9)], [vec(x, y, .8)]], m, cap0=m))])
t.save()
