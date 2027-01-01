"""The tower of North Watch: a square foot of stone with a wide timber room on top."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'north-parts'))
from north import *

t = Thing('north-tower', colors)
K = H
H, r = 5.2, 1.8
quarter = lambda k: Matrix.Rotation(k*math.pi/2, 4, 'Z')
wall = [Solid.box((2*r-.4, 2*r-.4, H), 'Shade', (0, 0, -.1))]
for k in range(4): wall += [p.turned(quarter(k)) for p in rows(-r, r-.3 if k % 2 else r, -.12, H, -r+.2, .42)]
t.add('full/wall', wall)
t.add('full/corbel', [beam((x, -r+.2, H-.75), (x, -r-.42, H-.06), .16, .18, 'Beam').turned(quarter(k)) for k in range(4) for x in (-1.4, 0, 1.4)])
w = r+.4
t.add('full/floor', [Solid.box((2*w+.16, 2*w+.16, .22), 'Beam', (0, 0, H))])
t.add('full/room', [p.turned(quarter(k)) for k in range(4) for p in planks(-w, w, H+.2, H+2.3, -w+.05)+[Solid.box((.2, .2, 2.2), 'Beam', (-w+.05, -w+.05, H+.2)), beam((-w, -w-.01, H+.3), (0, -w-.01, H+2.1), .12, .08, 'Beam')]])
t.add('full/windows', [p.turned(quarter(k)) for k in range(4) for p in window(.75, -w-.02, H+.95, .7, .72)])
sq = lambda q, z: [vec(x*q, y*q, z) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
lo, mid, hi = sq(2.75, H+2.24), sq(1.36, H+3.6), sq(.07, H+5.1)
roof = [Solid.loft([[p*1. for p in sq(2.7, H+2.16)], sq(2.7, H+2.24), sq(1.32, H+3.56), sq(.04, H+5.04)], 'Beam', cap0='Beam', cap1='Beam')]
roof += K.hip(R, lo, mid, SHINGLE, 3, .58, .07, 'Clay')+K.hip(R, mid, hi, SHINGLE, 3, .5, .07, 'Clay')
t.add('full/roof', roof+[Solid.loft([ring(0, 0, H+4.9, .09, 6), ring(0, 0, H+5.9, .03, 6)], 'Iron', cap1='Iron')]+[K.sheet(lambda u, v: vec(.03+1.05*u, .09*math.sin(u*5.5)*u, H+5.86-.1*u-(.5-.4*u)*v), 6, 1, lambda i, j: tone('Blue', (1., 1.15, .95, .9, 1.1, 1.)[i]), .025)])
t.add('full/door', [Solid.box((1.1, .2, 2.), 'Pit', (0, -r-.02, .05))]+[Solid.box((.25, .12, 1.9), ('Board', 'Oak')[i % 2], (-.39+.26*i, -r-.12, .08)) for i in range(4)]+[Solid.box((1.04, .07, .1), 'Iron', (0, -r-.2, z)) for z in (.5, 1.5)]+list(arch(0, -r-.05, 2., .56, .28, .5, .4, 7))+[stone(0, -r-.5, -.1, 1.6, .8, .22, 'Lime')])
t.add('full/slit', [Solid.box((.24, .1, .95), 'glow window', (-.95, -r-.02, 3.1)), stone(-.95, -r-.04, 2.95, .5, .3, .14, 'Lime'), stone(-.95, -r-.04, 4.06, .5, .3, .14, 'Lime')])
t.add('full/lamp', [beam((.95, -r, 2.4), (.95, -r-.4, 2.5), .05, .05, 'Iron')]+lantern(.95, -r-.4, 1.85, .7))
t.add('full/shield', [Solid.loft([ring(0, 0, z, q, 12) for z, q in ((0, .42), (.07, .42), (.12, .3))], 'Blue', cap1='Gold').turned(Matrix.Rotation(math.pi/2, 4, 'X')).moved(.75, -r-.04, 3.5)])
t.add('full/ivy', list(ivy(-1.35, -r-.02, 2.6, 10)))
t.add('full/turf', K.tufts(R, [(-1.6, -2.), (1.7, -2.), (-2., .4), (2., -.7), (2., 1.2), (-.6, 2.)])); 
t.save()
