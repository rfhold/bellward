"""Shared shapes for the raw materials. Built on the tools of _groups/materials. Metres, x right, y back, z up."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'materials'))
from forge import *
import itertools, random
from mathutils import Matrix, noise
from mathutils.bvhtree import BVHTree

V = lambda *p: Vector(p if len(p) > 1 else p[0])
mix = lambda a, b, t: tuple(p + (q-p)*t for p, q in zip(a, b))
shade = lambda c, k: tuple(min(255, max(0, v*k)) for v in c)


def turn(x=0, y=0, z=0):
    return Matrix.Rotation(math.radians(z), 4, 'Z') @ Matrix.Rotation(math.radians(y), 4, 'Y') @ Matrix.Rotation(math.radians(x), 4, 'X')


class Goods:
    """Collects closed shells. Shells that touch go to different meshes, so no mesh cuts itself."""
    def __init__(self, tag, name, seed=1):
        self.item, self.name, self.shells, self.rng = Item(tag), name, [], random.Random(seed)

    def mat(self, name, col, rough=.9):
        return name if name in self.item.mats else self.item.mat(name, col, rough)

    def shades(self, name, col, steps=(1.12, 1, .87), rough=.9):
        return [self.mat(f'{name} {n}', shade(col, k), rough) for n, k in zip(('light', 'mid', 'dark', 'deep'), steps)]

    def add(self, verts, faces, at=None):
        """faces: (vertex numbers, material). Bent faces are split into flat triangles."""
        P = [V(p) for p in verts]; at = at or Matrix(); size = max((p-P[0]).length for p in P); F = []
        for f, m in faces:
            c = [P[i] for i in f]
            if len(f) == 4:
                n = (c[2]-c[0]).cross(c[3]-c[1])
                if n.length and abs((c[1]-c[0]).dot(n.normalized())) > size*.002:
                    a, b = ((f[0], f[1], f[2]), (f[0], f[2], f[3])), ((f[1], f[2], f[3]), (f[1], f[3], f[0]))
                    F += [(t, m) for t in (a if (c[0]-c[2]).length <= (c[1]-c[3]).length else b)]; continue
            F.append((f, m))
        self.shells.append(([at @ p for p in P], F)); return self.shells[-1]

    def move(self, m, start=0):
        for P, _ in self.shells[start:]: P[:] = [m @ p for p in P]

    def rest(self):
        """Tip everything until it lies on three points, close to how it was placed."""
        P = [p for s in self.shells for p in s[0]]; mid = sum(P, Vector())/len(P); best = None
        b = bmesh.new(); [b.verts.new(p) for p in P]; bmesh.ops.convex_hull(b, input=b.verts); b.normal_update()
        for f in b.faces:
            c = [v.co for v in f.verts]; q = mid - f.normal*(mid-c[0]).dot(f.normal)
            inside = all((c[i]-c[i-1]).cross(q-c[i-1]).dot(f.normal) > 0 for i in range(3))
            if inside and (best is None or f.normal.z < best.z): best = f.normal.copy()
        b.free(); self.move(best.rotation_difference(V(0, 0, -1)).to_matrix().to_4x4())

    def save(self, size, axis):
        groups = []
        for P, F in self.shells:
            T = BVHTree.FromPolygons(P, [f for f, _ in F], epsilon=2e-4)
            for g in groups:
                if not any(T.overlap(t) for t in g[1]): break
            else: groups.append(([], [])); g = groups[-1]
            g[0].append((P, F)); g[1].append(T)
        for i, (S, _) in enumerate(groups):
            p = self.item.part(self.name if i == 0 else f'{self.name} {i+1}')
            for P, F in S:
                W = [p.v(q) for q in P]
                for f, m in F: p.f([W[k] for k in f], m)
        self.item.save(self.name, size, axis)

    # shapes

    def solid(self, planes, paint, at=None, merge=.02):
        """Convex body bounded by planes (normal, distance from 0). paint(normal, middle, number) names the material."""
        N = np.array([V(n).normalized() for n, _ in planes]); D = np.array([d for _, d in planes]); P = []
        for t in itertools.combinations(range(len(N)), 3):
            t = list(t)
            if abs(np.linalg.det(N[t])) < 1e-3: continue
            p = np.linalg.solve(N[t], D[t])
            if (N @ p <= D + 1e-7).all(): P.append(p)
        size = np.ptp(np.array(P), 0).max(); Q = []
        for p in P:
            if all(np.linalg.norm(p-q) > size*merge for q in Q): Q.append(p)
        return self.hull(Q, paint, at)

    def hull(self, points, paint, at=None, flat=2.5):
        b = bmesh.new(); [b.verts.new(p) for p in points]; bmesh.ops.convex_hull(b, input=b.verts)
        bmesh.ops.delete(b, geom=[v for v in b.verts if not v.link_faces], context='VERTS')
        bmesh.ops.dissolve_limit(b, angle_limit=math.radians(flat), verts=b.verts, edges=b.edges)
        b.normal_update(); b.verts.index_update(); P = [v.co.copy() for v in b.verts]
        F = [([v.index for v in f.verts], paint(f.normal.copy(), f.calc_center_median(), i)) for i, f in enumerate(b.faces)]
        b.free(); return self.add(P, F, at)

    def loft(self, rings, mat, caps=None, at=None):
        """rings of equal length. A ring of one point closes the end. mat(i, j) or a name; caps: names of the two ends."""
        P, R = [], []
        for r in rings: R.append(list(range(len(P), len(P)+len(r)))); P += r
        n = max(map(len, R)); F = []; g = mat if callable(mat) else lambda i, j: mat
        for i in range(len(R)-1):
            for j in range(n):
                f = []
                for k in (R[i][j % len(R[i])], R[i][(j+1) % len(R[i])], R[i+1][(j+1) % len(R[i+1])], R[i+1][j % len(R[i+1])]):
                    if k not in f: f.append(k)
                F.append((f, g(i, j)))
        a, b = caps or (g(0, 0), g(len(R)-2, 0))
        if len(R[0]) > 2: F.append((R[0][::-1], a))
        if len(R[-1]) > 2: F.append((R[-1], b))
        return self.add(P, F, at)

    def tube(self, path, radius, mat, sides=5, caps=None, wob=0, flat=1, roll=0, at=None):
        """path: points. radius: one number each, 0 for a sharp end."""
        T = path if len(path) == len(radius) else None; assert T, 'one radius per point'
        T = [V(p) for p in path]; rings = []; side = None
        for i, p in enumerate(T):
            d = (T[min(i+1, len(T)-1)] - T[max(i-1, 0)]).normalized()
            if side is None: side = d.cross(V(0, 0, 1) if abs(d.z) < .9 else V(0, 1, 0)).normalized()
            side = (side - d*side.dot(d)).normalized(); up = side.cross(d); r = radius[i]
            if r == 0: rings.append([p]); continue
            q = []
            for j in range(sides):
                a = math.tau*(j+roll)/sides; k = r*(1 + wob*self.rng.uniform(-1, 1)); q.append(p + side*math.cos(a)*k + up*math.sin(a)*k*flat)
            rings.append(q)
        return self.loft(rings, mat, caps, at)

    def sheet(self, outline, place, paint, thick, inner=(), regions=(), under=None, rim=None, at=None, folds=()):
        """A thin closed body over a flat outline (u, v). regions: polygons of their own material inside it. folds: lines that must stay edges.
        place(u, v) gives the point on the middle; paint(u, v, region number or None) the material on top."""
        pts, edges = [V(p) for p in outline], []; n = len(pts); edges += [(i, (i+1) % n) for i in range(n)]
        for r in regions:
            k = len(pts); pts += [V(p) for p in r]; edges += [(k+i, k+(i+1) % len(r)) for i in range(len(r))]
        for r in folds:
            k = len(pts); pts += [V(p) for p in r]; edges += [(k+i, k+i+1) for i in range(len(r)-1)]
        pts += [V(p) for p in inner]
        Q, _, F, _, _, _ = delaunay_2d_cdt(pts, edges, [], 1, 1e-6)
        F = [f if sum(Q[f[i-1]].cross(Q[f[i]]) for i in range(3)) > 0 else f[::-1] for f in F]
        def inside(p, L):
            c = False
            for i in range(len(L)):
                a, b = L[i-1], L[i]
                if (a[1] > p.y) != (b[1] > p.y) and p.x < (b[0]-a[0])*(p.y-a[1])/(b[1]-a[1]) + a[0]: c = not c
            return c
        e = 1e-4; up, lo = [], []
        for p in Q:
            c = V(place(p.x, p.y)); nrm = (V(place(p.x+e, p.y))-V(place(p.x-e, p.y))).cross(V(place(p.x, p.y+e))-V(place(p.x, p.y-e))).normalized()
            up.append(c + nrm*thick/2); lo.append(c - nrm*thick/2)
        m = len(Q); G = []; seen = {}
        for f in F:
            c = sum((Q[i] for i in f), Vector((0, 0)))/3; r = next((i for i, L in enumerate(regions) if inside(c, L)), None)
            a = paint(c.x, c.y, r); G.append((tuple(f), a)); G.append((tuple(i+m for i in reversed(f)), under(c.x, c.y) if callable(under) else under or a))
            for i in range(3): seen[f[i-1], f[i]] = a
        for (a, b), k in seen.items():
            if (b, a) not in seen: G.append(((b, a, a+m, b+m), rim or k))
        return self.add(up + lo, G, at)

    def leaf(self, at, length, width, top, rib, under, prof, fold=.25, droop=.3, thick=.0035, ribw=.05, cup=0):
        """Leaf along +y from 0, face up. prof: (share of the length, share of the half width). top: two materials, left and right."""
        rings = [[V(0, 0, 0)]]
        for t, w in prof:
            h = width/2*w; b = max(ribw*width/2*(1.1-t), .0006); y = t*length; z = -droop*length*t*t; f = fold*h
            s = V(0, -2*droop*t, 1).normalized()
            rings.append([V(-h, y, z+f), V(-b, y, z)+s*thick/2, V(b, y, z)+s*thick/2, V(h, y, z+f), V(0, y, z)-s*thick])
        rings.append([V(0, length, -droop*length)])
        return self.loft(rings, lambda i, j: (top[0], rib, top[1], under, under)[j], at=at)


def along(path, t):
    """Point on a smooth curve through the points, t from 0 to 1."""
    P = [V(p) for p in path]; k = t*(len(P)-1); i = min(int(k), len(P)-2); f = k-i
    a, b, c, d = P[max(i-1, 0)], P[i], P[i+1], P[min(i+2, len(P)-1)]
    return ((2*b) + (c-a)*f + (2*a-5*b+4*c-d)*f*f + (3*b-a-3*c+d)*f**3)/2


def aim(p, d, up=(0, 0, 1)):
    """Matrix that puts the origin at p and turns +y to d, +z close to up."""
    y = V(d).normalized(); x = y.cross(V(up)); x = x.normalized() if x.length > 1e-4 else V(1, 0, 0); z = x.cross(y)
    m = Matrix((x, y, z)).transposed().to_4x4(); m.translation = V(p); return m


def ball(rng, n, squash=(1, 1, 1), rough=.15):
    """Uneven directions spread over a ball, as planes for solid()."""
    out = []
    for i in range(n):
        z = 1 - 2*(i+.5)/n; a = i*2.39996 + rng.uniform(-.35, .35); r = math.sqrt(1-z*z)
        d = V(r*math.cos(a), r*math.sin(a), z + rng.uniform(-.12, .12)).normalized()
        out.append((d, V(d.x*squash[0], d.y*squash[1], d.z*squash[2]).length*(1 + rng.uniform(-rough, rough*.4))))
    return out


def worn(planes, width, least=35):
    """Add a worn plane on every sharp edge of the body."""
    N = np.array([V(n).normalized() for n, _ in planes]); D = np.array([d for _, d in planes]); extra = []
    for i, j in itertools.combinations(range(len(N)), 2):
        a = math.acos(max(-1, min(1, N[i] @ N[j])))
        if not math.radians(least) < a < math.radians(140): continue
        line = np.cross(N[i], N[j]); A = np.array([N[i], N[j], line]); p = np.linalg.solve(A, (D[i], D[j], 0)); lo, hi = -9, 9
        for k in range(len(N)):   # is this edge on the body
            if k in (i, j): continue
            s, r = N[k] @ line, D[k] - N[k] @ p
            if abs(s) < 1e-9: hi = hi if r > 0 else lo; continue
            if s > 0: hi = min(hi, r/s)
            else: lo = max(lo, r/s)
        if (hi-lo)*np.linalg.norm(line) < width: continue
        n = N[i]+N[j]; n /= np.linalg.norm(n); extra.append((V(n), float(n @ p) - width/2*math.tan(a/2)))
    return list(planes) + extra
