"""E01 knotwood staff: three branches woven into an open knot above a wrapped shaft."""
import sys, pathlib, math
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/staves'))
from family import *
it = Item('E01', 180, 535, SHEET)
# centre lines, (x, depth, row, radius); traced over the crown in 02.15.jpg
# Depth swings front to back along each branch, so every crossing is a real over or under.
LOOP = [(182,-6,368,8.6),(181,-12,342,9.8),(186,-22,314,10.6),(201,-29,290,11.2),(219,-25,274,11.2),(232.5,-12,258,11.2),(230.5,-3,242,11),
        (212,-12,235,11),(191,-22,245.5,11.3),(169,-29,259,11.4),(151,-32,271,11.4),(141.5,-28,287,11.4),(145,-15,307,11),(153,-3,328,10.4),(160,3,348,9.4),(164,5,368,8.6)]
ARCH = [(174,10,368,7.4),(168,10,338,8.6),(163,9,308,9.5),(160,3,282,10),(163,-6,262,10.2),(174,-16,242,10.8),(189,-19,227,11),(204,-5,219,11),
        (218,11,221.5,11),(228,25,236,11),(229,32,256,11.2),(224,31,277,11.4),(213,20,300,11.4),(202,7,325,10.6),(195,-1,348,9.4),(192,-3,368,8.6)]
COIL = [(172,8,368,7),(166,12,340,8.8),(155,11,313,10),(142,4,290,10.8),(132,-6,269,11.2),(129,-15,251,11.4),(135,-21,236.5,11.3),(147,-22,228.5,11),(163,-14,226.5,10.8),
        (180,-1,229,10.2),(193,11,233,9.1),(204,21,234.5,8.3),(213,32,230.5,8.1),(214.5,36,220.5,8.2),(205,33,211.5,9.2),(191,23,208.5,10.9),(174,10,209,11.4),(157,1,213.5,11.3),(143,5,224,10.8),
        (137,18,238,10.6),(144,30,252,10.6),(160,34,261,10.6),(179,30,266,10.4),(196,25,275,10),(208,22,289,9),(212,20,301,6)]
S = [spline([(x, y * .87, z + (3.1 if z < 215 else 0), r * (1.1 if z < 325 else 1)) for x, y, z, r in c], 10.4) for c in (LOOP, ARCH, COIL)]
base = [[p for p in s] for s in S]
arc = 3.4   # samples along one strand that count as neighbours
for _ in range(150):
    push = [[Vector((0, 0, 0)) for _ in s] for s in S]
    for a in range(3):
        for b in range(a, 3):
            for i, p in enumerate(S[a]):
                for j, q in enumerate(S[b]):
                    if a == b and j - i < arc: continue
                    if p[2] > 318 and q[2] > 318 or b == 2 and j > len(S[2]) - 6 and a == 1: continue
                    d = Vector(p[:3]) - Vector(q[:3]); need = p[3] + q[3] + (1.6 if a == b else -4.5) - d.length
                    if need > 0:
                        e = Vector((d.x * .25, d.y or .01, d.z * .25)).normalized() * need * .25
                        push[a][i] += e; push[b][j] -= e
    for a in range(3):
        n = len(S[a]); Q = []
        for i, p in enumerate(S[a]):
            v = Vector(p[:3]) + push[a][i]
            if 0 < i < n - 1:
                avg = sum((push[a][k] for k in (i - 1, i + 1)), Vector()) / 2; v += avg * .5
            o = base[a][i]
            v = Vector((v.x + (o[0] - v.x) * .10, v.y + (o[1] - v.y) * .02, v.z + (o[2] - v.z) * .10))
            Q.append((v.x, max(-28, min(31, v.y)), v.z, p[3]) if 0 < i < n - 1 else o)
        S[a] = Q
worst = sorted((round(math.dist(p[:3], q[:3]) - p[3] - q[3], 1), a, b, round(p[0]), round(p[2])) for a in range(3) for b in range(a, 3)
               for i, p in enumerate(S[a]) for j, q in enumerate(S[b]) if (a != b or j - i > arc) and min(p[2], q[2]) < 322)
print('CLEAR', worst[:12])
print('TURN', [max(round(math.degrees((Vector(s[i+1][:3]) - Vector(s[i][:3])).angle(Vector(s[i][:3]) - Vector(s[i-1][:3]))), 0) for i in range(1, len(s)-1)) for s in S])
for n, s, tw, sh in zip(('front loop', 'arch branch', 'coil branch'), S, (1.1, -.9, 1.6), ((1, 1.04, .97, 1, 1.03, .96, 1), (1.03, .96, 1, 1.04, .98, 1, .98), (.98, 1.03, 1, .97, 1.04, 1, 1))):
    it.loft(n, tube_rings(s, 7, tw, sh), [('Wood', 'Wood', 'Wood light', 'Wood', 'Wood', 'Wood shade', 'Wood')] * len(s), 'Wood dark')
B, BG = 'Brass', 'Brass groove'
rows = [(360, 18, 'Brass light'), (362.2, 20, B), (370, 20, BG), (372.5, 18, BG), (375, 18, BG), (377.2, 20, B), (388, 20, BG), (391, 17, BG)]
rows += wrap(391.5, 664, 16.4, [403, 428, 456, 490, 511, 531, 554, 578, 602, 641], seed=3)
rows += [(664.3, 17.2, 'Leather'), (677, 17.2, 'Leather seam'), (677.3, 15.9, 'Wood'), (860, 16.4, 'Wood'), (1066.7, 16.2, BG),
         (1067, 18, 'Brass light'), (1069.5, 19.5, B), (1079.5, 19.5, BG), (1087, 15.5, BG)]
it.lathe('shaft', rows, cap=BG)
it.save()
