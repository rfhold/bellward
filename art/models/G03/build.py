"""G03 clasped book. Icon coordinates are the 87x90 icon enlarged 5.44 times, offset (1000, 500)."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/shields'))
from books import *
b = Book('G03', .37, 1240, 508, 480, 1022, 1116, 1452, 258, 62, 34,
         {'Cover': (92, 74, 85), 'Cover edge': (116, 95, 108), 'Spine': (103, 71, 84)})
b.bands([(592, 626, 658), (838, 868, 899)], 1130, 17)
b.corners(75, 72)
# strap folds over the fore-edge and opens with the front cover
S = b.I.part('Clasp strap', 'Front cover', b.fp)
z0, z1, xr, D = b.fz(705), b.fz(781), b.xr, b.D
path = [((b.fx(1385), -17), (b.fx(1385), 4)), ((xr+14, -17), (xr-6, 4)), ((xr+34, -4), (xr+10, 8)),
        ((xr+38, 12), (xr+14, 16)), ((xr+38, D-24), (xr+14, D-24)), ((xr+32, D-8), (xr+14, D-8))]
rings = []
for o, n in path:
    m = lerp(o, n, 8/math.dist(o, n))
    rings.append([(*n, z1), (*n, z0), (*m, z0), (*o, z0+8), (*o, z1-8), (*m, z1)])
S.loft(rings, 'Brass', ('Brass', 'Brass deep'), colmat=[None, None, 'Brass edge', None, 'Brass deep', None])
C = b.I.part('Clasp disc', 'Front cover', b.fp)
C.lathe(b.p((1358, 742)), [(115, 3), (115, -22), (103, -35), (86, -36), (79, -30), (66, -32)], 20,
        ['Brass deep', 'Brass edge', 'Brass', 'Brass deep', 'Brass'])
b.I.save('G03 Clasped Book')
