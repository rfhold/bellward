"""Ingredients Z38 to Z48."""
from food import *
from plants import mound, pack, tie, stalks

CLAY = (158, 98, 68)


def wheat():
    """Sheaf: straw spread out at the foot, a cord round the waist, heavy ears that bend over."""
    g = Food('Z38', 'Wheat', 5)
    st = [g.mat('Straw light', (214, 180, 108)), g.mat('Straw', (188, 150, 84)), g.mat('Straw dark', (156, 120, 66))]; e = g.shades('Ear', (206, 160, 82), (1.14, 1, .78)); awn = g.mat('Beard', (222, 192, 128)); cord, knot = g.mat('Cord', (146, 104, 66)), g.mat('Cord dark', (116, 80, 52))
    spots = pack((5, 4, 1), .0165); ends = stalks(g, spots, .0078, .17, .12, 3.0, st, 3, 1.3, .06, more=(-.01, .015, .035, .01, -.015, .02, .045, .04, .015, .055, .03)); tie(g, spots, .009, -.02, .014, cord, knot)
    for i, (p, d) in enumerate(ends):
        l = .088*g.rng.uniform(.92, 1.1); bow = V(0, d.y*.4, -.24); q = [p - d*.006, p + d*l*.35, p + d*l*.72 + bow*l*.22, p + d*l + bow*l*.55]; n = 5
        P = [along(q, k/n) for k in range(n+1)]; R = [.006, .0145, .0112, .0148, .0100, 0]
        g.tube(P, R, lambda a, j: e[(a+j) % 2] if a % 2 == 0 else e[2 if j in (0, 3) else 1], 4, wob=.05, roll=.5)
        if i % 3 == 0: a = (P[-1]-P[-3]).normalized(); g.tube([P[-2], P[-1] + a*.040 + V(0, g.rng.uniform(-.008, .008), .004)], [.0032, 0], awn, 3)
    g.save(.42, 0)


def flour():
    """Small sack, its mouth rolled down, heaped with flour, a wooden scoop in it."""
    g = Food('Z39', 'Flour', 4)
    c = g.shades('Sack', (184, 154, 112), (1.1, 1, .84), .95); roll = g.mat('Sack rim', (206, 180, 138), .95); f = g.shades('Flour', (236, 228, 208), (1.03, .98, .9), .95); w = g.shades('Wood', (138, 94, 60), (1.15, .85)); band = g.mat('Sack band', (134, 82, 62), .95)
    n = 12; prof = [(.060, 0), (.082, .014), (.088, .046), (.080, .058), (.081, .072), (.070, .098), (.064, .112), (.078, .110), (.083, .122), (.076, .133), (.064, .130), (.058, .112)]; R = []
    for i, (r, z) in enumerate(prof): R.append([V(math.cos(a)*k, math.sin(a)*k*.86, z + (.005*math.sin(2*a+1) + .003*math.sin(3*a) if i > 4 else 0)) for j in range(n) for a in [math.tau*j/n] for k in [r*(1 + (.045*math.sin(4*a+.5) + .035*math.sin(3*a+2))*(i < 6) + g.rng.uniform(-.015, .015))]])
    g.loft(R, lambda i, j: band if i == 3 else roll if i in (7, 8, 9) else c[2] if i in (0, 6, 10) else c[(j*2+i) % 3 if (j+i) % 3 else 0], (c[2], f[2]))
    mound(g, (0, 0, .116), (.066, .057, .040), f, 24, rough=.12)
    for x, y, r in ((-.082, -.070, .026), (-.108, -.044, .014), (-.052, -.094, .013)): mound(g, (x, y, .002), (r*1.2, r, r*.5), f, 11, rough=.2)
    p, d = V(.012, -.006, .146), V(.62, -.20, .55).normalized(); g.tube([p, p + d*.055, p + d*.100, p + d*.108], [.0085, .0075, .0095, .006], lambda i, j: w[j % 2], 6)
    M_ = aim(p, -d, (0, 0, 1)); g.loft([[V(math.cos(a)*r, y, math.sin(a)*r*.8) for a in (math.tau*k/7 for k in range(7))] for r, y in ((.010, -.004), (.024, .008), (.025, .045), (.020, .045), (.018, .014))], lambda i, j: w[j % 2], at=M_)
    g.save(.21, 0)


def honey():
    """Clay pot full of honey that runs over the lip; a piece of comb stands in it."""
    g = Food('Z40', 'Honey', 6)
    cl = g.shades('Clay', CLAY, (1.14, 1, .82)); lip = g.mat('Clay rim', (182, 122, 86)); inn = g.mat('Clay inside', (104, 66, 50)); h = g.shades('Honey', (206, 134, 40), (1.16, 1, .8), .7); wax = g.shades('Comb', (218, 170, 88), (1.1, 1, .84)); cell = g.mat('Cell', (156, 92, 32))
    n = 12; g.turned([(.046, 0), (.050, .010), (.070, .032), (.074, .056), (.064, .080), (.052, .090), (.053, .096), (.064, .100), (.064, .110), (.054, .111), (.047, .090)], lambda i, j: lip if i in (6, 7, 8) else inn if i > 8 else cl[2] if i in (0, 4) else cl[(j*3+i) % 3 if j % 2 else 1], n, .02)
    g.turned([(.0485, .094), (.0485, .103), (.030, .106), (0, .106)], lambda i, j: h[0] if i else h[2], n, .0)
    def run(a, w, low):   # honey running over the lip and down the belly
        P = [(.044, .102, .6), (.059, .1115, .9), (.0665, .105, .9), (.0640, .092, .8), (.0680, .078, .8)] + ([(.0745, .060, 1.0), (.0725, .046, 1.25), (.069, .036, .7)] if low else [(.071, .069, .5)])
        g.tube([pol(a + (i % 2)*2, q) + V(0, 0, z) for i, (q, z, _) in enumerate(P)], [w*k for *_, k in P], lambda i, j: h[(1, 0, 0, 1, 2, 2)[j]], 6, flat=.55)
    run(-62, .0125, True); run(-104, .009, False); run(24, .009, False)
    M_ = at(-.004, .006, .118) @ turn(-14, 16, -24); O = [(-.040, -.034), (.034, -.036), (.040, .010), (.030, .040), (.004, .034), (-.014, .046), (-.038, .030)]   # comb, upright
    hexes = [[(x + math.cos(a)*.0098, y + math.sin(a)*.0098) for a in (math.radians(60*k+30) for k in range(6))] for x, y in ((-.021, -.012), (.0, -.012), (.021, -.012), (-.0105, .0062), (.0105, .0062), (-.021, .0244))]
    g.sheet(O, lambda u, v: (u, 0, v), lambda x, y, r: wax[1] if r is None else h[2] if r % 3 else cell, .020, (), hexes, rim=wax[0], under=wax[2], at=M_)
    g.save(.165, 0)


def milk():
    """Pottery jug with a handle and a spout, milk to the brim and one run of milk on the side."""
    g = Food('Z41', 'Milk', 3)
    c = g.shades('Clay', (166, 142, 116), (1.12, 1, .82)); foot = g.mat('Bare clay', (142, 92, 66)); inn = g.mat('Clay inside', (112, 92, 76)); mk_ = g.shades('Milk', (240, 232, 214), (1, .95), .7); n = 14
    prof = [(.044, 0), (.047, .010), (.062, .040), (.065, .066), (.056, .096), (.042, .122), (.041, .136), (.050, .158), (.045, .158), (.037, .140), (.037, .132)]
    W = [1 + g.rng.uniform(-.015, .015) for _ in range(n)]; R = []
    for i, (r, z) in enumerate(prof):
        q = []
        for j in range(n):
            a = 360*j/n; s = max(0, 1 - abs((a - 180 + 180) % 360 - 180)/34)*(i in (7, 8))   # spout at 180 degrees
            q.append(pol(a, r*W[j] + .022*s) + V(0, 0, z + .008*s))
        R.append(q)
    g.loft(R, lambda i, j: foot if i < 2 else c[0] if i == 7 else inn if i > 7 else c[2] if i == 5 else c[(j*2+i) % 3 if j % 2 else 1], (foot, inn))
    g.turned([(.0375, .134), (.0405, .1465), (.022, .148), (0, .148)], lambda i, j: mk_[j % 2] if i == 1 else mk_[0], n, 0)
    P = [V(.042, 0, .146), V(.074, 0, .150), (V(.098, 0, .126)), V(.094, 0, .090), V(.060, 0, .062)]; g.body([(p, .0105, .0065) for p in [along(P, k/7) for k in range(8)]], lambda i, j: c[(0, 0, 1, 2, 2, 1)[j]], 6, wob=.05, up=(0, 1, 0), roll=.5)
    g.tube([V(-.060, 0, .162), V(-.0735, -.001, .158), V(-.058, -.002, .140), V(-.050, -.003, .118), V(-.060, -.004, .096), V(-.066, -.004, .084)], [.005, .0075, .007, .0065, .0075, .003], lambda i, j: mk_[j % 2], 5, flat=.8)
    g.save(.175, 0)


def cap(g, M_, r, h, c, gill, stem, l, w, tilt=0, n=11):
    """Mushroom: M_ stands at the foot, +z up the stem."""
    b = tilt*l; g.body([(V(0, 0, 0), w*1.15, w*1.1), (V(b*.1, 0, l*.22), w*1.3, w*1.25), (V(b*.5, 0, l*.62), w*.92, w*.9), (V(b, 0, l*1.02), w*.95, w*.95)], lambda i, j: stem[(j+i) % 2] if j < 5 else stem[2], 7, wob=.06, up=(0, 1, 0), M=M_)
    W = [1 + g.rng.uniform(-.06, .05) for _ in range(n)]; D = [g.rng.uniform(-.06, .06)*h for _ in range(n)]
    ring = lambda k, z: [V(math.cos(math.tau*j/n)*r*k*W[j], math.sin(math.tau*j/n)*r*k*W[j], z + D[j]*k) for j in range(n)]
    g.loft([ring(.30, .10*h), ring(.92, -.10*h), ring(1, .10*h), ring(.86, .52*h), ring(.48, .90*h), [V(0, 0, h)]], lambda i, j: gill[j % 2] if i == 0 else c[2] if i == 1 else g.pick(c, (3, 5, 1)) if i < 4 else c[0], (gill[1], c[0]), M_ @ at(b, 0, l) @ turn(y=math.degrees(tilt)*.8))


def mushrooms():
    """Three thick brown caps from one foot, and one that lies on its side."""
    g = Food('Z42', 'Mushrooms', 7)
    c = g.shades('Cap', (122, 82, 56), (1.2, 1, .76)); gill = [g.mat('Pores', (206, 180, 128)), g.mat('Pores shade', (182, 152, 102))]; st = g.shades('Stem', (218, 200, 166), (1.05, .96, .84)); soil = g.shades('Soil', (88, 66, 50), (1.15, 1, .8)); grass = g.mat('Blade', (100, 122, 66))
    cap(g, at(-.022, .022, .004), .066, .048, c, gill, st, .092, .024, .10); cap(g, at(.050, .010, .004) @ turn(z=-30), .046, .036, c, gill, st, .056, .019, .25); cap(g, at(-.064, -.022, .004) @ turn(z=200), .036, .030, c, gill, st, .036, .015, .25)
    mound(g, (-.012, .008, .0), (.082, .052, .016), soil, 18, rough=.2)
    cap(g, at(.052, -.098, .058) @ V(0, 0, 1).rotation_difference(V(.28, .80, -.42)).to_matrix().to_4x4(), .040, .030, c, gill, st, .056, .016, .05)
    for a, l in ((160, .05), (100, .055), (20, .04)): p = pol(a, .058); g.leaf(aim(p + V(-.012, .008, .004), pol(a) + V(0, 0, .8)), l, .009, (grass, grass), grass, grass, [(.4, 1)], droop=.4, thick=.0025)
    g.save(.23, 0)


def coconut():
    """One whole nut with its beard and three dark eyes, one half with thick white flesh, a splinter of shell."""
    g = Food('Z43', 'Coconut', 5)
    h = g.shades('Husk', (112, 76, 52), (1.24, 1, .76), .95); fib = g.mat('Fibre', (166, 124, 84), .95); w = g.shades('Flesh', (240, 232, 214), (1, .95, .88)); sh = g.mat('Shell edge', (84, 56, 42)); eye = g.mat('Nut eye', (50, 36, 32)); water = g.mat('Hollow', (214, 206, 188))
    c = V(-.052, .026, .062); g.solid([(d, k*.062) for d, k in ball(g.rng, 30, (1.1, 1, 1), .05)], lambda n, c_, i: h[0] if n.z > .7 else h[2] if n.z < -.1 else g.pick(h, (2, 5, 2)), Matrix.Translation(c))
    f = V(.45, -.80, .42).normalized(); M_ = aim(c, V(0, 0, 1).cross(f), f)   # +z of M_ looks out of the face with the eyes
    for a in (90, 210, 330): p = M_ @ (pol(a, .019) + V(0, 0, .0575)); g.solid(ball(g.rng, 8, (.0088, .0088, .006), .05), lambda *a: eye, Matrix.Translation(p) @ M_.to_3x3().to_4x4(), .05)
    for k in range(9):   # beard, combed back from the eyes
        a = 40*k + 14; b = g.rng.uniform(42, 60); u = lambda q, r: M_ @ (pol(a, math.sin(math.radians(q))*r) + V(0, 0, math.cos(math.radians(q))*r)); g.tube([u(b, .062), u(b+22, .0655), u(b+42, .068)], [.0024, .0036, 0], fib, 3)
    n = 13; R = .062; M2 = at(.066, -.030, .048) @ turn(z=-20) @ turn(x=26, y=8); W = [1 + g.rng.uniform(-.03, .03) for _ in range(n)]
    def ring(r, z): return [V(math.cos(math.tau*j/n)*r*W[j], math.sin(math.tau*j/n)*r*W[j], z + (.003*math.sin(j*2.3) if z > -.01 else 0)) for j in range(n)]
    g.loft([ring(.022, -.052), ring(.046, -.038), ring(.060, -.012), ring(.061, .006), ring(.0555, .008), ring(.044, .007), ring(.034, -.014), ring(.016, -.028)], lambda i, j: h[2] if i == 0 else h[(j*2+i) % 3] if i < 3 else sh if i == 3 else w[0] if i == 4 else w[1 + (j+i) % 2] if i == 5 else water, (h[2], water), M2)
    g.slab([(-.020, -.010), (.002, -.018), (.022, -.006), (.010, .014), (-.012, .012)], .007, lambda *a: w[0], (h[1], h[2]), top=lambda x, y: -8*(x*x+y*y), M=at(-.030, -.078, .003) @ turn(4, -5, 30))
    g.save(.25, 0)


def dates():
    """Cluster: strands from one yellow stalk, hung with long brown fruits."""
    g = Food('Z44', 'Dates', 9)
    d = g.shades('Date', (124, 66, 40), (1.3, 1, .72), .75); ripe = g.shades('Date ripe', (88, 46, 36), (1.3, 1, .75), .75); st = g.shades('Stalk', (198, 154, 84), (1.12, .88)); cup = g.mat('Date cup', (212, 176, 112)); cut = g.mat('Stalk cut', (226, 204, 152))
    g.tube([V(-.170, .022, .030), V(-.125, .012, .034), V(-.080, .002, .032), V(-.050, 0, .028)], [.0125, .010, .0095, .007], lambda i, j: st[j % 2], 6, (cut, st[1]), wob=.06, flat=.7)
    for k, (way, l, z) in enumerate(((-40, .125, .018), (-20, .155, .018), (-2, .168, .038), (18, .155, .018), (38, .130, .018), (6, .110, .060))):
        P = [V(-.060, 0, .028), V(-.060, 0, .028) + pol(way*.7, l*.5) + V(0, 0, (z-.028)*.6 + .008), V(-.060, 0, 0) + pol(way, l) + V(0, 0, z)]; g.tube(P, [.0048, .0036, .0022], st[k % 2], 3, None)
        for q in range(3):
            t = 1 - q*.23; p = along(P, t); s = (1 if (q+k) % 2 else -1) if q else 0; u = (pol(way + s*62) + V(0, 0, .10 if q else -.05)).normalized(); m = ripe if (k*2+q) % 3 == 0 else d; r = .0160*g.rng.uniform(.92, 1.08); h = .048*g.rng.uniform(.92, 1.08)
            o = p + u*.003; o.z = max(o.z, .014)
            g.tube([o, o + u*h*.30, o + u*h*.74, o + u*h], [r*.60, r, r*.86, r*.32], lambda i, j: m[(0, 0, 1, 2, 2)[j] if i else 1], 5, (cup, m[2]), wob=.05, roll=.5)
    g.save(.31, 0)


def cactus():
    """Cut pads of the prickly pear with red fruits on the edge, groups of pale thorns."""
    g = Food('Z45', 'Cactus', 6)
    c = g.shades('Pad', (102, 130, 84), (1.18, 1, .78)); th = g.mat('Thorn', (226, 212, 170)); f = g.shades('Fruit', (142, 48, 58), (1.25, 1, .76)); crown = g.mat('Fruit top', (196, 124, 92)); cut = g.mat('Cut', (196, 204, 146)); cut2 = g.mat('Cut heart', (170, 184, 118))
    def pad(M_, l, w, t, fruits, seed):
        r = random.Random(seed); O = [(0, .10), (.13, .16), (.32, .60), (.55, .94), (.76, 1.0), (.93, .70), (1, .24)]
        o = [(w/2*k*r.uniform(.96, 1.04), l*y) for y, k in O]; L = o + [(-x*r.uniform(.96, 1.04), y) for x, y in o[::-1]]; mid = (0, l*.55); n = len(L)
        ring = lambda k, z: [V(mid[0]+(x-mid[0])*k, mid[1]+(y-mid[1])*k if y > .001 or k > .99 else mid[1]+(y-mid[1])*k, z) for x, y in L]
        g.loft([ring(.55, 0), ring(.88, t*.14), ring(1, t*.5), ring(.88, t*.86), ring(.5, t*1.02)], lambda i, j: (cut if i in (1, 2) else cut2) if j == n-1 and i in (1, 2) else c[2] if i < 2 else c[(j*2+i) % 3 if j % 3 == 0 else (i+1) % 2], (c[2], c[0]), M_)
        for x, y in ((-.22, .40), (.20, .36), (-.02, .58), (-.30, .70), (.30, .66), (.04, .82)):
            p = V(x*w, y*l, t*.98)
            for q in (60, 200, 320): g.tube([M_ @ (p - V(0, 0, t*.1)), M_ @ (p + pol(q + x*200, .009) + V(0, 0, .013))], [.0016, 0], th, 3)
        for a, s in fruits:
            i = min(range(len(L)), key=lambda i: abs(math.degrees(math.atan2(L[i][1]-mid[1], L[i][0]))-a)); q = V(L[i][0], L[i][1], t*.5); u = (q - V(0, mid[1], t*.5)).normalized(); b = q - u*.008
            g.tube([M_ @ (b + u*k*s) for k in (0, .012, .030, .044, .046)], [k*s for k in (.008, .0135, .0165, .0125, .011)], lambda i, j: crown if i == 3 else f[(1, 0, 0, 1, 2, 2)[j]], 6, (f[2], crown), wob=.05)
    pad(at(-.030, -.105, .006) @ turn(z=14, x=2), .205, .135, .026, ((86, 1.05), (48, .95), (118, .9)), 3)
    pad(at(.112, -.058, .016) @ turn(z=62, y=0) @ turn(x=11, y=-6), .150, .102, .022, ((100, .85),), 8)
    g.save(.30, 0)


def swamp_herbs():
    """Bunch of round notched marsh leaves on long stalks, wet roots still on, small white flowers."""
    g = Food('Z46', 'Swamp herbs', 8)
    st = g.shades('Herb stalk', (128, 122, 82), (1.14, .9)); lf = g.shades('Marsh leaf', (66, 96, 74), (1.24, 1, .76)); lf2 = g.shades('Marsh leaf old', (102, 112, 62), (1.2, 1, .78)); vein = g.mat('Leaf vein', (142, 162, 108)); root = g.shades('Root', (92, 70, 58), (1.2, .85)); wh = g.mat('Petal', (228, 224, 206)); eye = g.mat('Flower eye', (204, 164, 78)); cord, knot = g.mat('Reed tie', (178, 158, 98)), g.mat('Reed tie dark', (142, 122, 74))
    spots = pack((3, 2), .013); tie(g, spots, .0075, -.050, .013, cord, knot)
    def round_leaf(M_, r, m):
        n = 9; O = [(0, -.22)] + [(math.cos(math.radians(a))*k, math.sin(math.radians(a))*k) for i in range(n) for a, k in [(-68 + 316*i/(n-1), 1.0 if i % 2 == 0 else .92)]]
        ribs = [[(-.05, -.10), (.0, -.16), (.05, -.10), (.045, .30), (0, .84), (-.045, .30)]]
        g.sheet([(x*r, y*r) for x, y in O], lambda x, y: (x, y, .9*(x*x+y*y)/r*.30 - .16*y), lambda x, y, q: vein if q is not None else m[0] if x*.6+y > .1*r else m[1], .0045, [(-.5*r, .1*r), (.5*r, .1*r)], [[(x*r, y*r) for x, y in q] for q in ribs], under=m[2], at=M_)
    for i, (w, l, z, r, m) in enumerate(((-42, .115, .012, .044, lf), (-14, .175, .016, .052, lf), (20, .165, .014, .048, lf2), (46, .110, .014, .042, lf), (2, .105, .056, .046, lf))):
        s = V(-.050, *spots[i]); d = pol(w); e = V(-.030, spots[i][0], 0) + d*l + V(0, 0, z+.012); g.tube([V(-.105, spots[i][0]*1.4, spots[i][1]+.004), s, (s+e)/2 + V(0, 0, .010), e], [.0050, .0055, .0045, .0032], st[i % 2], 3)
        round_leaf(aim(e + V(0, 0, .002), d + V(0, 0, .10), V(0, -.25, 1)), r, m)
    for i, (w, l) in enumerate(((33, .150), (8, .215))):
        e = V(-.03, 0, .040) + pol(w, l) + V(0, 0, (.022, .022, .016)[i]); g.tube([V(-.05, .0, .022), e*.5 + V(-.02, 0, .034), e], [.0036, .003, .0024], st[0], 3)
        P = [pol(36*k, .0190 if k % 2 == 0 else .0085) + V(0, 0, .004 if k % 2 == 0 else .001) for k in range(10)]; M_ = aim(e, pol(w), V(.1, -.25, 1)); g.add([V(0, 0, -.005), V(0, 0, .002)] + P, [((1, 2+k, 2+(k+1) % 10), wh) for k in range(10)] + [((0, 2+(k+1) % 10, 2+k), wh) for k in range(10)], M_)
        g.solid(ball(g.rng, 7, (.0055, .0055, .004), .05), lambda *a: eye, M_ @ at(0, 0, .003), .05)
    for y, l, b in ((-.018, .056, -.018), (.002, .074, .004), (.018, .050, .020)): g.tube([V(-.098, y*.8, .012), V(-.098-l*.5, y*1.3, .008), V(-.098-l, y*1.6+b, .004)], [.0046, .0034, 0], root[y > 0], 3)
    mound(g, (-.104, 0, .010), (.020, .022, .011), (root[0], root[0], root[1]), 11, rough=.2)
    g.save(.33, 0)


def lichen():
    """Pale curled lobes and small cups on a flake of dark stone."""
    g = Food('Z47', 'Lichen', 10)
    s = g.shades('Flake', (94, 90, 88), (1.2, 1, .74)); l = g.shades('Lichen', (176, 186, 156), (1.1, 1, .84)); un = g.mat('Lichen under', (112, 104, 86)); o = g.shades('Lichen yellow', (196, 172, 98), (1.08, .9)); cu = g.mat('Cup', (150, 112, 76))
    O = [(-.120, -.030), (-.070, -.074), (.010, -.066), (.072, -.082), (.122, -.030), (.108, .038), (.050, .066), (-.020, .058), (-.082, .072), (-.126, .024)]
    g.slab(O, .026, lambda x, y, r: s[0] if x + y > -.02 else s[1], (s[1], s[2]), top=lambda x, y: .008*math.sin(x*22) + .05*y, inner=[(-.05, 0), (.04, -.01)], inset=.9)
    def rosette(x, y, z, r, m, n, seed, lift):   # lobes ruffled at the edge
        q = random.Random(seed); a0 = q.uniform(0, 360); D = []
        for k in range(n):
            a = a0 + 360*k/n; w = 180/n; D += [(a - w*.62, r*q.uniform(.86, 1.0)), (a, r*q.uniform(1.0, 1.14)), (a + w*.62, r*q.uniform(.86, 1.0)), (a + w, r*.52)]
        P = [tuple(pol(a, k)[:2]) for a, k in D]
        def place(u, v): e = math.hypot(u, v)/r; b = math.atan2(v, u); return (u, v, lift*max(0, e-.35)**1.4*(1 + .45*math.sin(b*n*.5+seed)))
        g.sheet(P, place, lambda x, y, r_: m[0] if math.hypot(x, y) > .62*r else m[1], .005, [tuple(pol(a0 + 360*(k+.5)/n*1.0 + 180/n, r*.30)[:2]) for k in range(n)], under=un, rim=m[0], at=at(x, y, z) @ turn(q.uniform(-7, 7), q.uniform(-7, 7)))
    for v in ((-.052, -.008, .030, .058, l, 6, 2, .030), (.046, .010, .034, .052, l, 6, 5, .028), (-.006, -.034, .036, .036, l, 4, 9, .026), (.086, -.036, .030, .030, o, 4, 4, .018), (-.088, .038, .034, .030, o, 5, 7, .016)): rosette(*v)
    for x, y, h, r in ((-.056, .000, .044, .0125), (-.034, .012, .058, .0135), (-.070, .020, .036, .010), (.044, .020, .050, .013)):   # little goblets
        b = V(x, y, .034); t = V(g.rng.uniform(-.006, .006), g.rng.uniform(-.006, .006), h); g.body([(b, .0045, .0045), (b + t*.65, .0042, .0042), (b + t, r, r)], l[1], 5, end=[(.72, .000, l[0]), (.3, -.008, cu)], wob=.06, up=(0, 1, 0))
    g.save(.27, 0)


def nightshade():
    """Upright sprig: pointed leaves in uneven pairs, single black berries on a green star, one hanging purple bell."""
    g = Food('Z48', 'Nightshade', 11)
    st = g.shades('Stem', (122, 94, 96), (1.2, .85)); lf = g.shades('Leaf', (82, 108, 74), (1.25, 1, .76)); rib = g.mat('Leaf rib', (138, 134, 104)); b = g.shades('Black berry', (56, 46, 66), (1.7, 1, .66), .6); cal = g.shades('Star', (124, 148, 92), (1.12, .85)); bell = g.shades('Bell', (112, 72, 104), (1.22, .86)); cut = g.mat('Stem cut', (178, 164, 118))
    P = [(-.170, -.030, .010), (-.080, -.008, .020), (.0, .004, .030), (.080, .0, .030), (.135, -.010, .026)]
    g.tube([along(P, t/6) for t in range(7)], [.0078, .0072, .0066, .006, .005, .0042, .003], lambda i, j: st[j % 2], 5, (cut, st[0]), wob=.08)
    for t, way, l, w, up, r in ((.30, 66, .128, .058, 6, -6), (.30, -52, .085, .040, 4, 8), (.60, 58, .122, .056, 10, -8), (.62, -78, .078, .036, 0, 6), (.86, 40, .104, .046, 16, -6), (1, -4, .098, .042, 10, 0)):
        p = along(P, t); d = V(math.cos(math.radians(way)), math.sin(math.radians(way)), math.tan(math.radians(up))).normalized(); g.tube([p, p + d*.020], [.0036, .003], st[0], 3); g.leafy(p + d*.017, way, up, l, w, lf, rib, r, ((.16, .62), (.42, 1), (.74, .5)), droop=.24)
    def berry(p, r, d):
        S = [pol(36*k, r*(1.75 if k % 2 == 0 else .74)) + V(0, 0, -r*.62 + (r*.34 if k % 2 == 0 else 0)) for k in range(10)]; M_ = aim(p, d.cross(V(1, .3, 0)), d); g.add([V(0, 0, -r*.98), V(0, 0, -r*.45)] + S, [((1, 2+k, 2+(k+1) % 10), cal[0]) for k in range(10)] + [((0, 2+(k+1) % 10, 2+k), cal[1]) for k in range(10)], M_)
        R = [[pol(60*k + 30*(i % 2), r*q) + V(0, 0, r*h) for k in range(6)] for i, (q, h) in enumerate(((.55, -.80), (1, -.10), (.70, .68)))]; g.loft(R + [[V(0, 0, r*.98)]], lambda i, j: b[2] if i == 0 else b[(1, 0, 1, 2, 2, 1)[j]] if i == 1 else b[0] if j == 1 else b[1], (b[2], b[1]), M_)
    for x, y, z, t, r in ((-.034, -.072, .028, .37, .0215), (.036, -.060, .030, .60, .0225), (.092, -.070, .026, .78, .020), (.030, .034, .060, .50, .021), (.150, -.058, .024, .92, .0175)):
        p, q = along(P, t), V(x, y, z); d = (V(q.x-p.x, q.y-p.y, 0)*.4 + V(0, 0, .045)).normalized(); g.tube([p, (p+q)/2 + V(0, 0, .012), q - d*r*.9], [.0032, .0028, .003], st[0], 3); berry(q, r, d)
    p = along(P, .14); q = p + V(-.012, -.040, .016); d = V(-.25, -.9, -.25).normalized(); g.tube([p, p + V(-.004, -.022, .018), q], [.003, .0026, .0026], st[0], 3)
    g.body([(q, .006, .006), (q + d*.012, .013, .013), (q + d*.036, .0145, .0145), (q + d*.050, .020, .020)], lambda i, j: cal[1] if i == 0 else bell[j % 2], 6, end=[(.72, -.004, bell[1]), (.3, -.020, bell[1])], wob=.05)
    g.save(.33, 0)
