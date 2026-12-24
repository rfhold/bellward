"""P01 sun signet: flared gold band under a rimmed oval with a low dome."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/jewelry"))
from rings import *

I = Item('P01', 'P01 Sun signet')
gold, side, bore = I.mat('Gold', (193, 146, 88)), I.mat('Gold edge', (170, 122, 72)), I.mat('Gold bore', (150, 104, 60))
lit, seat = I.mat('Gold face', (208, 163, 102)), I.mat('Gold shadow', (128, 86, 50))
band(I, gold, side, bore, [(0, 4.4), (24, 4.3), (48, 3.6), (100, 3.35), (180, 3.3)], [(0, 12.7), (52, 12.7), (103, 12.5), (180, 12.4)], cham=.7, lit=lit)
S = I.part('Oval seal'); n = 20
rows = [(5.5, 3.5, 11.0), (6.2, 3.8, 12.3), (6.2, 3.8, 13.3), (5.8, 3.5, 13.8), (5.1, 2.9, 13.8), (4.8, 2.65, 13.45), (3.5, 2.0, 14.05)]
mats = [seat, side, lit, gold, side, lit]
S.loft([ellipse(*r, n) for r in rows] + [[(0, 0, 14.3)]], lambda i, j: (mats + [lit])[i], (seat, None))
I.save()
