"""Shared shapes for food. Built on _groups/goods. Metres, x right, y back, z up."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'goods'))
from shapes import *
from shapes import Goods as Base

pol = lambda d, r=1: V(math.cos(math.radians(d))*r, math.sin(math.radians(d))*r, 0)
at = lambda *p: Matrix.Translation(V(*p))
RAW, FAT, BONE = (150, 56, 50), (222, 196, 160), (226, 210, 178)


class Food(Base):
    def pick(self, m, odds=(3, 5, 2)):
        return self.rng.choices(m, odds[:len(m)])[0]

    def body(self, stations, mat, sides=9, start=(), end=(), wob=.04, shape=None, roll=0, up=(0, 0, 1), M=None, jog=0, slant=(0, 0)):
        """Loft along stations (point, half width, half height). shape(i, degrees) scales the section; 0 is front, 90 is up.
        jog moves inner points along the body; slant tilts the two end cuts, positive toward the viewer.
        start, end: rings of a cut face (scale, push outward, material name or function of j). mat(i, j) or a name.
        Returns on(t, degrees, out), a point on the skin; t counts stations."""
        S = [(V(p), w, h) for p, w, h in stations]; n = len(S); sec = []
        for i, (p, w, h) in enumerate(S):
            d = (S[min(i+1, n-1)][0] - S[max(i-1, 0)][0]).normalized(); s = d.cross(V(up)).normalized(); u = s.cross(d); q = []
            for j in range(sides):
                a = math.tau*(j+roll)/sides; k = (shape(i, math.degrees(a) % 360) if shape else 1)*(1 + self.rng.uniform(-wob, wob)); q.append((s*math.cos(a)*w + u*math.sin(a)*h)*k)
            if 0 < i < n-1: q = [v + d*self.rng.uniform(-jog, jog) for v in q]
            elif w: q = [v + d*(slant[0] if i == 0 else -slant[1])*(v.dot(s)*.6 + v.dot(u)) for v in q]
            sec.append((p, d, q, s, u))
        ring = lambda i, k=1, push=0: [sec[i][0] + sec[i][1]*push + v*k for v in sec[i][2]]
        rings, seg = [], []; g = mat if callable(mat) else lambda i, j: mat; use = lambda m, j: m(j) if callable(m) else m
        solid = lambda i: [S[i][0]] if S[i][1] == 0 else ring(i)
        for k, push, m in reversed(start): rings.append(ring(0, k, -push)); seg.append(('s', m))
        for i in range(n): rings.append(solid(i)); seg.append(('b', i))
        seg = seg[:-1]
        for k, push, m in end: rings.append(ring(n-1, k, push)); seg.append(('e', m))
        a = start[-1][3] if start and len(start[-1]) > 3 else use(start[-1][2], 0) if start else g(0, 0); b = use(end[-1][2], 0) if end else g(n-2, 0)
        self.loft(rings, lambda i, j: g(seg[i][1], j) if seg[i][0] == 'b' else use(seg[i][1], j), (a, b), M)
        def on(t, a, out=0):
            i = min(int(t), n-2); f = t-i; r = math.radians(a); P = []
            for e in (i, i+1):
                p, w, h = S[e]; k = shape(e, a % 360) if shape else 1; P.append(p + (sec[e][3]*math.cos(r)*(w*k+out) + sec[e][4]*math.sin(r)*(h*k+out)))
            q = P[0].lerp(P[1], f); return M @ q if M else q
        return on

    def slab(self, outline, thick, paint, side, regions=(), inner=(), top=None, base=None, inset=.95, belly=1, M=None, under=None):
        """A thick cut over a flat outline (x, y). paint(x, y, region) names the top; side: materials of the upper and lower half of the edge, names or functions of (x, y)."""
        pts = [V(p) for p in outline]; n = len(pts); c = sum(pts, Vector((0, 0)))/n; pts = [c + (p-c)*inset for p in pts]; edges = [(i, (i+1) % n) for i in range(n)]
        for r in regions: k = len(pts); pts += [V(p) for p in r]; edges += [(k+i, k+(i+1) % len(r)) for i in range(len(r))]
        pts += [V(p) for p in inner]; Q, _, F, _, _, _ = delaunay_2d_cdt(pts, edges, [], 1, 1e-6); m = len(Q)
        F = [tuple(f) if sum(Q[f[i-1]].cross(Q[f[i]]) for i in range(3)) > 0 else tuple(f[::-1]) for f in F]
        z = lambda p: thick + (top(p.x, p.y) if top else 0); b = lambda p: base(p.x, p.y) if base else 0
        P = [V(p.x, p.y, z(p)) for p in Q] + [V(p.x, p.y, b(p)) for p in Q]; G = []; seen = {}; mid = {}
        for f in F:
            q = sum((Q[i] for i in f), Vector((0, 0)))/3; r = next((i for i, L in enumerate(regions) if inside(q, L)), None); a = paint(q.x, q.y, r)
            G.append((f, a)); G.append((tuple(i+m for i in reversed(f)), under or a))
            for i in range(3): seen[f[i-1], f[i]] = a
        for (i, j) in list(seen):
            if (j, i) in seen: continue
            for e in (i, j):
                if e not in mid: p = c + (Q[e]-c)/inset*belly; mid[e] = len(P); P.append(V(p.x, p.y, (z(Q[e])+b(Q[e]))*(.5 + self.rng.uniform(-.06, .06))))
            q = (Q[i]+Q[j])/2; s = [m_(q.x, q.y) if callable(m_) else m_ for m_ in side]; G.append(((j, i, mid[i], mid[j]), s[0])); G.append(((mid[j], mid[i], i+m, j+m), s[-1]))
        return self.add(P, G, M)

    def lump(self, p, size, m, n=18, rough=.14, M=None):
        """Uneven solid body, chunk of meat or root."""
        return self.solid(ball(self.rng, n, size, rough), lambda n_, c, i: m[0] if n_.z > .75 else m[2] if n_.z < -.2 else self.pick(m), at(*p) @ (M or Matrix()), .03)

    def strip(self, path, radius, mat, sides=3):
        return self.tube(path, [radius*k for k in ([.5] + [1]*(len(path)-2) + [.5])], mat, sides)

    def fin(self, outline, thick, m, under=None, M=None, folds=(), wave=0):
        return self.sheet(outline, lambda x, y: (x, y, wave*math.sin(x*90+y*40)), lambda x, y, r: self.pick(m), thick, under=under or m[-1], at=M, folds=folds)

    def turned(self, prof, mat, n=14, wob=.012, M=None, squash=1):
        """Vessel turned on a wheel: profile (radius, height) from the middle of the foot, up the outside, over the rim and down inside."""
        W = [1 + self.rng.uniform(-wob, wob) for _ in range(n)]
        R = [[V(0, 0, z)] if r == 0 else [V(math.cos(math.tau*j/n)*r*W[j], math.sin(math.tau*j/n)*r*W[j]*squash, z) for j in range(n)] for r, z in prof]
        return self.loft(R, mat, at=M)

    def leafy(self, p, way, up, l, w, m, rib, roll=0, prof=((.25, .8), (.55, 1), (.8, .6)), fold=.25, droop=.3, thick=.004, ribw=.08):
        d = V(math.cos(math.radians(way)), math.sin(math.radians(way)), math.tan(math.radians(up)))
        self.leaf(aim(V(p), d) @ turn(y=roll), l, w, (m[0], m[1]), rib, m[2], list(prof), fold=fold, droop=droop, thick=thick, ribw=ribw)


def inside(p, L):
    c = False
    for i in range(len(L)):
        a, b = L[i-1], L[i]
        if (a[1] > p.y) != (b[1] > p.y) and p.x < (b[0]-a[0])*(p.y-a[1])/(b[1]-a[1]) + a[0]: c = not c
    return c


def blob(rx, ry, n=12, rough=.06, seed=1, turn_=0, at_=(0, 0)):
    """Uneven flat round, counterclockwise."""
    r = random.Random(seed); return [(at_[0]+math.cos(a)*rx*k, at_[1]+math.sin(a)*ry*k) for i in range(n) for a, k in [(math.tau*i/n+turn_, 1+r.uniform(-rough, rough))]]
