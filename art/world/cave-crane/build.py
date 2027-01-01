"""A mason's crane with a white block in the air."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, Stone=(170, 156, 130), Face=(194, 180, 152), Cut=(150, 135, 112), Pole=(134, 98, 66), Plank=(168, 128, 86), Dark=(98, 72, 54), Rope=(186, 158, 112))
t = Thing('cave-crane', colors); cut = shade(R, ('Cut', 'Stone', 'Face'))
top = vec(0, .3, 4.5)
t.add('full/legs', [beam((s*1.5, .9, -.05), (s*.14, .3, 4.6), .28, .28, 'Pole') for s in (-1, 1)]+[beam((0, 3.4, -.05), top, .24, .24, 'Dark'), beam((-1.15, .75, 1.2), (1.15, .75, 1.2), .2, .2, 'Plank'), beam((-.72, .55, 2.6), (.72, .55, 2.6), .18, .18, 'Plank')])
# The arm leans out over what it lifts.
t.add('full/arm', [beam((0, 1.6, 2.9), (0, -2.35, 5.0), .30, .34, 'Pole'), beam((0, .4, 4.55), (0, -1.5, 4.55), .12, .12, 'Dark')])
t.add('full/wheel', [Solid.loft([[vec(x, -2.2+math.cos(a)*r, 4.72+math.sin(a)*r) for a in [q*math.tau/10 for q in range(10)]] for x, r in ((-.09, .36), (-.04, .30), (.04, .30), (.09, .36))], 'Dark', cap0='Dark', cap1='Dark')])
t.add('full/rope', [tube([(0, -2.5, 4.7), (0, -2.5, 2.35)], [.05, .05], 'Rope', 5), tube([(0, -1.95, 4.95), (0, .8, 3.55), (0, 1.0, .95)], [.045, .045, .045], 'Rope', 5)]+[tube([(0, -2.5, 2.4), (x, -2.5+y, 1.72)], [.04, .04], 'Rope', 5) for x, y in ((-.55, -.42), (.55, -.42), (-.55, .42), (.55, .42))])
t.add('full/block', [Solid.box((1.3, 1.05, .95), 'rock', (0, 0, -.5)).painted(cut).turned(Matrix.Translation((0, -2.5, 1.25)) @ Matrix.Rotation(rad(14), 4, 'Z'))])
t.add('full/winch', [Solid.loft([[vec(x, 1.0+math.cos(a)*r, .95+math.sin(a)*r) for a in [q*math.tau/9 for q in range(9)]] for x, r in ((-.8, .22), (.8, .22))], 'Rope', cap0='Plank', cap1='Plank')]+[beam((s*.95, 1.0+math.cos(a)*.5, .95+math.sin(a)*.5), (s*.95, 1.0-math.cos(a)*.5, .95-math.sin(a)*.5), .08, .08, 'Plank') for s in (-1, 1) for a in (.4, 1.97)])
t.add('full/stack', [Solid.box((1.5, 1.1, .8), 'rock', (-2.3, 2.1, -.05)).painted(cut), Solid.box((1.2, 1.0, .8), 'rock', (-2.2, 2.15, .75)).painted(cut), Solid.box((1.1, 1.3, .7), 'rock', (2.3, 1.9, -.05)).painted(cut)])
t.save()
