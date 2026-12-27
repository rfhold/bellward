"""B06 packfang knife: a wolf's fang as long as a hand, ground on one side, its grip bound in grey fur. Units are mm."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/staves'))
from family import *
PALETTE.update({
    'Fang': ((198, 184, 156), .75), 'Fang light': ((218, 206, 178), .72), 'Fang shade': ((172, 154, 122), .8), 'Fang root': ((142, 118, 86), .85), 'Fang dark': ((112, 90, 64), .88),
    'Fur': ((116, 106, 95), .97), 'Fur light': ((146, 134, 118), .97), 'Fur dark': ((84, 74, 65), .97), 'Fur pale': ((172, 158, 136), .97),
    'Thong': ((84, 54, 40), .92), 'Thong dark': ((56, 37, 29), .94)})
it = Item('B06', 0, 0, .001)
# (x, z, half width, half depth) from root to tip; the inner edge on the left is ground sharp
S = spline([(2, -40, 21, 15), (3, -72, 26, 18), (5, -100, 27, 18), (6, -140, 25.5, 16.5), (3, -185, 22.5, 14), (-6, -230, 18, 11), (-21, -270, 12, 7.5), (-38, -300, 6, 4)], 24)
R = []
for i, (x, z, w, d) in enumerate(S):
    a, b = S[max(i - 1, 0)], S[min(i + 1, len(S) - 1)]; tx, tz = b[0] - a[0], b[1] - a[1]; l = math.hypot(tx, tz); nx, nz = -tz / l, tx / l
    k = min(1, max(0, (-z - 92) / 26))   # ground part starts above the root
    sec = [(-1.0, -.42 * (1 - k)), (-.62 + .1 * k, -.82 + .06 * k), (.05, -1), (.72, -.72), (1, 0), (.72, .72), (.05, 1), (-.62 + .1 * k, .82 - .06 * k), (-1.0, .42 * (1 - k) + .015 * k)]
    sec[0] = (-1.0, -.42 * (1 - k) - .015 * k)
    R.append([(x + nx * w * p, d * q, z + nz * w * p) for p, q in sec])
R.append([(-47, 0, -314)])
def hue(z):
    if z > -78: return ['Fang dark'] * 9
    if z > -108: return ['Fang root', 'Fang root', 'Fang shade', 'Fang root', 'Fang root', 'Fang root', 'Fang shade', 'Fang root', 'Fang dark']
    return ['Fang light', 'Fang', 'Fang', 'Fang shade', 'Fang shade', 'Fang shade', 'Fang', 'Fang light', 'Fang light']
it.loft('Fang', R, [hue(s[1]) for s in S], 'Fang dark')
# fur: three ragged layers, each lying over the one below
def layer(name, z0, z1, r0, r1, seed, a, b):
    g = random.Random(seed); n = 12; V = []
    for z, r, jag in ((z0, r0 - 3, 0), (z0 + 5, r0, 0), ((z0 + z1) / 2, (r0 + r1) / 2 + 1.5, 3), (z1, r1, 9), (z1 - 9, r1 - 7, 2)):
        ring = []
        for k in range(n):
            q = 2 * math.pi * k / n; s = 1 if k % 2 else -1; f = 1 + g.uniform(-.09, .09)
            ring.append((r * f * math.sin(q), -r * .9 * f * math.cos(q), z + s * jag + g.uniform(-1, 1) * jag * .7))
        V.append(ring)
    pick = [[g.choice(a) for _ in range(n)], [g.choice(a) for _ in range(n)], [g.choice(a if k % 3 else b) for k in range(n)], ['Fur dark'] * n]
    it.loft(name, V, pick, 'Fur dark')
G, L, D, W = 'Fur', 'Fur light', 'Fur dark', 'Fur pale'
layer('Fur low', 12, 64, 24, 29, 1, (G, D, G), (L,)); layer('Fur middle', -30, 24, 24, 30.5, 2, (G, G, L), (W,)); layer('Fur top', -78, -18, 25, 31.5, 3, (G, L, D), (W,))
it.lathe('Thong top', [(-82, 27, 'Thong', 21), (-76, 29.5, 'Thong dark', 24, 2), (-73.5, 27, 'Thong', 22, 2), (-71, 29.5, 'Thong', 24, 2), (-64, 27, 'Thong', 23)], 10, cap='Thong dark')
it.lathe('Butt', [(54, 20, 'Fang root', 18), (68, 21, 'Fang shade', 19), (80, 25, 'Fang', 21), (92, 23, 'Fang shade', 19), (99, 14, 'Fang root', 12)], 8, cap='Fang shade')
it.save()
