"""H04 mithril shield. Outline from the icon, scaled to 920 tall; depth from the side view."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/shields'))
from lib import *

I = Item('H04', .88/920, (0, 572, 543))
rim, hi, lip = I.mat('Mithril rim', (161, 174, 153), .7), I.mat('Mithril edge', (208, 217, 199), .6), I.mat('Mithril groove', (96, 114, 100), .85)
upper, lower, inner = I.mat('Mithril light', (186, 196, 176), .68), I.mat('Mithril', (136, 152, 129), .72), I.mat('Mithril back', (112, 124, 106), .85)
leather, mount = I.mat('Strap leather', (128, 88, 70), .85), I.mat('Strap mount', (92, 80, 74), .8)

K = 920/582
half = [(0, 0), (36, 45.5), (72, 79.5), (108, 107.5), (144, 129), (182, 145), (216, 153.5), (252, 155.5), (288, 153.5), (324, 145.5),
        (360, 135), (396, 121), (432, 104.5), (468, 85), (504, 62), (540, 36), (582, 0)]
right = [(x*K, z*K) for z, x in half]
OUT = right + [(-x, z) for x, z in right[-2:0:-1]]
n = len(right)
R = I.part('Rim')
R.sweep(OUT, [(27, 614), (7, 601), (0, 595), (0, 551), (4, 547), (25, 529), (30, 527), (38, 539), (38, 604)],
        [rim, rim, rim, hi, rim, hi, lip, lip, rim])

# four ruled facets: centre ridge to rim, split where the V line meets the edge
E = inset(OUT, 33)
half_e = E[:n]
APEX, TOP, BOT = (0, 409, 423), half_e[0], half_e[-1]
SPLIT = 5
ye = 540
def ridge(t, up):
    """Centre ridge from the apex, bowed slightly forward."""
    z = APEX[2] + ((TOP if up else BOT)[1] - APEX[2])*t
    return (0, APEX[1] + (ye - APEX[1])*(t*.45 + .55*t*t), z)
def grid(side):
    """Columns from the ridge to the edge; every row is a straight ruling."""
    rows = [(ridge(1 - i/SPLIT, True), half_e[i]) for i in range(SPLIT+1)]
    m = n - 1 - SPLIT
    rows += [(ridge(i/m, False), half_e[SPLIT+i]) for i in range(1, m+1)]
    return [[lerp(a, (side*b[0], ye, b[1]), t) for t in (0, .5, 1)] for a, b in rows]
P = I.part('Face'); T = 11
sharp = []
def skin(dy, m1, m2):
    made = {}
    def v(p):
        k = (round(p[0], 2), round(p[2], 2))
        if k not in made: made[k] = P.v((p[0], p[1]+dy, p[2]))
        return made[k]
    loop = {}
    for s in (1, -1):
        G = [[v(p) for p in r] for r in grid(s)]
        for i in range(len(G)-1):
            for c in range(2):
                P.f([G[i][c], G[i][c+1], G[i+1][c+1], G[i+1][c]], m1 if i < SPLIT else m2, True)
        loop[s] = [r[2] for r in G]
        if not dy:
            sharp.extend(P.bm.edges.get((G[i][0], G[i+1][0])) for i in range(len(G)-1) if s == 1)
            sharp.extend(P.bm.edges.get((G[SPLIT][c], G[SPLIT][c+1])) for c in range(2))
    return loop[1] + loop[-1][-2:0:-1]
a, b = skin(0, upper, lower), skin(T, inner, inner)
for i in range(len(a)): P.f([a[i-1], a[i], b[i], b[i-1]], lip)
P.ridges.append((sharp, 5, hi))

def back(x, z):
    """Inner surface depth, by ray against the ruled rows."""
    x = abs(x); G = grid(1); best = ye
    from mathutils.geometry import intersect_ray_tri
    for i in range(len(G)-1):
        a, b, c, d = (Vector(p) for p in (G[i][0], G[i][2], G[i+1][2], G[i+1][0]))
        for t in ((a, b, c), (a, c, d)):
            h = intersect_ray_tri(*t, Vector((0, 1, 0)), Vector((x, 0, z)))
            if h: best = h.y
    return best + T
straps(I, back, leather, mount, (322, 537), 142, 66, grip_y=556, arm_y=606, bw=40, bh=90)
I.save('H04 Mithril Shield')
