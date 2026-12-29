"""The camp of somebody who has just left: a warm fire, a kettle and a bedroll."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "road-parts"))
from road import *

t = Thing('road-camp', colors)
t.add('full/ring', [lump(R, (.3, .26, .24), 9).painted(S).moved(math.cos(k*math.tau/8)*.52, -.35+math.sin(k*math.tau/8)*.52, .06) for k in range(8)])
t.add('full/fire', [Solid.box((.7, .7, .05), 'Ash', (0, -.35, 0))]+[tube([(math.cos(a)*.34, -.35+math.sin(a)*.34, .07), (-math.cos(a)*.3, -.35-math.sin(a)*.3, .17)], [.06, .05], 'Bark', 6, cap='glow ember') for a in (.4, 1.5, 2.6)]+[lump(R, (.26, .26, .12), 8, 'glow ember').moved(0, -.35, .1)])
t.add('full/tripod', [tube([(math.cos(a)*.62, -.35+math.sin(a)*.62, 0), (0, -.35, 1.3)], [.04, .03], 'Beam', 5) for a in (.6, 2.7, 4.8)]+[Solid.box((.03, .03, .42), 'Iron', (0, -.35, .86)), Solid.loft([[vec(math.cos(k*math.tau/8)*r, -.35+math.sin(k*math.tau/8)*r, z) for k in range(8)] for r, z in ((.13, .52), (.21, .62), (.2, .8), (.14, .88))], 'Iron', cap0='Iron', cap1='Deep')])
t.add('full/bed', [Solid.box((1.9, .78, .07), 'Straw', (-.1, 1.15, 0)), Solid.box((1.25, .72, .13), 'Blue', (.2, 1.15, .06)), Solid.box((.34, .62, .14), 'Cream', (-.8, 1.15, .06))])
t.add('full/log', [tube([(-1.75, -.9, .16), (-1.6, .55, .2)], [.2, .17], 'Bark', 8, cap='End')])
t.add('full/pack', [lump(R, (.62, .46, .66), 11, 'Oak').moved(1.5, .5, .3), Solid.box((.5, .1, .12), 'Rope', (1.5, .28, .3)), tube([(1.18, .5, .68), (1.82, .5, .68)], [.12, .12], 'Red', 8, cap='Cream')])
t.save()
