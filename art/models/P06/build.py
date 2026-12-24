"""P06 pearl ring: tapered band, raised oval bezel and a tall grey pearl."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/jewelry"))
from rings import *

I = Item('P06', 'P06 Pearl ring')
gold, side, bore = I.mat('Gold', (199, 146, 82)), I.mat('Gold edge', (176, 122, 64)), I.mat('Gold bore', (152, 104, 56))
lit, seat = I.mat('Gold rim', (216, 164, 98)), I.mat('Gold shadow', (124, 82, 46))
pearl, low = I.mat('Pearl', (170, 163, 172)), I.mat('Pearl shade', (138, 131, 142))
band(I, gold, side, bore, [(0, 3.4), (52, 3.1), (180, 2.6)], [(0, 12.6), (180, 12.4)], n=14, cham=.7, lit=lit)
n = 20; B = I.part('Bezel')
rows = [(5.6, 3.7, 11.0), (7.4, 5.3, 12.5), (7.55, 5.45, 13.9), (7.1, 5.0, 14.45), (6.35, 4.3, 14.45), (6.1, 4.05, 13.6)]
B.loft([ellipse(*r, n) for r in rows], lambda i, j: [side, gold, lit, lit, seat][i], (seat, seat))
P = I.part('Pearl'); n = 18
rows = [(5.9, 3.9, 13.2), (6.25, 4.25, 14.6), (5.75, 3.85, 16.1), (4.4, 2.9, 17.4), (2.3, 1.5, 18.2)]
P.loft([ellipse(*r, n, (i % 2)*math.pi/n) for i, r in enumerate(rows)] + [[(0, 0, 18.45)]], lambda i, j: low if i < 1 else pearl, (low, None))
I.save()
