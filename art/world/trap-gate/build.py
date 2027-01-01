"""The gate of the Trappers' Post. The way through is 3.6 m wide."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'trap-parts'))
from trap import *

t = Thing('trap-gate', colors)
t.add('full/posts', [tube([(s*2.1, 0, -.2), (s*2.06, 0, 4.3)], [.27, .22], bark, 8, cap='Sap') for s in (-1, 1)]+[tube([(s*2.1, .75, -.15), (s*2.08, .1, 2.3)], [.13, .1], bark, 6) for s in (-1, 1)]+[tube([(s*2.08, 0, 2.95), (s*1.2, 0, 3.78)], [.1, .09], bark, 6) for s in (-1, 1)])
t.add('full/beam', [tube([(-2.95, 0, 3.8), (2.95, 0, 3.92)], [.22, .19], bark, 8, cap='Sap')]+[w for s in (-1, 1) for w in wound((s*2.08, 0, 3.42), (s*2.08, 0, 3.66), .25, turns=4)+wound((s*2.0, 0, 3.8), (s*2.24, 0, 3.81), .245, turns=4)])
t.add('full/snow', [snow(-1.15, 0, 4.02, 2.2, .36, .16), snow(1.3, 0, 4.08, 2.5, .34, .19), snow(-2.06, 0, 4.3, .5, .46, .16), snow(2.06, 0, 4.3, .5, .46, .16)]+icicles(R, (-2.8, 0, 3.62), (2.8, 0, 3.74), 16, .36))
t.add('full/antlers', antlers(0, -.24, 3.92, 1.25))
t.add('full/lamps', [p for s in (-1, 1) for p in lamp(s*1.42, -.02, 3.62)])
t.add('full/furs', moved(pelt(.8, 1.25, 'Fox', 'Fox'), -2.1, -.31, 1.95)+moved(pelt(.8, 1.25, 'Wolf', 'Wolf'), 2.1, -.31, 1.95))
t.save()
