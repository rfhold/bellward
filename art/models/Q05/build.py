"""Q05 golden seed: one long grooved seed between two wide gold beads."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/jewelry"))
from neck import *

I = Neck('Q05', 'Q05 Golden seed', TILT.get('Q05', 30)); lit, body, deep, edge = golds(I)
I.cord(CORD, CORD)
for s, n in ((-1, 'left'), (1, 'right')): I.collar('Bead '+n, s*24, 23, 16, (lit, body, edge), ends=.6)
P = I.part('Seed', None, I.at(0)[0], I.tilt); seed(P, 6.5, 104, 29.5, 16, (lit, body, deep))
I.save()
