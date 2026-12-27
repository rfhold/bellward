"""Shared bits of the island's tools: tubes along a path and laid cord. Millimetres, z up from the grip centre."""
from tools import *
PALETTE.update({'Hazel': ((150, 108, 72), .85), 'Hazel light': ((172, 128, 88), .8), 'Hazel shade': ((122, 84, 56), .9), 'Hazel cut': ((196, 154, 106), .85), 'Hazel knot': ((92, 62, 44), .9),
                'Cord': ((198, 160, 112), .9), 'Cord shade': ((150, 112, 72), .95), 'Line': ((206, 192, 160), .9),
                'Rope': ((206, 167, 115), .9), 'Rope light': ((222, 186, 134), .9), 'Rope groove': ((150, 112, 72), .95),
                'Horn': ((196, 170, 128), .7), 'Horn light': ((222, 202, 164), .65), 'Horn mid': ((150, 116, 82), .7), 'Horn dark': ((92, 68, 54), .75), 'Horn deep': ((58, 42, 36), .85),
                'Silver': ((184, 184, 190), .55), 'Silver light': ((214, 214, 218), .5), 'Silver shade': ((146, 146, 154), .6), 'Silver deep': ((98, 98, 108), .7)})


def tube(it, name, C, mats, sides=6, twist=0, shape=None, caps=(None, None)):
    """C: (x, y, z, radius); a radius of 0 closes to a point. mats: name or f(row, side)."""
    R = tube_rings(C, sides, twist, shape); R = [[c[:3]] if c[3] == 0 else r for c, r in zip(C, R)]
    rows = [mats if isinstance(mats, str) else [mats(i, k) for k in range(sides)] for i in range(len(R)-1)]
    first = rows[0] if isinstance(rows[0], str) else rows[0][0]
    return it.loft(name, R, rows, caps[0] or first, caps[1] or first)


def laid(it, name, C, strands=3, pitch=30, body='Rope', groove='Rope groove', cut=.78, closed=False, light=None):
    """Rope: strands run round the tube, so each groove is a slanting cut. Path points must be evenly spaced."""
    P = [Vector(c[:3]) for c in C]; n = len(P); k = strands*2; step = (P[1]-P[0]).length
    T = [((P[(i+1) % n]-P[i-1]) if closed else (P[min(i+1, n-1)]-P[max(i-1, 0)])).normalized() for i in range(n)]
    N = T[0].orthogonal().normalized(); F = [N]
    for i in range(1, n): N = T[i-1].rotation_difference(T[i]) @ N; N = (N - T[i]*N.dot(T[i])).normalized(); F.append(N)
    rate = math.tau*step/(pitch*strands); off = 0
    if closed:
        e = T[-1].rotation_difference(T[0]) @ F[-1]; off = math.atan2(F[0].cross(e).dot(T[0]), F[0].dot(e))
        turns = round((rate*n + off)/(math.tau/strands)); rate = (turns*math.tau/strands - off)/n
    V, G = [], []
    for i in range(n):
        B = T[i].cross(F[i])
        for j in range(k):
            a = math.tau*(j//2 + (.36 if j % 2 else -.36))/strands + rate*i; r = C[i][3]
            V.append(tuple(P[i] + (F[i]*math.cos(a) + B*math.sin(a))*r))
    shift = (round((rate*n+off)/(math.tau/strands)) % strands)*2 if closed else 0
    for i in range(n if closed else n-1):
        for j in range(k):
            a, b = i*k + j, i*k + (j+1) % k; q = ((i+1) % n)*k; s = shift if closed and i == n-1 else 0
            c, d = q + (j+1+s) % k, q + (j+s) % k; m = groove if j % 2 else body
            G += [((a, b, c), m), ((a, c, d), m)]
    if not closed: G += [(tuple(range(k))[::-1], groove), (tuple(range((n-1)*k, n*k)), groove)]
    return it.part(name, V, G)
