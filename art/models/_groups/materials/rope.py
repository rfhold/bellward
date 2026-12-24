"""Rope coils: strands laid round a torus, plus a strap binding.
Mesh lines follow the strands, so each groove is a true diagonal cut and the tube keeps long flat facets."""
from forge import *

def coil(P, path, r, strands, lobes, sides, cuts, body, dark, groove, phase=0, dip=.86, roll=0):
    """path(phi) -> ring radius, height, tube scale; phi runs from the front to the right.
    lobes: strands crossed in one trip round the tube. cuts: crown points per strand. groove(k, a) -> width share, 0..1."""
    w = cuts + 2; rows, W = [], []
    for i in range(sides):
        a = math.tau*(i + roll)/sides; row = []
        for k in range(strands):
            g = max(.004, groove(k, a)); W.append(g); deep = 1 - (1-dip)*min(1, g/.1)
            for u, d in [(-g/2, deep), (g/2, deep)] + [(g/2 + (1-g)*q/(cuts+1), 1) for q in range(1, cuts+1)]:
                p = math.tau*(k + u + phase + lobes*i/sides)/strands
                R, z, s = path(p % math.tau); q = R + r*s*d*math.cos(a - math.pi/2)
                row.append(P.v((q*math.sin(p), -q*math.cos(p), z + r*s*d*math.sin(a - math.pi/2))))
        rows.append(row)
    rows.append(rows[0][lobes*w:] + rows[0][:lobes*w])
    P.loft(rows, lambda i, j: dark if j % w == 0 and W[i*strands + j//w] > .02 else body)

def stack(o, z0, z1, n=5):
    """Closed path hugging a stack of coils from tube centre height z0 to z1."""
    A = [math.pi*i/n for i in range(n+1)]
    return [(o*math.cos(a), z0 - o*math.sin(a)) for a in A] + [(-o*math.cos(a), z1 + o*math.sin(a)) for a in A]

def binding(P, phi, R, loop, prof, lean=0):
    """prof: (across, out, material) points across the strap."""
    n = len(loop); rings = []
    for i, (a, z) in enumerate(loop):
        p, q = loop[i-1], loop[(i+1) % n]; tx, tz = q[0]-p[0], q[1]-p[1]; l = math.hypot(tx, tz); nx, nz = -tz/l, tx/l
        row = []
        for u, h, _ in prof:
            rad = R + a + nx*h; row.append((rad*math.sin(phi) + u*math.cos(phi), -rad*math.cos(phi) + u*math.sin(phi), z + nz*h))
        rings.append(row)
    P.loft(rings, lambda i, j: prof[j][2], closed=True)
