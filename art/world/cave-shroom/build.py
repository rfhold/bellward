"""Mushrooms as tall as a house, with light under their caps."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

t = Thing('cave-shroom', colors)
t.add('full/shrooms', [p for x, y, r, h in ((0, 0, 1.45, 2.5), (1.25, -.75, .6, 1.05), (-1.15, -.85, .46, .72), (.55, -1.3, .32, .5), (-1.5, .35, .52, 1.2), (1.75, .1, .27, .42)) for p in mushroom(x, y, r, h)])
t.add('full/stones', [rock(.24, .2, .16).moved(x, y, .03) for x, y in ((.5, .3), (-.5, -.35), (1.6, -1.1), (-1.7, -.6))])
t.save()
