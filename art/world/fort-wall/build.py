"""Six metres of a palisade."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'fort-parts'))
from fort import *

t = Thing('fort-wall', colors)
t.add('full/logs', fence(-3., 3.)); t.add('full/ties', ties(-3., 3.)); t.add('full/bank', [bank(-3., 3., 0.)]); t.add('full/foot', foot(-3., 3., 0.))
t.save()
