"""Quartz Y16, slate Y17, sandstone Y18, ice Z36, boulder Z37. Colors as the rocks in art/world."""
from stones import *


def quartz():
    g = Goods('Y16', 'Quartz', 16)
    c = [g.mat(n, v, .85) for n, v in (('Quartz light', (218, 215, 208)), ('Quartz', (190, 188, 186)), ('Quartz dark', (154, 153, 160)), ('Quartz deep', (128, 126, 134)), ('Quartz fresh', (238, 228, 210)))]
    r = [g.mat(n, v, .95) for n, v in (('Quartz base light', (146, 140, 136)), ('Quartz base', (128, 122, 120)), ('Quartz base dark', (100, 96, 98)))]
    lumps(g, [((.0, .006, .018), (.092, .062, .034), (0, 4, 20), 12), ((.062, -.018, .014), (.046, .044, .028), (0, 0, 60), 10), ((-.066, -.006, .016), (.042, .046, .030), (8, 0, 10), 10)], r, wear=.008)
    for at, rad_, body, tip, roll, chop in (((-.012, .012, .016, 6, 200), .037, .088, .028, 12, None), ((.044, .002, .014, 24, 98), .030, .064, .023, 40, ((.5, -.45, .8), .84)), ((-.058, .000, .014, 27, 262), .028, .052, .021, 5, None),
                                      ((.014, -.040, .012, 30, 22), .024, .036, .018, 28, None), ((-.034, -.036, .010, 38, 320), .019, .028, .014, 50, None)):
        crystal(g, stand(*at), rad_, body, tip, c, roll=roll, chop=chop)
    flat(g); g.save(.22, 0)


def slate():
    g = Goods('Y17', 'Slate', 5); li, mid, da, fr = (g.mat(n, v, .9) for n, v in (('Slate light', (102, 110, 124)), ('Slate', (76, 83, 98)), ('Slate dark', (54, 59, 73)), ('Slate fresh', (150, 157, 166))))
    lean = turn(x=7, y=-9); z = .0
    for i, (x, y, a, b, h, spin, n) in enumerate(((.006, .004, .108, .078, .017, 10, 7), (-.012, .002, .096, .074, .013, 45, 6), (.014, .010, .088, .062, .019, 80, 7), (-.010, .012, .070, .056, .011, 20, 5), (.016, .004, .046, .042, .012, 70, 5))):
        P = [(V(g.rng.uniform(-.05, .05), g.rng.uniform(-.05, .05), 1), h), (V(0, 0, -1), 0)]
        for k in range(n):
            w = math.radians(spin + 360/n*k + g.rng.uniform(-14, 14)); d = V(math.cos(w), math.sin(w), g.rng.uniform(-.25, .35)); P.append((d, V(d.x*a, d.y*b, 0).length*g.rng.uniform(.84, 1.02)))
            if g.rng.random() < .45: e = V(d.x, d.y, 2.4); P.append((e, V(d.x*a*.80, d.y*b*.80, h*2.4).length*0 + (abs(d.x*d.x)*a + d.y*d.y*b)*.86/e.length + h*2.4/e.length))
        def paint(n, c, j, i=i): return (li if g.rng.random() < .8 or i > 2 else mid) if n.z > .93 else fr if n.z > .5 else da if n.z < -.5 or n.x > .55 else (da, mid, mid)[g.rng.randrange(3)]
        g.solid(P, paint, lean @ Matrix.Translation(V(x, y, z)), .012); z += h + .0012
    # one leaf has split off and leans on the pile
    P = [(V(0, 0, 1), .009), (V(0, 0, -1), 0)] + [(V(math.cos(w), math.sin(w), .1), q) for w, q in ((.2, .040), (1.5, .030), (2.7, .044), (3.9, .034), (5.2, .032))]
    g.solid(P, lambda n, c, i: li if n.z > .9 else mid if n.x < .3 else da, Matrix.Translation(V(.058, -.078, .010)) @ turn(x=14, y=4, z=-20), .012)
    lo = min(p.z for P, _ in g.shells[:1] for p in P); g.move(Matrix.Translation(V(0, 0, -lo-.012))); flat(g); g.save(.22, 0)


def sandstone():
    g = Goods('Y18', 'Sandstone', 18); C = {n: g.mat('Sandstone '+n if n else 'Sandstone', v, .92) for n, v in (('', (146, 88, 64)), ('light', (172, 112, 80)), ('dark', (106, 60, 47)), ('band', (178, 124, 92)), ('soft', (88, 54, 46)), ('fresh', (208, 146, 106)))}
    tilt = turn(y=15, x=-6); n = 8; sides = []
    for k in range(n): a = math.tau*(k + g.rng.uniform(-.26, .26))/n; sides.append((V(math.cos(a), math.sin(a), g.rng.uniform(-.1, .22)), math.hypot(math.cos(a)*.108, math.sin(a)*.080)*g.rng.uniform(.93, 1.04)))
    z = -.035
    for name, h, inset, cut in (('dark', .046, 1, 0), ('band', .016, 1.02, 0), ('', .032, .99, .10), ('soft', .012, .89, 0), ('light', .034, .96, .5), ('band', .012, .84, .5)):
        P = [(V(0, 0, 1), z+h), (V(0, 0, -1), -z)] + [(d, q*inset*g.rng.uniform(.975, 1.015) + V(d).normalized().z*z*.3) for d, q in sides]
        if cut: P.append((V(.85, -.35, .35), .060 if cut < .3 else .044 + z*.2))
        for d, q in sides[::3] if name in ('light', '') else ():
            e = V(d.x, d.y, 1.3).normalized(); P.append((e, e.dot(V(d.x*q*.93, d.y*q*.93, z+h*.9))))
        def paint(nn, c, i, name=name): return C['fresh'] if nn.dot(V(.85, -.35, .35).normalized()) > .98 and name in ('light', 'band') and cut else C['light'] if nn.z > .55 and name not in ('soft', 'dark') else C[name] if g.rng.random() < .75 or name in ('soft', 'band') else C['dark' if nn.x > 0 else 'light']
        g.solid(P, paint, tilt, .012); z += h + .0004
    flat(g); g.save(.22, 0)


def ice():
    g = Goods('Z36', 'Ice', 36); c = [g.mat(n, v, .55) for n, v in (('Ice light', (214, 230, 236)), ('Ice', (178, 206, 220)), ('Ice dark', (138, 174, 196)), ('Ice deep', (108, 146, 174)), ('Ice frost', (236, 242, 242)))]
    P = [(V(1, .06, .05), .098), (V(-1, .1, .08), .094), (V(.05, -1, .10), .072), (V(-.08, 1, .04), .072), (V(.07, -.05, 1), .082), (V(0, 0, -1), .070),
         (V(1, -1, .8), .118), (V(-1, -.7, 1), .121), (V(.6, .9, 1.1), .124), (V(-.9, 1, .1), .108), (V(.2, -1, 1.1), .107), (V(1, -.9, -.4), .117)]
    def paint(n, q, i):
        if n.z > .9: return c[0]
        if n.z > .45: return c[4] if n.y < .2 else c[0]
        return c[3] if n.z < -.2 or n.x > .8 else c[2] if n.x > .3 or n.y > .5 else c[1]
    k = len(g.shells); g.solid(worn(P, .007, 60), paint, None, .02)
    # cracks inside show as paler and deeper planes on the big faces
    S, F = g.shells[k]; out = []
    for f, m in F:
        q = [S[i] for i in f]
        if len(f) < 5 or m in (c[4],) or sum(((q[i]-q[0]).cross(q[i+1]-q[0]) for i in range(1, len(q)-1)), Vector()).length < .012: out.append((f, m)); continue
        n = len(f); a = 0; b = n//2; i0, i1 = len(S), len(S)+1; S += [q[a].lerp(q[a+1], .42), q[b].lerp(q[(b+1) % n], .55)]
        j = c.index(m); x, y = [f[a], i0, i1] + [f[t] for t in range(b+1, n)], [i0] + [f[t] for t in range(1, b+1)] + [i1]
        out += [(x, m), (y, c[max(j-1, 0)] if j else c[1])]
        for e, v in ((a, i0), (b, i1)): out.append(((f[e], f[(e+1) % n]), v))
    F[:] = stitch(out)
    g.solid([(turn(10, 6, 30) @ V(*d), q) for d, q in (((1, 0, .1), .030), ((-1, .1, 0), .028), ((0, 1, .1), .022), ((0, -1, .2), .023), ((.1, 0, 1), .022), ((0, 0, -1), .02), ((1, -1, 1), .035))], paint, Matrix.Translation(V(.108, -.072, -.052)), .03)
    g.solid(worn([(V(1, .1, .16), .050), (V(-1, .05, .2), .046), (V(0, -1, .05), .036), (V(.1, 1, .1), .036), (V(-.35, -.1, 1), .098), (V(.9, 0, 1), .098), (V(0, 0, -1), .07), (V(-1, -1, .5), .062)], .006, 60), paint, Matrix.Translation(V(-.052, .078, 0)) @ turn(z=14, y=-5), .02)
    g.move(Matrix.Translation(V(0, 0, .07))); flat(g); g.save(.25, 0)


def stitch(faces):
    """Put the new points of split edges into the faces beside them. Entries ((a, b), v) name an edge and its new point."""
    cut = {}; body = []
    for f, m in faces:
        if len(f) == 2 and isinstance(m, int): cut[frozenset(f)] = cut.get(frozenset(f), []) + [m]
        else: body.append((list(f), m))
    out = []
    for f, m in body:
        n = []
        for i, a in enumerate(f):
            b = f[(i+1) % len(f)]; n.append(a); v = cut.get(frozenset((a, b)))
            if v: n += v
        out.append((tuple(n), m))
    return out


def boulder():
    g = Goods('Z37', 'Boulder', 41); r = g.shades('Boulder', (118, 112, 106), (1.17, 1, .80, .62), .95); lich = g.mat('Lichen', (138, 140, 110), .95); fresh = g.mat('Boulder fresh', (140, 132, 122), .95)
    P = ball(g.rng, 23, (.285, .235, .205), .17); hit = V(-.5, -.75, .42).normalized(); P.append((hit, .196))
    def paint(n, c, i): return fresh if n.dot(hit) > .985 else r[0] if n.z > .62 else r[3] if n.z < -.45 else r[2] if n.z < -.05 or n.x > .74 else lich if n.y > .1 and n.z > .3 and g.rng.random() < .3 else r[1]
    g.solid(worn(P, .035, 32), paint, None, .03); g.rest(); g.save(.55, 0)
