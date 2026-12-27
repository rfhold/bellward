"""P10 moonclaw ring: a pale claw bent once round the finger; its point crosses the root and stands off a little."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/jewelry"))
from rings import *
from rare_kit import *

I = Rare('P10', 'P10 Moonclaw ring')
lit, face, side, bore = (I.mat('Pale metal '+n, c, .68) for n, c in (('light', (204, 199, 187)), ('face', (180, 175, 165)), ('side', (150, 145, 138)), ('bore', (130, 125, 120))))
dark, darkl, root = I.mat('Claw point', (96, 91, 88), .7), I.mat('Claw point light', (122, 116, 110), .7), I.mat('Claw root', (134, 124, 110), .82)
# angle, y, half width, thickness, lift: broad and thick at the root, thin at the point
P = I.part('Claw'); n = 34; rings = []
T = lambda q, u: interp(q, u)
for i in range(n+1):
    u = i/n; a = 40-432*u
    w = T([(0, 2.9), (.05, 3.7), (.16, 4.5), (.4, 3.7), (.7, 2.9), (.88, 2.2), (.96, 1.3), (1, .35)], u); t = T([(0, 2.9), (.05, 3.7), (.16, 4.5), (.4, 3.5), (.7, 2.8), (.88, 2.6), (.96, 1.7), (1, .5)], u)
    y = T([(0, 2.2), (.16, 1.7), (.5, .2), (.72, -.9), (.84, -4.2), (.9, -5.0), (1, -5.4)], u); lift = T([(0, 0), (.84, 0), (.92, 1.6), (1, 5.4)], u)
    rings.append([wrap(a, y+v*w, HOLE+lift+t*h) for v, h in ((-.62, 0), (-1, .30), (-.60, .82), (0, 1), (.60, .82), (1, .30), (.62, 0))])
row = [side, face, lit, lit, face, side, bore]
def hue(i, j):
    if i >= n-5: return darkl if j in (2, 3) else dark
    if i < 2: return root
    return row[j]
P.loft(rings, hue, (root, dark), smooth=(6,))
# two shallow cuts across the back, as claws show them near the root
for k, a in enumerate((8, -3)):
    G = I.part(f'Growth ridge {k+1}'); w, t = 4.55, 4.35
    G.loft([[wrap(a+d, 1.65+v*w*(1.03+e), HOLE+.4+(t+e*4)*h) for v, h in ((-1, .22), (-1.0, .34), (-.60, .84), (0, 1.02), (.60, .84), (1.0, .34), (1, .22), (0, .2))] for d, e in ((2.6, 0), (1.2, .05), (-1.2, .05), (-2.6, 0))], lambda i, j: root, (root, root))
I.save()
