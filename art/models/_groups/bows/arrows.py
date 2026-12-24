"""Bellward arrow family. Each ID passes icon measurements; x is the distance from the centre line, z runs down from the tip."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from lib import *

LENGTH = .88
WOOD, COLLAR = (154, 109, 82), (218, 182, 144)
RING = [(math.cos(a), math.sin(a)) for a in (math.pi + math.tau*i/8 for i in range(8))]   # left edge, front ridge at 2, right edge at 4
FLAT = [(math.cos(a), math.sin(a)) for a in (math.tau*(i+.5)/8 for i in range(8))]

NOCK = [(.89, .46), (.42, .91), (-.42, .91), (-.89, .46), (-.89, -.46), (-.42, -.91), (.42, -.91), (.89, -.46)]   # inner corners set the slot width


def build(tag, metal, head, socket, vane, colors, end=134.4, neck=False):
    """head rows: (edge x, edge z, crease x, crease z, crease y, ridge z, ridge y). socket rows: (radius, z). vane: inner top, outer top, inner bottom, outer bottom z, half width."""
    name = f'{metal} Arrow'; top = .6; u = LENGTH/(end-top)
    I = Item(tag, u, (0, 0, end))
    m, low_m, lip = I.mat(metal, colors['head'], .7), I.mat(f'{metal} shade', tuple(round(c*.86) for c in colors['head']), .75), I.mat(f'{metal} light', colors['lip'], .65)
    wood, collar = I.mat('Arrow wood', WOOD), I.mat('Arrow collar', COLLAR)
    shaft, feather, barb = I.mat(f'{metal} shaft paint', colors['shaft']), I.mat(f'{metal} feather', colors['vane']), I.mat(f'{metal} feather light', colors['barb'])
    it, ot, ib, ob, hw = vane; r = 2.5

    H = I.part('Head')
    rows = [[(-ex, 0, ez), (-cx, -cy, cz), (0, -ry, rz), (cx, -cy, cz), (ex, 0, ez), (cx, cy, cz), (0, ry, rz), (-cx, cy, cz)] for ex, ez, cx, cz, cy, rz, ry in head]
    rows += [[(rad*x, rad*y, z) for x, y in RING] for rad, z in socket]
    apex = max(range(len(head)), key=lambda i: head[i][6])   # facets behind the highest ridge point are shaded
    H.loft([[(p[0]*s, p[1]*s, top+.35) for p in ((-.4, 0), (-.28, -.28), (0, -.4), (.28, -.28), (.4, 0), (.28, .28), (0, .4), (-.28, .28))] for s in (1,)] + rows,
           [m]*(1+apex) + [low_m]*(len(head)-1-apex) + [low_m if neck else m] + [m]*(len(socket)-3) + [lip, m])

    zt = socket[0][1] + 1.5; zc = it - 3.6; zn = end - 5.4
    S = I.part('Shaft')
    S.loft([[(rad*x, rad*y, z) for x, y in FLAT] for rad, z in ((r-.15, zt), (r, zc), (r+.4, zc+.15), (r+.4, zc+2.3), (r, zc+2.45), (r, zn+.6))], [wood, collar, collar, collar, shaft])

    # nock: solid throat, then two prongs; the slot runs along x and holds the string
    N = I.part('Nock'); R = r+.35
    a = [N.v((R*x, R*y, zn)) for x, y in NOCK]; b = [N.v((R*x, R*y, zn+2.2)) for x, y in NOCK]
    for i in range(8): N.f([a[i], a[(i+1) % 8], b[(i+1) % 8], b[i]], shaft)
    N.f(a[::-1], shaft)
    for q in ((0, 1, 2, 3), (4, 5, 6, 7)):
        low = [b[i] for i in q]
        for rad, z in ((R, end-1.1), (R*.8, end)):
            s = .46*R if q[0] == 0 else -.46*R
            hi = [N.v((rad*NOCK[i][0], s if i in (0, 3, 4, 7) else rad*NOCK[i][1], z)) for i in q]
            for i in range(4): N.f([low[i], low[(i+1) % 4], hi[(i+1) % 4], hi[i]], shaft)
            low = hi
        N.f(low, shaft)
    N.f([b[0], b[3], b[4], b[7]], shaft)

    # three feathers at 120 degrees; the front pair is foreshortened to the icon width
    F = I.part('Fletching'); L = hw/math.cos(math.radians(30)); th = .5
    span = ob - ot; bars = [ot, ot+span*.25, ot+span*.25+1.5, ot+span*.57, ot+span*.57+1.5, ob]
    def zat(l, z, i):
        g = (l-r)/(L-r); lift = (ot-it) if i == 0 else (ob-ib) if i == 5 else (ot-it)*.85
        return z - lift*(1-g)
    for ang in (90, 210, 330):
        c, s = math.cos(math.radians(ang)), math.sin(math.radians(ang))
        cols = [(1.35, th), (L-1.1, th*.9), (L, th*.55)]
        P = [[[F.v((l*c - side*t*s, l*s + side*t*c, zat(l, z, i))) for l, t in cols] for i, z in enumerate(bars)] for side in (-1, 1)]
        for g in P:
            for i in range(5):
                for j in range(2): F.f([g[i][j], g[i][j+1], g[i+1][j+1], g[i+1][j]], barb if j or i in (1, 3) else feather)
        A, B = P; rim = [(0, 0), (0, 1), (0, 2)] + [(i, 2) for i in range(1, 6)] + [(5, 1), (5, 0)] + [(i, 0) for i in range(4, 0, -1)]
        for (i, j), (p, q) in zip(rim, rim[1:]+rim[:1]): F.f([A[i][j], A[p][q], B[p][q], B[i][j]], barb)
    I.save(name)
