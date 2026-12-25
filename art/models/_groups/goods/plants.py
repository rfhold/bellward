"""Foraged things Z02 to Z09."""
from shapes import *


def pack(rows, gap):
    """Middles of stalks lying in rows on the ground, as (y, z)."""
    return [((i-(n-1)/2)*gap, k*gap*.88) for k, n in enumerate(rows) for i in range(n)]


def tie(g, spots, r, x, wide, m, knot):
    """Cord round the stalks at x, with a knot on top and two loose ends."""
    P = sorted({(round(y+r*math.cos(a), 5), round(z+r*math.sin(a), 5)) for y, z in spots for a in (math.tau*k/6 for k in range(6))}); H = []
    for Q in (P, P[::-1]):   # hull
        h = []
        for p in Q:
            while len(h) > 1 and (h[-1][0]-h[-2][0])*(p[1]-h[-2][1]) - (h[-1][1]-h[-2][1])*(p[0]-h[-2][0]) <= 1e-9: h.pop()
            h.append(p)
        H += h[:-1]
    H = [p for i, p in enumerate(H) if math.dist(p, H[i-1]) > r*.55]; c = [sum(p[k] for p in H)/len(H) for k in (0, 1)]; n = len(H)
    grow = lambda p, d: (p[0] + (p[0]-c[0])/math.dist(p, c)*d, p[1] + (p[1]-c[1])/math.dist(p, c)*d)
    for s in (-1, 1):
        prof = [(-.5, .001), (-.36, .006), (.36, .006), (.5, .001)]; V_ = []; F = []; o = x + s*wide*.55
        for u, d in prof: V_ += [(o + u*wide + .3*wide*p[0]/r*.1, *grow(p, d)) for p in H]
        for i in range(4):
            for j in range(n): F.append(((i*n+j, i*n+(j+1) % n, (i+1) % 4*n+(j+1) % n, (i+1) % 4*n+j), m))
        g.add(V_, F)
    top = max(H, key=lambda p: p[1] - abs(p[0])*.3); k = V(x, top[0], top[1]+.007)
    g.solid(ball(g.rng, 8, (.013, .012, .009)), lambda *a: knot, Matrix.Translation(k), .08)
    for s in (-1, 1): g.tube([k, k+V(.012*s+.004, -.022, .004), k+V(.026*s, -.046, -.014)], [.0045, .004, .003], knot, 3)


def stalks(g, spots, r, back, front, spread, m, sides=4, lift=.0, var=.03, more=None):
    """Straight stalks along x through the tie at 0. Returns the point and direction at each front end."""
    out = []
    for i, (y, z) in enumerate(spots):
        a, b = front*(1 + g.rng.uniform(-var, var)*3) + (more[i] if more else 0), back*(1 + g.rng.uniform(-var, var)*2.4)
        w = y*spread + g.rng.uniform(-.2, .2)*r; h = z*(1 + (spread-1)*.55) + lift*(z+r*2)
        P = [V(-b, y*(1 + (spread-1)*.3), z*1.12), V(0, y, z), V(a*.55, y+(w-y)*.42, z+(h-z)*.42), V(a, w, h)]
        g.tube(P, [r*1.05, r, r*.9, r*.62], m[i % len(m)], sides, (m[-1], m[-1]), roll=g.rng.random()); out.append((P[3], (P[3]-P[2]).normalized()))
    return out


def hemp():
    g = Goods('Z02', 'Hemp', 4)
    st = [g.mat('Stalk light', (168, 164, 98)), g.mat('Stalk', (142, 142, 80)), g.mat('Stalk cut', (204, 192, 140))]
    leaf = g.shades('Leaf', (76, 112, 62), (1.2, 1, .8)); rib = g.mat('Leaf rib', (142, 164, 96)); cord, knot = g.mat('Cord', (178, 140, 92)), g.mat('Cord dark', (146, 108, 68))
    spots = pack((4, 3, 1), .0205); ends = stalks(g, spots, .009, .15, .17, 2.1, st, lift=.5); tie(g, spots, .0105, -.02, .012, cord, knot)
    fans = [(0, .0, -48, 8, 1), (3, .0, 46, 8, 1), (1, .02, -16, 18, 1.12), (5, .01, 24, 26, 1.1), (7, .012, 2, 36, 1.1)]
    for e, off, way, up, size in fans:
        p, d = ends[e]; dirn = V(math.cos(math.radians(way)), math.sin(math.radians(way)), math.sin(math.radians(up))*.55).normalized(); hub = p + dirn*(.022+off)
        g.tube([p - d*.004, hub+dirn*.004], [.004, .003], rib, 3); M = aim(hub, dirn)
        for a, k in ((0, 1), (27, .88), (-27, .88), (57, .66), (-57, .66), (98, .38), (-98, .38))[:5 if e in (5, 7) else 7]:
            f = M @ turn(z=a, x=g.rng.uniform(-6, 4)) @ Matrix.Translation(V(0, .008, 0))
            g.leaf(f, .118*k*size, .027*k*size+.002, (leaf[0], leaf[1]), rib, leaf[2], [(.46, 1)], fold=.35, droop=.22, thick=.004, ribw=.16)
    g.save(.45, 0)


def reeds():
    g = Goods('Z03', 'Reeds', 7)
    st = [g.mat('Reed light', (158, 156, 98)), g.mat('Reed', (130, 136, 80)), g.mat('Reed cut', (206, 196, 148))]
    head, lit, tip = g.mat('Head', (106, 66, 42)), g.mat('Head light', (134, 88, 56)), g.mat('Spike', (190, 160, 104))
    blade = [g.mat('Blade light', (124, 142, 86)), g.mat('Blade', (98, 118, 68)), g.mat('Blade dark', (78, 96, 58))]; cord, knot = g.mat('Cord', (178, 140, 92)), g.mat('Cord dark', (146, 108, 68))
    spots = pack((4, 3), .0175); ends = stalks(g, spots, .0062, .17, .155, 3.3, st, lift=1.6, var=.03, more=(0, .04, .012, .03, .058, .0, .045)); tie(g, spots, .0078, -.015, .011, cord, knot)
    for i, (p, d) in enumerate(ends):
        q = p - d*.006; n = .082*g.rng.uniform(.9, 1.12)
        g.tube([q, q+d*.007, q+d*(n-.008), q+d*n], [.007, .0148, .014, .006], lambda a, j: lit if j in (1, 2) else head, 5, (head, head), roll=.3)
        g.tube([q+d*(n-.002), q+d*(n+.03)], [.0035, 0], tip, 3)
    for y, z, a, up, l in ((-.034, .012, -19, 6, .27), (.034, .014, 20, 8, .25), (-.006, .032, -7, 24, .27), (.04, .002, 34, 2, .2)):
        g.leaf(aim(V(-.03, y, z), V(math.cos(math.radians(up))*math.cos(math.radians(a)), math.sin(math.radians(a)), math.sin(math.radians(up)))), l, .017, blade[:2], blade[0], blade[2], [(.12, .8), (.5, 1), (.8, .7)], fold=.4, droop=.32, thick=.003, ribw=.1)
    g.save(.45, 0)


def flax():
    g = Goods('Z06', 'Flax', 3)
    st = [g.mat('Flax light', (178, 176, 108)), g.mat('Flax', (148, 154, 86)), g.mat('Flax cut', (212, 200, 146))]
    petal = [g.mat('Petal light', (134, 164, 218), .85), g.mat('Petal', (102, 134, 200), .85), g.mat('Petal under', (80, 106, 170), .85)]; eye = g.mat('Flower eye', (236, 220, 156)); pod = g.mat('Pod', (174, 142, 82))
    cord, knot = g.mat('Cord', (178, 140, 92)), g.mat('Cord dark', (146, 108, 68))
    spots = pack((4, 4, 2), .0095); ends = stalks(g, spots, .0032, .17, .2, 7.6, st, 3, 2.6, .05, more=(-.03, .0, .02, -.02, .015, -.045, -.01, .03, -.04, .035)); tie(g, spots, .0042, -.02, .009, cord, knot)
    for i, (p, d) in enumerate(ends):
        face = (d*.75 + V(0, g.rng.uniform(-.3, .3), .9)).normalized(); M = aim(p + face*.002, d, face) ; r = .0285*g.rng.uniform(.88, 1.12); a0 = g.rng.uniform(0, 72)
        ring = [V(q*math.cos(a), q*math.sin(a), h) for k in range(10) for a in [math.radians(a0+36*k)] for q, h in [((r, .006) if k % 2 == 0 else (r*.68, .003))]]
        g.add([(0, 0, .0), (0, 0, -.005)] + ring, [((0, 2+k, 2+(k+1) % 10), petal[(k//2) % 2]) for k in range(10)] + [((1, 2+(k+1) % 10, 2+k), petal[2]) for k in range(10)], M)
        g.solid([(V(0, 0, 1), .003), (V(0, 0, -1), .003)] + [(V(math.cos(a), math.sin(a), 0), .0042) for a in (math.tau*k/4 for k in range(4))], lambda *a: eye, M @ Matrix.Translation(V(0, 0, .002)))
        if i % 3 == 1:
            q = p - d*.045; s = q + V(.02, .02 if i % 2 else -.02, .016); g.tube([q, s], [.0022, .0018], st[0], 3); g.solid(ball(g.rng, 7, (.008, .008, .009), .1), lambda *a: pod, Matrix.Translation(s), .08)
    g.save(.45, 0)


def leaves():
    g = Goods('Z04', 'Leaves', 6)
    twig = g.mat('Twig', (112, 80, 56)); cut = g.mat('Twig cut', (196, 164, 118)); A = [g.shades(f'Leaf {n}', c, (1.13, 1, .74)) for n, c in (('a', (92, 134, 66)), ('b', (108, 142, 70)), ('c', (78, 118, 62)))]; rib = g.mat('Leaf rib', (160, 180, 108))
    path = [(-.15, -.012, .012), (-.07, .004, .02), (.02, .0, .026), (.1, .012, .028)]
    g.tube([along(path, t/5) for t in range(6)], [.0075, .0068, .006, .0052, .0045, .003], twig, 5, (cut, twig), wob=.1)
    prof = [(.1, .42), (.3, .93), (.52, 1), (.76, .64)]
    for i, (t, way, up, l, roll) in enumerate(((.24, -62, 4, .135, 10), (.42, 58, 10, .15, -8), (.56, -44, 20, .155, 14), (.74, 40, 22, .145, -14), (.88, -22, 12, .135, 6), (1, 12, 30, .15, 0))):
        p = along(path, t); d = V(math.cos(math.radians(way)), math.sin(math.radians(way)), math.tan(math.radians(up))).normalized(); c = A[i % 3]
        g.tube([p, p+d*.022], [.0032, .0026], twig, 3); g.leaf(aim(p+d*.02, d) @ turn(y=roll), l, l*.54, (c[0], c[1]), rib, c[2], prof, fold=.24, droop=.3, thick=.004, ribw=.055)
    g.save(.33, 0)


def heartleaf():
    g = Goods('Z05', 'Heartleaf', 2)
    top = g.shades('Leaf', (66, 104, 74), (1.2, 1, .72)); vein = g.mat('Red vein', (172, 58, 56)); edge = g.mat('Leaf edge', (112, 78, 64)); stem = g.mat('Stem', (146, 56, 54)); cut = g.mat('Stem cut', (198, 150, 118))
    half = [(0, .0), (.1, -.17), (.28, -.25), (.47, -.13), (.54, .14), (.41, .52), (.22, .8), (0, 1.06)]
    out = half + [(-x, y) for x, y in half[-2:0:-1]]
    ribs = [[(-.03, .03), (.03, .03), (.018, .5), (0, .94), (-.018, .5)]]
    for s in (-1, 1): ribs += [[(s*x, y) for x, y in r] for r in ([(.045, .05), (.36, -.09), (.055, .115)], [(.04, .2), (.4, .27), (.04, .26)], [(.035, .44), (.27, .58), (.03, .5)])]
    path = [(-.16, -.02, .008), (-.08, .0, .016), (.0, .006, .026), (.06, .0, .04)]
    g.tube([along(path, t/5) for t in range(6)], [.0062, .006, .0055, .005, .0045, .0035], stem, 5, (cut, stem))
    for t, way, up, size, roll in ((.35, -66, 6, .118, 6), (.52, 62, 8, .125, -6), (.78, -30, 22, .135, 10), (1, 22, 26, .15, -4)):
        p = along(path, t); d = V(math.cos(math.radians(way)), math.sin(math.radians(way)), math.tan(math.radians(up))).normalized(); q = p + d*.042
        g.tube([p, p+d*.022+V(0, 0, .005), q+d*size*.05], [.0034, .003, .0026], stem, 3)
        g.sheet([(x*size, y*size) for x, y in out], lambda x, y: (x, y, .3*abs(x) - 2.3*y*y/size*.14 - 1.2*x*x/size), lambda x, y, r: vein if r is not None else top[0] if x < 0 else top[1],
                .0042, regions=[[(x*size, y*size) for x, y in r] for r in ribs], under=top[2], rim=edge, at=aim(q, d) @ turn(y=roll))
    g.save(.33, 0)


def quickroot():
    g = Goods('Z07', 'Quickroot', 5)
    r = g.shades('Root', (222, 172, 124), (1.09, 1, .86)); ring = g.mat('Root ring', (182, 124, 82)); leaf = g.shades('Top', (96, 134, 70), (1.15, 1, .78)); rib = g.mat('Top rib', (168, 184, 112))
    def paint(i, j): return ring if i in rings and j % 7 < 5 else r[0] if j in (1, 2) else r[2] if j in (4, 5) else r[1]
    for M, k in ((Matrix.Translation(V(0, -.045, .02)) @ turn(z=-9), 1), (Matrix.Translation(V(.0, .05, .02)) @ turn(z=11, x=180), .88)):
        s = len(g.shells); rings = (3, 6)
        main = [(.105, 0, .004), (.06, .002, .003), (.0, -.004, 0), (-.06, .006, -.002), (-.12, .03, -.006), (-.17, .034, -.008)]
        T = [0, .06, .2, .3, .325, .46, .6, .62, .8, 1]; R = [.014, .027, .031, .027, .026, .021, .0155, .015, .008, 0]
        g.tube([along(main, t) for t in T], R, paint, 7, (r[2], r[2]), wob=.07)
        rings = ()
        for q, w in (([(-.03, -.002, 0), (-.07, -.028, .001), (-.12, -.036, -.003), (-.155, -.066, -.008)], .019), ([(.03, .012, 0), (.0, .034, .004), (-.04, .052, .0), (-.085, .078, -.006)], .013)):
            g.tube([along(q, t/4) for t in range(5)], [w, w*.92, w*.72, w*.45, 0], paint, 6, wob=.08)
        for way, up, l in ((-34, 12, .085), (32, 10, .09), (-6, 34, .1), (12, -4, .075)):
            d = V(math.cos(math.radians(way)), math.sin(math.radians(way)), math.tan(math.radians(up))).normalized(); p = V(.1, 0, .004)
            g.tube([p, p+d*l*.45], [.0045, .003], rib, 3); g.leaf(aim(p+d*l*.36, d), l*.8, .034, leaf[:2], rib, leaf[2], [(.3, .85), (.62, 1)], fold=.3, droop=.25, thick=.004, ribw=.1)
        g.move(M @ Matrix.Scale(k, 4), s)
    g.save(.33, 0)


def mound(g, at, size, m, n=26, seed=None, rough=.13):
    """Low uneven dome. m: light, mid, dark."""
    P = []
    for i in range(n):
        z = 1 - 1.25*(i+.5)/n; a = i*2.39996 + g.rng.uniform(-.3, .3); q = math.sqrt(max(0, 1-z*z)); k = 1 + g.rng.uniform(-rough, rough*.6); P.append(V(math.cos(a)*q*size[0]*k, math.sin(a)*q*size[1]*k, z*size[2]*k))
    return g.hull(P, lambda n, c, i: m[0] if n.z > .72 or n.z > .35 and g.rng.random() < .25 else m[2] if n.z < .22 else m[1], at if isinstance(at, Matrix) else Matrix.Translation(V(at)), 7)


def moss():
    g = Goods('Z08', 'Moss', 9)
    m = [g.shades(f'Moss {n}', c, (1.16, 1, .78)) for n, c in (('a', (104, 122, 66)), ('b', (90, 110, 62)), ('c', (118, 130, 70)))]; soil = g.shades('Soil', (98, 74, 56), (1.12, 1, .78)); root = g.mat('Root thread', (150, 118, 84))
    big = ((0, 0, .078, .064, .058, 0), (.066, .014, .062, .056, .046, 1), (-.068, .012, .06, .056, .042, 2), (.03, -.05, .062, .044, .036, 2), (-.046, -.046, .052, .042, .032, 1), (.022, .052, .062, .042, .04, 1))
    low = ((.108, -.03, .036, .034, .024, 0), (-.112, -.022, .034, .036, .022, 0), (.082, .052, .036, .03, .026, 2), (-.06, .058, .04, .03, .026, 0), (.074, -.066, .032, .026, .02, 1), (-.004, -.086, .036, .022, .02, 0))
    for x, y, a, b, h, k in big + low: mound(g, (x, y, .012), (a, b, h), m[k], 24 if a > .045 else 15, rough=.17)
    # the torn side: earth and threads under the front edge
    for x, y, a, b, w in ((.0, .0, .112, .074, 10), (-.058, -.05, .046, .032, 30), (.05, -.058, .04, .03, 100)):
        g.solid([(V(0, 0, 1), .012), (V(0, 0, -1), .012)] + [(V(math.cos(q), math.sin(q), g.rng.uniform(-.7, .3)), V(math.cos(q)*a, math.sin(q)*b, 0).length*g.rng.uniform(.85, 1.15)) for q in (math.tau*(i+g.rng.uniform(-.25, .25))/8 for i in range(8))],
                lambda n, c, i: soil[0] if n.z > .5 else soil[2] if n.z < -.3 else soil[1], Matrix.Translation(V(x, y, .008)) @ turn(z=w), .03)
    for a in (-112, -66, -150):
        d = V(math.cos(math.radians(a)), math.sin(math.radians(a)), 0); p = V(d.x*.1, d.y*.076, .006); g.tube([p, p+d*.026+V(0, 0, .003), p+d*.044+V(.007, 0, -.004)], [.003, .0022, 0], root, 3)
    g.save(.27, 0)


def berries():
    g = Goods('Z09', 'Berries', 5)
    b = g.shades('Berry', (138, 32, 44), (1.28, 1, .74), .75); eye = g.mat('Berry eye', (70, 28, 34)); twig = g.mat('Twig', (112, 80, 56)); cut = g.mat('Twig cut', (196, 164, 118)); leaf = g.shades('Leaf', (88, 122, 66), (1.15, 1, .75)); rib = g.mat('Leaf rib', (158, 174, 108))
    path = [(-.15, .03, .012), (-.07, .02, .034), (.02, .012, .046), (.1, -.004, .04)]
    g.tube([along(path, t/5) for t in range(6)], [.0068, .0062, .0055, .0048, .004, .003], twig, 5, (cut, twig), wob=.1)
    def berry(p, r, d):
        M = aim(p, d); R = [[V(math.cos(a)*r*q, h*r, math.sin(a)*r*q) for a in (math.tau*(k+.5*i)/6 for k in range(6))] for i, (q, h) in enumerate(((.5, -.84), (1, -.12), (.62, .76), (.26, .7)))]
        g.loft(R, lambda i, j: eye if i == 2 else b[(1, 0, 0, 1, 2, 2)[j]] if i == 1 else b[(1, 1, 0, 1, 2, 2)[j]], (b[1], eye), M)
    for i, (x, y, z, t) in enumerate(((.115, -.03, .022, 1), (.085, -.064, .021, .95), (.13, .016, .022, 1), (.05, -.036, .024, .8), (.046, -.082, .02, .8), (.09, -.018, .055, .92), (.01, -.056, .022, .66), (.02, -.022, .05, .66), (-.03, -.046, .02, .5))):
        p, q = along(path, t), V(x, y, z); d = V(q.x-p.x+.01, q.y-p.y-.01, .35*(q.z-p.z)+.012).normalized(); berry(q, .021*g.rng.uniform(.9, 1.08), d); g.tube([p, (p+q)/2+V(0, 0, .007), q], [.0026, .0022, .002], twig, 3)
    for t, way, up, l, roll in ((.2, 70, 6, .10, -8), (.3, -60, 2, .095, 8), (.52, 62, 14, .12, -8), (.74, 80, 10, .1, -4), (.98, 28, 20, .1, 0)):
        p = along(path, t); d = V(math.cos(math.radians(way)), math.sin(math.radians(way)), math.tan(math.radians(up))).normalized()
        g.tube([p, p+d*.016], [.003, .0024], twig, 3); g.leaf(aim(p+d*.014, d) @ turn(y=roll), l, l*.5, leaf[:2], rib, leaf[2], [(.24, .82), (.55, 1), (.8, .6)], fold=.26, droop=.32, thick=.004, ribw=.07)
    g.save(.33, 0)
