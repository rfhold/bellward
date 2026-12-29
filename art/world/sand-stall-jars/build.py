"""A stall with jars, bowls and a water skin."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sand-parts"))
from sand import *

t = Thing('sand-stall-jars', colors)
stall(t, ('Teal', 'Cream', 'Ochre', 'Cream'))
goods = [s for x, k, m in ((-1.15, .5, 'Clay2'), (-.78, .62, 'Teal'), (-.36, .45, 'Dark'), (.75, .66, 'Ochre'), (1.15, .5, 'Clay2')) for s in jar(x, -.84, .99, k, m)]
goods += [Solid.loft([[vec(.18+math.cos(k*math.tau/9)*r, -.9+math.sin(k*math.tau/9)*r, .99+z+i*.07) for k in range(9)] for r, z in ((.1, 0), (.22, .1))], m, cap0=m, cap1='Deep') for i, m in enumerate(('Clay2', 'Teal', 'Cream'))]
t.add('full/goods', goods)
t.add('full/jars', jar(-1.95, -.5, 0, 1.15)+jar(-1.9, .3, 0, .9, 'Dark')+jar(1.95, -.6, 0, 1., 'Teal')+jar(2., .15, 0, 1.2, 'Clay2'))
t.save()
