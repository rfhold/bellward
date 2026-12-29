"""The tower of North Watch: a square foot of stone with a wide timber room on top."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'north-parts'))
from north import *

t = Thing('north-tower', colors)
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
roof = []
for i in range(6):
    a, b = 2.75*(1-i/6), 2.75*(1-min(1, (i+1.2)/6))
    roof.append(Solid.loft([sq(a, H+2.2+i*.48), sq(a, H+2.32+i*.48), sq(max(b, .05), H+2.24+(i+1.2)*.48)], SHINGLE[i % 3], cap0='Beam', cap1='Clay'))
t.add('full/roof', roof+[Solid.loft([ring(0, 0, H+4.9, .09, 6), ring(0, 0, H+5.9, .03, 6)], 'Iron', cap1='Iron')]+[Solid.mesh([vec(0, 0, H+5.85), vec(.95, .1, H+5.6), vec(0, 0, H+5.3), vec(0, .05, H+5.85), vec(.95, .15, H+5.6), vec(0, .05, H+5.3)], [(0, 2, 1), (3, 4, 5), (0, 1, 4, 3), (1, 2, 5, 4), (2, 0, 3, 5)], 'Blue')])
t.add('full/door', [Solid.box((1.1, .2, 2.), 'Pit', (0, -r-.02, .05))]+[Solid.box((.25, .12, 1.9), ('Board', 'Oak')[i % 2], (-.39+.26*i, -r-.12, .08)) for i in range(4)]+[Solid.box((1.04, .07, .1), 'Iron', (0, -r-.2, z)) for z in (.5, 1.5)]+list(arch(0, -r-.05, 2., .56, .28, .5, .4, 7))+[stone(0, -r-.5, -.1, 1.6, .8, .22, 'Lime')])
t.add('full/slit', [Solid.box((.24, .1, .95), 'glow window', (-.95, -r-.02, 3.1)), stone(-.95, -r-.04, 2.95, .5, .3, .14, 'Lime'), stone(-.95, -r-.04, 4.06, .5, .3, .14, 'Lime')])
t.add('full/lamp', [beam((.95, -r, 2.4), (.95, -r-.4, 2.5), .05, .05, 'Iron')]+lantern(.95, -r-.4, 1.85, .7))
t.add('full/shield', [Solid.loft([ring(0, 0, z, q, 12) for z, q in ((0, .42), (.07, .42), (.12, .3))], 'Blue', cap1='Gold').turned(Matrix.Rotation(math.pi/2, 4, 'X')).moved(.75, -r-.04, 3.5)])
t.add('full/ivy', list(ivy(-1.35, -r-.02, 2.6, 10)))
t.save()
