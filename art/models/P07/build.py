"""P07 folded ring: the left layer laps the band and ends in a slanted S-shaped step."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/jewelry"))
from rings import *

I = Item('P07', 'P07 Folded ring')
body, side, bore = I.mat('Green band', (138, 147, 114)), I.mat('Green band edge', (116, 126, 92)), I.mat('Green band bore', (94, 103, 74))
fold, lip, shade = I.mat('Green fold', (154, 164, 128)), I.mat('Green fold lip', (184, 193, 156)), I.mat('Green shadow', (78, 88, 62))
band(I, body, side, bore, [(0, 3.95), (77, 3.6), (180, 3.4)], [(0, 12.8), (180, 12.6)], cham=.6, lit=fold)
P = I.part('Fold')
ys = [-4.05, -3.3, -1.6, .6, 2.5, 3.3, 4.05]; end = [-24, -20, -10, -1, 5, 9.5, 15]
hs = [-.6, .4, .8, .95, 1, 1, .75]
def turn(i, e, foot):
    """Columns follow the band's facet edges, then bend to the S-shaped step."""
    if i < 4: return (-90, -67.5, -45, -31)[i]
    return (-31+(e+31)*.5, e-2.2, e+foot)[i-4]
rings = []
for i, h in enumerate(hs):
    w = interp([(0, .9), (2, .98), (4, 1)], i)
    top = [wrap(turn(i, e, 0), y*w, 12.75+.8*h-(.6 if abs(y) > 4 else 0)) for y, e in zip(ys, end)]
    low = [wrap(turn(i, e, 1 if abs(y) > 4 else 9), y*w, 11.2) for y, e in zip(ys, end)]
    rings.append(top+low[::-1])
P.loft(rings, lambda i, j: side if j in (6, 13) else shade if j > 6 else lip if i == 5 or j in (0, 5) else fold, (shade, shade))
I.save()
