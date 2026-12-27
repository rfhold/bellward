"""Wraps, horn and earth on top of the boot and glove builders. extra(S, D) adds parts to the built side before it is mirrored."""
import random
import craft, boots, gloves
from craft import *
from boots import section
from gloves import plan, SHELL, OVAL
def build(maker, tag, D, extra):
    class Rare(craft.Item):
        def finish(self, sep): extra(self, D); super().finish(sep)
    boots.Item = gloves.Item = Rare; maker(tag, D)
def add(S, name, rgb, rough=.92): S.mat(name, rgb, rough); return name
def band(S, name, R, mats, soft=30):
    """Closed wrap from four rings: inner top, outer top, outer foot, inner foot."""
    p = Part(S, name); p.loft(list(R) + [R[0]], [mats[1], mats[0], mats[2], mats[2]]); p.done(soft)
def strip(S, name, pts, mat, edge):
    """Loose end through [(x, y, z, half width vector, half thickness)]."""
    p = Part(S, name); R = []
    for x, y, z, (a, b, c), t in pts:
        n = Vector((a, b, c)).cross(Vector((0, 0, 1))).normalized() * t; R.append([(x + a * s + n.x * u, y + b * s + n.y * u, z + c * s + n.z * u) for s, u in ((-1, -1), (1, -1), (1, 1), (-1, 1))])
    p.loft(R, lambda j, i: mat if i % 2 == 0 else edge, (edge, edge)); p.done()
def cone(S, name, path, mats, sec=6, caps=None, up=(1, 0, 0)):
    """Horn along [(point, half width, half height)]; every second gap is a groove."""
    p = Part(S, name); V = [Vector(q[0]) for q in path]; R = []
    for i, (q, w, h) in enumerate(path):
        d = (V[min(i + 1, len(V) - 1)] - V[max(i - 1, 0)]).normalized(); s = Vector(up); s = (s - d * s.dot(d)).normalized(); n = d.cross(s)
        R.append([tuple(V[i] + s * w * math.cos(a) + n * h * math.sin(a)) for a in (2 * math.pi * (k + .5) / sec for k in range(sec))])
    p.loft(R, mats, caps or ('horn dark', 'horn')); p.done()
def soil(S, only, mat, f):
    """Give faces of the parts named in only the material mat where f(x, y, z) in concept pixels is above 0."""
    for o in S.obs:
        if not o.name.startswith(only): continue
        me = o.data; k = len(me.materials); hit = False
        for q in me.polygons:
            c = q.center
            if f(c.x / S.U / S.sx + S.x0, c.y / S.U + S.y0, S.z0 - c.z / S.U) > 0: q.material_index = k; hit = True
        if hit: me.materials.append(S.mats[mat])
def fur(S, name, rnd, ring, z0, z1, mats, long=(10, 46), n=26, thick=16):
    """Fur band of uneven locks. ring(grow, z) gives the twelve points of the boot edge."""
    p = Part(S, name); R = []; top, mid, low = (ring(g, z) for g, z in ((4, z0), (15, (z0 + z1) / 2), (16, z1)))
    def on(r, t): t = t % 1 * len(r); i = int(t); return lerp(r[i], r[(i + 1) % len(r)], t - i)
    for k in range(n):
        t = (k + rnd.uniform(-.25, .25)) / n; tip = k % 2; d = rnd.uniform(*long) if tip else rnd.uniform(-16, 4); a, b, c = on(top, t), on(mid, t), on(low, t); cen = (0, sum(q[1] for q in low) / len(low))
        o = lambda q, g, z=0: (q[0] + (q[0] - cen[0]) / 200 * g, q[1] + (q[1] - cen[1]) / 200 * g, q[2] + z); h = rnd.uniform(-10, 12)
        R.append([o(a, 0, h), o(b, 9 * tip), o(c, 8 * tip, d), o(c, 8 * tip - thick * .8, d - 4), o(b, -thick - 12), o(a, -thick, h)])
    col = [rnd.choice(mats[:2]) for _ in range(n)]
    p.loft(R + [R[0]], lambda j, i: col[j // 2 * 2 % n] if i < 2 else mats[2]); p.done()
