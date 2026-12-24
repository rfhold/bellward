"""P08 amethyst signet: kite frame and cut stone, leaning toward the front above an open band."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/jewelry"))
from rings import *

I = Item('P08', 'P08 Amethyst signet')
gold, side, bore = I.mat('Copper gold', (190, 134, 84)), I.mat('Copper gold edge', (164, 111, 68)), I.mat('Copper gold bore', (142, 94, 56))
lit, seat = I.mat('Copper gold rim', (208, 152, 100)), I.mat('Copper gold shadow', (112, 72, 46))
g = [I.mat('Amethyst '+n, c) for n, c in (('light', (172, 112, 184)), ('mid', (156, 98, 170)), ('deep', (130, 80, 146)), ('dark', (116, 68, 132)))]
band(I, gold, side, bore, [(0, 3.7), (52, 3.4), (180, 3.1)], [(0, 12.9), (180, 12.5)], cham=.7, lit=lit)
LEAN = 24
M = Matrix.Translation((0, -.6, 14.4)) @ Matrix.Rotation(rad(LEAN), 4, 'X')
K = [(0, 7.2), (6.5, .7), (0, -9.0), (-6.5, .7)]
def kite(s, z, c=.05):
    """Kite with small cut corners."""
    q = [(x*s, .3+(y-.3)*s) for x, y in K]; out = []
    for i, p in enumerate(q):
        for o in (q[i-1], q[(i+1) % 4]): out.append((p[0]+(o[0]-p[0])*c, p[1]+(o[1]-p[1])*c, z))
    return out
F = I.part('Kite frame'); F.M = M
F.loft([kite(.58, -2.3), kite(.95, -.5), kite(1, .3), kite(1, 1.0), kite(.93, 1.5), kite(.77, 1.5), kite(.75, .7)],
       lambda i, j: [seat, side, gold, lit, lit, seat][i], (seat, seat))
G = I.part('Amethyst'); G.M = M
q = lambda s, z: [(x*s, .3+(y-.3)*s, z) for x, y in K]
G.loft([q(.755, .5), q(.755, 1.3), [(0, .7, 4.6)]], lambda i, j: g[3] if i == 0 else [g[1], g[3], g[2], g[0]][j], (g[3], None))
I.save()
