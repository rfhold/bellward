"""Hood, feathers, horns and pelts for the rare headwear. Concept pixels as in forge.py."""
import random
import forge
from forge import *
from mathutils import Vector
from mathutils.bvhtree import BVHTree
class Scene(forge.Scene):
    def part(self, name, mirror=True): return Part(self, name, mirror)
    def finish(self):
        bpy.ops.object.select_all(action='SELECT')
        bpy.ops.wm.save_as_mainfile(filepath=str(self.out / f'{self.tag}.blend'), compress=True)
        bpy.ops.export_scene.gltf(filepath=str(self.out / f'{self.tag}.glb'), use_selection=True, export_apply=True, export_format='GLB')
        for p in self.out.glob('*.blend1'): p.unlink()
class Part(forge.Part):
    def loft(self, rings, mat, caps):
        """Flat facets between closed rings; mat(j, i) or one name."""
        n = len(rings[0]); m = mat if callable(mat) else lambda j, i: mat
        for j, (a, b) in enumerate(zip(rings, rings[1:])):
            for i in range(n): k = (i + 1) % n; self.face([a[i], a[k], b[k], b[i]], m(j, i), (), range(4))
        for r in (rings[0], rings[-1]): self.face(r, caps, (), range(n))
        return self
    def tube(self, path, mat, caps, up=(0, 0, -1), sec=8):
        """Loft along [(point, half width, half height)]."""
        V = [Vector(p) for p, _, _ in path]; U = Vector(up); R = []
        for i, (p, w, h) in enumerate(path):
            d = (V[min(i + 1, len(V) - 1)] - V[max(i - 1, 0)]).normalized(); s = d.cross(U).normalized(); u = s.cross(d).normalized()
            R.append([tuple(V[i] + s * w * math.cos(2 * math.pi * (a + .5) / sec) + u * h * math.sin(2 * math.pi * (a + .5) / sec)) for a in range(sec)])
        return self.loft(R, mat, caps)
class Skull:
    """A shell of quads seen from a centre: at(theta, phi, out), theta from the pole at the brow, phi 0 to the rear."""
    def __init__(self, quads, c, pole):
        P, F = [], []
        for q in quads:
            for s in (1, -1): F.append(range(len(P), len(P) + 4)); P += [(p[0] * s, p[1], p[2]) for p in q]
        self.t = BVHTree.FromPolygons(P, F); self.c = Vector(c); self.p = Vector(pole).normalized(); self.a = Vector((1, 0, 0)); self.b = self.a.cross(self.p).normalized()
        if self.b.y < 0: self.b.negate()
    def dir(self, th, ph): t, f = math.radians(th), math.radians(ph); return self.p * math.cos(t) + (self.b * math.cos(f) + self.a * math.sin(f)) * math.sin(t)
    def hit(self, th, ph): return self.t.ray_cast(self.c, self.dir(th, ph))[3]
    def edge(self, th, step=1.5):
        f = 0
        while f < 178 and self.hit(th, f + step): f += step
        return f
    def at(self, th, ph, out=0):
        t = th; d = None
        while d is None and t > 0: d = self.hit(t, ph); t -= 1.5
        return tuple(self.c + self.dir(t + 9 * (1 - math.exp(-max(th - t, 0) / 9)) if th > t + 1.6 else th, ph) * ((d or 200) + out))
def plumes(S, name, rnd, at, half, n, root, tip, mats, long=.22, out=(5, 15, 20), thick=9, swell=6):
    """Closed row of broad feathers: at(v, f * half(v), out) with v from root to tip and f from -1 to 1; mats(rnd) gives (web, web shade, end, under)."""
    k = S.part(name, False); w = [rnd.uniform(.8, 1.2) for _ in range(n)]; t = sum(w); x = -1; R, C = [], []; L = tip - root
    def ring(f, e, r, sh=0):
        v = tip + e * L; m = root + L * .7 + e * L * .6; q = lambda v, o: at(v, f * half(min(v, tip)) + sh * (v - root) / L, o)
        return [q(root, out[0]), q(m, out[1] + r), q(v, out[2] + r * .5), q(v - L * .03, out[2] + r * .5 - thick), q(m, out[1] - thick), q(root, out[0] - thick)]
    for g in w:
        y = x + 2 * g / t; e = rnd.uniform(-.03, long * .5); c = mats(rnd); a = lambda u: x + (y - x) * u
        R += [ring(a(0), -.12, 0), ring(a(.24), e, swell * .7), ring(a(.52), e + long * .55, swell), ring(a(.8), e, swell * .7)]; C += [(c[0], c[2], c[3])] * 2 + [(c[1], c[2], c[3])] * 2; x = y
    R.append(ring(1, -.12, 0)); k.loft(R, lambda j, i: C[min(j, len(C) - 1)][min(i, 2)], C[0][2]); return k.done()
def disc(S, name, p, n, up, rings, mats, k=10, mirror=True, phase=.5):
    """Low turned disc: rings [(radius, height)] from the root to the crown, mats per gap plus root and crown."""
    p, n = Vector(p), Vector(n).normalized(); s = Vector(up).cross(n).normalized(); u = n.cross(s); q = S.part(name, mirror)
    r = lambda i, j: rings[j][0](i) if callable(rings[j][0]) else rings[j][0]
    R = [[tuple(p + (s * math.cos(2 * math.pi * (i + phase) / k) + u * math.sin(2 * math.pi * (i + phase) / k)) * r(i, j) + n * rings[j][1]) for i in range(k)] for j in range(len(rings))]
    for j, (a, b) in enumerate(zip(R, R[1:])):
        for i in range(k): m = mats[j + 1]; q.face([a[i], a[(i + 1) % k], b[(i + 1) % k], b[i]], m[i % len(m)] if isinstance(m, tuple) else m, (), range(4))
    q.face(R[0], mats[0], (), range(k)); q.face(R[-1], mats[-1], (), range(k)); return q.done()

E_ = [(0,163,230),(87,188,252),(163,262,328),(192,312,405),(186,320,485),(130,300,575),(62,284,634)]
HOOD = [[(0,200,186),(95,226,208),(183,298,300),(219,352,395),(217,366,480),(165,338,582),(86,300,644)],
 [(0,272,120),(92,294,148),(178,352,236),(222,405,345),(231,418,446),(192,385,554),(124,348,624)],
 [(0,350,82),(88,366,106),(170,412,188),(223,462,305),(240,472,412),(216,440,520),(165,402,600)],
 [(0,520,52),(82,542,86),(161,582,155),(220,602,258),(243,602,360),(230,572,468),(200,530,550)],
 [(0,655,160),(68,664,178),(132,678,214),(184,688,288),(204,690,375),(190,668,458),(158,636,520)],
 [(0,700,212),(0,722,250),(0,727,300),(0,727,350),(0,722,398),(0,700,450),(0,678,507)]]
def hood(S, name, LE, LT, DK, IN, E=E_):
    """The hood of J07 with a face edge E of its own."""
    inn = lambda p: (p[0] * .905, 470 + (p[1] - 470) * .905, 400 + (p[2] - 400) * .925)
    B, D, C, M, R, Q = HOOD; G = [E] + HOOD
    Ei = [(p[0] * .88, p[1] + 4, p[2] + (14 if i < 2 else 5 if i < 4 else 0)) for i, p in enumerate(E)]
    Eb = [(p[0] * .87, E_[i][1] + 34, E_[i][2] + (6 if i < 2 else 0)) for i, p in enumerate(E)]
    Ih = [Eb] + [[inn(p) for p in c] for c in G[2:]]
    Ih[2][6] = (145, 414, 598); Ih[2][5] = (192, 446, 516); Ih[1][6] = (106, 364, 622); Ih[1][5] = (166, 398, 548); h = S.part(name)
    h.grid([E, B], LE, True, True, (0, 0, 0, 0), lit=(1, 0, 0, 0)); h.grid(G[1:4], LE, True, True, (0, 0, 0, 0), lit=(0, 0, 0, 0), plain=True); h.grid(G[3:], LE, False, False, (0, 0, 0, 0), plain=True)
    h.strip(E, Ei, LT); h.strip(Ei, Eb, DK, plain=True); h.grid(Ih, IN, True, True, (1, 1, 1, 1), lit=(0, 0, 0, 0)); bi = [c[6] for c in Ih]
    h.face([E[6], B[6], D[6], bi[1], Eb[6], Ei[6]], DK, (), range(6)); h.strip([D[6], C[6], M[6], R[6], Q[6]], bi[1:], DK, plain=True); h.done(LT, 2.6, dull=(IN, DK))
    return Skull([(a[j], a[j+1], b[j+1], b[j]) for a, b in zip(G, G[1:]) for j in range(6)], (0, 455, 390), (0, -.88, -.47))
def mantle(S, name, LE, MI, LT, DK, IN, front=((24,300,640),(34,280,702),(50,248,812),(66,236,936))):
    """The shoulder mantle of J07 with a front edge of its own; returns at(v, f, out), v 0 neck to 4 hem, f 0 rear to 1 front."""
    top = [front[0],(98,330,622),(158,410,586),(188,530,538),(150,626,508),(0,664,496)]; mid = [front[1],(116,328,690),(196,424,648),(234,556,606),(176,668,582),(0,706,572)]
    hem = [front[3],(236,318,908),(362,440,850),(427,606,776),(276,792,776),(0,858,786)]; half = [front[2],(194,299,788),(302,424,732),(352,578,670),(238,738,664),(0,792,664)]
    neck = [lerp(a, b, .45) for a, b in zip(top, mid)]; neck = [(p[0] * .96, p[1], p[2]) for p in neck]
    def under(p, k): s = .90 if k < 2 else .95; return (p[0] * s, 530 + (p[1] - 530) * s, p[2] + (4 if k < 2 else 13))
    m = S.part(name); O = [list(c) for c in zip(top, neck, mid, half, hem)]; I = [[under(p, k) for k, p in enumerate(c)] for c in O]
    for a in range(5):
        m.grid([c[:3] for c in O[a:a+2]], DK if a else MI, True, True, plain=True); m.grid([c[2:] for c in O[a:a+2]], LE, True, True, lit=(a == 0, 0, 0, 1))
    m.grid(I, IN, True, True, (1, 1, 0, 0), lit=(0, 0, 0, 0)); m.strip(O[0], I[0], DK, plain=True)
    m.strip([c[0] for c in O], [c[0] for c in I], DK, plain=True); m.strip([c[-1] for c in O], [c[-1] for c in I], DK, plain=True); m.done(LT, 2.6, dull=(IN, DK))
    def raw(v, f):
        a = abs(f); s = max(0, 5 * (1 - a)); i = min(int(s), 4); k = min(max(int(v), 0), 3); q = lerp(lerp(O[i][k], O[i][k+1], v - k), lerp(O[i+1][k], O[i+1][k+1], v - k), s - i); return Vector((q[0] * (1 if f >= 0 else -1), q[1], q[2]))
    def at(v, f, out=0):
        f = max(-1, min(1, f)); g = max(-.985, min(.985, f)); n = (raw(v, g + .015) - raw(v, g - .015)).cross(raw(v + .05, g) - raw(v - .05, g)).normalized(); p = raw(v, f); c = Vector((0, 540, 600)); n = n if n.dot(p - c) > 0 else -n
        return tuple(p + n * out)
    return at
