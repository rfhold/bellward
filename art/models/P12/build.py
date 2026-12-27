"""P12 blood signet: heavy old gold with a plain, dark red seal."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/jewelry"))
from rings import *
from rare_kit import *

I = Rare('P12', 'P12 Blood signet')
gold, side, bore = I.mat('Old gold', (166, 122, 70), .7), I.mat('Old gold edge', (136, 97, 55), .74), I.mat('Old gold bore', (116, 82, 48), .75)
lit, seat = I.mat('Old gold worn', (192, 150, 92), .66), I.mat('Old gold dirt', (84, 58, 38), .85)
red = [I.mat('Blood stone '+n, c, .7) for n, c in (('light', (128, 46, 42)), ('mid', (106, 34, 34)), ('deep', (78, 26, 28)))]
# the shoulders swell into the head
band(I, gold, side, bore, [(0, 6.2), (30, 5.8), (62, 4.6), (180, 3.3)], [(0, 13.9), (30, 14.3), (62, 13.6), (180, 12.7)], n=14, cham=1.0, lit=lit)
def cush(a, b, z, c=.42): return [(x*a, y*b, z) for x, y in ((1, -c), (1, c), (c+.18, 1), (-c-.18, 1), (-1, c), (-1, -c), (-c-.18, -1), (c+.18, -1))]
H = I.part('Head')
H.loft([cush(7.0, 5.4, 11.6), cush(8.5, 7.1, 13.4), cush(8.9, 7.5, 14.6), cush(8.9, 7.5, 15.8), cush(8.3, 6.9, 16.5), cush(6.9, 5.5, 16.5), cush(6.6, 5.2, 15.5)],
       lambda i, j: [side, gold, lit if j in (5, 6, 7) else gold, lit, gold, seat][i], (seat, seat))
S = I.part('Seal')
S.loft([cush(6.75, 5.35, 15.0), cush(6.7, 5.3, 16.5), cush(5.6, 4.3, 17.5)], lambda i, j: red[2] if i == 0 else [red[1], red[1], red[2], red[1], red[0], red[0], red[0], red[1]][j], (red[2], red[1]))
I.save()
