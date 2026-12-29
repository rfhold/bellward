"""The rock from which the water falls into the gorge. Its spout points toward -Y."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

t = Thing('deep-spring', colors)
t.add('full/rock', [rock(w, d, h).moved(x, y, z) for x, y, z, w, d, h in ((-3.3, .1, .5, 1.5, 1.3, 2.1), (-2.5, .9, 1.2, 1.4, 1.1, 2.6), (2.7, .2, .4, 1.4, 1.25, 1.9), (3.7, .7, .2, 1.2, 1.1, 1.4), (0, 1.35, 1., 2.6, .9, 2.7), (1.6, 1.1, 1., 1.3, .9, 2.3), (-4.4, .5, 0, .9, .9, 1.2), (-2.35, -.9, .1, .62, .7, .95), (2., -.85, .1, .6, .7, .8), (-.3, -.2, .1, 2.1, 1., 1.2))])
t.add('full/moss', [lump(R, (a, b, .09), 9, 'Moss').moved(x, y, z) for x, y, z, a, b in ((-2.5, -.8, 1., .4, .42), (2.1, -.8, .86, .4, .4), (3.4, .1, 2.0, .5, .4), (-3.4, 0, 2.42, .5, .4))])
t.save()
