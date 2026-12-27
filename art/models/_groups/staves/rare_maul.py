"""Heads of the two-handed mauls. Units are mm here: x right, y depth (front negative), z down, grip at 0."""
from family import *
from mathutils.bvhtree import BVHTree

def lump(rows, sides, seed, rough):
    """Rings round the x axis; rows = (x, y, z, half depth, half height)."""
    g = random.Random(seed); R = []
    for x, cy, cz, ry, rz in rows:
        ring = []
        for k in range(sides):
            a = 2 * math.pi * (k + .5) / sides; f = 1 + g.uniform(-rough, rough)
            ring.append((x + g.uniform(-9, 9), cy + ry * f * math.sin(a), cz - rz * f * math.cos(a)))
        R.append(ring)
    return R

def hull(points):
    """Convex block with flat facets, as (verts, faces as index lists, outward normals)."""
    bm = bmesh.new(); vs = [bm.verts.new(p) for p in points]
    r = bmesh.ops.convex_hull(bm, input=vs)
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context='VERTS')
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bmesh.ops.dissolve_limit(bm, angle_limit=.12, verts=bm.verts, edges=bm.edges)
    bmesh.ops.triangulate(bm, faces=bm.faces); bm.normal_update()
    bm.verts.index_update(); V = [tuple(v.co) for v in bm.verts]; F = [([v.index for v in f.verts], f.normal.copy()) for f in bm.faces]; bm.free()
    return V, F

def tree(V, F): return BVHTree.FromPolygons([Vector(v) for v in V], F)

def band(it, name, T, center, across, up, lo, hi, mats, n=16, thick=9, sink=6, slant=0, edge=None):
    """Hide strap laid round a body. `across` is the axis it goes round; it covers lo..hi along that axis."""
    c, u, w = Vector(center), Vector(across).normalized(), Vector(up).normalized(); s = u.cross(w); V, F = [], []
    def out(t, a):
        best = 0; d = w * math.cos(a) + s * math.sin(a)
        for da in (-math.pi / n * .8, 0, math.pi / n * .8):
            e = w * math.cos(a + da) + s * math.sin(a + da); o = c + u * t; hit = T.ray_cast(o + e * 900, -e, 900)
            if hit[0]: best = max(best, (hit[0] - o).length * (math.cos(da) if da else 1))
        return best, d
    for k in range(n):
        a = 2 * math.pi * k / n; sl = slant * math.cos(a + .6)
        r0, d = out(lo + sl, a); r1, _ = out(hi + sl, a); m = (lo + hi) / 2 + sl; rm, _ = out(m, a); rm = max(rm, (r0 + r1) / 2)
        p0, p1, pm = c + u * (lo + sl), c + u * (hi + sl), c + u * m
        V += [tuple(p0 + d * max(r0 - sink, 8)), tuple(p0 + d * (r0 + thick * .7)), tuple(pm + d * (rm + thick)), tuple(p1 + d * (r1 + thick * .7)), tuple(p1 + d * max(r1 - sink, 8))]
    for k in range(n):
        a, b = 5 * k, 5 * ((k + 1) % n)
        F += [((a, a + 1, b + 1, b), edge or mats[1]), ((a + 1, a + 2, b + 2, b + 1), mats[k % 2]), ((a + 2, a + 3, b + 3, b + 2), mats[0]), ((a + 3, a + 4, b + 4, b + 3), edge or mats[1]), ((a + 4, a, b, b + 4), mats[1])]
    return it.part(name, V, F)
