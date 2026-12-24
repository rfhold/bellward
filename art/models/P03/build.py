"""P03 leaf band: two veined leaves lap across the top of a green band."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/jewelry"))
from rings import *

I = Item('P03', 'P03 Leaf band')
top, rim, shade, vein = I.mat('Leaf metal', (148, 158, 122)), I.mat('Leaf rim', (168, 178, 139)), I.mat('Leaf shadow', (84, 94, 66)), I.mat('Leaf vein', (174, 184, 145))
body, side, bore = I.mat('Green band', (128, 138, 102)), I.mat('Green band edge', (112, 122, 88)), I.mat('Green band bore', (92, 101, 70))
band(I, body, side, bore, [(0, 3.3), (180, 3.1)], [(0, 12.3), (180, 12.4)], cham=.6, lit=top)
A = I.part('Large leaf')
leaf(A, [(-92, -2.7, -92, -.6, -92, 2.7, -.1), (-68, -3.6, -68, -1.2, -68, 3.6, .5), (-46, -3.9, -46, -.8, -46, 3.9, 1), (-28, -4.0, -26, .2, -26, 3.95, 1),
         (-15, -3.7, -13, 1.2, -12, 4.0, 1), (-6, -2.2, -4, 2.2, -3, 4.0, 1), (0, .3, 1, 3.0, 3, 4.0, 1), (4, 3.0, 4.6, 3.4, 5, 3.8, .95)], 12.4, 1.6, top, rim, shade, vein, rw=.45, vw=.2, wall=side, near=3)
B = I.part('Small leaf')
leaf(B, [(-14, -3.9, -14, -3.4, -14, -2.9, .8), (-3, -4.0, -4, -2.4, -5, -.6, 1), (11, -4.0, 10, -1.1, 7, 2.2, 1), (25, -3.85, 23, .3, 20, 3.9, 1),
         (36, -2.8, 34, 1.5, 32, 3.95, 1), (43, -.7, 41.5, 2.5, 40, 3.95, 1), (47, 2.0, 47, 2.9, 47, 3.8, .85)], 12.35, .85, top, rim, shade, vein, rw=.45, vw=.2, wall=side, near=2)
I.save()
