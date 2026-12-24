"""Q02 three leaves: a fan of three leaves under three gold beads."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/jewelry"))
from neck import *

I = Neck('Q02', 'Q02 Three leaves', TILT.get('Q02', 28)); lit, body, deep, edge = golds(I); L = leaves(I)
I.cord(CORD, CORD)
I.collar('Bead centre', 0, 21, 14.5, (lit, body, edge), ends=.45)
for s, n in ((-1, 'left'), (1, 'right')): I.collar('Bead '+n, s*20, 17, 11.8, (body, edge, edge), ends=.6)
c = I.at(0)[0]
P = I.part('Leaf centre', None, c, I.tilt)
blade(P, [(9, 5, 5, 0), (24, 13, 13, 1), (46, 22.5, 22.5, 2), (68, 27, 27, 2), (88, 22, 22, 1), (107, 10.5, 10.5, 0), (122, .7, .7, 0)], L, 4.5, 3.5)
for s, n in ((-1, 'left'), (1, 'right')):
    P = I.part('Leaf '+n, None, c, I.tilt); o, i = (24, 19), (27, 20)
    rows = [(2, 5, 5, 0), (18, 14, 11, 0), (42, 23, 19, 0), (66, 26, 22, 0), (88, 18, 17, 0), (104, 8, 8, 0), (117, .7, .7, 0)]
    if s < 0: rows = [(d, a, b, f) for d, a, b, f in rows]
    else: rows = [(d, b, a, f) for d, a, b, f in rows]
    blade(P, rows, L, 4, 3, Matrix.Translation((s*13, 4.5, -9)) @ Matrix.Rotation(rad(-s*41), 4, 'Y'))
I.save()
