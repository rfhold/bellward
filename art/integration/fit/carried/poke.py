"""Blender: count body triangles that come through a worn shape. A triangle counts when the shape lies up to `deep` metres inside it."""
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree
import base


def merge(D, ps):
    P, F, n = [], [], 0
    for x in ps: q = base.posed(D, x); P.append(q); F.append(x["f"] + n); n += len(q)
    return np.concatenate(P), np.concatenate(F)


def tree(p, f): return BVHTree.FromPolygons(p.tolist(), f.tolist())


def pokes(P, F, T, deep=.08, own=None):
    own = own or tree(P, F); a = P[F]; n = np.cross(a[:, 1] - a[:, 0], a[:, 2] - a[:, 0]); l = np.linalg.norm(n, axis=1); ok = l > 1e-8; n[ok] /= l[ok][:, None]; c = a.mean(1); hit = []
    for i in np.where(ok)[0]:
        v = Vector(-n[i]); r = T.ray_cast(Vector(c[i]) + v * 1e-4, v, deep)
        if r[0] is None: continue
        b = own.ray_cast(Vector(c[i]) + v * 1e-4, v, r[3])
        if b[0] is None: hit.append(i)
    return np.array(hit, int)
