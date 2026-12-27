"""I33 whistle: the tip of a cow's horn, cut open at the side, on a looped cord. Grip centre at 0, mouth end up."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/tools'))
from isle_tools import *
it = Tool('I33')
P = [(-20, 0, 74, 9.5), (-16, 0, 60, 13), (-10, 0, 44, 15.5), (-4, 0, 24, 18), (0, 0, 2, 20), (1, 0, -22, 21.5), (-2, 0, -46, 23), (-7, 0, -62, 23.5)]
col = ['Horn deep', 'Horn dark', 'Horn dark', 'Horn mid', 'Horn', 'Horn light', 'Horn']
V, F = [], []
R = tube_rings(P, 8, .25, [1, .96, 1.03, .97, 1, .95, 1.02, .98])
for r in R: V += r
# side 0 faces the front; between rows 1 and 2 the window is cut, a notch down to the bore
for i in range(7):
    for k in range(8):
        a, b, c, d = i*8+k, i*8+(k+1) % 8, i*8+8+(k+1) % 8, i*8+8+k
        front = sum(V[j][1] for j in (a, b, c, d)) < -30 and k == min(range(8), key=lambda q: V[i*8+q][1]+V[i*8+(q+1) % 8][1])
        if i == 2 and front:
            m = [Vector(V[j]) for j in (a, b, c, d)]; s = len(V)
            hi = m[0].lerp(m[3], .1), m[1].lerp(m[2], .1); lo = m[0].lerp(m[3], .62), m[1].lerp(m[2], .62); low = m[0].lerp(m[3], .97), m[1].lerp(m[2], .97)
            V += [tuple(p) for p in (hi[0].lerp(hi[1], .08), hi[0].lerp(hi[1], .92), lo[0].lerp(lo[1], .92)+Vector((0, 11, 0)), lo[0].lerp(lo[1], .08)+Vector((0, 11, 0)), low[1].lerp(low[0], .08), low[0].lerp(low[1], .08))]
            p, q, u, w, x, y = range(s, s+6)
            F += [((a, b, q, p), 'Horn dark'), ((b, c, x, q), 'Horn dark'), ((c, d, y, x), 'Horn dark'), ((d, a, p, y), 'Horn dark'),
                  ((p, q, u, w), 'Horn deep'), ((w, u, x, y), 'Horn light'), ((q, x, u), 'Horn deep'), ((p, w, y), 'Horn deep')]
            continue
        F.append(((a, b, c, d), col[i] if (k + i) % 5 else col[max(i-1, 0)]))
F.append((tuple(range(8))[::-1], 'Horn deep')); n = 56
# the wide end is sawn off and hollow
rim = Vector((-7, 0, -62)); e = len(V); V += [tuple(rim + (Vector(V[n+k])-rim)*.66) for k in range(8)]; V += [tuple(rim + (Vector(V[n+k])-rim)*.5 + Vector((4, 0, 17))) for k in range(8)]
for k in range(8):
    j = (k+1) % 8; F += [((n+k, n+j, e+j, e+k), 'Horn light'), ((e+k, e+j, e+8+j, e+8+k), 'Horn dark')]
F.append((tuple(range(e+8, e+16)), 'Horn deep'))
it.part('horn', V, F)
tube(it, 'cord ring', [(1, 0, -14, 21), (1, 0, -17, 25), (.8, 0, -23, 25.5), (.4, 0, -26, 23.5), (0, 0, -29, 25.8), (-.6, 0, -35, 25.8), (-1, 0, -38, 22)], lambda i, k: 'Leather seam' if i in (3,) else 'Leather', 8)
loop = [(20, -10, -27), (38, -13, -42), (56, -12, -74), (62, -7, -112), (49, 0, -146), (26, 7, -154), (9, 11, -136), (8, 13, -106), (15, 14, -74), (20, 12, -48), (19, 10, -32)]
tube(it, 'cord', [(*p, 5.2) for p in spline(loop, 21)], lambda i, k: 'Leather edge' if (i+k) % 5 == 0 else 'Leather', 5)
tube(it, 'knot', [(26, 0, -24, 6), (30, -1, -30, 10.5), (34, -2, -38, 10), (37, -3, -44, 6)], 'Leather', 6)
it.save()
