"""Q01 twin seeds: two grooved gold seeds, each on its own strap."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/jewelry"))
from neck import *

I = Neck('Q01', 'Q01 Twin seeds', TILT.get('Q01', 28)); lit, body, deep, edge = golds(I)
I.cord(CORD, CORD)
for s, n in ((-1, 'left'), (1, 'right')):
    _, c = I.collar('Strap '+n, s*23, 15, 12.5, (lit, body, edge))
    P = I.part('Seed '+n, None, c, I.tilt); seed(P, 11, 86, 27.5, 14.5, (lit, body, deep), -s*9)
I.save()
