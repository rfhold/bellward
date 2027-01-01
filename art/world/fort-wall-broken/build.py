"""Six metres of a palisade where somebody came through. The gap is 2.2 m wide."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'fort-parts'))
from fort import *

t = Thing('fort-wall-broken', colors)
t.add('full/logs', fence(-3., -1.1)+fence(1.1, 3.))
t.add('full/ties', ties(-3., -1.1)+ties(1.1, 3.)); t.add('full/bank', [bank(-3., -1.1, 0.), bank(1.1, 3., 0.)]); t.add('full/foot', foot(-3., -1.1, 0.)+foot(1.1, 3., 0.))
# Two logs lean out of the row, one lies flat outside.
t.add('full/fallen', [tube([(-1.02, .02, -.1), (-1.34, -.72, 1.98), (-1.42, -.9, 2.36)], [.2, .18, .03], lambda i, k: 'Sap' if i else bark(i, k), 7),
                      tube([(1.02, -.02, -.1), (1.28, .66, .92)], [.2, .19], bark, 7, cap='Sap'),
                      tube([(1.3, -1.02, .16), (3.1, -1.32, .19), (3.52, -1.4, .2)], [.19, .17, .03], lambda i, k: 'Sap' if i else bark(i, k), 7)])
t.save()
