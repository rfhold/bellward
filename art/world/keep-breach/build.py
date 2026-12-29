"""Six metres of the wall of Frost Keep that fell in. The way through is 2.8 m wide."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'keep-parts'))
from keep import *

t = Thing('keep-breach', colors)
t.add('full/left', courses(-3., -1.4, lambda x: 3.6 if x < -2.4 else 2.1))
t.add('full/right', courses(1.4, 3., lambda x: 2.9 if x > 2.3 else 1.35))
t.add('full/rubble', rubble([(-1.75, -1.05, .95), (-2.5, -1.25, .7), (1.85, -1.1, 1.), (2.65, -1.3, .75), (1.8, 1.0, .85), (-1.9, 1.05, .7), (-2.7, .95, .55)]))
t.add('full/drift', [drift(-3., -1.5, -.2, .8, .3), drift(1.5, 3., -.2, .8, .3)])
t.save()
