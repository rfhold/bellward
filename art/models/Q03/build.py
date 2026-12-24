"""Q03 twin bells: two open bells on wide straps, leaning apart."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/jewelry"))
from neck import *

I = Neck('Q03', 'Q03 Twin bells', TILT.get('Q03', 30)); lit, body, deep, edge = golds(I); dark = I.mat('Bell inside', (104, 68, 36))
I.cord(CORD, CORD)
for s, n in ((-1, 'left'), (1, 'right')):
    _, c = I.collar('Strap '+n, s*33, 18, 13, (lit, body, edge))
    P = I.part('Bell '+n, None, c, I.tilt); bell(P, 11.5, 78, 38, (lit, body, lit, dark), -s*13)
I.save()
