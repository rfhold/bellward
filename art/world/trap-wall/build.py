"""Six metres of a low palisade against wolves."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'trap-parts'))
from trap import *

t = Thing('trap-wall', colors)
t.add('full/logs', capped(-3., 3., 1.6, 2.05, step=.4))
t.add('full/rails', [rail((-2.95, .25, z), (2.95, .25, z+.05), .09) for z in (.55, 1.3)]+ties(-3., 3., z=1.3))
t.add('full/drift', [drift(-3., 3., -.1, .85, .4)])
t.add('full/pelt', moved(pelt(.95, 1.05, 'Wolf', 'Wolf'), .9, -.24, 1.12))
t.save()
