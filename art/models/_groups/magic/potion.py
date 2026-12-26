"""Potion bottles. Half widths and heights come from the visible pixels of each icon; depth comes from views/1.png.
Icon pixels: x right from the centre, z down, y back."""
import math
from magic import Item, tessellate_polygon, Vector
WOOD = dict(Cork=(162,116,75), Cork_top=(194,149,104), Brass=(211,167,108))
SPEC = {
 'T01': dict(bottom=89, squash=1.04, cork=12.6, collar=14.1,
   path=[(12,19),(12.4,25.5),(14.8,29),(27.6,39.6),(31,43.6),(34.2,52),(34,58.5),(31.5,66.5),(26.2,75.6),(18.5,82.4),(4.5,89)],
   col={'Glass': (152,130,131), 'Liquid': (194,43,49), 'Liquid surface': (192,79,81)}),
 'T02': dict(bottom=88, squash=.95, cork=12, collar=13.5,
   path=[(11.4,19),(12,25.5),(14.2,29),(26.8,39.6),(29.9,43.6),(33.1,52),(32.8,58.5),(30,66.8),(24.4,75.8),(16.6,82.4),(4,88)],
   col={'Glass': (130,146,136), 'Liquid': (102,151,57), 'Liquid surface': (107,159,91)}),
 # No icon to follow: a tall cone that stands on its belt, so that its outline differs from the round ones.
 'T03': dict(bottom=100, high=.185, squash=.92, cork=11.2, collar=12.7, belt=(8, 88.4),
   path=[(10.6,19),(10.9,30),(12.8,37),(19.6,50),(23.8,58.5),(27.3,66),(29.2,70.5),(31.7,76.5),(34.6,87),(34.4,95.5),(30,100)],
   col={'Glass': (150,143,126), 'Liquid': (203,134,38), 'Liquid surface': (217,163,79)}),
}
N = 12

def offset(P, d):
    """Move the right-hand profile inwards by d along its normals."""
    out = []
    for i, p in enumerate(P):
        a, b = P[max(i-1, 0)], P[min(i+1, len(P)-1)]
        dx, dz = b[0]-a[0], b[1]-a[1]
        if i == len(P)-1: dx, dz = -1, 0
        l = math.hypot(dx, dz); out.append((p[0]-dz/l*d, p[1]+dx/l*d))
    return out

def solid(item, name, rings, mats, caps=(None, None), torus=False):
    V, F, R = [], [], []
    for r in rings: R.append(range(len(V), len(V)+len(r))); V += r
    n = len(rings[0]); k = len(R)
    for i in range(k if torus else k-1):
        a, b = R[i], R[(i+1) % k]; m = mats if isinstance(mats, str) else mats[i]
        F += [((a[j-1], a[j], b[j], b[j-1]), m) for j in range(n)]
    for l, m in ((R[0], caps[0]), (R[-1], caps[1])):
        if m: F.append((tuple(l), m))
    item.add(name, V, F, item.col)

def potion(tag):
    S = SPEC[tag]; P = S['path']; q = S['squash']
    it = Item(tag, S.get('high', .16)/S['bottom'], (0, S['bottom']))
    it.col = {**{k.replace('_', ' '): v for k, v in WOOD.items()}, **S['col']}
    ring = lambda r, z, sq=q: [(r*math.sin(t*math.tau/N), -r*math.cos(t*math.tau/N)*sq, z) for t in range(N)]
    B = offset(P, 2.8); B[0] = (B[0][0], 19); L = 4   # node 4 is the liquid line
    neck = lambda r, z: 1 + (q-1)*min(1, max(0, (z-28)/16))
    body = {i: ring(r, z, neck(r, z)) for i, (r, z) in enumerate(B)}; top, low = (0, 1, 2, 3), (L, 5, 7, 8, 9, 10)   # row 6 is left out for broad planes
    r, z = B[L]; solid(it, 'Glass', [body[i] for i in top] + [ring(r-.5, z), ring(r-2, z+1.5)], 'Glass', ('Glass', 'Glass'))
    solid(it, 'Liquid', [body[i] for i in low], ['Liquid surface'] + ['Liquid']*4, ('Liquid surface', 'Liquid'))
    I, O, C = offset(P, 5.6), P, offset(P, 1.1)
    def section(i, s):
        d = 3.7 if i < 2 else 4.2
        return [(s*x, y, z) for (x, z), y in ((I[i], -d), (C[i], -d), (O[i], -d+1.1), (O[i], d-1.1), (C[i], d), (I[i], d))]
    solid(it, 'Hoop', [section(i, 1) for i in range(len(P))] + [section(i, -1) for i in range(len(P)-1, -1, -1)], 'Brass', ('Brass', 'Brass'))
    row, z = S.get('belt', (5, 51)); r = B[row][0]
    solid(it, 'Belt', [ring(r+o, z+h) for o, h in ((-1.8, 0), (2.3, .6), (2.3, 4.8), (-1.8, 5.4))], 'Brass', torus=True)
    c, k = S['collar'], S['cork']
    solid(it, 'Collar', [ring(c-1.8, 22.3, 1), ring(c, 20.6, 1), ring(c, 14.6, 1), ring(c-1.2, 13.2, 1)], ['Cork', 'Cork', 'Cork top'], ('Cork', 'Cork top'))
    solid(it, 'Stopper', [ring(k-.9, 15, 1), ring(k, 3.6, 1), ring(k-1.1, 2, 1)], ['Cork', 'Cork top'], ('Cork', 'Cork top'))
    it.save()
