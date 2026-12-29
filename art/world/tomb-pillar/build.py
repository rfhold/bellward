"""A carved pillar of the desert kings."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

t = Thing('tomb-pillar', colors)
t.add('full/pillar', [stone(0, 0, -.1, 1.2, 1.2, .35, 'Dune'), Solid.loft([[vec(x*w, y*w, z) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for z, w in ((.25, .42), (2.7, .32), (3.1, .02))], 'Sand')]+[Solid.box((.5, .02, .05), 'Gold', (0, -.43+.04*i*.55, .7+.6*i)) for i in range(4)]+[Solid.box((.16, .03, .26), 'Blue', (0, -.41+.03*i, .85+.6*i)) for i in range(3)])
t.save()
