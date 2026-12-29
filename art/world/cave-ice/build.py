"""Pillars of clear ice."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

t = Thing('cave-ice', colors)
G = ('glow ice', 'glow ice pale', 'glow ice deep')
t.add('full/ice', [prism(x, y, r, h, (lx, ly), G, 5) for x, y, r, h, lx, ly in ((0, 0, .46, 2.9, .15, .05), (.75, -.2, .33, 1.9, .3, -.05), (-.72, .05, .36, 2.2, -.25, .08), (.3, -.65, .24, 1.1, .1, -.2), (-.4, -.6, .2, .8, -.15, -.25), (1.25, .2, .2, .95, .3, .1), (-1.25, -.15, .18, .7, -.3, 0))])
t.save()
