"""C01 yew bow. Stations are read from the icon at eight times size: outer edge, inner edge, half depth."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/bows"))
from lib import *

P = lambda S, ox=0: [(a-ox, b, c-ox, d, h*8) for a, b, c, d, h in S]
C = (56, 822)
I = Item('C01', 1.5/199/8, (C[0], 0, C[1]))
wood, tip, collar = I.mat('Yew', (156, 111, 86)), I.mat('Yew tip', (164, 113, 84)), I.mat('Yew dark', (128, 84, 68))
wrap, groove, string = I.mat('Wrap leather', (112, 70, 68)), I.mat('Wrap leather shadow', (92, 56, 56)), I.mat('Bowstring', (186, 147, 108))

g = P([(4, 733, 106, 733, 4.5), (3, 820, 104, 820, 4.7), (6, 912, 110, 912, 4.5)])
R, M = coils(g, 7, wrap, groove, 4, 3)
I.part('Grip', (C[0], 0, C[1])).loft(R, M)

up = P([(28, 775, 96, 775, 3.5), (21, 700, 108, 704, 3.9), (35, 630, 119, 643, 3.9), (64, 563, 141, 590, 3.8), (99, 514, 161, 548, 3.5),
        (148, 438, 212, 476, 3.6), (178, 396, 234, 440, 3.5), (236, 328, 291, 370, 3.3), (298, 262, 350, 305, 3.1), (350, 202, 401, 242, 2.9),
        (393, 142, 441, 172, 2.6), (420, 98, 474, 108, 2.4)])
end = P([(426, 90, 490, 90, 2.9), (431, 62, 490, 62, 2.9), (440, 55, 485, 55, 2.4), (436, 38, 491, 38, 2.9), (437, 20, 490, 20, 2.8), (448, 5, 480, 5, 1.8)])
lo = P([(29, 868, 97, 868, 3.5), (24, 935, 108, 930, 3.9), (42, 1012, 121, 996, 3.9), (76, 1083, 150, 1052, 3.8), (106, 1126, 167, 1092, 3.5),
        (145, 1194, 207, 1152, 3.6), (171, 1226, 232, 1187, 3.5), (232, 1297, 293, 1254, 3.3), (301, 1368, 354, 1325, 3.1), (358, 1430, 406, 1387, 2.9),
        (401, 1487, 445, 1446, 2.6), (425, 1520, 478, 1505, 2.4)])
lend = P([(430, 1530, 486, 1526, 2.6), (434, 1537, 489, 1535, 2.5), (430, 1556, 495, 1556, 2.9), (440, 1576, 488, 1576, 2.6), (452, 1589, 476, 1589, 1.6)])
for name, body, cap, m, piv, w in (
        ('Upper limb', up, end, [collar, collar, collar, tip, tip, tip], (62, 0, 733), P([(80, 520, 166, 572, 4.5), (142, 418, 226, 466, 4.3)])),
        ('Lower limb', lo, lend, [collar, collar, tip, tip, tip], (66, 0, 912), P([(74, 1108, 164, 1060, 4.5), (154, 1212, 221, 1161, 4.3)]))):
    s = smooth_path(body)
    p = I.part(name, piv)
    p.loft([section(x) for x in s + cap], [wood]*(len(s)-1) + m, smooth=True)
    R, M = coils(w, 5, wrap, groove, 4, 3)
    I.part(name + ' wrap', parent=name).loft(R, M)
cord(I.part('String', (471, 0, C[1])), 471, 74, C[1], 1530, 8.5, string)
I.save('C01 Yew Bow')
