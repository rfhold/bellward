"""Tablets of the island, S06 to S12: the stone of magic.py, with sigils from isle_circles.txt and rims of their own."""
import math, pathlib
import magic
from shapes import NAMES, SIGIL, STONE

for row in (pathlib.Path(__file__).resolve().parent/'isle_circles.txt').read_text().splitlines():
    if row and row[0] != '#':
        name, tag, color, outlines = (v.strip() for v in row.split('|'))
        NAMES[tag] = f'{name} teleport tablet'
        SIGIL[tag] = tuple(bytes.fromhex(color)), [[tuple(map(float, p.split(','))) for p in o.split()] for o in outlines.split(';')]


def rim(base, flip, wide, chips):
    """A rim of shapes.py, turned over or widened. chips: (x, z, reach, depth), broken out toward the middle."""
    outer, face = ([(x*wide, z) for x, z in P] for P in STONE[base])
    W = max(x for x, _ in outer) + min(x for x, _ in outer)
    if flip: outer, face = ([(W - x, z) for x, z in P][::-1] for P in (outer, face))
    mid = W/2, max(z for _, z in outer)/2; out = []
    for P in (outer, face):
        Q = []
        for a, b in zip(P, P[1:] + P[:1]):   # long sides need points to break at
            n = max(1, round(math.dist(a, b)/9)); Q += [(a[0]+(b[0]-a[0])*k/n, a[1]+(b[1]-a[1])*k/n) for k in range(n)] if any(math.dist(((a[0]+b[0])/2, (a[1]+b[1])/2), c[:2]) < math.dist(a, b)/2 + c[2] for c in chips) else [a]
        for x, z, reach, depth in chips:
            for i, p in enumerate(Q):
                k = 1 - math.dist(p, (x, z))/reach
                if k > 0: l = math.dist(p, mid); Q[i] = (p[0] + (mid[0]-p[0])/l*depth*k**.7, p[1] + (mid[1]-p[1])/l*depth*k**.7)
        out.append(Q)
    return tuple(out)


RIM = {
 'S06': ('S04', True, 1.06, [(6, 22, 11, 4.5)]),
 'S07': ('S01', True, .98, [(84, 86, 11, 7)]),
 'S08': ('S05', False, 1.12, [(66, 10, 10, 4), (2, 60, 9, 3.2)]),
 'S09': ('S02', False, .97, [(2, 82, 12, 7), (77, 26, 8, 2.6)]),
 'S10': ('S05', True, 1.08, [(20, 4, 12, 5)]),
 'S11': ('S01', False, .97, [(88, 60, 10, 4), (30, 1.5, 9, 3.6)]),
 'S12': ('S04', False, 1.02, [(4, 78, 11, 5), (70, 3, 9, 3.4)]),
}

def tablet(tag):
    STONE[tag] = rim(*RIM[tag]); magic.stone(tag)
