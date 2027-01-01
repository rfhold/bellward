"""A crooked tree in the light that falls down the sinkhole."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, Bark0=(72, 56, 46), Bark1=(104, 82, 62), Bark2=(138, 110, 80), Leaf0=(34, 58, 40), Leaf1=(54, 84, 46), Leaf2=(84, 114, 56), Leaf3=(126, 146, 76), Grass0=(52, 74, 42), Grass1=(76, 102, 52), Grass2=(106, 128, 66), Petal=(244, 226, 200))
t = Thing('sink-tree', colors); bark = lit('Bark0', 'Bark1', 'Bark2'); leaf = lit('Leaf0', 'Leaf1', 'Leaf1', 'Leaf2', 'Leaf3', rough=.16); grass = lit('Grass0', 'Grass1', 'Grass2')
t.add('full/isle', [rock(w, d, h, ('Flint', 'Rock', 'Ledge'), 9).moved(x, y, -.12) for x, y, w, d, h in ((-1.5, -.9, 1.3, 1.0, .7), (1.5, -.8, 1.2, 1.1, .6), (.1, -1.6, 1.4, .9, .5), (1.4, 1.1, 1.4, 1.1, .8), (-1.3, 1.1, 1.4, 1.1, .75))]+[lump(R, (3.3, 2.9, .9), 13).painted(grass).moved(0, 0, -.12)])
t.add('full/trunk', [gnarl([(0, 0, .3), (.35, .1, 1.3), (-.25, .15, 2.2), (-.1, 0, 3.0), (.7, -.1, 3.7)], [.62, .44, .38, .30, .18], bark, 9, 3, .16, .5, 4), gnarl([(-.2, .1, 2.2), (-1.1, .2, 2.9), (-1.7, .1, 3.5)], [.28, .20, .10], bark, 7, 2, .1, .5, 3), gnarl([(.1, .05, 2.9), (.3, .9, 3.4), (.2, 1.3, 3.9)], [.22, .15, .08], bark, 7, 2, .1, .5, 3)]
      +[gnarl([(math.cos(a)*.3, math.sin(a)*.3, .75), (math.cos(a)*1.0, math.sin(a)*.95, .62), (math.cos(a+.3)*1.75, math.sin(a+.3)*1.6, .1)], [.30, .20, .05], bark, 6, 2, .1, .5, 3) for a in (.3, 1.5, 2.7, 3.9, 5.1)])
t.add('full/leaves', [lump(R, (w, w*.92, w*.62), 24).painted(leaf).moved(x, y, z) for x, y, z, w in ((.9, -.2, 3.55, 2.5), (-1.7, .1, 3.25, 2.0), (.2, 1.3, 3.65, 1.9), (-.4, -.7, 3.9, 1.9), (0, .3, 4.45, 2.0), (1.9, .4, 3.3, 1.4), (-1.1, 1.0, 3.8, 1.5))])
t.add('full/fall', [tube([(x, y, z), (x+.05, y, z-h)], [.03, .015], 'Leaf1', 4) for x, y, z, h in ((-2.2, -.3, 3.4, 1.3), (-1.6, -.7, 3.4, 1.0), (1.6, -.9, 3.6, 1.2), (2.3, .1, 3.4, .9), (.4, -1.1, 3.7, .8), (-.4, 1.8, 3.8, 1.1))])
t.add('full/ferns', [beam(a, b, w, .04, m) for x, y in ((-1.4, -1.1), (1.3, -1.2), (1.7, .6), (-1.8, .5), (0, -1.5)) for q in (0, 1.05, 2.1, 3.15, 4.2, 5.25) for u in (vec(math.cos(q), math.sin(q), 0),) for a, b, w, m in ((vec(x, y, .1), vec(x, y, .52)+u*.32, .15, 'Grass1'), (vec(x, y, .50)+u*.30, vec(x, y, .36)+u*.72, .12, 'Grass2'))])
t.add('full/flowers', [lump(R, (.16, .16, .10), 6).painted(lambda P, m: 'Petal').moved(math.cos(a)*d, math.sin(a)*d*.9, .62-.18*d) for a, d in ((.8, 1.2), (1.9, 1.0), (2.4, 1.4), (4.2, 1.2), (4.8, .9), (5.7, 1.3), (3.3, 1.1))])
t.save()
