"""An open shelter with two bunks, a table and a rack of shields."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'north-parts'))
from north import *

t = Thing('north-shelter', colors)
t.add('full/foot', [stone(x, y, -.1, .5, .5, .3, 'Lime') for x in (-2.5, 0, 2.5) for y in (-1.3, 1.3)])
t.add('full/posts', [beam((x, y, .1), (x, y, .1+h), .2, .2, 'Beam', up=(0, 1, 0)) for x in (-2.5, 0, 2.5) for y, h in ((-1.3, 2.35), (1.3, 2.95))])
t.add('full/beams', [beam((-2.75, -1.3, 2.5), (2.75, -1.3, 2.5), .2, .2, 'Beam'), beam((-2.75, 1.3, 3.1), (2.75, 1.3, 3.1), .2, .2, 'Beam')])
t.add('full/back', planks(-2.5, 2.5, .05, 2.95, 1.4))
t.add('full/roof', slope(-2.95, 2.95, -1.2, 2.72, 1.75, 3.42, 5))
def bunk(x, m):
    return [Solid.box((1., 2., .34), 'Oak', (x, .25, .02)), Solid.box((.9, 1.9, .1), 'Straw', (x, .25, .34)), H.sheet(lambda u, v: vec(x-.5+1.*u, -.7+1.28*v, .53+.03*math.sin(u*7+v*3)-(.1 if u in (0, 1) else 0)), 6, 4, lambda i, j: tone(m, 1.+.1*math.sin(i*2.1+j)), .06, (0, 0, 1)), Solid.box((.94, .22, .18), 'Wool', (x, .55, .42)), lump(R, (.62, .38, .22), 11, 'Wool').moved(x, .95, .56)]
t.add('full/bunks', bunk(-1.85, 'Blue')+bunk(-.55, 'Rust'))
t.add('full/table', [Solid.box((1.25, .8, .09), 'Plank', (1.5, .2, .78))]+[Solid.box((.1, .1, .78), 'Beam', (1.5+a*.5, .2+b*.3, 0)) for a in (-1, 1) for b in (-1, 1)]+candle(1.75, .3, .87, .2)+[Solid.box((.3, .2, .12), 'Straw', (1.3, .1, .87)), Solid.loft([ring(1.05, .35, z, q, 8) for z, q in ((.87, .08), (1.05, .09))], 'Iron', cap1='Pit')])
t.add('full/shields', [Solid.loft([ring(0, 0, z, q, 12) for z, q in ((0, .36), (.06, .36), (.1, .24))], m, cap1='Gold').turned(Matrix.Rotation(math.pi/2, 4, 'X')).moved(x, 1.33, 2.05) for x, m in ((.75, 'Blue'), (1.6, 'Rust'), (2.2, 'Blue'))])
t.add('full/lamp', [beam((0, -1.3, 2.4), (0, -1.62, 2.4), .05, .05, 'Iron')]+lantern(0, -1.6, 1.8, .7))
t.add('full/turf', H.tufts(R, [(-2.8, -1.2), (2.8, -1.), (2.75, 1.4), (-.3, -1.5), (-2.75, .6)])); 
t.save()
