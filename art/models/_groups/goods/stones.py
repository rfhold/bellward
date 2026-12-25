"""Ore lumps Y01 to Y08, coal Y09, rough crystals Y10 to Y14, jade Y15."""
from shapes import *


def lumps(g, chunks, tones, rough=.16, wear=.012):
    """Broken body of a few convex chunks: (middle, size, turn, number of planes). Returns their planes in place."""
    out = []
    for c, s, t, n in chunks:
        P = [((turn(*t) @ N).normalized(), d) for N, d in ball(g.rng, n, s, rough)]
        out.append((V(c), P))
        g.solid(worn(P, wear), lambda n, c, i: tones[0] if n.z > .72 else tones[2] if n.z < -.2 or g.rng.random() < .22 else tones[1], Matrix.Translation(V(c)))
    return out


def ore(tag, name, metal, rock, patina=None, variant=0):
    """metal: light, mid, dark. rock: mid color."""
    g = Goods(tag, name, 11 + variant); r = g.shades('Rock', rock, (1.16, 1, .8), .95)
    m = [g.mat(f'Metal {n}', c, .75) for n, c in zip(('light', 'mid', 'dark'), metal)]; p = patina and g.mat('Patina', patina, .9)
    big = [[((0, 0, .075), (.105, .085, .08), (0, 12, 10), 13), ((.075, .02, .045), (.055, .06, .05), (20, 0, 40), 10), ((-.07, -.035, .04), (.052, .05, .045), (0, 30, 0), 10)],
           [((-.01, 0, .07), (.095, .09, .078), (15, -14, 60), 12), ((-.078, .015, .05), (.055, .055, .058), (0, 20, 15), 10), ((.07, -.035, .042), (.058, .05, .045), (25, 0, 80), 10)]][variant]
    bodies = lumps(g, big, r)
    tone = lambda n, c, i: m[0] if n.z > .62 or g.rng.random() < .15 else m[2] if n.z < .02 or n.x > .75 else m[1]
    # each vein is a chain of broken patches that follow the body and stand out of it: body, from, to, patches, width, height
    veins = [[(0, (-.75, -.35, .75), (.45, -.8, .12), 5, .026, .010), (0, (.1, -.5, .9), (.75, .5, .7), 3, .019, .008), (1, (.35, -.85, .35), (.8, .1, .75), 3, .018, .008), (2, (-.75, -.5, .5), (.1, -.95, .2), 2, .017, .008)],
             [(0, (.8, -.3, .6), (-.5, -.8, .2), 5, .027, .010), (0, (-.1, -.4, .9), (-.7, .5, .7), 3, .02, .008), (1, (-.6, -.7, .45), (-.4, .2, .9), 3, .017, .008), (2, (.0, -.9, .4), (.8, -.3, .6), 2, .019, .008)]][variant]
    for b, start, end, count, wide, high in veins:
        c, P = bodies[b]; start, end = V(start).normalized(), V(end).normalized()
        for k in range(count):
            t = (k+.5)/count; d = start.lerp(end, t); d = (d + V([g.rng.uniform(-.17, .17) for _ in range(3)])).normalized()
            far = min(q/N.dot(d) for N, q in P if N.dot(d) > .05); run = (end-start-d*(end-start).dot(d)).normalized(); over = d.cross(run)
            w = wide*(.92 - .9*abs(t-.45))*g.rng.uniform(.8, 1.2); h = high*g.rng.uniform(.6, 1.3); a0 = g.rng.uniform(0, 60)
            Q = [(N, q+h) for N, q in P if N.dot(d) > -.1] + [(-d, -far*.55)]
            for i in range(6):
                a = math.radians(a0 + i*60 + g.rng.uniform(-18, 18)); n = (run*math.cos(a) + over*math.sin(a) + d*g.rng.uniform(.15, .7)).normalized()
                Q.append((n, n.dot(d*far) + w*g.rng.uniform(.75, 1.15)*math.hypot(1.55*math.cos(a), math.sin(a))))
            pick = g.rng.random()
            g.solid(Q, (lambda n, c, i: p) if patina and pick < .25 else tone, Matrix.Translation(c), .05)
    flat(g); g.save(.22, 0)


def flat(g, z=0):
    """Cut everything level with the ground."""
    keep = []
    for P, F in g.shells:
        b = bmesh.new(); W = [b.verts.new(p) for p in P]; names = []
        for f, m in F:
            q = b.faces.new([W[i] for i in f])
            if m not in names: names.append(m)
            q.material_index = names.index(m)
        cut = bmesh.ops.bisect_plane(b, geom=b.verts[:]+b.edges[:]+b.faces[:], plane_co=(0, 0, z), plane_no=(0, 0, 1), clear_inner=True, dist=1e-4)
        if not b.verts: b.free(); continue
        edges = [e for e in b.edges if e.is_boundary]
        if edges: bmesh.ops.contextual_create(b, geom=edges)
        bmesh.ops.remove_doubles(b, verts=b.verts, dist=4e-4); bmesh.ops.dissolve_degenerate(b, dist=1e-4, edges=b.edges)
        b.normal_update(); b.verts.index_update()
        keep.append(([v.co.copy() for v in b.verts], [([v.index for v in f.verts], names[f.material_index]) for f in b.faces])); b.free()
    g.shells[:] = keep


def coal():
    g = Goods('Y09', 'Coal', 5)
    c = [g.mat(f'Coal {n}', v, r) for n, v, r in (('light', (92, 92, 98), .7), ('mid', (56, 55, 59), .8), ('dark', (36, 35, 38), .9), ('sheen', (124, 126, 134), .6))]
    # coal breaks along three nearly square directions
    for (x, y, z), (a, b, h), t in [((-.02, .01, .062), (.066, .058, .062), (6, -9, 18)), ((.062, -.012, .045), (.042, .05, .046), (-8, 14, -12)), ((-.075, -.03, .036), (.036, .038, .036), (10, 8, 40)),
                                    ((.02, -.062, .032), (.042, .03, .032), (0, -12, 28)), ((.03, .05, .06), (.045, .036, .05), (12, 10, 5)), ((-.035, -.012, .118), (.04, .034, .02), (4, 10, 50))]:
        P = [(V(s*1, g.rng.uniform(-.14, .14), g.rng.uniform(-.14, .14)), a) for s in (1, -1)] + [(V(g.rng.uniform(-.14, .14), s, g.rng.uniform(-.14, .14)), b) for s in (1, -1)] + [(V(g.rng.uniform(-.14, .14), g.rng.uniform(-.14, .14), s), h) for s in (1, -1)]
        for k in range(4):
            n = V(g.rng.choice((-1, 1)), g.rng.choice((-1, 1)), g.rng.choice((-.2, 1, 1))).normalized(); P.append((n, (abs(n.x)*a+abs(n.y)*b+abs(n.z)*h)*g.rng.uniform(.72, .86)))
        def paint(n, c_, i):
            n = turn(*t) @ n
            return (c[3] if g.rng.random() < .35 else c[0]) if n.z > .45 else c[2] if n.z < 0 or n.x > .6 else c[0] if g.rng.random() < .3 else c[1]
        g.solid(worn(P, .007, 60), paint, Matrix.Translation(V(x, y, z)) @ turn(*t), .03)
    flat(g); g.save(.22, 0)


def crystal(g, at, r, body, tip, cols, sides=6, chop=None, barrel=0, roll=None):
    """Uncut crystal along +z. body: length of the prism, tip: length of the point. barrel: how far the sides bulge, as a slope.
    chop: (normal, share of the length) of a broken tip."""
    a0 = g.rng.uniform(0, 60) if roll is None else roll; P = []
    for i in range(sides):
        a = math.radians(a0 + 360/sides*i); d = V(math.cos(a), math.sin(a), 0); q = r*g.rng.uniform(.84, 1.1)
        if barrel: P += [(V(d.x, d.y, s*barrel), V(d.x*q, d.y*q, body*.48).dot(V(d.x, d.y, s*barrel).normalized())) for s in (1, -1)]
        else: P.append((d, q))
        if tip: n = V(d.x, d.y, r/tip*g.rng.uniform(.85, 1.2)); P.append((n, V(d.x*q, d.y*q, body*g.rng.uniform(.9, 1.06)).dot(n.normalized())))
    P += [(V(0, 0, -1), r*.6), (V(g.rng.uniform(-.1, .1), g.rng.uniform(-.1, .1), 1), body + tip*.96 if tip else body)]
    if chop: P.append((V(chop[0]), V(chop[0]).normalized().z*(body+tip)*chop[1]))
    rot = at.to_3x3(); hit = V(chop[0]).normalized() if chop else None
    def paint(n, c, i):
        if hit and n.dot(hit) > .985: return cols[4]
        w = rot @ n; q = w.dot(V(-.5, -.45, .75).normalized())
        return cols[0] if q > .72 else cols[1] if q > .3 else cols[2] if q > -.25 else cols[3]
    g.solid(worn(P, .009, 60) if sides == 4 else P, paint, at, .03)


def stand(x, y, z, lean, way):
    """Matrix for a crystal at a point, leaning by some degrees to a compass direction (0 is the front)."""
    return Matrix.Translation(V(x, y, z)) @ turn(z=way) @ turn(x=lean)


def dull(gem, k=.88):
    """Colors of the cut gem, a little grayer and darker: light, mid, dark, deep, broken face."""
    gray = lambda c: mix(shade(c, k), (sum(c)/3*k,)*3, .14)
    g = [gray(c) for c in gem]; return [mix(g[0], g[1], .5), mix(g[1], g[2], .4), g[2], shade(g[3], .92), mix(g[0], (235, 230, 225), .35)]


def cluster(tag, name, gem, rock, crystals, seed=3):
    g = Goods(tag, name, seed); r = g.shades('Rock', rock, (1.16, 1, .8), .95)
    c = [g.mat(f'Crystal {n}', v, .8) for n, v in zip(('light', 'mid', 'dark', 'deep', 'broken'), dull(gem))]
    k = g.rng.uniform
    lumps(g, [((0, .004, .018), (.074, .06, .034), (0, 6, k(0, 90)), 12), ((.05, -.02, .014), (.04, .038, .026), (0, 0, k(0, 90)), 10), ((-.05, .008, .013), (.042, .042, .026), (10, 0, k(0, 90)), 10)], r, wear=.008)
    for a in crystals:
        a = dict(a); crystal(g, stand(*a.pop('at')), a.pop('r'), a.pop('body'), a.pop('tip'), c, **a)
    flat(g); g.save(.22, 0)


def jade():
    g = Goods('Y15', 'Jade', 8)
    skin = g.shades('River skin', (116, 134, 108), (1.14, 1, .84)); rind = g.mat('Rind', (126, 134, 100))
    face = [g.mat('Jade light', (172, 208, 178), .7), g.mat('Jade', (150, 192, 160), .7), g.mat('Jade vein', (120, 168, 136), .7)]
    n = 74; P = []
    for i in range(n):
        z = 1 - 2*(i+.5)/n; a = i*2.39996; r = math.sqrt(1-z*z); d = V(r*math.cos(a), r*math.sin(a), z)
        k = 1 + .07*math.sin(d.x*2.6+1) + .05*math.sin(d.y*3+d.z*2); P.append(V(d.x*.125*k, d.y*.088*k, d.z*.07*k))
    N = V(-.42, -.62, .66).normalized(); off = .062
    side = N.cross(V(0, 0, 1)).normalized(); up = side.cross(N)
    b = bmesh.new()
    # rim of the cut: where the stone meets the plane
    rim = []
    for i in range(16):
        a = math.tau*i/16; d = side*math.cos(a)+up*math.sin(a); lo, hi = 0, .2
        for _ in range(30):
            t = (lo+hi)/2; q = N*off+d*t; e = V(q.x/.125, q.y/.088, q.z/.07).length; e /= 1 + .07*math.sin(q.x/.125*2.6+1)+.05*math.sin(q.y/.088*3+q.z/.07*2)
            lo, hi = (t, hi) if e < 1 else (lo, t)
        rim.append(N*off + d*lo*.985)
    Q = [p for p in P if p.dot(N) < off and min((p-r).length for r in rim) > .02]
    [b.verts.new(p) for p in Q+rim]; bmesh.ops.convex_hull(b, input=b.verts); bmesh.ops.dissolve_limit(b, angle_limit=math.radians(3), verts=b.verts, edges=b.edges); b.normal_update()
    b.faces.ensure_lookup_table(); cut = max(b.faces, key=lambda f: f.normal.dot(N)*f.calc_area())
    inner = bmesh.ops.inset_region(b, faces=[cut], thickness=.006, depth=0, use_even_offset=True)['faces']
    F = []; b.verts.index_update(); b.verts.ensure_lookup_table(); b.normal_update(); P2 = [v.co.copy() for v in b.verts]
    for f in b.faces:
        w = [v.index for v in f.verts]
        if f is cut:
            q = [b.verts[i].co.copy() for i in w]; k = len(w)
            # a darker streak runs bent through the cut
            h = k//2; p, z = (q[0]+q[-1])/2, (q[h]+q[h+1])/2; e = len(P2); n = up.normalized()
            P2 += [p.lerp(z, .36)+n*.008, p.lerp(z, .7)-n*.002, p.lerp(z, .4)-n*.002, p.lerp(z, .66)-n*.010]
            F += [(w[:h+1] + [e+1, e], face[0]), ([w[0], e, e+1, w[h], w[h+1], e+3, e+2, w[k-1]], face[2]), (w[h+1:] + [e+2, e+3], face[1])]
        elif f in inner: F.append((w, rind))
        else: F.append((w, skin[0] if f.normal.z > .62 else skin[2] if f.normal.z < -.15 or f.normal.x > .72 else skin[1]))
    g.add(P2, F); b.free()
    g.move(Matrix.Translation(V(0, 0, .062))); flat(g); g.save(.23, 0)
