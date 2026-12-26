"""Q08 threefold pendant: three red stones side by side in old, dull gold, on a dark cord."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/jewelry"))
from neck import *

# It hangs on the same loop as the sapphire drop, so it sits on everybody the same way.
CORDS['Q08'] = CORDS['Q07']
I = Neck('Q08', 'Q08 Threefold pendant', TILT.get('Q07', 28))
lit, body, deep, edge = [I.mat('Old gold '+n, c) for n, c in (('lit', (176, 142, 86)), ('body', (152, 118, 68)), ('deep', (112, 84, 48)), ('edge', (134, 104, 60)))]
face, light, mid, dark = [I.mat('Red stone '+n, c) for n, c in (('face', (148, 42, 34)), ('light', (172, 58, 44)), ('mid', (124, 33, 29)), ('deep', (90, 24, 25)))]
dye = (92, 66, 54); I.cord(dye, dye); c = I.at(0)[0]
SIX = [(0, 1), (1, .46), (1, -.46), (0, -1), (-1, -.46), (-1, .46)]
six = lambda w, h, y: [(w*x, y, h*z) for x, z in SIX]
TURN, SIDE, LIFT = 27, 57, 18

def stone(name, at, turn, w, h):
    """An upright six-sided stone in a tray with a rim. The upper facets are light, the lower ones deep."""
    M = Matrix.Translation(at) @ Matrix.Rotation(rad(turn), 4, 'Z')
    P = I.part('Setting '+name, None, c, I.tilt); P.M = M
    P.loft([six(w+4, h+4, 7), six(w+6.5, h+7.5, 3), six(w+6.5, h+7.5, -7), six(w+4.5, h+5.5, -10), six(w+.5, h+.5, -10), six(w-1, h-1, -4)],
        lambda i, j: (deep, body if j in (4, 5, 0) else edge, lit if j in (5, 0) else body, lit if j in (5, 0) else body, deep)[i], (deep, deep))
    P = I.part('Stone '+name, None, c, I.tilt); P.M = M
    P.loft([six(w-1.5, h-1.5, -3), six(w-.5, h-.5, -10), six(w*.56, h*.52, -20)],
        lambda i, j: dark if i == 0 else (light, mid, dark, dark, mid, light)[j], (dark, face))

stone('centre', (0, 0, -48), 0, 23, 31)
for s, n in ((-1, 'left'), (1, 'right')): stone(n, (s*SIDE, 17, -48+LIFT), s*TURN, 18, 24)
P = I.part('Bar', None, c, I.tilt)
P.loft([[(x, y-3, z+6), (x, y-3, z-6), (x, y+3, z-6), (x, y+3, z+6)] for x, y, z in ((-SIDE, 18, -48+LIFT), (-24, 2, -46), (24, 2, -46), (SIDE, 18, -48+LIFT))], (body, edge, deep, lit), (deep, deep))
I.collar('Strap centre', 0, 17, 14.5, (lit, body, edge), ends=.8)
for s, n in ((-1, 'left'), (1, 'right')): I.collar('Strap '+n, s*55, 14, 13.5, (body, edge, edge), ends=.8)
I.save()
