"""Six metres of the old stone wall of Frost Keep, with a window and a worn top."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'keep-parts'))
from keep import *

t = Thing('keep-stone', colors)
def top(x): return 3.9 if x < -1.9 else 2.75 if x < -.6 else 3.35 if x < 1.4 else 2.3
wall = courses(-3., 3., top)
t.add('full/stone', wall)
t.add('full/slit', [Solid.box((.34, .84, .86), 'Gloom', (-2.35, 0, 1.75)), Solid.box((.62, .9, .16), 'Lit', (-2.35, 0, 2.6)), Solid.box((.6, .92, .12), 'Lit', (-2.35, 0, 1.64))])
t.add('full/drift', [drift(-3., 3., -.4, .9, .42)])
t.add('full/rubble', rubble([(1.9, -.95, .8), (2.6, -.8, .6)]))
t.save()
