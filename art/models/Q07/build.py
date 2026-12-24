"""Q07 sapphire drop: cut blue drop hanging free inside a gold hoop."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/jewelry"))
from neck import *

I = Neck('Q07', 'Q07 Sapphire drop', TILT.get('Q07', 28)); lit, body, deep, edge = golds(I)
B = [I.mat('Sapphire '+n, c) for n, c in (('light', (116, 168, 232)), ('mid', (86, 136, 206)), ('deep', (68, 112, 184)))]
col = (122, 82, 60); I.cord(col, col); c = I.at(0)[0]
I.link(c, 17, (lit, body, edge), 40, 20, 8)
H = I.part('Hoop', 'Bail', c); z0, n = -13-67, 20
sec = [(67, -5), (62.5, -9), (55, -9), (50.5, -4), (50.5, 4), (55, 9), (62.5, 9), (67, 5)]
H.loft([[(r*math.sin(k*math.tau/n), y, z0+r*math.cos(k*math.tau/n)) for r, y in sec] for k in range(n)], [body, lit, body, edge, body, edge, body, body], torus=True)
G = I.part('Sapphire', 'Bail', (c.x, c.y, c.z-36)); L, a, b, m = 78, 22.5, 19, 8
r = lambda u, k, ph: [(a*k*math.sin((j+ph)*math.tau/m), -b*k*math.cos((j+ph)*math.tau/m), -L*u) for j in range(m)]
G.loft([[(0, 0, 0)], r(.32, .47, 0), r(.62, .97, 0), r(.77, .98, .5), r(.93, .52, 0), [(0, 0, -L)]], lambda i, j: B[(0, 1, 1, 2, 2)[i]] if j % 2 else B[(1, 0, 0, 1, 2)[i]])
I.save()
