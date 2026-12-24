"""H03 steel shield. Frame: pixels, 894 tall; hexagon and corner studs from the icon, depth from the side view."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/shields"))
from lib import *

I = Item('H03', .64/894, (0, 545, 558))
rim, hi, lip = I.mat('Steel rim', (126, 122, 120), .7), I.mat('Steel edge', (165, 161, 163), .6), I.mat('Steel shadow', (58, 56, 58), .85)
face, shade, inner = I.mat('Steel face', (124, 120, 119), .72), I.mat('Steel face shade', (94, 91, 91), .74), I.mat('Steel back', (84, 81, 83), .85)
leather, mount = I.mat('Strap leather', (130, 90, 72), .85), I.mat('Strap mount', (82, 72, 74), .8)
K = 894/460
fx = lambda p: ((p[0]-1249.5)*K, (p[1]-10)*K)
OUT = [fx(p) for p in ((1130, 10), (1370, 10), (1491, 273), (1357, 470), (1143, 470), (1008, 273))]
R = I.part('Rim')
R.sweep(OUT, [(88, 634), (10, 630), (0, 614), (0, 550), (10, 538), (14, 535), (80, 521), (85, 520), (95, 534), (95, 626)],
        [rim, rim, rim, rim, hi, rim, hi, lip, lip, rim])

TL, TR, RT, BR, BL, LF = inset(OUT, 86)
C = (0, 388, RT[1]); ye = 540; T = 12
MT, MB = (0, TL[1]), (0, BL[1])
quads = [(MT, TR, RT), (RT, BR, MB), (MB, BL, LF), (LF, TL, MT)]
loop, corner = [], []
for a, b, c in quads:
    corner.append(len(loop))
    loop += ([a, lerp(a, b, .5), b, lerp(b, c, .33), lerp(b, c, .67)] if len(corner) % 2 else
             [a, lerp(a, b, .33), lerp(a, b, .67), b, lerp(b, c, .5)])
DIP = [(0, .5, 1, .67, .33), (0, .5, 1, .67, .33)]*2
DIP = [DIP[0], (0, .33, .67, 1, .5), DIP[0], (0, .33, .67, 1, .5)]
P = I.part('Face')
def skin(dy, tone):
    rows = []
    for t in (.34, .67, 1):
        y = C[1] + (ye-C[1])*(.72*t + .28*t*t) + dy
        rows.append([P.v((x*t, y, C[2]+(z-C[2])*t)) for x, z in loop])
        for i, v in enumerate(rows[-1]): v.co.y += (DIP[i//5][i % 5])*28*t*I.u
    c = P.v((0, C[1]+dy, C[2])); n = len(loop)
    for i in range(n):
        j = (i+1) % n; m = tone[i//5]
        P.f([c, rows[0][i], rows[0][j]], m, True)
        for r, s in zip(rows, rows[1:]): P.f([r[i], s[i], s[j], r[j]], m, True)
    return c, rows
c, rows = skin(0, [shade, shade, face, face]); _, rb = skin(T, [inner]*4)
for i in range(len(loop)): P.f([rows[2][i-1], rows[2][i], rb[2][i], rb[2][i-1]], lip)
creases = [P.bm.edges.get(p) for i in corner for p in ((c, rows[0][i]), (rows[0][i], rows[1][i]), (rows[1][i], rows[2][i]))]
back = back_of(P)
P.creases = creases
V = I.part('Corner rivets')
for x, z, r in ((1146, 43, 13), (1355, 38, 13), (1463, 273, 12), (1348, 440, 12), (1160, 440, 12), (1033, 273, 12)):
    X, Z = fx((x, z)); V.rivet((X, Z), 531, r, hi, 6, h=13)
straps(I, back, leather, mount, (310, 558), 190, 68, grip_y=530, arm_y=590, bw=50, bh=100)
I.save('H03 Steel Shield')
