"""What the animals and mobs of the island leave behind, Z22 to Z35. Colors as the creatures in art/animals."""
from shapes import *
from plants import mound


def ragged(g, L, out=.006, least=.02):
    """Tufts along a closed outline."""
    R = []
    for i, p in enumerate(L):
        a, b = V(p), V(L[(i+1) % len(L)]); n = V(b.y-a.y, a.x-b.x)
        R += [p] if n.length < least else [p, tuple(a.lerp(b, g.rng.uniform(.4, .6)) + n.normalized()*g.rng.uniform(-out*.5, out))]
    return R


def hide():
    """Cattle hide folded twice to a flat packet: two bends at the front and one at the back."""
    g = Goods('Z22', 'Hide', 22); h = g.shades('Cow hair', (112, 68, 46), (1.18, 1, .80), .95); white = [g.mat('White hair', (206, 190, 164), .95), g.mat('White hair shade', (182, 164, 138), .95)]
    skin = [g.mat('Hide skin', (214, 186, 148)), g.mat('Hide skin shade', (194, 162, 122))]; rim = g.mat('Hide edge', (226, 204, 170))
    r = .0125; H = r*math.pi; L = [.200, .185, .170]   # three layers, two bends
    s0 = -.27; s1 = s0 + L[0]; s2 = s1 + H; s3 = s2 + L[1]; s4 = s3 + H; s5 = s4 + L[2]; Y = -.10
    def wave(u, k): return .0035*math.sin(u*19 + k*1.7) + .0025*math.sin(u*31 + k)
    def place(u, v):
        u = -u
        if v <= s1: return (u, Y + L[0] - (v-s0), .006 + wave(u, 0)*.4)
        if v <= s2: a = (v-s1)/r; return (u, Y - r*math.sin(a), .006 + r - r*math.cos(a) + wave(u, 0)*.4 + (wave(u, 1)-wave(u, 0)*.4)*(v-s1)/H)
        if v <= s3: return (u, Y + (v-s2), .006 + 2*r + wave(u, 1))
        if v <= s4: a = (v-s3)/r; return (u, Y + L[1] + r*math.sin(a), .006 + 3*r - r*math.cos(a) + wave(u, 1))
        return (u + .03*(v-s4), Y + L[1] - (v-s4), .006 + 4*r + wave(u, 1) + .010*math.sin((v-s4)*15)*max(0, u*3+.5))
    bends = [s1, s1+H/3, s1+2*H/3, s2, s3, s3+H/3, s3+2*H/3, s4]
    right = [(.172, s0), (.18, s0+.1)] + [(.176+.004*(i % 2), b) for i, b in enumerate(bends[:4])] + [(.17, s2+.09)] + [(.176-.005*(i % 2), b) for i, b in enumerate(bends[4:])] + [(.182, s4+.05), (.170, s4+.10), (.186, s4+.14), (.166, s5)]
    left = [(-.05, s5-.012), (-.12, s5+.006), (-.172, s5-.01), (-.18, s4+.11), (-.166, s4+.06)] + [(-.176+.004*(i % 2), b) for i, b in enumerate(bends[4:][::-1])] + [(-.182, s2+.09)] + [(-.174-.004*(i % 2), b) for i, b in enumerate(bends[:4][::-1])] + [(-.178, s0+.1), (-.17, s0)]
    O = right + [(.09, s5+.008), (.02, s5-.006)] + left
    Lx = dict(); [Lx.setdefault(round(b, 6), []).append(u) for u, b in O if b in bends]
    folds = [[(min(Lx[round(b, 6)]), b), (-.09, b), (0, b), (.09, b), (max(Lx[round(b, 6)]), b)] for b in bends]
    inner = [(u + g.rng.uniform(-.012, .012), v) for u in (-.12, -.04, .04, .12) for v in (s2+.06, s2+.12, s4+.05, s4+.11)]
    patch = [[(-.13, s4+.035), (-.03, s4+.022), (.012, s4+.07), (-.02, s4+.125), (-.10, s4+.140), (-.145, s4+.09)], [(.085, s4+.085), (.145, s4+.065), (.150, s4+.125), (.10, s4+.142)]]
    def hair(u, v, q=None):
        if q is not None: return white[g.rng.random() < .3]
        if s1 <= v <= s2 and (u < -.09 or .0 < u < .09): return white[1] if u < 0 else h[2]
        return h[2] if s1 <= v <= s2 else h[(0, 1, 1, 0)[g.rng.randrange(4)]]
    g.sheet(ragged(g, O, .005, .03), place, hair, .0085, inner, patch, under=lambda u, v: skin[g.rng.random() < .3], rim=rim, folds=folds); g.save(.38, 0)


def thick_hide():
    """Crocodile: a stiff slab with rows of keeled plates, one side bent up to show the pale belly skin."""
    g = Goods('Z23', 'Thick hide', 23); o = g.shades('Croc skin', (101, 97, 70), (1.2, 1, .78)); b = g.shades('Croc plate', (112, 94, 69), (1.22, 1, .76)); dark = g.mat('Croc crease', (62, 58, 46)); pale = [g.mat('Croc belly', (196, 182, 143)), g.mat('Croc belly shade', (168, 152, 114))]; rim = g.mat('Croc cut', (176, 146, 110))
    def surf(u, v):
        z = .012 + .030*(1 - (v/.13)**2) + .006*math.sin(u*14+.6); x = u
        if u > .10: a = (u-.10)/.052; x = .10 + .052*math.sin(a); z += .052*(1-math.cos(a))
        return V(x, v + .008*math.sin(u*9), z)
    O = [(-.19, -.10), (-.14, -.122), (-.115, -.108), (-.05, -.126), (.02, -.120), (.05, -.106), (.11, -.12), (.17, -.112), (.212, -.09), (.200, -.03), (.216, .02), (.198, .075), (.206, .10), (.14, .122), (.08, .108), (.0, .124), (-.06, .112), (-.12, .124), (-.18, .10), (-.205, .055), (-.188, .01), (-.21, -.045)]
    g.sheet(O, lambda u, v: surf(u, v), lambda u, v, r: dark if abs(v) < .02 and g.rng.random() < .6 else o[g.rng.randrange(3)], .012, [(u, v) for u in (-.13, -.04, .05, .10, .135, .17) for v in (-.06, 0, .06)], under=lambda u, v: pale[g.rng.random() < .35], rim=rim)
    for row, (v, w, hi) in enumerate(((-.086, .032, .010), (-.044, .037, .018), (0, .036, .012), (.044, .037, .018), (.086, .032, .010))):
        for k in range(8):
            u = -.168 + k*.046 + (.012 if row % 2 else 0) + g.rng.uniform(-.003, .003)
            if u > .178: continue
            e = 1e-3; c = surf(u, v); du = (surf(u+e, v)-surf(u-e, v)).normalized(); n = du.cross(surf(u, v+e)-surf(u, v-e)).normalized(); s = g.rng.uniform(.9, 1.06); a, d = .021*s, w/2*s; H = hi*g.rng.uniform(.8, 1.2)
            P = [V(x*a, y*d, z) for x, y, z in ((-1, 0, .004), (-.35, 1, .004), (.8, .75, .004), (.8, -.75, .004), (-.35, -1, .004), (-.5, 0, .013+H*.4), (.72, 0, .013+H), (-.6, 0, -.004), (.6, 0, -.004))]
            T = b if hi > .011 else o; M = Matrix((du, n.cross(du), n)).transposed().to_4x4(); M.translation = c
            g.hull(P, lambda q, m, i, T=T: T[0] if q.y < -.2 and q.z > .3 else T[1] if q.z > .3 else T[2], M, 2)
    g.save(.40, 0)


def pelt():
    """Wolf or bear fur, rolled hair outward, two thongs, the tail end hanging loose."""
    g = Goods('Z24', 'Pelt', 24); f = [g.mat(n, c, .95) for n, c in (('Fur light', (150, 130, 106)), ('Fur', (122, 106, 90)), ('Fur dark', (84, 71, 60)), ('Fur sand', (178, 154, 120)))]; skin = [g.mat('Pelt skin', (208, 176, 136)), g.mat('Pelt skin shade', (170, 134, 98))]; th = [g.mat('Thong', (112, 72, 48)), g.mat('Thong dark', (76, 48, 36))]
    n = 9; X = [-.168, -.150, -.08, 0, .08, .150, .168]; R = .066
    def ring(x, k): return [V(x, math.cos(math.tau*j/n + .2)*R*k*(1 + .05*math.sin(j*2.3+x*20)), math.sin(math.tau*j/n + .2)*R*k*.88) for j in range(n)]
    g.loft([ring(x, k) for x, k in zip(X, (.80, .97, 1, 1.02, 1, .96, .82))], lambda i, j: f[2], (skin[1], skin[1]))
    for s in (-1, 1):   # the wound layers seen at both ends
        W = []
        for i in range(17): a = i*.72 + (0 if s > 0 else 1.2); r = .008 + .0025*i; W.append((r*math.cos(a), r*math.sin(a)*.88))
        g.loft([[V(s*(.171 + d), y*(1+k/V(y, z).length), z*(1+k/V(y, z).length)) for d, k in ((-.006, -.0025), (.007, -.002), (.006, .003), (-.006, .003))] for y, z in W], lambda i, j: skin[0], (skin[1], skin[1]))
    for row in range(7):   # overlapping locks, all lying toward the left end
        q = math.radians(-58 + row*47)
        for k in range(5 + row % 2):
            x = .150 - (k + .5*(row % 2) + g.rng.uniform(-.18, .18))*.063
            if x < -.135: continue
            a = q + g.rng.uniform(-.12, .12); u = V(0, math.cos(a), math.sin(a)*.88).normalized(); d = (V(-1, 0, 0) + u*.13 + V(0, -u.z, u.y)*g.rng.uniform(-.3, .3)).normalized(); l, w = g.rng.uniform(.076, .098), g.rng.uniform(.025, .031)
            p = V(x, math.cos(a)*R, math.sin(a)*R*.88) - u*.006; M = aim(p, d, u); t = g.rng.random(); T = (f[3], f[0]) if t < .16 else (f[0], f[1]) if t < .6 else (f[1], f[2])
            P = [V(-w*.6, 0, 0), V(w*.6, 0, 0), V(0, 0, .013), V(-w, l*.42, .001), V(w, l*.42, .001), V(0, l*.42, .017), V(w*.25, l, .006)]
            g.hull(P, lambda nn, c, i, T=T: T[0] if nn.x < .1 else T[1], M, 1)
    for x, tw in ((-.082, .010), (.088, -.012)):
        m = 12; path = [V(x + tw*math.sin(a) + .004*math.sin(3*a), math.cos(a)*(R+.0125), math.sin(a)*(R+.0125)*.90) for a in (math.tau*i/m for i in range(m))]
        ringed(g, path, (.0065, .0055), th)
        k = V(x, -.028, .062); g.tube([k + V(-.012, -.004, .002), k + V(0, 0, .008), k + V(.012, .003, .002)], [.005, .009, .005], th[0], 5); g.tube([k + V(.006, 0, .004), k + V(.018, -.024, .004), k + V(.014, -.044, -.016)], [.0045, .004, .003], th[0], 4)
    g.save(.36, 0)


def ringed(g, path, size, mats):
    """Closed strap round the x axis."""
    n = len(path); w, t = size; V_, F = [], []
    for p in path:
        o = V(0, p.y, p.z).normalized(); V_ += [p + V(-w, 0, 0) - o*t, p + V(w, 0, 0) - o*t, p + V(w*.8, 0, 0) + o*t*.8, p + V(-w*.8, 0, 0) + o*t*.8]
    for i in range(n):
        for j in range(4): a, b = i*4, (i+1) % n*4; k = (j+1) % 4; F.append(((a+j, a+k, b+k, b+j), mats[0] if j == 2 else mats[1]))
    P = V_; a, b, c, d = (P[i] for i in F[2][0]); m = (a+b+c+d)/4
    if (c-a).cross(d-b).dot(V(0, m.y, m.z)) < 0: F = [(f[::-1], q) for f, q in F]
    g.add(P, F)


def horn():
    g = Goods('Z25', 'Horn', 25); c = [g.mat(n, v, .75) for n, v in (('Horn light', (216, 196, 158)), ('Horn', (190, 164, 124)), ('Horn mid', (146, 114, 82)), ('Horn dark', (88, 66, 54)), ('Horn tip', (54, 42, 38)), ('Horn hollow', (74, 50, 40)))]
    path = [(0, 0, 0), (.065, -.016, .012), (.125, -.012, .042), (.172, .012, .088), (.196, .040, .145), (.196, .062, .196)]; n = 13; T = [i/n for i in range(n+1)]
    P = [along(path, t) for t in T]; R = [.041*(1 - .30*t - .62*t**2.4) + (.0022 if i in (1, 3) else 0) for i, t in enumerate(T)]; R[-1] = 0; s = 9
    def ringat(p, d, r, side): u = side.cross(d); return [p + side*math.cos(a)*r*(1+.05*math.sin(2*a+1)) + u*math.sin(a)*r*.88 for a in (math.tau*j/s for j in range(s))]
    side = V(0, 0, 1); rings = []
    for i, p in enumerate(P):
        d = (P[min(i+1, n)]-P[max(i-1, 0)]).normalized(); side = (side - d*side.dot(d)).normalized(); rings.append([p] if R[i] == 0 else ringat(p, d, R[i], side))
        if i == 0: d0, sd = d, side
    rings = [ringat(P[0]+d0*.040, d0, .016, sd), ringat(P[0]+d0*.002, d0, .031, sd)] + rings
    def paint(i, j):
        if i == 0: return c[5]
        if i == 1: return c[0]
        k = i-2; return c[4] if k > 10 else c[3] if k > 8 or k == 8 and j % 2 else c[2] if k > 5 or k == 5 and j % 3 else c[(1, 0, 0, 1, 2, 1, 1, 0, 1)[(j + k//3) % 9]]
    g.loft(rings, paint, (c[5], c[4])); g.rest(); g.save(.30, 0)


def silver_hair():
    """A lock from the mane, tied near one end."""
    g = Goods('Z26', 'Silver hair', 26); c = [g.mat(n, v, .75) for n, v in (('Mane light', (210, 211, 213)), ('Mane', (182, 185, 192)), ('Mane shade', (160, 164, 176)), ('Mane deep', (118, 122, 138)))]; th = [g.mat('Tie', (92, 70, 88)), g.mat('Tie dark', (64, 48, 64))]
    base = [(-.165, .030, 0), (-.10, .010, 0), (-.03, -.030, 0), (.045, -.030, 0), (.11, .020, 0), (.165, .045, 0), (.205, .020, 0)]
    for k, (o, z, r, l) in enumerate(((-.020, .010, .0125, .96), (.020, .010, .0125, .90), (.001, .011, .014, 1.0), (-.011, .024, .0125, .92), (.012, .024, .0130, .97), (.001, .034, .0105, .88), (-.031, .008, .008, .80), (.031, .008, .008, .84))):
        n = 8; P, R = [], []
        for i in range(n+1):
            t = i/n*l; p = along(base, t); q = (along(base, min(1, t+.01))-along(base, max(0, t-.01))).normalized(); w = q.cross(V(0, 0, 1)); tie = max(0, 1 - abs(t-.17)/.10); f = 1 - .52*tie + .55*max(0, t-.62)*2 + .8*max(0, .1-t)*5
            zz = z*(1 - .25*tie) if t < .8 else z*(1 - .9*(t-.8)/.2*.7); P.append(p - w*o*f*(1 + .10*math.sin(t*9+k*1.9)) + V(0, 0, max(.006, zz + (.012 if tie else 0)*tie + .002*math.sin(t*14+k)))); R.append(r*(.55 if i == 0 else 1 - .22*tie)*(1 - max(0, t-.6)*1.3))
        R[-1] = 0; g.tube(P, R, lambda i, j, k=k: c[(0, 1, 3, 2, 0)[j]] if (i+k) % 4 else c[1], 5, flat=.76, wob=.06, roll=.3)
    p = along(base, .17); d = (along(base, .18)-along(base, .16)).normalized(); w = d.cross(V(0, 0, 1))
    for i, s in enumerate((-.0075, .0065)):
        a = [V(0, 0, 0) + p + d*(s + .003*math.sin(q+i)) - w*math.cos(q)*.0275 + V(0, 0, .0265 + math.sin(q)*.0225) for q in (math.tau*j/10 for j in range(9))]; closed(g, a, d, .0078, th, 4)
    g.save(.36, 0)


def closed(g, path, axis, r, mats, sides=5):
    """Closed ring of cord round an axis."""
    n = len(path); mid = sum(path, V(0, 0, 0))/n; P, F = [], []
    for p in path:
        o = (p-mid); o = (o - axis*o.dot(axis)).normalized(); P += [p + axis*math.cos(a)*r + o*math.sin(a)*r for a in (math.tau*(j+.25)/sides for j in range(sides))]
    for i in range(n):
        for j in range(sides): a, b = i*sides, (i+1) % n*sides; k = (j+1) % sides; F.append(((a+j, a+k, b+k, b+j), mats[0] if j in (0, 1) else mats[1]))
    vol = sum(P[f[0]].cross(P[f[1]]).dot(P[f[2]]) + P[f[0]].cross(P[f[2]]).dot(P[f[3]]) for f, _ in F)
    if vol < 0: F = [(f[::-1], m) for f, m in F]
    g.add(P, F)


def black_feather():
    """Long flight feather of a raven: a narrow leading vane, a broad trailing one, blunt tip."""
    g = Goods('Z27', 'Black feather', 27); c = [g.mat(n, v, .8) for n, v in (('Black light', (82, 86, 102)), ('Black', (60, 60, 70)), ('Black dark', (42, 41, 48)), ('Black cold', (102, 118, 144)))]; quill = g.mat('Black quill', (128, 122, 120)); down = g.mat('Black down', (92, 86, 84)); under = g.mat('Black under', (74, 74, 84))
    bend = lambda x: V(x, -.55*x*x, .022 + .10*x - .75*x*x)
    up = [(-.085, .003), (-.080, .017), (-.060, .026), (-.02, .030), (.03, .031), (.043, .018), (.051, .031), (.09, .029), (.128, .021), (.150, .008)]
    lo = [(.153, -.004), (.142, -.012), (.115, -.0145), (.07, -.0155), (.064, -.008), (.056, -.016), (.0, -.017), (-.05, -.016), (-.075, -.013), (-.085, -.003)]
    bars = [[(x, .005), (x+.012, .005), (x+.034, .026), (x+.020, .026)] for x in (-.05, -.012, .066)] + [[(x, -.004), (x+.022, -.013), (x+.032, -.013), (x+.012, -.004)] for x in (-.04, .02, .088)]
    def place(x, y): p = bend(x); y *= 1.25; return (p.x + .15*y, p.y + y, p.z - .22*abs(y) - 3*y*y)
    g.sheet(up + lo, place, lambda x, y, r: down if x < -.066 else c[3] if r is not None and r < 3 else c[2] if r is not None else c[0] if y > 0 and x < .1 else c[1], .003, [(x, 0) for x in (-.055, -.025, .005, .035, .065, .1, .13)], bars, under)
    T = [-.165, -.13, -.085, -.04, .02, .08, .135]; g.tube([bend(x) + V(0, 0, .0012) for x in T], [.0022, .0046, .0046, .0038, .003, .0024, 0], quill, 5)
    for x, y in ((-.095, .016), (-.100, -.013)):
        p = bend(-.088); q = V(x, bend(x).y+y, bend(x).z+.002); g.leaf(aim(p, q-p), .028, .010, (down, down), down, under, [(.6, 1)], thick=.0025)
    g.save(.32, 0)


def silk():
    """Hank of spider silk: a skein twisted on itself, an open eye at one end, held in the middle."""
    g = Goods('Z28', 'Silk', 28); c = [g.mat(n, v, .7) for n, v in (('Silk light', (216, 211, 196)), ('Silk', (194, 187, 171)), ('Silk shade', (176, 170, 158)), ('Silk deep', (138, 132, 126)))]; th = [g.mat('Silk tie', (122, 100, 82)), g.mat('Silk tie dark', (86, 68, 58))]
    n = 14; r = .0235
    def strand(ph):
        P, R = [], []
        for i in range(n+1):
            t = i/n; x = -.150 + .285*t; a = ph + t*math.tau*1.35; eye = max(0, (t-.70)/.30); w = .0205*(1 + 1.35*math.sin(min(1, eye)*math.pi*.62))
            P.append(V(x + .012*math.sin(t*3), math.cos(a)*w*(1.0), .040 + math.sin(a)*w*.86)); R.append(r*(.72 if i in (0, n) else 1 - .14*math.exp(-((t-.42)/.07)**2)))
        return P, R
    for ph in (.3, .3+math.pi):
        P, R = strand(ph); g.tube(P, R, lambda i, j: c[(0, 1, 3, 0, 2, 1)[(j + i//3) % 6]], 6, (c[2], c[2]), wob=.05)
    e = V(.135, 0, .040); pts = [V(.128 + .062*math.sin(a), -.037*math.cos(a), .036 - .008*math.sin(a)) for a in (math.pi*i/7 for i in range(8))]
    g.tube(pts, [.014, .017, .018, .018, .018, .018, .017, .014], lambda i, j: c[(0, 1, 3, 0, 2, 1)[(j+i//2) % 6]], 6, (c[2], c[2]), wob=.05)
    m = 9
    for i, s in enumerate((-.0125, 0, .0125)): closed(g, [V(-.030 + s + .002*math.sin(q*2+i), math.cos(q)*.0445, .040 + math.sin(q)*.041) for q in (math.tau*k/m for k in range(m))], V(1, 0, 0), .0074, th, 4)
    for y, l in ((-.012, .05), (.010, .038)): g.tube([V(-.148, y, .040), V(-.170, y*1.6, .026), V(-.150-l, y*3, .008)], [.008, .0055, 0], c[1], 5)
    g.save(.36, 0)


def venom():
    """Gland cut out whole: two fused sacs, a stub of the duct tied off so nothing runs out."""
    g = Goods('Z29', 'Venom', 29); c = [g.mat(n, v, .7) for n, v in (('Gland light', (176, 172, 92)), ('Gland', (142, 142, 70)), ('Gland dark', (102, 106, 54)), ('Gland vein', (112, 60, 72)))]; m = [g.mat('Duct', (190, 144, 120), .75), g.mat('Duct dark', (142, 94, 86), .75)]; th = [g.mat('Sinew', (214, 196, 158)), g.mat('Sinew dark', (160, 138, 104))]
    def sac(path, R, veins, seed):
        n = len(R)-1; g.tube([along(path, i/n) for i in range(n+1)], R, lambda i, j: c[3] if (i, j) in veins else c[(0, 0, 1, 2, 2, 1, 1, 0, 1)[(j+i) % 9]] if i < n-2 else m[j % 2], 9, (c[2], m[1]), wob=.07)
    sac([(-.085, -.030, .036), (-.045, -.034, .046), (.0, -.022, .044), (.045, -.008, .034), (.075, .0, .030)], [.016, .037, .046, .042, .030, .019, .0135, .013], {(1, 2), (2, 2), (2, 1), (3, 1), (4, 1), (2, 7), (3, 7)}, 1)
    sac([(-.060, .045, .028), (-.025, .046, .036), (.015, .030, .034), (.050, .010, .030), (.070, .004, .030)], [.013, .029, .036, .033, .023, .014, .011, .010], {(1, 3), (2, 3), (3, 2)}, 2)
    g.tube([V(.066, .001, .030), V(.092, .003, .031), V(.108, .006, .030), V(.128, .004, .034), V(.138, .002, .037)], [.017, .015, .0088, .0135, .0165], lambda i, j: m[(i+j) % 2], 7, (m[1], m[1]), wob=.06)
    for s in (0, .0085): closed(g, [V(.103+s, .006 + math.cos(q)*.0128, .030 + math.sin(q)*.0128) for q in (math.tau*k/8 for k in range(8))], V(1, 0, 0), .0048, th, 4)
    g.tube([V(.108, -.008, .032), V(.114, -.030, .020), V(.104, -.052, .005)], [.004, .0036, .003], th[0], 4); g.save(.22, 0)


def plates():
    """Back plates of a scorpion, still hanging together, and one broken loose."""
    g = Goods('Z30', 'Shell plates', 30); c = [g.mat(n, v, .75) for n, v in (('Plate light', (172, 152, 114)), ('Plate', (150, 127, 91)), ('Plate amber', (121, 91, 58)), ('Plate rust', (92, 66, 44)), ('Plate dark', (54, 42, 33)))]; inn = [g.mat('Plate inside', (186, 168, 134)), g.mat('Plate inside shade', (150, 130, 100))]
    A = [-1, -.80, -.50, -.20, .20, .50, .80, 1]; m = len(A)
    def plate(M, w, l, h, lift):
        """An arch across x, its hind edge (front of the picture) raised over the next plate and drawn out at the corners."""
        def arc(v, up, k, t): return [V(q*w*k, v - (.16*l*abs(q)**3 if v < 0 else -.05*l*abs(q)), h*k*(1-abs(q)**2.2) + up + (.007 if abs(q) == .5 else 0)*k - t) for q in A]
        t = .008; rows = [arc(l*.5, 0, .88, 0), arc(l*.12, .002, .97, 0), arc(-l*.36, lift*.7, 1.02, 0), arc(-l*.5, lift, 1.0, .002)]
        rings = [r + [V(p.x*.95, p.y, p.z-t) for p in r[::-1]] for r in rows]
        def paint(i, j):
            if j >= m-1: return c[4] if j in (m-1, 2*m-1) else inn[i % 2]
            return c[3] if i == 2 else c[2] if j in (0, m-2) else c[0] if j in (1, 3, m-3) and i == 1 else c[1]
        g.loft(rings, paint, (c[4], c[4]), M)
    for y, w, l, h, x, tz in ((.105, .086, .088, .046, -.055, 7), (.045, .100, .090, .054, -.047, 3), (-.018, .103, .090, .056, -.043, -2), (-.080, .092, .086, .050, -.045, -7)): plate(Matrix.Translation(V(x, y, .002)) @ turn(z=tz), w, l, h, .017)
    plate(Matrix.Translation(V(.120, -.060, .050)) @ turn(z=48) @ turn(y=14) @ turn(x=176), .064, .076, .036, .008)
    lo = min(p.z for P, _ in g.shells for p in P); g.move(Matrix.Translation(V(0, 0, -lo))); g.save(.34, 0)


def crab_shell():
    """Empty back shell of a crab, front -Y: broad, low, toothed at the front edge, notched for the eyes."""
    g = Goods('Z31', 'Shell', 31); c = [g.mat(n, v, .8) for n, v in (('Crab light', (190, 118, 80)), ('Crab', (158, 86, 58)), ('Crab dark', (118, 60, 46)), ('Crab groove', (84, 44, 38)), ('Crab pale', (214, 164, 118)))]; inn = [g.mat('Crab inside', (222, 196, 160)), g.mat('Crab inside shade', (188, 154, 120))]
    half = [(0, -.076), (.011, -.086), (.020, -.080), (.026, -.058), (.036, -.057), (.044, -.082), (.056, -.074), (.074, -.070), (.080, -.056), (.100, -.050), (.104, -.034), (.138, -.020), (.116, .000), (.104, .024), (.082, .048), (.060, .066), (.030, .074), (0, .076)]
    O = [(x, y) for x, y in half] + [(-x, y) for x, y in half[-2:0:-1]]
    def place(x, y):
        q = (x/.118)**2; p = (y/.082)**2; s = min(1, q + p*(1-.2*q)); z = .058*(1 - s**1.25) + .012*max(0, 1-((abs(x)-.040)/.024)**2-((y+.018)/.034)**2) + .011*max(0, 1-(x/.026)**2-((y-.012)/.03)**2)
        z -= .008*max(0, 1-abs(math.hypot((abs(x)-.0)*.8, y-.012)-.032)/.007) if y > -.03 else 0
        return (x, y, z + .010)
    groove = [[(-.050, .020), (-.024, .032), (.024, .032), (.050, .020), (.054, .027), (.026, .041), (-.026, .041), (-.054, .027)]]
    inner = [(sx*x, y) for sx in (-1, 1) for x, y in ((.034, -.045), (.062, -.038), (.050, -.014), (.078, -.012), (.066, .014), (.086, .008), (.026, .058))] + [(0, -.052), (0, -.022), (0, .010), (0, .056), (.026, .004), (-.026, .004)]
    def paint(x, y, r):
        if r is not None: return c[2]
        e = (x/.118)**2 + (y/.078)**2; return c[4] if e > .93 and y < .01 else c[2] if e > .66 else c[0] if e < .40 else c[1]
    g.sheet(O, place, paint, .0065, inner, groove, under=lambda x, y: inn[(x/.118)**2+(y/.078)**2 > .45], rim=c[4]); g.move(turn(x=5)); lo = min(p.z for P, _ in g.shells for p in P); g.move(Matrix.Translation(V(0, 0, -lo))); g.save(.26, 0)


BONE = (('Bone light', (196, 180, 144)), ('Bone', (170, 150, 112)), ('Bone tan', (144, 122, 86)), ('Bone brown', (106, 84, 58)))


def long_bone(g, c, a, b, r, seed, bow=.010):
    """Shaft with two knuckles at each end, as one body: knuckles are pairs of side bulges of the outline."""
    a, b = V(a), V(b); d = (b-a).normalized(); s = d.cross(V(0, 0, 1)).normalized(); u = s.cross(d); l = (b-a).length; q = g.rng.uniform(-.5, .5); s, u = s*math.cos(q)+u*math.sin(q), u*math.cos(q)-s*math.sin(q); R = []
    for t, w, h, dent in ((0, 1.35, .95, .50), (.06, 2.1, 1.35, .86), (.15, 1.2, 1.08, 1), (.5, .86, .9, 1), (.85, 1.15, 1.03, 1), (.94, 2.0, 1.3, .84), (1, 1.3, .9, .50)):
        p = a + d*l*t + u*bow*math.sin(t*math.pi) + s*bow*.6*math.sin(t*5+seed); R.append([p + s*x*w*r + u*y*h*r*(dent if x == 0 else 1) + d*(0 if x else (.011 if t < .03 else -.011 if t > .97 else 0)) for x, y in ((1, 0), (.62, 1), (0, .92), (-.62, 1), (-1, 0), (-.62, -1), (0, -.92), (.62, -1))])
    g.loft(R, lambda i, j: c[2] if i in (0, 5) or 4 <= j <= 7 else c[0] if (j+i) % 4 else c[1], (c[3], c[3]))


def bones():
    g = Goods('Z32', 'Bones', 32); c = [g.mat(n, v) for n, v in BONE]; th = [g.mat('Bone cord', (122, 84, 54)), g.mat('Bone cord dark', (84, 56, 40))]
    for i, (a, b, r) in enumerate((((-.180, -.034, .020), (.172, -.052, .022), .0135), ((-.168, .012, .019), (.186, .004, .020), .0145), ((-.186, .052, .020), (.150, .046, .020), .0125), ((-.160, -.030, .050), (.178, .010, .052), .0135), ((-.176, .038, .050), (.152, -.034, .064), .0115))): long_bone(g, c, a, b, r, i)
    rib = [(-.13, .062, .036), (-.06, .078, .062), (.02, .070, .078), (.09, .048, .076), (.14, .012, .064)]; g.tube([along(rib, i/6) for i in range(7)], [.0075, .0095, .010, .010, .0095, .008, .006], lambda i, j: c[(0, 1, 2, 2, 0)[j]], 5, (c[3], c[3]), flat=.7)
    for x, k in ((-.012, 0), (.004, 1)):
        L = [(-.072, .020), (-.066, .046), (-.036, .072), (.006, .082), (.050, .092), (.082, .084), (.090, .056), (.078, .014), (.040, .001), (0, -.0005), (-.044, .002)]; closed(g, [V(x + .004*math.sin(i*1.3+k), y, z+.003) for i, (y, z) in enumerate(L)], V(1, 0, 0), .0082, th, 4)
    g.tube([V(.002, -.036, .076), V(.022, -.062, .066), V(.032, -.080, .036)], [.0062, .0052, .0042], th[0], 5); lo = min(p.z for P, _ in g.shells for p in P); g.move(Matrix.Translation(V(0, 0, -lo))); g.save(.38, 0)


def skull():
    """The skull of art/animals/skeleton, same rings, with its jaw. Read from its build.py, so both stay alike."""
    import re
    g = Goods('Z33', 'Skull', 33); c = [g.mat(n, v) for n, v in BONE] + [g.mat('Skull hole', (33, 26, 22)), g.mat('Tooth', (166, 150, 114))]
    s = (pathlib.Path(__file__).resolve().parents[3]/'animals/skeleton/build.py').read_text(); half = eval(re.search(r'^half = (\[\[.*?\]\])$', s, re.S | re.M)[1]); arch = eval(re.search(r'^arch = (\[.*?\])$', s, re.M)[1])
    B = lambda p: V(p[0], -p[2], p[1]-1.55); rings = [[B(p) for p in r + [(-x, y, z) for x, y, z in r[-2:0:-1]]] for r in half] + [[B((0, 1.788, .034))]]; n = 16
    def paint(i, j):
        P = [rings[i][j], rings[i][(j+1) % n]] + ([rings[i+1][j], rings[i+1][(j+1) % n]] if len(rings[i+1]) > 1 else [rings[i+1][0]]); q = sum(P, V(0, 0, 0))/len(P); x, z, y = abs(q.x), -q.y, q.z+1.55
        if i in (3, 4, 5) and .013 < x < .052 and z > .085 and (i == 4 or z < .122): return c[4]
        if i in (1, 2) and x < .009 and z > .09: return c[4]
        if i == 0 or z < .03 and y < 1.66: return c[3]
        if i in (1, 2) and x > .03: return c[2]
        return c[(0, 1, 0, 0, 1)[(j*3+i*2) % 5]]
    g.loft(rings, paint, (c[3], c[0]))
    for y0, y1, d, gap, bow in ((1.5925, 1.6060, 0, 3, (-.0245, -.0150, -.0052, .0050, .0150, .0245)), (1.5835, 1.5915, -.003, 9, (-.0215, -.0072, .0075, .0215))):
        for i, x in enumerate(bow):
            if i == gap: continue
            w = .0042 if len(bow) > 4 else .0062; f = .1345 + d - x*x*24; g.hull([B((x+k*w, y, f-e)) for k in (-1, 1) for y in (y0, y1) for e in (0, .010)], lambda *a: c[5])
    row = [[V(p) + V(o)*a + V(u)*b for a, b in ((1, -1), (1, 1), (-1, 1), (-1, -1))] for p, o, u in arch]; row += [[V(-p.x, p.y, p.z) for p in r] for r in row[::-1]]
    g.loft([[B(p) for p in r] for r in row], lambda i, j: c[(1, 0, 2, 2)[j]], (c[3], c[3])); lo = min(p.z for P, _ in g.shells for p in P); g.move(Matrix.Translation(V(0, 0, -lo))); g.save(.23, 1)


def pale_cloth():
    """What a ghost leaves: a torn piece of its shroud, dropped in a loose heap of two large soft folds with one corner turned over."""
    g = Goods('Z34', 'Pale cloth', 34); c = [g.mat(n, v, .95) for n, v in (('Shroud light', (194, 201, 203)), ('Shroud', (170, 179, 184)), ('Shroud shade', (124, 135, 146)), ('Shroud deep', (102, 112, 123)))]
    # folds: middle line x(y), half width, height, lean to the side; both rise toward the torn hem in front
    ease = lambda y, a, b: (lambda k: k*k*(3-2*k))(max(0, min(1, (y-a)/(b-a))))
    F = [(lambda y: -.096 + .16*y + .9*y*y, lambda y: .040 - .05*y, lambda y: .052*ease(y, .17, -.10), .40),
         (lambda y: .046 + .30*y - .012*math.sin(22*y), lambda y: .046 - .03*y, lambda y: .022 + .044*ease(y, .15, -.06), .50)]
    A, B, R = V(.082, -.200, 0), V(.215, -.030, 0), .009; along_ = (B-A).normalized(); out = V(along_.y, -along_.x, 0)   # the corner turns over on this line
    def lie(x, y):
        z = .004 + .010*math.sin(9*x+2)*math.sin(11*y+1)**2; dx = 0
        for m, w, h, lean in F:
            t = (x-m(y))/w(y)
            if abs(t) < 1: b = h(y)*(.5+.5*math.cos(math.pi*t))**.8; z += b; dx += lean*b
        return V(x+dx, y, z)
    def place(x, y):
        s = (V(x, y, 0)-A).dot(out)
        if s <= 0: return lie(x, y)
        f = V(x, y, 0)-out*s; a = min(s/R, math.pi); q = f + out*(R*math.sin(a) - max(0, s-math.pi*R)); return lie(q.x, q.y) + V(0, 0, R*(1-math.cos(a)))
    O = [(-.200, .150), (-.190, .060), (-.198, -.020), (-.188, -.080), (-.200, -.150), (-.180, -.172), (-.168, -.150), (-.152, -.176), (-.143, -.066), (-.128, -.166), (-.106, -.186), (-.090, -.166), (-.070, -.190), (-.050, -.176), (-.034, -.196), (-.018, -.150), (-.004, -.188),
         (.022, -.200), (.038, -.176), (.050, -.196), (.068, -.202), (.080, -.176), (.100, -.196), (.150, -.186), (.208, -.194), (.200, -.120), (.206, -.040), (.198, .050), (.206, .136), (.120, .142), (.040, .156), (-.030, .144), (-.110, .152)]
    lines = [[(m(y)+t*w(y), y) for y in (-.21, -.135, -.060, .015, .085, .17)] for m, w, h, _ in F for t in (-1, -.4, .4, 1)]
    lines += [[tuple((A+out*s-along_*.1).xy), tuple((B+out*s+along_*.1).xy)] for s in (0, R*math.pi/2, R*math.pi)]
    def inside(p, L):
        k = False
        for (ax, ay), (bx, by) in zip(L[-1:]+L[:-1], L):
            if (ay > p.y) != (by > p.y) and p.x < (bx-ax)*(p.y-ay)/(by-ay)+ax: k = not k
        return k
    pts, edges = [], []
    for L, shut in [(O, 1)] + [(L, 0) for L in lines]:
        k = len(pts); pts += [V(p).xy for p in L]; edges += [(k+i, k+(i+1) % len(L)) for i in range(len(L)-1+shut)]
    Q, _, T, *_ = delaunay_2d_cdt(pts, edges, [], 0, .004)
    T = [t for t in T if inside(m := sum((Q[i] for i in t), Vector((0, 0)))/3, O)]
    T = [t if (Q[t[1]]-Q[t[0]]).cross(Q[t[2]]-Q[t[0]]) > 0 else t[::-1] for t in T]; use = sorted({i for t in T for i in t}); T = [tuple(use.index(i) for i in t) for t in T]; Q = [Q[i] for i in use]
    C = [place(*p) for p in Q]; N = [V(0, 0, 0) for _ in C]; n = len(C); face = []; seen = set()
    for t in T:
        k = (C[t[1]]-C[t[0]]).cross(C[t[2]]-C[t[0]]).normalized(); face.append(k)
        for i in range(3): N[t[i]] += k*(C[t[i-2]]-C[t[i]]).angle(C[t[i-1]]-C[t[i]]); seen.add((t[i-1], t[i]))
    N = [k.normalized()*.0018 for k in N]; G = []
    for t, k in zip(T, face):
        low = sum(C[i].z for i in t)/3; q = k.dot(V(-.35, -.35, .87)); a = c[3] if low < .016 and abs(k.z) < .80 else c[0] if q > .86 else c[1] if q > .55 else c[2]
        G += [(t, a), (tuple(i+n for i in t[::-1]), c[2])]
    G += [((b, a, a+n, b+n), c[2]) for a, b in sorted(seen) if (b, a) not in seen]
    g.add([p+k for p, k in zip(C, N)] + [p-k for p, k in zip(C, N)], G)
    g.move(turn(0, 0, -8)); g.move(Matrix.Translation(V(0, 0, -min(p.z for P, _ in g.shells for p in P)))); g.save(.38, 0)


def blood_vial():
    """Slim vial with a cork, wax and a cord round the neck; it lies propped on its cord."""
    g = Goods('Z35', 'Blood vial', 35); gl = [g.mat('Vial glass', (150, 158, 156), .5), g.mat('Vial glass light', (186, 192, 188), .5), g.mat('Vial glass dark', (108, 116, 118), .5)]; b = [g.mat(n, v, .6) for n, v in (('Blood light', (142, 34, 34)), ('Blood', (108, 22, 26)), ('Blood dark', (72, 16, 22)))]; k = [g.mat('Vial cork', (178, 130, 88)), g.mat('Vial cork dark', (134, 92, 62))]; th = [g.mat('Vial cord', (122, 84, 56)), g.mat('Vial cord dark', (82, 54, 40))]
    n = 8; rows = [(0, .017), (.004, .0215), (.040, .0225), (.088, .0220), (.0885, .0218), (.110, .0205), (.119, .0135), (.133, .0125), (.135, .0165), (.142, .0165)]
    g.loft([[V(math.cos(a)*r, math.sin(a)*r, z) for a in (math.tau*(j+.5)/n for j in range(n))] for z, r in rows], lambda i, j: (b[(1, 2, 2, 1, 1, 0, 1, 1)[j]] if i < 3 else gl[(0, 2, 2, 0, 0, 1, 0, 0)[j]]), (b[2], gl[2]))
    g.tube([V(0, 0, .138), V(0, 0, .148), V(.001, 0, .163), V(.001, 0, .166)], [.0115, .0132, .0140, .0115], lambda i, j: k[j % 3 == 0], 7, (k[1], k[0]), wob=.05)
    for i, z in enumerate((.1225, .1295)): closed(g, [V(math.cos(q)*.0160, math.sin(q)*.0160, z + .001*math.sin(q+i)) for q in (math.tau*j/9 for j in range(9))], V(0, 0, 1), .0040, th, 4)
    L = [(.014, -.010, .125), (.034, -.020, .110), (.046, -.026, .072), (.050, -.022, .034), (.044, -.034, .008), (.022, -.044, .005)]; g.tube([V(p) for p in L], [.0042, .0038, .0036, .0036, .0036, .0030], th[0], 4)
    g.save(.17, 2)
