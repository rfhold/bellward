"""C03 ancient bow. Stations are read from the icon at eight times size; inlays are slabs through the limb."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/bows"))
from lib import *

OX = 1064
P = lambda S: [(a-OX, b, c-OX, d, h*8) for a, b, c, d, h in S]
C = (1210-OX, 886)
I = Item('C03', 1.42/214/8, (C[0], 0, C[1]))
wood, dark = I.mat('Ancient wood', (128, 85, 68)), I.mat('Ancient wood shadow', (88, 54, 46))
gold, light = I.mat('Horn band', (201, 156, 102)), I.mat('Horn band light', (222, 182, 128))
jade, pale = I.mat('Jade inlay', (156, 188, 164)), I.mat('Inlay sliver', (226, 220, 196))
wrap, groove, string = I.mat('Wrap leather', (112, 70, 68)), I.mat('Wrap leather shadow', (92, 56, 56)), I.mat('Bowstring', (186, 147, 108))
PROF = [(-.66, -1), (-1, -.45), (-1, .45), (-.66, 1), (.62, 1), (1, .45), (1, -.45), (.62, -1)]

def collar(a, b, x0, x1, d):
    h = b-a
    return [section(s) for s in P([(x0+10, a, x1-10, a, d-.8), (x0, a+h*.25, x1, a+h*.25, d), (x0, a+h*.72, x1, a+h*.72, d), (x0+10, b, x1-10, b, d-.8)])]
R, M = coils(P([(1160, 805, 1259, 805, 4.2), (1158, 886, 1260, 886, 4.3), (1160, 969, 1261, 969, 4.2)]), 5, wrap, groove, 4, 3)
I.part('Grip', (C[0], 0, C[1])).loft(collar(742, 805, 1132, 1281, 5.6) + R + collar(969, 1025, 1134, 1282, 5.6),
                                     [light, gold, gold, gold] + M + [gold, light, gold, gold])

def strap(part, pts, d):
    """Bent band over the outer edge; pts = (x, z, half width)."""
    q = [(x-OX, z, w) for x, z, w in pts]; R = []
    for i, (x, z, w) in enumerate(q):
        a, b = q[max(i-1, 0)], q[min(i+1, len(q)-1)]
        tx, tz = b[0]-a[0], b[1]-a[1]; l = math.hypot(tx, tz); nx, nz = -tz/l*w, tx/l*w
        k = 8*(d - (1.1 if i in (0, len(q)-1) else 0))
        R.append([(x+nx*s, k*t, z+nz*s) for s, t in ((-.7, -1), (-1, -.82), (-1, .82), (-.7, 1), (.7, 1), (1, .82), (1, -.82), (.7, -1))])
    part.loft(R, gold, colmat={0: light, 2: light})

def inlay(part, S, body, mats, rise=.55):
    """S = (fractional station, outer fraction, inner fraction); a bevelled slab proud of both faces."""
    R = []
    for t, a, b in S:
        s = at(body, t/(len(body)-1)); p, q = lerp(s[0:2], s[2:4], a), lerp(s[0:2], s[2:4], b); d = s[4]; w = math.hypot(q[0]-p[0], q[1]-p[1])
        e = min(.3, 7/w); r = rise*8
        g = lambda k: lerp(p, q, k)
        R.append([(*x[:1], y, x[1]) for x, y in ((g(e), -d-r), (g(0), -d+3), (g(0), d-3), (g(e), d+r), (g(1-e), d+r), (g(1), d-3), (g(1), -d+3), (g(1-e), -d-r))])
    part.loft(R, mats, colmat={0: dark, 2: dark, 4: light, 6: light})

UP = P([(1158, 772, 1254, 772, 4.0), (1150, 735, 1250, 735, 4.0), (1132, 702, 1247, 700, 4.2), (1092, 660, 1243, 652, 4.5), (1092, 612, 1250, 612, 4.7), (1140, 540, 1272, 566, 4.7),
        (1180, 478, 1303, 532, 4.7), (1228, 418, 1344, 497, 4.6), (1270, 384, 1390, 462, 4.4), (1335, 368, 1442, 424, 4.1), (1402, 334, 1498, 374, 3.7),
        (1465, 290, 1544, 315, 3.2), (1518, 231, 1583, 245, 2.8), (1550, 176, 1606, 185, 2.5), (1568, 140, 1620, 142, 2.4)])
UE = P([(1566, 134, 1637, 134, 3.0), (1569, 119, 1638, 119, 3.0), (1573, 112, 1634, 112, 2.6), (1570, 105, 1638, 105, 3.0), (1572, 90, 1637, 90, 3.0), (1572, 84, 1637, 76, 2.5), (1558, 56, 1622, 40, 2.3), (1537, 34, 1588, 12, 1.8), (1521, 25, 1548, 6, 1.2)])
LO = P([(1158, 995, 1256, 995, 4.0), (1150, 1030, 1251, 1030, 4.0), (1130, 1064, 1249, 1068, 4.2), (1094, 1102, 1250, 1110, 4.5), (1094, 1152, 1258, 1152, 4.7), (1140, 1214, 1282, 1202, 4.7),
        (1184, 1274, 1312, 1240, 4.7), (1230, 1334, 1350, 1268, 4.6), (1282, 1374, 1392, 1294, 4.4), (1352, 1388, 1446, 1326, 4.1), (1428, 1424, 1502, 1366, 3.7),
        (1492, 1476, 1553, 1422, 3.2), (1536, 1530, 1592, 1484, 2.8), (1564, 1576, 1614, 1546, 2.5), (1574, 1592, 1628, 1582, 2.4)])
LE = P([(1573, 1594, 1640, 1590, 3.0), (1575, 1609, 1641, 1607, 3.0), (1579, 1615, 1637, 1614, 2.6), (1576, 1621, 1641, 1621, 3.0), (1578, 1636, 1640, 1636, 3.0), (1584, 1642, 1636, 1644, 2.4), (1578, 1666, 1628, 1674, 2.2), (1562, 1684, 1604, 1700, 1.8), (1549, 1691, 1570, 1704, 1.1)])
JOBS = (('Upper limb', UP, UE, (1505, 14), (1200, 0, 742),
         [(1074, 622, 22), (1088, 620, 27), (1120, 621, 26), (1165, 640, 25), (1208, 672, 22)],
         [(1229, 404, 13), (1242, 400, 20), (1272, 402, 20), (1294, 428, 17), (1310, 456, 13)]),
        ('Lower limb', LO, LE, (1537, 1700), (1200, 0, 1025),
         [(1076, 1130, 22), (1090, 1130, 27), (1125, 1122, 25), (1170, 1106, 21), (1216, 1080, 17)],
         [(1230, 1350, 14), (1244, 1348, 21), (1272, 1338, 21), (1294, 1310, 15), (1312, 1282, 12)]))
for name, body, end, tip, piv, s1, s2 in JOBS:
    s = body[:3] + smooth_path(body[3:])
    I.part(name, piv).loft([section(x, PROF) for x in s + end], [wood]*(len(s)-1) + [gold, light, gold, gold, light, gold] + [wood], smooth=True, tip=(tip[0]-OX, 0, tip[1]))
    inlay(I.part(name + ' inlay', parent=name), [(3.6, .2, .64), (4.5, .2, .66), (5.5, .2, .67), (6.5, .21, .67), (7.6, .22, .64), (8.7, .22, .61), (9.6, .26, .58), (10.4, .31, .57), (11.2, .33, .57), (12.2, .42, .52)], body,
          [jade]*7 + [pale]*2)
    b = I.part(name + ' bands', parent=name); strap(b, s1, 6.0); strap(b, s2, 5.8)
cord(I.part('String', (1616-OX, 0, C[1])), 1616-OX, 112, C[1], 1608, 8.2, string)
I.save('C03 Ancient Bow')
