"""Cut blocks on a sledge, ready for Deepgate."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, Stone=(186, 178, 164), Face=(208, 200, 184), Cut=(150, 142, 132))
t = Thing('cave-blocks', colors); cut = shade(R, ('Cut', 'Stone', 'Face'))
t.add('full/runners', [beam((-1.9, y, .14), (1.9, y, .14), .26, .26, 'Oak') for y in (-.65, .65)])
t.add('full/bars', [beam((x, -.85, .36), (x, .85, .36), .2, .16, 'Oak') for x in (-1.2, 0, 1.2)])
t.add('full/stone', [Solid.box((2.7, 1.5, 1.15), 'rock', (0, 0, .47)).painted(cut), Solid.box((1.3, 1.2, .9), 'rock', (2.9, .6, -.05)).painted(cut), Solid.box((1.2, 1.3, .7), 'rock', (-2.9, -.4, -.05)).painted(cut)])
t.save()
