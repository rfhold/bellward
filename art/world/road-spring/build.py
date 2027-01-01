"""A spring in a stone basin where travellers drink."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "road-parts"))
from road import *

t = Thing('road-spring', colors)
t.add('full/basin', drum(R, .98, 1.28, -.15, .5, 13, ('Stone', 'Lit', 'Dark', 'Stone'), (0, -.3), squash=.66)+[Solid.loft([[vec(math.cos(k*math.tau/16)*1.05, -.3+math.sin(k*math.tau/16)*.69, z) for k in range(16)] for z in (-.15, .3)], 'Dark', cap1='Water')])
t.add('full/foam', [disc((0, -.05, .31), .22, .03, 'Foam', 'Z', 8)])
t.add('full/back', course(-.85, .85, .62, lambda x: 1.95-abs(x)*.75, .42, .36))
t.add('full/spout', [Solid.box((.24, .4, .16), 'Lit', (0, .3, 1.02)), tube([(0, .08, 1.08), (0, -.02, .85), (0, -.05, .32)], [.05, .045, .06], 'Foam', 6)])
t.add('full/cup', [tube([(.62, -1.08, .5), (.62, -1.08, .68)], [.07, .09], 'Brass', 7)])
t.add('full/rocks', rocks([(-1.35, .2, .42), (1.4, .35, .5), (1.2, -1.05, .3)]))
t.add('full/rings', [Solid.loft([[vec(math.cos(k*math.tau/12)*r, -.12+math.sin(k*math.tau/12)*r*.6, z) for k in range(12)] for z in (.29, .31)], 'Foam', cap1='Water') for r in (.42,)])
t.add('full/moss', moss(R, [(-.8, -.86, .5, .36), (.95, -.7, .5, .26), (.3, .62, 1.72, .3)])+ivy(R, -.55, .38, .5, .5, 1.1, n=24)+tufts(R, [(-1.3, -.9), (1.35, -.7), (1., .9), (-1., .95)])+tuft(-1.45, -.6, .4)+tuft(1.55, -.45, .36))
t.save()
