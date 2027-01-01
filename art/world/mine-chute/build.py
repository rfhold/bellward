"""A bin for ore on tall legs, with a chute that fills the carts."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, Oak0=(70, 48, 36), Oak1=(98, 68, 48), Oak2=(130, 92, 62), Oak3=(160, 118, 80), Ore0=(92, 50, 34), Ore1=(142, 76, 42), Ore2=(186, 114, 62), Stone=(92, 78, 72), Stone2=(118, 100, 90))
t = Thing('mine-chute', colors); oak = lit('Oak0', 'Oak1', 'Oak2', 'Oak3'); ore = lit('Ore0', 'Ore1', 'Ore1', 'Ore2')
bar = lambda a, b, w=.24, m='Oak1': beam(a, b, w, w, m)
t.add('full/legs', [bar((x*1.55, y*1.15, -.05), (x*1.35, y*.95, 2.7), .30) for x in (-1, 1) for y in (-1, 1)]
      +[bar((-1.5*s, y*1.1, .3), (1.42*s, y*1.0, 2.2), .16, 'Oak2') for s, y in ((1, 1), (-1, 1))]+[bar((x*1.5, -1.05, .5), (x*1.42, 1.0, 2.1), .16, 'Oak2') for x in (-1, 1)]
      +[bar((-1.7, y, 2.62), (1.7, y, 2.62), .22, 'Oak2') for y in (-1, 1)]+[bar((x*1.4, -1.3, 2.42), (x*1.4, 1.3, 2.42), .22, 'Oak0') for x in (-1, 1)])
# The bin widens to its rim, and ore lies in it in a heap.
box = lambda w, d, z: [vec(-w, -d, z), vec(w, -d, z), vec(w, d, z), vec(-w, d, z)]
t.add('full/bin', [Solid.loft([box(.75, .55, 2.6), box(1.55, 1.2, 3.75)], 'rock', cap0='rock', cap1='Oak0').painted(shade(R, ('Oak1', 'Oak2', 'Oak1')))]
      +[bar((-1.68, y*1.28, 3.75), (1.68, y*1.28, 3.75), .22, 'Oak3') for y in (-1, 1)]+[bar((x*1.6, -1.3, 3.75), (x*1.6, 1.3, 3.75), .22, 'Oak3') for x in (-1, 1)]
      +[beam((x, -1.26, 3.7), (x*.52, -.62, 2.66), .12, .10, 'Oak0') for x in (-1.1, -.35, .35, 1.1)])
t.add('full/ore', [lump(R, (2.7, 2.1, 1.0), 14).painted(ore).moved(0, 0, 3.55)]+[lump(R, (r, r*.9, r*.8), 7).painted(ore).moved(x, y, z) for x, y, z, r in ((-.7, -.4, 4.25, .5), (.5, .3, 4.35, .55), (.1, -.6, 4.2, .45), (0, -2.9, .1, .5), (.55, -2.7, 0, .4), (-.5, -2.75, 0, .42), (.2, -2.4, .35, .38), (-1.1, -2.3, 0, .3), (1.1, -2.5, 0, .28))])
t.add('full/chute', [Solid.loft([[vec(-.5, -.6, 2.55), vec(.5, -.6, 2.55), vec(.5, -.6, 2.72), vec(-.5, -.6, 2.72)], [vec(-.42, -2.3, .95), vec(.42, -2.3, .95), vec(.42, -2.3, 1.1), vec(-.42, -2.3, 1.1)]], 'Oak2', cap0='Oak2', cap1='Oak2')]
      +[beam((x*.55, -.6, 2.85), (x*.47, -2.35, 1.2), .10, .42, 'Oak1') for x in (-1, 1)]+[bar((x*.5, -2.05, -.05), (x*.45, -2.05, 1.1), .16, 'Oak0') for x in (-1, 1)]
      +[lump(R, (.36, .4, .26), 6).painted(ore).moved(x, y, z) for x, y, z in ((.1, -1.0, 2.35), (-.12, -1.5, 1.86), (.12, -1.95, 1.42))])
t.add('full/ladder', [bar((1.95, y, -.05), (1.75, y, 3.9), .10, 'Oak3') for y in (-.25, .3)]+[bar((1.94-.2*z/3.9, -.25, z), (1.94-.2*z/3.9, .3, z), .08, 'Oak2') for z in (.45, .9, 1.35, 1.8, 2.25, 2.7, 3.15, 3.6)])
t.add('full/lamp', [bar((-1.35, -1.0, 3.2), (-1.9, -1.6, 3.35), .10, 'Oak0')]+lantern(-1.85, -1.55, 2.6, .85))
t.save()
