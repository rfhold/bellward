"""Keeled hide plates laid on the quads of a garment."""
from cloth import *
def mixq(q, u, v): return Vector(lerp(lerp(q[0], q[1], u), lerp(q[3], q[2], u), v))
def scute(k, q, axis, mats, h=11, rise=9, gap=.07, sink=4, skew=0):
    """One plate on quad q (a, b, c, d); its keel runs from edge ab to edge cd. axis(p): a point inside the body."""
    P = [mixq(q, u, v) for u, v in ((gap, gap), (1 - gap, gap), (1 - gap, 1 - gap), (gap, 1 - gap))]; c = sum(P, Vector()) / 4
    n = (P[2] - P[0]).cross(P[3] - P[1]).normalized(); n = n if n.dot(c - Vector(axis(c))) > 0 else -n
    t = lambda p, d, s: tuple(c + (p - c) * s + n * d); B = [t(p, -sink, 1) for p in P]; M = [t(p, rise * .5, .97) for p in P]
    a, b = mixq(q, .5 + skew, .3), mixq(q, .5 + skew, .84); K = [tuple(a + n * (rise * .6 + h * .7)), tuple(b + n * (rise * .6 + h))]
    k.f(B[::-1], mats[2]);
    for i in range(4): j = (i + 1) % 4; k.f([B[i], B[j], M[j], M[i]], mats[2])
    k.f([M[0], M[1], K[0]], mats[0]); k.f([M[1], M[2], K[1], K[0]], mats[1]); k.f([M[2], M[3], K[1]], mats[1]); k.f([M[3], M[0], K[0], K[1]], mats[0])
def cut(q, nu, nv):
    """Split a quad in nu by nv smaller ones."""
    return [[tuple(mixq(q, u, v)) for u, v in ((i / nu, j / nv), ((i + 1) / nu, j / nv), ((i + 1) / nu, (j + 1) / nv), (i / nu, (j + 1) / nv))] for j in range(nv) for i in range(nu)]
