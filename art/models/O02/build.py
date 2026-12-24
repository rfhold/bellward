"""O02 leaf cape: closed capelet of large creased leaves in three tiers; the front centre leaf hangs from the clasp and covers the closure."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/cloth'))
from cape import *
S = Scene('O02', (.001, .001, .001), 0, 0, [
    ('Leaf', (102, 114, 74), .88), ('Leaf light', (116, 128, 85), .88), ('Leaf edge', (72, 82, 50), .9), ('Leaf backing', (52, 60, 38), .94),
    ('Brass', (190, 140, 74), .66), ('Brass light', (208, 160, 94), .62)])
F = table([(-1462, (190, 161, 161, 180, 36)), (-1425, (216, 182, 168, 180, 32)), (-1385, (243, 200, 178, 180, 25)), (-1300, (278, 220, 197, 180, 15)), (-1200, (303, 232, 215, 180, 8)),
           (-1100, (322, 238, 232, 180, 2)), (-1000, (338, 240, 246, 180, 0)), (-900, (350, 240, 256, 180, 0))])
drape(S, 'Backing', [1462, 1385, 1300, 1190, 1070], 8, [0] * 9, lambda h: 0, ('Leaf backing', 'Leaf backing', 'Leaf backing', 'Leaf backing'), None, 0, form=F)
M, N = ('Leaf', 'Leaf light', 'Leaf edge'), ('Leaf light', 'Leaf', 'Leaf edge')
WIDE = ((0, .96), (.30, 1), (.55, .84), (.80, .46), (1, .03))
def pair(name, phi, *a, lean=0, prof=None, tuck=1):
    leaf(S, name + '.L', phi, *a, F, M, lean=lean, prof=prof, tuck=tuck); leaf(S, name + '.R', -phi, *a, F, N, lean=-lean, prof=prof, tuck=tuck)
# lowest tier
pair('Low leaf side', 106, 142, 1290, 985, 3); pair('Low leaf rear side', 69, 132, 1290, 975, 11); pair('Low leaf front', 146, 146, 1330, 938, 12)
pair('Low leaf rear', 34, 128, 1290, 950, 3); leaf(S, 'Low leaf rear centre', 0, 106, 1290, 925, 13, F, M)
leaf(S, 'Front centre leaf', 180, 122, 1405, 925, 24, F, N, crease=14)
# middle tier
pair('Middle leaf side', 101, 262, 1335, 1135, 20, prof=WIDE); pair('Middle leaf rear', 47, 170, 1325, 1120, 27); leaf(S, 'Middle leaf centre', 0, 128, 1325, 1062, 36, F, M)
pair('Clasp leaf', 173, 84, 1408, 1150, 38, lean=-30, prof=((0, .35), (.20, .72), (.45, 1), (.68, .86), (.86, .48), (1, .035)))
# shoulder tier
pair('Shoulder leaf', 108, 262, 1448, 1272, 34, prof=WIDE, tuck=.1); pair('Shoulder leaf rear', 31, 168, 1450, 1242, 42, prof=WIDE, tuck=.15)
collar(S, ('Leaf backing', 'Leaf light', 'Leaf', 'Leaf', 'Leaf edge', 'Leaf edge', 'Leaf edge', 'Leaf backing'), 6, .9, n=9)
ring(S, 1410, -254, 64, 47, 26, ('Brass', 'Brass light', 'Brass light', 'Brass', 'Brass', 'Brass'), n=14)
S.finish()
