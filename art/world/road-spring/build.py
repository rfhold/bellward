"""A spring in a stone basin where travellers drink."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "road-parts"))
from road import *

t = Thing('road-spring', colors)
def oval(a, b, z, n=12): return [vec(math.cos(k*math.tau/n)*a, -.3+math.sin(k*math.tau/n)*b, z) for k in range(n)]
t.add('full/basin', [Solid.loft([oval(1.3, .85, -.15), oval(1.25, .82, .5), oval(1.02, .62, .5), oval(1., .6, .3)], lambda i, k: ('Stone', 'Lit', 'Dark')[i] if k % 3 else ('Dark', 'Stone', 'Dark')[i], cap0='Dark', cap1='Water')])
t.add('full/foam', [disc((0, -.05, .31), .22, .03, 'Foam', 'Z', 8)])
t.add('full/back', course(-.85, .85, .62, lambda x: 1.95-abs(x)*.75, .42, .36))
t.add('full/spout', [Solid.box((.24, .4, .16), 'Lit', (0, .3, 1.02)), tube([(0, .08, 1.08), (0, -.02, .85), (0, -.05, .32)], [.05, .045, .06], 'Foam', 6)])
t.add('full/cup', [tube([(.62, -1.08, .5), (.62, -1.08, .68)], [.07, .09], 'Brass', 7)])
t.add('full/rocks', rocks([(-1.35, .2, .42), (1.4, .35, .5), (1.2, -1.05, .3)]))
t.add('full/moss', [lump(R, (.6, .3, .12), 8, 'Moss').moved(-.75, -.95, .5)]+tuft(-1.45, -.6, .4)+tuft(1.55, -.45, .36))
t.save()
