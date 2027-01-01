"""A milestone with a painted band."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "town-parts"))
from town import *

t = Thing('road-mile', colors)
S = shade(R, ('Dark', 'Stone', 'Lit'))
rows = [oct4(w, d, z, c=.3) for w, d, z in ((.36, .24, -.2), (.33, .22, .5), (.33, .22, .72), (.31, .2, 1.05), (.17, .16, 1.26))]
t.add('full/stone', [Solid.loft(rows, lambda row, k: tone('Red' if row == 1 else ('Lit' if row > 2 else 'Stone'), (1., 1.16, .95, 1.1)[k % 4]), cap0='Dark', cap1='Lit')])
t.add('full/marks', [Solid.box((.05, .03, .26), 'Deep', (x, -.235, .16)) for x in (-.12, 0, .12)])
t.add('full/moss', moss(R, [(.2, .05, 1.2, .2), (-.3, -.1, .1, .24)])+tufts(R, [(-.45, .2), (.5, -.2), (0, .35), (-.1, -.4)]))
t.add('full/foot', [lump(R, (s, s*.8, s*.7), 9).painted(S).moved(x, y, .06) for x, y, s in ((-.5, -.12, .34), (.46, .1, .4), (.3, -.36, .24))])
t.save()
