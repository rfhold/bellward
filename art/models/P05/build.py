"""P05 crown ring: a rising row of four gold beads, small one at the left as in the icon."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/jewelry"))
from rings import *

I = Item('P05', 'P05 Crown ring')
gold, side, bore = I.mat('Gold', (193, 146, 88)), I.mat('Gold edge', (170, 122, 72)), I.mat('Gold bore', (150, 104, 60))
lit, seat = I.mat('Gold bead', (212, 166, 104)), I.mat('Gold shadow', (128, 86, 50))
band(I, gold, side, bore, [(0, 3.5), (52, 3.2), (180, 2.9)], [(0, 12.6), (180, 12.4)], n=16, cham=.7, lit=lit)
egg = [(-.78, .60), (-.38, .93), (.06, 1), (.48, .82), (.82, .47)]   # height and width, broad below the middle
for name, a, r, ax, ay, az in (('Bead centre', 1, 15.6, 2.95, 3.3, 4.7), ('Bead left', -19.5, 14.9, 2.7, 3.0, 4.0), ('Bead right', 21.5, 14.7, 2.65, 2.9, 3.7), ('Bead small', -37.5, 13.7, 2.1, 2.4, 2.8)):
    P = I.part(name); P.sharp = 75; n = 10     # upright: each bead leans only half as far as the band turns
    P.M = Matrix.Translation(wrap(a, 0, r)) @ Matrix.Rotation(rad(a*.5), 4, 'Y')
    P.loft([[(0, 0, -az)]] + [ellipse(ax*k, ay*k, az*h, n) for h, k in egg] + [[(0, 0, az)]], lambda i, j: seat if i < 1 else lit, smooth=range(n))
I.save()
