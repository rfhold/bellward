"""Where one wakes: a bed of moss in a broken ring of stone, under half an arch with three little bells."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'isle-parts'))
from isle import *

t = Thing('isle-cradle', colors); at = lambda a, r, z: (math.cos(a)*r, math.sin(a)*r, z)
t.add('full/bed', [Solid.loft([ring(0, 0, -.1, 1.75, 14), ring(0, 0, .05, 1.62, 14)], 'P1', cap1='P2'), Solid.loft([ring(0, 0, 0, 1.25, 13), ring(.03, 0, .10, 1.12, 13), ring(0, .03, .13, .7, 13)], 'rock', cap1='rock').painted(turf)])
t.add('full/ring', [Solid.box((.62, .42, h), 'rock').clip(vec(0, -1, 1.2), .30*h+.16, 'rock').painted(pale).turned(Matrix.Rotation(a+math.pi/2+R.uniform(-.1, .1), 4, 'Z')).moved(*at(a, 1.98, h/2-.12)) for a, h in ((.35, .62), (.72, .78), (1.1, .9), (1.95, .85), (2.3, .7), (2.66, .55), (3.1, .4), (3.7, .28), (5.9, .3), (6.2, .45))])
t.add('full/arch', rib([(1.75, 1.75, -.2), (1.95, 1.9, 1.5), (1.45, 1.75, 3.0), (.35, 1.45, 3.85), (-.65, 1.2, 3.9)], [.40, .33, .28, .24, .20])+[lump(R, (1.1, 1.0, .6), 10).painted(pale).moved(1.85, 1.85, .1), lump(R, (.75, .6, .42), 9).painted(pale).moved(-1.75, 1.75, .08), lump(R, (.5, .45, .3), 8).painted(pale).moved(-2.15, 1.3, .05)])
B = []
for x, y, top, z, r in ((-.45, 1.25, 3.72, 2.75, .20), (.05, 1.38, 3.75, 2.35, .25), (.62, 1.5, 3.55, 2.68, .17)):
    B += [tube([(x, y, top), (x, y, z+r*2.05)], [.018, .018], 'Rope', 4)]+bells(x, y, z, r, 9)+[tube([(x, y, z+.05), (x, y, z-.16)], [.014, .014], 'Rope', 4), Solid.box((.05, .015, .22), 'Red', (x, y, z-.26))]
t.add('full/bells', B)
t.add('full/green', [p for a, r in ((.1, 2.4), (.9, 2.45), (1.7, 2.3), (2.5, 2.4), (3.3, 2.35), (6.0, 2.4)) for p in tuft(*at(a, r, 0), .9)]+[lump(R, (.13, .13, .08), 6, 'Bloom').moved(*at(a, r, .16)) for a, r in ((.5, 1.0), (1.4, 1.1), (2.3, .95), (2.9, 1.15), (4.0, 1.05), (5.6, 1.1))])
t.save()
