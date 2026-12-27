"""G05 dragon book: heavy boards under rows of black scales, held shut by a strap with a claw. Frame as G03."""
import sys, pathlib, random
G = pathlib.Path(__file__).resolve().parents[1] / '_groups'; sys.path.insert(0, str(G / 'shields'))
from books import *
b = Book('G05', .37, 1240, 508, 480, 1022, 1116, 1452, 258, 62, 34,
         {'Cover': (76, 50, 43), 'Cover edge': (100, 68, 56), 'Spine': (70, 47, 41)})
I = b.I
SC = [I.mat('Scale', (70, 66, 65), .75), I.mat('Scale light', (92, 87, 84), .72), I.mat('Scale brown', (80, 69, 61), .78)]
edge, low = I.mat('Scale edge', (112, 104, 97), .7), I.mat('Scale dark', (46, 43, 42), .85)
hide, hided, hidel = I.mat('Hide', (104, 70, 54), .9), I.mat('Hide dark', (70, 47, 38), .92), I.mat('Hide light', (126, 88, 66), .9)
claw, clawl, tip_ = I.mat('Claw', (112, 97, 76), .7), I.mat('Claw light', (150, 132, 102), .68), I.mat('Claw tip', (74, 63, 52), .7)
rnd = random.Random(8)

def scales(front, rows, cols):
    """Rows laid from the bottom up like shingles; odd and even rows are two meshes, so no mesh cuts itself."""
    Y, name, piv = b.side(front); x0, x1, z0, z1 = b.xh + 26, b.xr - 16, 14, 890
    P = [b.I.part(f'{name.split()[0]} scales {k}', name, piv) for k in 'ab']; dz = (z1 - z0) / rows
    for r in range(rows):
        n = cols - r % 2; w = (x1 - x0) / cols; off = w / 2 * (r % 2)
        for c in range(n):
            a, e = x0 + off + c * w + 3, x0 + off + (c + 1) * w - 3; m = (a + e) / 2 + rnd.uniform(-5, 5); t = z0 + r * dz + rnd.uniform(-3, 3); h = dz * 1.20
            if r == rows - 1: h = dz * 1.02
            up = -4 - rnd.uniform(0, 3); dn = -19 - rnd.uniform(0, 5); q = P[r % 2]
            top = [(a, t, up), (m, t, up - 8), (e, t, up), (e, t + h * .56, dn), (m, t + h, dn + 2), (a, t + h * .56, dn)]
            U = [q.v((x, Y(y), z)) for x, z, y in top]; L = [q.v((x, Y(9), z)) for x, z, y in top]; k = q.v((m, Y(dn - 12), t + h * .52))
            hue = rnd.choice((SC[0], SC[0], SC[1], SC[2]))
            for f, mt in (((0, 1, k, 5), hue), ((1, 2, 3, k), hue if rnd.random() < .5 else SC[0]), ((5, k, 4), edge if rnd.random() < .45 else SC[1]), ((k, 3, 4), SC[0])):
                q.f([U[i] if isinstance(i, int) else i for i in f], mt)
            for i in range(6): q.f([U[i], U[(i + 1) % 6], L[(i + 1) % 6], L[i]], low)
            q.f(L[::-1], low)
scales(True, 5, 4); scales(False, 4, 3)

# raised cords under the hide of the spine
xs, D = b.xs, b.D
P = I.part('Spine cords'); path = [((b.xh - 14, -7), (0, -1)), ((xs + 46, -7), (-.35, -1)), ((xs, 37), (-1, -.35)), ((xs, D - 37), (-1, .35)), ((xs + 46, D + 7), (-.35, 1)), ((b.xh - 14, D + 7), (0, 1))]
for z in (170, 460, 750):
    P.loft([[(p[0] + n[0] * o, p[1] + n[1] * o, z + u) for o, u in ((-8, -26), (6, -26), (16, -10), (16, 10), (6, 26), (-8, 26))] for p, n in path], hide, (hide, hide), colmat=[hided, hidel, hide, hided, hided, hided])

# strap from the back over the fore-edge
xr, zc = b.xr, 470; C = I.part('Clasp strap', 'Front cover', b.fp)
path = [((xr - 150, -34), (xr - 150, -4)), ((xr + 4, -34), (xr - 6, 2)), ((xr + 30, -14), (xr + 10, 6)), ((xr + 36, 12), (xr + 14, 16)), ((xr + 36, D - 24), (xr + 14, D - 24)), ((xr + 30, D - 8), (xr + 14, D - 8))]
rings = []
for i, (o, n) in enumerate(path):
    m = lerp(o, n, 9 / math.dist(o, n)); w = 50 + 4 * (i % 2)
    rings.append([(*n, zc + w), (*n, zc - w), (*m, zc - w), (*o, zc - w + 9), (*o, zc + w - 9), (*m, zc + w)])
C.loft(rings, hide, (hide, hided), colmat=[None, None, hidel, None, hided, None])

# the claw lies on the cover, its root sewn into the strap
K = I.part('Clasp claw', 'Front cover', b.fp)
S = [(xr - 78, zc + 2, 40, 36), (xr - 104, zc, 50, 42), (xr - 150, zc - 6, 48, 38), (xr - 206, zc - 6, 41, 34), (xr - 262, zc + 12, 32, 28), (xr - 308, zc + 48, 21, 20), (xr - 334, zc + 86, 10, 10)]
R = []
for i, (x, z, w, d) in enumerate(S):
    p, q = S[max(i - 1, 0)], S[min(i + 1, 6)]; tx, tz = q[0] - p[0], q[1] - p[1]; l = math.hypot(tx, tz); nx, nz = -tz / l, tx / l
    R.append([(x + nx * w * u, -30 - d * .42 - d * v, z + nz * w * u) for u, v in ((-1, -.5), (-1, .2), (-.5, .85), (.1, 1), (.7, .7), (1, .1), (1, -.5))])
K.loft(R, [tip_, claw, clawl, claw, claw, tip_], (tip_, None), colmat=None); t = K.v((xr - 344, -30, zc + 112)); K.bm.verts.ensure_lookup_table()
last = list(K.bm.verts)[-8:-1]
for j in range(7): K.f([last[j], last[(j + 1) % 7], t], tip_)
W = I.part('Claw binding', 'Front cover', b.fp)
for x in (xr - 100, xr - 128): W.loft([[(x + u, y, z) for u, y, z in ((s, -18, zc - 58), (s, -64, zc - 50), (s, -96, zc - 16), (s, -96, zc + 18), (s, -64, zc + 50), (s, -18, zc + 58))] for s in (-9, 9)], hided, (hidel, hidel))
b.I.save('G05 Dragon Book')
