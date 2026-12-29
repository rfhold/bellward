"""A pillar of rock in the shallows that hides the boats."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cove-parts'))
from cove import *

t = Thing('cove-stack', colors)
def rock(x, y, z, a, b, c, m, cuts=16): return lump(R, (a, b, c), cuts, m).moved(x, y, z+c/2)
t.add('full/foot', [rock(0, 0, -2.4, 4.6, 3.8, 4.2, 'Wet'), rock(2., .5, -2.2, 2.6, 2.4, 3.3, 'Wet'), rock(-2., -.5, -2.2, 2.4, 2.2, 3., 'Wet')])
t.add('full/body', [rock(0, .1, .3, 3.7, 3.1, 4., 'Cliff'), rock(1.5, .4, .2, 2.1, 2., 2.6, 'Slab'), rock(-1.4, -.2, .1, 1.9, 1.8, 2.1, 'Slab')])
t.add('full/top', [rock(.2, .2, 3.2, 2.9, 2.5, 3., 'Slab'), rock(-.4, 0, 5., 1.7, 1.6, 1.7, 'Cliff')])
t.add('full/weed', [rock(x, y, z, a, .5, .3, 'Weed', 9) for x, y, z, a in ((-.6, -1.6, .5, .9), (.9, -1.5, .3, .7), (.3, -1.1, 5.6, .6), (-1.6, -1.1, 1.9, .7))])
t.save()
