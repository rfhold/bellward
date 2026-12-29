"""A cluster of blue crystals."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

t = Thing('cave-crystal', colors)
G = ('glow gem', 'glow gem pale', 'glow gem deep')
t.add('full/crystals', [prism(x, y, r, h, (lx, ly), G) for x, y, r, h, lx, ly in ((0, 0, .27, 1.75, .1, -.05), (.32, -.14, .2, 1.2, .45, -.12), (-.34, -.05, .21, 1.35, -.5, 0), (.05, -.38, .16, .8, .1, -.4), (-.22, .28, .17, 1., -.2, .3), (.42, .24, .13, .7, .4, .25), (-.6, -.32, .1, .45, -.25, -.2))])
t.add('full/stones', [rock(.3, .26, .2).moved(x, y, .02) for x, y in ((.45, -.42), (-.5, .22), (.1, .5), (-.25, -.55))])
t.save()
