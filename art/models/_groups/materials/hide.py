"""Hide slabs. Outlines are icon pixels traced from each icon, x right and z down."""
from forge import *

def inset(P, d):
    s = 1 if sum(P[i-1][0]*P[i][1] - P[i][0]*P[i-1][1] for i in range(len(P))) > 0 else -1; out = []
    for i, p in enumerate(P):
        a, b = P[i-1], P[(i+1) % len(P)]
        def nrm(u, v):
            x, z = v[0]-u[0], v[1]-u[1]; l = math.hypot(x, z); return -z/l*s, x/l*s
        n, m = nrm(a, p), nrm(p, b); k = d/max(1 + n[0]*m[0] + n[1]*m[1], .6)
        out.append((p[0] + (n[0]+m[0])*k, p[1] + (n[1]+m[1])*k))
    return out

def slab(tag, name, pts, thick, bumps, face, rim, side, size, w=2.3, wave=.2):
    """bumps: interior points (x, z, height) that break the face into broad planes."""
    I = Item(tag); f, r, s = I.mat(f'{name} face', face, .9), I.mat(f'{name} rim', rim, .85), I.mat(f'{name} side', side, .9)
    P = I.part(name); h = thick/2; n = len(pts)
    ripple = lambda x, z: wave*(math.sin(x*.075 + z*.05) + math.sin(z*.09 - x*.03 + 1))
    lift_ = lambda Q, y: [(x, y + ripple(x, z), -z) for x, z in Q]
    out, inn = pts, inset(pts, w)
    V = P.loft([lift_(inset(pts, w*.8), h), lift_(out, h-1.8), lift_(out, -h+2.9), lift_(inn, -h)], lambda i, j: [s, s, r][i])
    P.fill(V[3], [(x, -z) for x, z, _ in bumps], lambda x, z: -h + ripple(x, -z) - next(q for a, b, q in bumps if abs(a-x)+abs(b+z) < 1e-6), f)
    P.fill(V[0], [(x, -z) for x, z, _ in bumps], lambda x, z: h + ripple(x, -z) + .5*next(q for a, b, q in bumps if abs(a-x)+abs(b+z) < 1e-6), f)
    I.save(name, size, 0)
