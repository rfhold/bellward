"""A pot as large as a goblin over a fire, with a ladder to stir it."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, T0=(70, 50, 38), T1=(104, 74, 50), T2=(142, 104, 68), Pot0=(50, 48, 58), Pot1=(76, 74, 86), Pot2=(112, 108, 116), Bone=(222, 208, 176), Rope=(170, 140, 96), Red=(176, 62, 44), Root=(220, 128, 52), **{'glow stew': (150, 214, 74), 'glow stew pale': (216, 246, 142)})
t = Thing('goblin-pot', colors); pot = lit('Pot0', 'Pot0', 'Pot1', 'Pot2')
Q = lambda z, r, n=14: ring(0, 0, z, r, n)
t.add('full/pot', [Solid.loft([Q(.62, .55), Q(.75, 1.05), Q(1.15, 1.42), Q(1.7, 1.48), Q(2.1, 1.25), Q(2.2, 1.38), Q(2.34, 1.40), Q(2.36, 1.22), Q(2.12, 1.14)], 'rock', cap0='rock', cap1='glow stew').painted(lambda P, m: m if m == 'glow stew' else pot(P, m))]+[lump(R, (.5, .45, .16), 8).painted(lambda P, m: 'glow stew pale').moved(x, y, 2.08) for x, y in ((.4, .3), (-.5, -.1), (.1, -.6))])
t.add('full/food', [beam((-.2, .5, 2.0), (-.5, .9, 2.75), .13, .13, 'Bone'), lump(R, (.26, .22, .2), 7).painted(lambda P, m: 'Bone').moved(-.52, .92, 2.7), Solid.loft([ring(.65, -.15, 2.05, .17, 6), ring(.75, -.2, 2.55, .03, 6)], 'Root', cap0='Root')])
# Three poles meet over it, and a chain holds a hook.
t.add('full/poles', [tube([(math.cos(a)*2.05, math.sin(a)*2.05, -.1), (math.cos(a+math.pi)*.28, math.sin(a+math.pi)*.28, 4.75)], [.15, .11], 'rock', 7).painted(shade(R, ('T0', 'T1', 'T2'))) for a in (rad(90), rad(210), rad(330))]+[lump(R, (.6, .6, .4), 9).painted(shade(R, ('Rope', 'T2', 'Rope'))).moved(0, 0, 4.0), tube([(0, 0, 4.1), (0, 0, 3.05)], [.05, .05], 'Pot2', 5)]+[tube([(0, 0, 3.1), (s*1.38, 0, 2.3)], [.045, .045], 'Pot2', 5) for s in (-1, 1)])
t.add('full/stones', [rock(.62, .55, .55, ('Flint', 'Rock', 'Ledge'), 8).moved(math.cos(a)*1.25, math.sin(a)*1.25, -.08) for a in [k*math.tau/9 for k in range(9)]])
t.add('full/fire', [Solid.loft([ring(x, y, .05, r, 6), ring(x*1.1, y*1.1, .05+h*.4, r*1.15, 6), ring(x*1.2, y*1.2, .05+h, .02, 6)], 'glow fire', cap0='glow fire') for x, y, r, h in ((0, -.5, .30, .85), (.65, -.35, .24, .8), (-.65, -.3, .24, .75), (.55, .5, .24, .8), (-.5, .55, .24, .8), (0, -.95, .18, .7), (1.0, .1, .18, .75), (-1.0, .15, .18, .7))]+[tube([(math.cos(a)*1.1, math.sin(a)*1.1, .05), (-math.cos(a)*.2, -math.sin(a)*.2, .28)], [.12, .10], 'T0', 6) for a in (.4, 1.6, 2.9, 4.0, 5.3)])
t.add('full/ladder', [tube([(x, -2.45, -.05), (x*.85, -1.42, 2.35)], [.07, .06], 'T2', 5) for x in (-.36, .36)]+[tube([(-.36, -2.45+.43*z, z), (.36, -2.45+.43*z, z)], [.05, .05], 'T1', 5) for z in (.35, .8, 1.25, 1.7, 2.1)]+[beam((-.9, -1.3, 3.1), (.35, .2, 2.15), .09, .09, 'T2')])
t.save()
