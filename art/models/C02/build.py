"""C02 bone bow. Stations are read from the icon at eight times size; tines grow out of the limb mesh."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/bows"))
from lib import *

OX = 524
P = lambda S: [(a-OX, b, c-OX, d, h*8, *(8*q for q in y)) for a, b, c, d, h, *y in S]
C = (595-OX, 826)
I = Item('C02', 1.42/202/8, (C[0], 0, C[1]))
bone, band, edge = I.mat('Bone', (229, 209, 180)), I.mat('Horn band', (206, 170, 122)), I.mat('Horn band light', (226, 194, 148))
wrap, groove, string = I.mat('Wrap leather', (112, 70, 68)), I.mat('Wrap leather shadow', (92, 56, 56)), I.mat('Bowstring', (186, 147, 108))

def collar(a, b, d):
    """Rounded band from z a to z b."""
    x0, x1, h = 530, 663, b-a
    return [section(s) for s in P([(x0+12, a, x1-12, a, d-1), (x0, a+h*.26, x1, a+h*.26, d), (x0, a+h*.7, x1, a+h*.7, d), (x0+10, b, x1-10, b, d-.9)])]
R, M = coils(P([(544, 696, 645, 696, 4.7), (543, 826, 643, 826, 4.9), (545, 957, 646, 957, 4.7)]), 8, wrap, groove, 4, 4)
top, bot = collar(641, 696, 6.2), collar(957, 1011, 6.2)
I.part('Grip', (C[0], 0, C[1])).loft(top + R + bot, [edge, band, band, band] + M + [band, edge, band, band])

def limb(name, piv, S, tip, tines):
    """tines: {station index: (rings, tip)}; the branch replaces the outer side between that station and the next."""
    p = I.part(name, piv)
    # finer rings between the tine roots
    px = P(S); fine = smooth_path([q if len(q) == 5 else q[:5] for q in px]); T, at_ = [], {}
    for i in range(len(px)-1):
        at_[i] = len(T); T += [fine[2*i]] if i in tines or i == 0 else fine[2*i:2*i+2]
    T.append(px[-1]); tines = {at_[i]: t for i, t in tines.items()}
    skip = {(i, j) for i in tines for j in (0, 1, 2)}
    V = p.loft([section(s) for s in T], bone, smooth=True, tip=(tip[0]-OX, 0, tip[1]), skip=skip)
    for i, (rings, t) in tines.items():
        loop = V[i][:4] + V[i+1][3::-1]
        for s in P(rings):
            nxt = [p.v(q) for q in section(s)]
            for j in range(8): p.f([loop[j], loop[(j+1) % 8], nxt[(j+1) % 8], nxt[j]], bone, True)
            loop = nxt
        t = p.v((t[0]-OX, t[2]*8, t[1]))
        for j in range(8): p.f([loop[j], loop[(j+1) % 8], t], bone, True)

limb('Upper limb', (598-OX, 0, 668),
     [(553, 668, 644, 668, 4.6), (554, 632, 647, 632, 4.6), (574, 580, 661, 594, 4.6), (592, 528, 684, 552, 4.6), (643, 470, 724, 498, 4.3), (690, 428, 773, 453, 4.1),
      (736, 380, 827, 412, 4.1), (806, 340, 880, 372, 3.8), (868, 298, 934, 322, 3.6), (928, 240, 984, 268, 3.4), (969, 175, 1021, 202, 3.1),
      (990, 114, 1037, 134, 2.7), (994, 62, 1030, 70, 1.9), (989, 30, 1006, 34, 1.0)], (984, 4),
     {3: ([(590, 490, 640, 464, 3.7), (595, 455, 631, 440, 2.7, -.1), (607, 424, 627, 418, 1.6, -.3)], (629, 384, -.5)),
      6: ([(757, 344, 808, 330, 3.3), (775, 312, 809, 303, 2.2, .1), (792, 284, 810, 281, 1.2, .3)], (810, 256, .4))})
limb('Lower limb', (600-OX, 0, 984),
     [(554, 984, 648, 984, 4.6), (556, 1020, 652, 1018, 4.6), (584, 1078, 672, 1070, 4.6), (605, 1132, 702, 1112, 4.6), (658, 1184, 742, 1156, 4.3), (703, 1206, 775, 1186, 4.1),
      (746, 1248, 826, 1222, 4.1), (814, 1296, 880, 1258, 3.8), (872, 1322, 928, 1288, 3.6), (925, 1379, 972, 1339, 3.4), (967, 1434, 1016, 1398, 3.1),
      (990, 1496, 1037, 1474, 2.7), (994, 1552, 1031, 1542, 1.9), (989, 1586, 1006, 1582, 1.0)], (985, 1612),
     {3: ([(615, 1170, 661, 1194, 3.7), (625, 1208, 661, 1219, 2.7, .1), (639, 1240, 660, 1245, 1.6, .3)], (655, 1272, .5)),
      6: ([(763, 1282, 815, 1310, 3.3), (777, 1316, 815, 1330, 2.2, -.1), (793, 1350, 813, 1356, 1.2, -.3)], (809, 1386, -.4))})
cord(I.part('String', (1017-OX, 0, C[1])), 1017-OX, 140, C[1], 1466, 8.2, string)
I.save('C02 Bone Bow')
