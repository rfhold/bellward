"""Six metres of Frost Keep: a stone foot that is mended with logs."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'keep-parts'))
from keep import *

t = Thing('keep-wall', colors)
t.add('full/stone', courses(-3., 3., lambda x: .95+.35*math.sin(x*2.1), white=False))
t.add('full/logs', capped(-2.95, 2.95, 2.75, 3.3, .1))
t.add('full/rails', [rail((-2.98, .4, z), (2.98, .4, z), .1) for z in (1.35, 2.25)]+ties(-3., 3., .1, 2.25))
t.add('full/drift', [drift(-3., 3., -.45)])
t.save()
