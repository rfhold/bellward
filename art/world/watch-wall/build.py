"""Six metres of a low wall with a lantern on its pillar."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'watch-parts'))
from watch import *

t = Thing('watch-wall', colors)
t.add('full/wall', rows(-3., 3., -.12, 1.2)+[stone(-2.55+1.02*i, 0, 1.18, 1., .74, .18, 'Lime') for i in range(6)])
t.add('full/pillar', rows(-.42, .42, -.12, 1.75, deep=.86, long=.84)+[stone(0, 0, 1.74, 1.06, 1.06, .2, 'Lime')])
t.add('full/lantern', lantern(0, 0, 1.93, 1.1))
t.add('full/ivy', list(ivy(-2.1, -.42, 1.3, 7))+list(ivy(1.7, -.42, 1.25, 5)))
t.add('full/turf', H.tufts(R, [(-2.7, -.45), (-1.3, -.5), (.8, -.5), (2.6, -.45), (-2., .45), (1.6, .45)])); t.add('full/moss', H.moss(R, [(-2.2, .05, 1.38, .5), (1.9, -.1, 1.38, .42), (2.8, .1, 1.36, .3)]))
t.save()
