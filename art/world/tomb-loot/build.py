"""What robbers left behind: a golden mask on a rope between three poles."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, Pole=(112, 80, 54), Rope=(176, 148, 104), G0=(140, 92, 36), G1=(190, 136, 52), G2=(226, 182, 88), L1=(38, 82, 134), Dark=(40, 32, 34), S0=(132, 98, 62), S1=(172, 132, 86), S2=(206, 168, 116))
t = Thing('tomb-loot', colors); gold = lit('G0', 'G1', 'G2')
t.add('full/poles', [tube([(math.cos(a)*1.45, math.sin(a)*1.45, -.05), (-math.cos(a)*.18, -math.sin(a)*.18, 3.9)], [.11, .08], 'Pole', 6) for a in (rad(90), rad(210), rad(330))]+[lump(R, (.32, .32, .26), 7).painted(lambda P, m: 'Rope').moved(0, 0, 3.25), tube([(0, 0, 3.4), (0, 0, 2.05)], [.035, .035], 'Rope', 5)])
def up(P): return (P[0]*1.6, P[1]*1.6, .55+(P[2]-.95)*1.5)
t.add('full/mask', [Solid.loft([ring(0, 0, z, r, 10) for z, r in ((.55, .24), (.78, .52), (1.28, .68), (1.80, .60), (2.12, .26))], 'rock', cap0='rock', cap1='rock').painted(gold), beam(up((0, -.42, 1.62)), up((0, -.50, 1.36)), .16, .16, 'G2')]
      +[Solid.box((.26, .12, .12), 'Dark', (s*.27, -.64, 1.50)) for s in (-1, 1)]
      +[beam((s*.62, .05, 2.05), (s*.98, .0, .45), .40, .34, 'L1') for s in (-1, 1)]
      +[beam((s*(.68+.085*k), .04, 1.80-.38*k), (s*(.71+.085*k), .04, 1.66-.38*k), .45, .38, 'G1') for s in (-1, 1) for k in range(4)])
t.add('full/hole', [rock(.6, .5, .4, ('S0', 'S1', 'S2'), 8).moved(math.cos(a)*.75, math.sin(a)*.7, -.08) for a in (0, .9, 2.0, 2.9, 4.0, 5.2)]+[Solid.loft([ring(0, 0, .01, .6, 10), ring(0, 0, .03, .58, 10)], 'Dark', cap1='Dark')])
t.save()
