"""Six metres of the wall of North Watch, with a coping and a buttress."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'north-parts'))
from north import *

t = Thing('north-wall', colors)
t.add('full/wall', rows(-3, 3, -.12, 1.9, deep=.62))
t.add('full/coping', [stone(-2.63+i*.75, 0, 1.88, .74, .84, .2, 'Lime' if i % 3 else 'Chip') for i in range(8)])
t.add('full/buttress', rows(-.45, .45, -.12, 1.5, -.5, .5)+[stone(0, -.5, 1.48, .95, .6, .18, 'Lime')])
t.add('full/ivy', list(ivy(-1.9, -.33, 1.8, 9))+list(ivy(2.1, -.33, 1.4, 6)))
t.save()
