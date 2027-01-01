"""What hands made: straw, shingles, sewn hides, rope, flames, planks. For the sets of buildings."""
from shape import *


def strip(m, rows, name, cap=None):
    """A closed strip along rows of four points: low and inside, low and outside, high and outside, high and inside."""
    return Solid.loft(rows, name, cap or m)


def slope(e0, e1, r0, r1):
    """A roof plane: a function from (0..1 along, 0..1 up, height above it) to a point."""
    e0, e1, r0, r1 = map(Vector, (e0, e1, r0, r1)); n = (e1 - e0).cross(r0 - e0).normalized()
    if n.z < 0: n = -n
    return (lambda u, t, h=0.: e0.lerp(e1, u).lerp(r0.lerp(r1, u), t) + n * h), (e1 - e0).length, ((r0 + r1) / 2 - (e0 + e1) / 2).length


def thatch(R, corners, rows=5, m='Thatch', pale='Straw', thick=.2, wide=.3):
    """Layers of straw with a ragged, shaded edge. corners = two at the eave, two at the ridge."""
    at, long, high = slope(*corners); out = []
    n = max(4, round(long / wide))
    for r in range(rows):
        lo, hi = r / rows, min((r + 1.35) / rows, 1.)
        d = [R.uniform(-.05, .09) + (.05 if k % 3 == 0 else 0) for k in range(n + 1)]
        tall = [thick * R.uniform(.85, 1.15) for _ in d]
        rings = [[at(k / n, lo - d[k] / high * 1.4, -.02), at(k / n, lo - d[k] / high, tall[k]), at(k / n, lo + (hi - lo) * .55, thick * .78), at(k / n, hi, .03), at(k / n, hi, -.05)] for k in range(n + 1)]
        tint = [R.uniform(.82, 1.14) for _ in d]
        def name(k, side, tint=tint, r=r):
            if side in (0, 3, 4): return tone(m, .5)
            return tone(pale if side == 1 else m, tint[min(k, n)] * (1.04 if side == 1 else .92))
        out.append(Solid.loft(rings, name, tone(m, .7)))
    return out


def shingles(R, corners, m, rows=6, wide=.42, thick=.07, miss=.0):
    """Rows of split boards, each with its own width, length and tone."""
    at, long, high = slope(*corners); out = []
    for r in range(rows):
        x, lo, hi = -R.uniform(0, .5) * wide, r / rows, (r + 1.3) / rows
        while x < long:
            w = wide * R.uniform(.75, 1.25); a, b = max(x, 0) + .008, min(x + w, long) - .008; x += w
            if b - a < .09 or R.random() < miss: continue
            d, h, q = R.uniform(-.03, .05) / high, thick * R.uniform(.8, 1.3), R.uniform(.86, 1.14)
            A, B, T = a / long, b / long, min(hi, 1.)
            rings = [[at(u, lo - d, .02), at(u, lo - d, .05 + h), at(u, T, h * .6), at(u, T, -.02)] for u in (A, B)]
            c = m if isinstance(m, str) else R.choice(m)
            out.append(Solid.loft(rings, lambda i, k, q=q, c=c: tone(c, q * (.66 if k == 0 else 1)), tone(c, .72)))
    return out


def hides(R, rim, top, names=('Hide', 'Pelt'), sag=.16, hem=.1, seam='Binding', cap='Smoke'):
    """Skins sewn together and stretched from poles to a top. rim: the ends of the poles, against the clock."""
    n, top = len(rim), Vector(top); rim = [Vector(p) for p in rim]
    def at(i, t):
        """i counts half fields: even ones lie on a pole."""
        a, b = rim[i // 2 % n], rim[(i + 1) // 2 % n]; p = a.lerp(b, .5) if i % 2 else a
        if i % 2: p = p.lerp(top, .11) - UP * sag * .25
        q = p.lerp(top, t); q.z -= sag * math.sin(math.pi * min(t * 1.05, 1)) * (1.35 if i % 2 else 1.)
        return q
    steps = (0, .07, .36, .68, .95)
    outer = [[at(i, t) for i in range(2 * n)] for t in steps]
    inner = [[p - UP * hem + (top - p).normalized() * .02 for p in outer[0]]]
    q = [R.uniform(.88, 1.1) for _ in range(3 * n)]; pick = [R.randrange(len(names)) for _ in range(3 * n)]
    def name(i, k):
        f = k // 2 + n * (i > 2)
        return tone(names[pick[f]], q[f] * (.62 if i == 0 else 1.2 if i == 1 else 1. if k % 2 else .93))
    out = [Solid.loft(inner + outer, name, cap, tone(names[1], .8))]
    for i in range(n):   # Seams with crossing stitches.
        line = [at(2 * i, t) + UP * .02 for t in (.05, .34, .66, .93)]
        out.append(tube(line, [.028, .028, .026, .022], seam, 4))
        for t in (.16, .27, .42, .54):
            p = at(2 * i, t) + UP * .035; side = (rim[i] - top).cross(UP).normalized() * .12; w = (rim[i] - top).normalized() * .04
            out.append(tube([p - side - w, p + UP * .02, p + side + w], [.016, .022, .016], tone(seam, 1.12), 3))
    return out


def rope(points, r=.035, m='Binding'):
    return tube(points, [r] * len(points), lambda i, k: tone(m, (.84, 1.1)[(i + k) % 2]), 4)


def wound(a, b, r, m='Binding', turns=3, thin=.055):
    """Rope wound round a round post between a and b."""
    a, b = Vector(a), Vector(b); d = (b - a).normalized(); out = []
    for i in range(turns):
        c = a.lerp(b, (i + .5) / turns)
        out.append(tube([c - d * thin * .55, c, c + d * thin * .55], [r * .96, r * 1.1, r * .96], tone(m, (1, .84, 1.1)[i % 3]), 7))
    return out


def flame(x, y, z, k=1., m='glow fire', core='glow core'):
    """Three tongues that bend, with a bright middle."""
    out = []
    for i, (a, h, w, c) in enumerate(((.4, .62, .13, m), (2.6, .46, .1, m), (4.6, .36, .09, core))):
        dx, dy = math.cos(a) * .06 * k, math.sin(a) * .06 * k
        out.append(tube([(x + dx, y + dy, z), (x + dx * 1.7, y + dy * 1.7, z + h * .3 * k), (x + dx * .7, y + dy * .7, z + h * .68 * k), (x + dx * 1.6, y + dy, z + h * k)],
                        [w * .7 * k, w * k, w * .6 * k, 0], c, 5))
    return out


def planks(R, corners, m, wide=.26, thick=.07, up=(0, -1, 0), gap=.012):
    """Boards side by side between two edges: corners = foot left, foot right, head left, head right."""
    a, b, c, d = map(Vector, corners); n = max(1, round((b - a).length / wide)); up = Vector(up).normalized(); out = []
    e = gap / max((b - a).length, .01)
    for i in range(n):
        u, v = i / n + e, (i + 1) / n - e; j = R.uniform(-.012, .012) * up; q = R.uniform(.86, 1.12)
        P = [a.lerp(b, u), a.lerp(b, v), c.lerp(d, v), c.lerp(d, u)]
        mid = (P[0] + P[2]) / 2
        front = [p + up * thick + j + (mid - p).normalized() * min(.016, thick * .3) for p in P]
        out.append(Solid.loft([[p + j for p in P], [p + up * thick * .7 + j for p in P], front], lambda i, k, q=q: tone(m, q * (1.14 if i else .8)), tone(m, q * .8), tone(m, q)))
    return out


def stones(R, x0, x1, y, deep, z0, rows, long=.6, high=.36, m='Slate', rough=.05, turn=None):
    """Courses of worn stones, each its own size. The wall runs along X."""
    out, z = [], z0
    for r in range(rows):
        h, x = high * R.uniform(.88, 1.12), x0 - (R.uniform(.2, .8) * long if r else 0)
        while x < x1 - .05:
            w = long * R.uniform(.65, 1.4); a, b = max(x, x0), min(x + w, x1); x += w
            if b - a < .16: continue
            d = deep + R.uniform(-rough, rough)
            out.append(Solid.box((b - a - .018, d, h - .014), tone(m, R.uniform(.86, 1.14)), ((a + b) / 2, y + R.uniform(-rough, rough) * .4, z)))
        z += h
    return [s.turned(turn) for s in out] if turn else out


def tufts(R, places, m='leaf turf', tall=.3):
    """Grass at the foot of things."""
    out = []
    for x, y in places:
        for _ in range(R.randint(3, 5)):
            a = R.uniform(0, math.tau); d = vec(math.cos(a) * .45, math.sin(a) * .45, 1)
            out.append(blade((x + math.cos(a) * .05, y + math.sin(a) * .05, -.05), d, vec(math.cos(a), math.sin(a), .2), tall * R.uniform(.7, 1.3), .06, m))
    return out


def mantle(R, corners, t0=.02, t1=1., u0=0., u1=1., thick=.24, m='Powder', edge='Drift', wide=.5, hang=.05):
    """Snow that lies on a roof plane: uneven, with a round lip that hangs over the lower edge."""
    at, long, high = slope(*corners); n = max(4, round(long * (u1 - u0) / wide)); rows = []; q = []
    for i in range(n + 1):
        u = u0 + (u1 - u0) * i / n; k = .45 if i in (0, n) else 1.
        lo = t0 + R.uniform(-hang, hang * .6) / high + (.05 if i in (0, n) else 0); h = thick * k * R.uniform(.82, 1.15); mid = lo + (t1 - lo) * R.uniform(.4, .6)
        lip = min(.09, (t1 - lo) * .22)
        rows.append([at(u, lo + lip * .55, -.02), at(u, lo, h * .42), at(u, lo + lip, h), at(u, mid, h * R.uniform(.8, 1.08)), at(u, t1, h * .85), at(u, t1, -.02)])
        q.append(R.uniform(.95, 1.03))
    return Solid.loft(rows, lambda i, k: (tone(edge, .84), tone(edge, 1.02), tone(m, q[i]), tone(m, q[i] * 1.02), edge, edge)[k], edge)


def ridge(R, a, b, r=.2, m='Powder', wide=.6, flat=1.3, side=None):
    """An uneven roll along a ridge: snow, straw or turf."""
    a, b = Vector(a), Vector(b); d = (b - a).normalized(); side = d.cross(UP).normalized(); up = side.cross(d); n = max(2, round((b - a).length / wide))
    rows = [[a.lerp(b, i / n) + side * math.cos(c) * k * flat + up * math.sin(c) * k for c in (j * math.tau / 7 for j in range(7))] for i in range(n + 1) for k in [r * R.uniform(.85, 1.15) * (.6 if i in (0, n) else 1)]]
    return Solid.loft(rows, lambda i, k: tone(m, (.98, 1.03, 1., .9, .84, .84, .92)[k]), tone(m, .88))


def icicles(R, a, b, n, long=.4, m='Ice'):
    a, b = Vector(a), Vector(b); out = []
    for _ in range(n):
        p = a.lerp(b, R.random()); h = long * R.uniform(.35, 1.1); r = h * .09 + .012
        out.append(tube([p, p - UP * h * .5, p - UP * h], [r, r * .7, 0], tone(m, R.uniform(.92, 1.08)), 4))
    return out


def beast(R, at, way, k=1., m='Bark', pale='Sap'):
    """The carved head of a beast at the end of a beam. `way` points out."""
    at, way = Vector(at), Vector(way).normalized(); side = way.cross(UP).normalized()
    P = lambda a, b: at + way * a * k + UP * b * k
    out = [tube([P(-.25, 0), P(.1, .12), P(.3, .42), P(.42, .72)], [.13 * k, .14 * k, .13 * k, .12 * k], lambda i, q: tone(m, 1.12 if q % 2 else .9), 6),
           tube([P(.32, .74), P(.62, .72), P(.92, .6)], [.15 * k, .12 * k, .05 * k], lambda i, q: tone(m, 1.1 if q % 2 else .95), 6), tube([P(.4, .6), P(.62, .52), P(.8, .42)], [.07 * k, .06 * k, .02 * k], tone(m, .8), 5)]
    for s in (-1, 1):
        out.append(tube([P(.36, .82) + side * s * .08 * k, P(.2, 1.02) + side * s * .17 * k, P(.02, 1.1) + side * s * .12 * k], [.045 * k, .035 * k, 0], pale, 5))
        out.append(lump(R, (.08 * k, .08 * k, .08 * k), 6, pale).moved(P(.55, .8) + side * s * .09 * k))
    return out


def sheet(at, nu, nv, name, thick=.04, out=(0, -1, 0)):
    """Closed cloth over a grid. at(u, v) -> point; name(i, j) or a name; `out` points off its back."""
    f = name if callable(name) else lambda i, j: name
    o = Vector(out).normalized() * thick; w = nu + 1
    top = [at(i / nu, j / nv) for j in range(nv + 1) for i in range(w)]; V = top + [p - o for p in top]; b = len(top); F = []
    for j in range(nv):
        for i in range(nu):
            q = (j * w + i, j * w + i + 1, (j + 1) * w + i + 1, (j + 1) * w + i)
            F += [(q, f(i, j)), (tuple(b + k for k in q[::-1]), tone(f(i, j), .7))]
    edge = [(i, 0) for i in range(nu)] + [(nu, j) for j in range(nv)] + [(nu - i, nv) for i in range(nu)] + [(0, nv - j) for j in range(nv)]
    for k, (i, j) in enumerate(edge):
        i2, j2 = edge[(k + 1) % len(edge)]; p, q = j * w + i, j2 * w + i2
        F.append(((p, q, b + q, b + p), tone(f(min(i, nu - 1), min(j, nv - 1)), .84)))
    return Solid.mesh(V, F)


def drape(R, x, y, z, w, h, m, hem='Gilt', folds=2, point=.14, deep=.045, rod='Beam'):
    """Cloth that hangs in folds from a rod, seen from -Y, with a hem along its pointed foot."""
    n = 4 * folds; turn = R.uniform(0, 6)
    rows = (0, .3, .62, .86, .93, 1.)
    def at(u, v):
        v = rows[round(v * 5)]; swing = math.sin(u * folds * math.tau + turn) * deep * (.35 + .65 * v)
        return vec(x + (u - .5) * w * (1 - .05 * math.sin(math.pi * v)), y + swing, z - h * v * (1 - point * abs(2 * u - 1)))
    lit = lambda i: 1. + .2 * math.cos((i + .5) / n * folds * math.tau + turn)
    out = [sheet(at, n, 5, lambda i, j: tone(hem if j == 3 else m, lit(i)), .035)]
    if rod: out += [tube([(x - w * .64, y + .02, z + .03), (x + w * .64, y + .02, z + .03)], [.045, .045], rod, 6)] + [lump(R, (.13, .13, .13), 7, hem).moved(x + s * w * .66, y + .02, z + .03) for s in (-1, 1)]
    return out


def drum(R, r0, r1, z0, z1, n, m, at=(0, 0), start=0., step=.012, squash=1.):
    """A ring of worn wedge stones. m: a name or several to pick from."""
    out = []; c = min(.04, (z1 - z0) * .22)
    for k in range(n):
        a, b = start + k * math.tau / n + step, start + (k + 1) * math.tau / n - step; j = R.uniform(-.012, .012)
        def row(z, d): return [vec(at[0] + math.cos(q) * r, at[1] + math.sin(q) * r * squash, z) for r, q in ((max(r0 + d, .01), a + d / r1), (r1 - d, a + d / r1), (r1 - d, b - d / r1), (max(r0 + d, .01), b - d / r1))]
        name = m if isinstance(m, str) else R.choice(m)
        out.append(Solid.loft([row(z0, 0), row(z1 - c + j, 0), row(z1 + j, c)], lambda i, k, q=name: tone(q, 1.2 if i else 1.), name, tone(name, 1.06)))
    return out


def tower(R, at, half, z0, rows, high, long, m, lean=.0, deep=.42, rough=.03, core='Joint'):
    """Courses of stones round a block; every second one starts at the other corner."""
    (x, y), (a, b) = at, half; top = z0 + rows * high; c = .1 + lean * rows
    out = [Solid.cube((2 * (a - c), 2 * (b - c), rows * high - .01), core, (x, y, z0))]
    for r in range(rows):
        p, q = a - lean * r, b - lean * r
        for s in range(4):
            u, v = (p, q) if s % 2 == 0 else (q, p)
            n = max(1, round((2 * u - deep) / long)); x0 = -u if r % 2 else -u + deep; w = (2 * u - deep) / n; cut = [x0 + w * (i + (R.uniform(-.16, .16) if 0 < i < n else 0)) for i in range(n + 1)]
            for i in range(n):
                d = deep + R.uniform(0, rough)
                out.append(Solid.box((cut[i + 1] - cut[i] - .022, d, high - .018), tone(m if isinstance(m, str) else R.choice(m), R.uniform(.92, 1.1)), ((cut[i] + cut[i + 1]) / 2, -v + deep / 2 - (d - deep) / 2, z0 + r * high)).turned(Matrix.Rotation(s * math.pi / 2, 4, 'Z')).moved(x, y, 0))
    return out


def voussoirs(R, r0, r1, y, deep, z, n, m, squash=1., key=.08):
    """Wedges of an arch that spans the way along Y, with a proud stone in the middle."""
    out = []
    for k in range(n):
        a, b = math.pi * k / n + .008, math.pi * (k + 1) / n - .008; e = key if n % 2 and k == n // 2 else 0; d = deep / 2 + e * .7
        P = [vec(math.cos(q) * r, y + s * d, z + math.sin(q) * r * squash) for s in (-1, 1) for r, q in ((r0 - e * .4, a), (r1 + e, a), (r1 + e, b), (r0 - e * .4, b))]
        name = tone(m if isinstance(m, str) else m[k % len(m)], R.uniform(.93, 1.08) * (1.1 if e else 1))
        out.append(Solid.mesh(P, [((0, 1, 2, 3), name), ((7, 6, 5, 4), name), ((1, 0, 4, 5), name), ((2, 1, 5, 6), tone(name, 1.1)), ((3, 2, 6, 7), name), ((0, 3, 7, 4), tone(name, .8))]))
    return out


def moss(R, places, m='Moss'):
    """Flat, broken cushions that creep over stone. places: (x, y, z, size)."""
    out = []
    for x, y, z, s in places:
        a = R.uniform(0, math.tau)
        for k in range(4):
            w = s * (.62 - .1 * k) * R.uniform(.85, 1.15); d = s * (0, .42, .5, .72)[k]; b = a + k * 2.2
            out.append(lump(R, (w, w * .8, s * R.uniform(.2, .28)), 9, tone(m, R.uniform(1.05, 1.4))).moved(x + math.cos(b) * d, y + math.sin(b) * d * .5, z + s * .04))
    return out


def ivy(R, x, y, z, wide, high, m=('Fern', 'Moss'), n=26, size=.17):
    """Leaves that climb a wall seen from -Y, thinner toward the top, with a stem."""
    out = [tube([(x, y, z), (x + wide * .1, y - .02, z + high * .5), (x - wide * .08, y, z + high * .92)], [.03, .022, .01], tone(m[0], .7), 4)]
    for _ in range(n):
        t = R.random() ** 1.4; a = R.uniform(-1.2, 1.2); s = size * R.uniform(.75, 1.25)
        out.append(blade((x + R.uniform(-.5, .5) * wide * (1 - .7 * t), y - R.uniform(.02, .09), z + high * t), (math.sin(a), -.35, -math.cos(a)), (0, -1, .4), s, s * .85, tone(R.choice(m), R.uniform(.8, 1.2)), .4, .15))
    return out


def flags(R, x, y, z, w, d, nx, ny, thick, m, gap=.02):
    """A floor or a flat roof of slabs, each with worn edges and its own tone."""
    out = []
    for j in range(ny):
        cut = [i / nx + (R.uniform(-.2, .2) / nx if 0 < i < nx else 0) for i in range(nx + 1)]
        out += [Solid.box(((b - a) * w - gap, d / ny - gap, thick + R.uniform(-.012, .012)), tone(m if isinstance(m, str) else R.choice(m), R.uniform(.92, 1.08)), (x - w / 2 + (a + b) / 2 * w, y - d / 2 + (j + .5) * d / ny, z)) for a, b in zip(cut, cut[1:])]
    return out


def oct4(w, d, z, x=0, y=0, c=.26):
    """A square with cut corners, for lofts."""
    k = min(w, d) * c
    return [vec(x + a, y + b, z) for a, b in ((-w + k, -d), (w - k, -d), (w, -d + k), (w, d - k), (w - k, d), (-w + k, d), (-w, d - k), (-w, -d + k))]


def block(R, x, y, z, w, d, h, m, c=.05):
    """One worn stone or brick that stands on z."""
    j = R.uniform(-.012, .012); m = tone(m if isinstance(m, str) else R.choice(m), R.uniform(.92, 1.08))
    row = lambda up, e: [vec(x + a * (w / 2 - e) + j, y + b * (d / 2 - e) + j, up) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    return Solid.loft([row(z, 0), row(z + h - c, 0), row(z + h, c)], lambda i, k: tone(m, 1.18 if i else 1.), cap0=m, cap1=tone(m, 1.05))


def hip(R, low, top, m, rows=5, wide=.5, thick=.07, cap=None):
    """Split boards on the four sides between two rings of four points."""
    low, top, out = [Vector(p) for p in low], [Vector(p) for p in top], []
    for i in range(4):
        a, b, c, d = low[i], low[(i + 1) % 4], top[i], top[(i + 1) % 4]
        for r in range(rows):
            t, u = r / rows, min(1., (r + 1.12) / rows)
            out += shingles(R, (a.lerp(c, t), b.lerp(d, t), a.lerp(c, u), b.lerp(d, u)), m, 1, wide, thick)
        if cap: out.append(beam(a.lerp(c, -.01) + UP * thick, c + UP * thick, .15, .13, cap))
    return out


def cone(R, x, y, z0, r0, z1, r1, m, rows=4, n=12, thick=.06):
    """Split boards round a cone."""
    out = []
    at = lambda q, t, h: vec(x + math.cos(q) * (r0 + (r1 - r0) * t), y + math.sin(q) * (r0 + (r1 - r0) * t), z0 + (z1 - z0) * t + h)
    for r in range(rows):
        k0 = max(5, round(n * (1 - .5 * r / rows)))
        for k in range(k0):
            a, b = (k + r % 2 * .5) * math.tau / k0 + .015, (k + 1 + r % 2 * .5) * math.tau / k0 - .015
            lo, hi, q = r / rows - R.uniform(0, .04), min(1., (r + 1.2) / rows), R.uniform(.86, 1.14)
            out.append(Solid.loft([[at(e, lo, -.02), at(e, lo, thick), at(e, hi, thick * .5), at(e, hi, -.05)] for e in (a, b)], lambda i, k, q=q: tone(m, q * (.66 if k == 0 else 1.)), tone(m, .75)))
    return out
