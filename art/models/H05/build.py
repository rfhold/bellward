"""H05 adamant shield. Frame: concept pixels, x from the centre line, z from the top (910 tall), y as in the side view."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/shields'))
from lib import *

GRIP = (0, 0, 588)
I = Item('H05', .64/910, (0, 562, GRIP[2]))
rim, hi, lip = I.mat('Adamant plum', (112, 83, 115), .72), I.mat('Adamant edge', (150, 116, 156), .6), I.mat('Adamant shadow', (62, 46, 65), .85)
dark, star, ridge = I.mat('Adamant panel', (62, 49, 67), .85), I.mat('Adamant star', (146, 105, 155), .65), I.mat('Adamant star edge', (190, 152, 199), .55)
deep = I.mat('Adamant star shade', (120, 85, 130), .7)
leather, mount = I.mat('Strap leather', (112, 78, 70), .85), I.mat('Strap mount', (74, 57, 66), .8)

OCT = [(-155, 0), (158, 0), (421, 266), (421, 633), (149, 910), (-150, 910), (-421, 633), (-421, 266)]
C = (1, 436)
R = I.part('Rim')
R.sweep(OCT, [(37, 614), (7, 603), (0, 597), (0, 556), (11, 538.5), (14, 536.5), (36, 520), (40, 519), (45, 526), (45, 604)],
        [rim, rim, rim, rim, hi, rim, hi, lip, lip, rim])

# domed panel tucked into the rim
DOME = [(0, 470), (.25, 473), (.5, 484), (.75, 503), (1, 530)]
EDGE = inset(OCT, 38)
def ring(t, dy=0): return [(C[0]+(x-C[0])*t, interp(DOME, t)+dy, C[1]+(z-C[1])*t) for x, z in EDGE]
def gauge(x, z):
    """0 at the centre, 1 on the panel edge."""
    best = 0
    for i, p in enumerate(EDGE):
        a = EDGE[i-1]; nx, nz = p[1]-a[1], a[0]-p[0]
        best = max(best, ((x-C[0])*nx + (z-C[1])*nz) / ((p[0]-C[0])*nx + (p[1]-C[1])*nz))
    return best
panel = lambda x, z: interp(DOME, gauge(x, z))
T = 13
P = I.part('Panel')
ts = (.02, .25, .5, .75, 1)
P.loft([ring(t, T) for t in ts] + [ring(t) for t in ts[::-1]], dark, (dark, dark), smooth=(0, 1, 2, 3, 5, 6, 7, 8))

# four-ray star: raised ridges fall to thin edges that follow the dome
tips = [(1, 61), (363, 437), (1, 845), (-362, 437)]
val = [(-71, 363), (72, 363), (73, 508), (-71, 508)]
apex = (1, 403, 436)
S = I.part('Star')
def ray(part, top, bot, m, tip, a, b, root, ya, ytip, yroot, steps, bow):
    """One ray as columns (edge a, ridge, edge b) from root to tip."""
    cols = []
    for i in range(steps+1):
        t = i/steps; q = []
        for s, y0 in ((a, ya), (root, yroot), (b, ya)):
            x, z = lerp(s, tip, t); y = y0 + (ytip-y0)*t - (bow*4*t*(1-t) if s is root else 0)
            q.append((x, y if s is root else min(y, panel(x, z)-6), z))
        cols.append(q)
    return cols
top_c = S.v(apex); bot_c = S.v((1, panel(1, 436)+7, 436))
VT = [S.v((x, 446, z)) for x, z in val]; VB = [S.v((x, panel(x, z)+5, z)) for x, z in val]
ridges = []
for k, tip in enumerate(tips):
    a, b = k, (k+1) % 4
    ma, mb_ = [(star, deep), (star, deep), (deep, star), (deep, star)][k]
    cols = ray(S, 0, 0, star, tip, val[a], val[b], (apex[0], apex[2]), 446, 516, 403, 3, 13)
    L, M, N, lb, nb = VT[a], top_c, VT[b], VB[a], VB[b]
    mb = bot_c
    for i, (p, q, r) in enumerate(cols[1:], 1):
        if i == 3:
            t, d = S.v((q[0], 513, q[2])), S.v((q[0], panel(q[0], q[2])+5, q[2]))
            l2 = m2 = n2 = t; lb2 = nb2 = d
        else:
            l2, m2, n2 = S.v(p), S.v(q), S.v(r)
            lb2, nb2 = (S.v((e[0], panel(e[0], e[2])+5, e[2])) for e in (p, r))
        S.f([L, M, m2, l2], ma); S.f([M, N, n2, m2], mb_)
        S.f([L, l2, lb2, lb], ma); S.f([N, nb, nb2, n2], mb_)
        S.f([lb, lb2, nb2, nb], star)
        ridges.append(S.bm.edges.get((M, m2)))
        L, M, N, lb, nb = l2, m2, n2, lb2, nb2
S.f(VB, star)
S.bm.verts.remove(bot_c)
S.ridges.append((ridges, 4.6, ridge))

# lesser rays pass under the main star
Q = I.part('Star lesser rays')
for tip, a, b in (((-231, 202), (-60, 322), (-124, 374)), ((235, 202), (126, 376), (62, 322)),
                  ((236, 673), (62, 552), (126, 498)), ((-235, 673), (-124, 496), (-60, 552))):
    sx, sz = (1 if tip[0] > 0 else -1), (1 if tip[1] > 436 else -1)
    root, inner = (sx*66, 436+sz*68), (sx*34, 436+sz*34)
    r2 = []
    pts = {}
    A, B = Q.v((a[0], 456, a[1])), Q.v((b[0], 456, b[1])); N = Q.v((root[0], 442, root[1])); O = Q.v((inner[0], 452, inner[1]))
    lo = lambda p: Q.v((p[0], panel(*p)+5, p[1]))
    Ab, Bb, Ob = lo(a), lo(b), lo(inner)
    f = .5
    a1, b1, n1 = lerp(a, tip, f), lerp(b, tip, f), lerp(root, tip, f)
    A1, B1, N1 = (Q.v((p[0], y, p[1])) for p, y in ((a1, panel(*a1)-8), (b1, panel(*b1)-8), (n1, 463)))
    A1b, B1b = lo(a1), lo(b1)
    Tt, Tb = Q.v((tip[0], panel(*tip)-6, tip[1])), lo(tip)
    for fc in ([O, A, N], [O, N, B], [A, A1, N1, N], [N, N1, B1, B], [A1, Tt, N1], [N1, Tt, B1],
               [O, Ob, Ab, A], [O, B, Bb, Ob], [A, Ab, A1b, A1], [B, B1, B1b, Bb], [A1, A1b, Tb, Tt], [B1, Tt, Tb, B1b],
               [Ob, Bb, B1b, Tb, A1b, Ab]): Q.f(fc, star)
    r2 += [Q.bm.edges.get((N, N1)), Q.bm.edges.get((N1, Tt))]
    Q.ridges.append((r2, 3.6, ridge))

back = lambda x, z: panel(x, z) + T
straps(I, back, leather, mount, (330, 588), 190, 68, grip_y=549, arm_y=604)
I.save('H05 Adamant Shield')
