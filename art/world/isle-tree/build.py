"""A tree that the wind of the sky has bent toward one side."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'isle-parts'))
from isle import *

t = Thing('isle-tree', colors)
t.add('full/trunk', [gnarl([(0, 0, -.2), (-.12, 0, .9), (.15, .05, 1.9), (.85, .05, 2.75), (1.75, 0, 3.25)], [.46, .33, .27, .20, .10], bark, 9, 3, .16, .5, 4), gnarl([(.15, .05, 1.8), (-.35, .15, 2.6), (-.25, .2, 3.3)], [.20, .13, .06], bark, 7, 2, .1, .5, 3), gnarl([(.6, .05, 2.5), (.9, -.7, 2.95), (1.5, -1.1, 3.1)], [.15, .10, .04], bark, 7, 2, .1, .5, 3)]
      +[gnarl([(0, 0, .35), (math.cos(a)*.55, math.sin(a)*.55, .14), (math.cos(a+.2)*1.15, math.sin(a+.2)*1.1, -.1)], [.22, .14, .04], bark, 6, 2, .1, .5, 3) for a in (.4, 1.7, 2.9, 4.1, 5.3)])
t.add('full/leaves', [lump(R, (w, w*.86, w*.52), 24).painted(leaf).moved(x, y, z) for x, y, z, w in ((-.35, .2, 3.35, 1.5), (.35, .3, 3.75, 1.8), (1.2, -.1, 3.75, 2.1), (2.1, .15, 3.55, 1.8), (2.9, 0, 3.3, 1.2), (1.4, -1.05, 3.3, 1.4), (.7, .95, 3.4, 1.4), (1.8, .95, 3.25, 1.2))]
      +[lump(R, (.15, .15, .11), 6, 'Bloom').moved(x+R.uniform(-.7, .7), y+R.uniform(-.7, .7), z) for x, y, z in ((.4, -.3, 4.15), (1.2, -.4, 4.2), (2.1, -.3, 3.95), (1.4, -1.2, 3.62), (.2, .1, 4.1), (2.7, -.2, 3.6), (1.0, .4, 4.3), (.9, -.9, 3.8))])
t.save()
