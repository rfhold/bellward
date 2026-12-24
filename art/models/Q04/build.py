"""Q04 single leaf: broad leaf with chevron veins and a gold stem under one bead."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/jewelry"))
from neck import *

I = Neck('Q04', 'Q04 Single leaf', TILT.get('Q04', 28)); lit, body, deep, edge = golds(I); L = leaves(I)
I.cord(CORD, CORD)
I.collar('Bead', 0, 26, 16.5, (lit, body, edge), ends=.45, n=10)
c = I.at(0)[0]; T, RG = 5, 4
P = I.part('Leaf', None, c, I.tilt); rows = [(9, 9, 9, 0), (24, 30, 30, 0), (44, 42, 42, 0), (62, 44.5, 44.5, 0), (84, 36, 36, 0), (106, 20.5, 20.5, 0), (120, 8, 8, 0), (129, .7, .7, 0)]
blade(P, rows, L, T, RG, rw=3, vw=1.8)
half = lambda d: interp([(a, b) for a, b, _, _ in rows], d)
def face(x, d): return (x, -T-RG*max(0, 1-(abs(x)-1.8)/(half(d)-4.8)), -d)
V = I.part('Leaf veins', 'Leaf', c)
for q, (a, b) in enumerate(((34, 54), (62, 80))):
    for s in (-1, 1): vein(V, face(s*2.6, a), face(s*(half(b)-4), b), L[3], w=2.4, h=2)
S = I.part('Stem', 'Leaf', c)
S.loft([[(-w, -T-RG+1, -d), (-w, -T-RG-h*.6, -d), (0, -T-RG-h, -d), (w, -T-RG-h*.6, -d), (w, -T-RG+1, -d)] for d, w, h in ((13, 4.2, 3.6), (40, 3.6, 3.2), (72, 2.4, 2.2), (98, .9, .9))], [body, lit, body, edge, edge], (edge, edge))
I.save()
