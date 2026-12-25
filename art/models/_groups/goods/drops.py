"""Ancient log Z01, pearl Z10 and what animals drop, Z11 to Z14."""
from shapes import *
from plants import mound


def ancient_log():
    g = Goods('Z01', 'Ancient log', 6)
    bark = g.shades('Old bark', (92, 74, 62), (1.26, 1, .74), .95); crack = g.mat('Bark crack', (44, 34, 32), .95); lip = g.mat('Bark lip', (60, 46, 40), .95)
    pale, ring, heart = g.mat('Pale wood', (222, 200, 158), .9), g.mat('Wood ring', (190, 160, 118), .9), g.mat('Heart crack', (118, 88, 66), .9); m = g.shades('Moss', (104, 124, 60), (1.18, 1, .78))
    N = 18; S = [-.3, -.258, -.18, -.09, .02, .12, .2, .262, .3]; split = {3: 0, 9: 1, 14: 0}
    def at(x, a): return V(x, .02*math.sin(x*9+.6), .018*math.sin(x*7-1)) + V(0, math.cos(a), math.sin(a))*0
    def rad(j, x):
        a = math.tau*j/N; r = .116*(1 + .10*math.sin(3*a+.7) + .08*math.sin(5*a+2) + .05*math.sin(x*13+a*2)) + .018*(abs(x)/.3)**3
        if j in split: r *= .74 if (x > -.1 if split[j] == 0 else x < .12) else .93
        return r
    rot = lambda x: x*2.6   # twist
    ends = {j: g.rng.uniform(-.02, .02) + (.035 if j in (5, 6, 7) else 0) for j in range(N)}; rings = []
    def row(x, k, dx=0):
        c = at(x, 0); return [c + V(dx + (ends[j]*(1 if x > 0 else -.8) if abs(x) == .3 else 0), math.cos(math.tau*j/N + rot(x))*rad(j, x)*k, math.sin(math.tau*j/N + rot(x))*rad(j, x)*k) for j in range(N)]
    def cap(s): return [row(s*.3, .8, -s*.012), row(s*.3, .52, -s*.006), row(s*.3, .43, -s*.006), row(s*.3, .13, -s*.002)]
    body = [row(x, .93 if abs(x) == .3 else 1) for x in S]; rings = cap(-1)[::-1] + body + cap(1); n = len(S)
    def paint(i, j):
        if i < 3 or i > n+3: k = i if i < 3 else n+6-i; return ring if k == 1 else pale
        if i == 3 or i == n+3: return lip
        if j in split or (j+1) % N in split: return crack
        return bark[(j*7 + (i//3)*2) % 3 if (j*5+i) % 4 else 0]
    g.loft(rings, paint, (heart, heart))
    p = V(.09, -.085, .075); d = V(.35, -.62, .7).normalized(); g.tube([p-d*.03, p+d*.02, p+d*.075], [.036, .026, .021], lambda i, j: bark[j % 3], 7, (pale, pale), wob=.12)
    for x, a, w, l in ((-.17, 82, .07, .085), (-.06, 62, .055, .06), (.17, 105, .06, .07), (.23, 78, .04, .045)):
        c = at(x, 0); q = math.radians(a); u = V(0, math.cos(q), math.sin(q)); mound(g, aim(c + u*(.112*(1 + .10*math.sin(3*(q-x*2.6)+.7) + .08*math.sin(5*(q-x*2.6)+2))-.008), V(1, 0, 0), u), (w, l*1.15, .02), m, 22, rough=.24)
    g.save(.60, 0)


def pearl():
    g = Goods('Z10', 'Pearl', 4)
    out = [g.mat('Shell light', (74, 80, 104)), g.mat('Shell', (60, 66, 90)), g.mat('Shell dark', (42, 46, 66))]; nac = [g.mat('Nacre light', (226, 220, 214), .75), g.mat('Nacre', (200, 198, 202), .75), g.mat('Nacre shade', (158, 162, 180), .75)]
    rim = g.mat('Shell rim', (108, 104, 118)); meat = g.shades('Mussel', (204, 158, 118), (1.08, 1, .85)); pe = [g.mat('Pearl light', (250, 244, 234), .6), g.mat('Pearl', (232, 222, 214), .6), g.mat('Pearl shade', (204, 194, 198), .6)]
    n = 16
    def edge(a):   # mussel seen from the side: pointed at the left, broad at the right, straight at the hinge
        x, y = math.cos(a), math.sin(a); w = .05*(1 + .36*x); return V(x*.1, y*w if y < .0 else min(y, .72)*.05)
    def R(a):
        best = min((math.tau*k/240 for k in range(240)), key=lambda t: abs((math.atan2(edge(t).y, edge(t).x) - a + math.pi) % math.tau - math.pi)); return edge(best).length
    O = [edge(math.tau*k/n) for k in range(n)]; inner = [(p.x*s, p.y*s) for s in (.76, .42) for p in O[::1 if s > .5 else 2]] + [(0, 0)]
    share = lambda x, y: min(1, math.hypot(x, y)/R(math.atan2(y, x))) if x or y else 0
    def valve(M, H):
        def paint(x, y, r): s = share(x, y); return nac[0] if s < .4 else nac[1] if s < .74 else nac[2]
        def under(x, y): s = share(x, y); return out[1] if s < .3 else out[0] if s < .7 else out[2]
        g.sheet([tuple(p) for p in O], lambda x, y: (x, y, -H*(1 - share(x, y)**2)), paint, .006, inner, under=under, rim=rim, at=M)
    valve(Matrix.Translation(V(0, 0, .034)), .03)
    hinge = V(0, .037, .034); valve(Matrix.Translation(hinge) @ turn(x=-104) @ Matrix.Diagonal((1, 1, -1, 1)) @ Matrix.Translation(-hinge) @ Matrix.Translation(V(0, 0, .034)), .03)   # the other half, opened at the hinge
    g.tube([hinge+V(-.055, 0, -.004), hinge+V(0, .002, -.005), hinge+V(.05, 0, -.004)], [.004, .0065, .004], out[2], 5)
    mound(g, (-.004, -.004, .012), (.052, .024, .011), meat, 20, rough=.2)
    r = .021; c = V(.016, -.008, .036); K = 8; prof = [(.45, -.89), (.88, -.47), (1, .08), (.8, .6), (.4, .92)]
    g.loft([[c + V(math.cos(a)*q*r, math.sin(a)*q*r, h*r) for a in (math.tau*(k+.5*(i % 2))/K for k in range(K))] for i, (q, h) in enumerate(prof)], lambda i, j: pe[2] if i < 1 else pe[0] if i == 3 else pe[1], (pe[2], pe[0]))
    g.save(.20, 0)


def stag_hide():
    g = Goods('Z11', 'Stag hide', 8)
    hair = g.shades('Hair', (150, 88, 56), (1.16, 1, .82), .95); dark = g.mat('Hair back', (98, 58, 42), .95); buff = g.mat('Hair belly', (198, 152, 106), .95); skin = [g.mat('Skin', (222, 196, 160)), g.mat('Skin shade', (204, 172, 134))]; rim = g.mat('Hide edge', (232, 212, 180))
    H = .02*math.pi/2
    top = [(.202, .0), (.206, .5*H), (.21, H), (.215, .07), (.2, .12), (.225, .165), (.215, .2), (.18, .195), (.15, .165), (.09, .182), (.02, .19), (-.05, .18), (-.11, .168), (-.15, .185), (-.175, .225), (-.21, .215), (-.215, .175), (-.19, .13), (-.2, .07), (-.226, H), (-.232, .5*H), (-.236, 0)]
    low = [(-.24, -.5*H), (-.24, -H), (-.21, -.075), (-.2, -.13), (-.235, -.18), (-.24, -.225), (-.2, -.24), (-.165, -.205), (-.11, -.2), (-.04, -.218), (.03, -.225), (.09, -.21), (.14, -.2), (.175, -.235), (.215, -.245), (.235, -.215), (.215, -.17), (.205, -.12), (.222, -.07), (.21, -H), (.204, -.5*H)]
    rough = []
    L = top + low
    for i, p in enumerate(L):   # tufts of hair at the edge
        q = L[(i+1) % len(L)]; a, b = V(p), V(q); n = V(b.y-a.y, a.x-b.x).normalized(); rough += [p] if abs(p[1]) <= H and abs(q[1]) <= H else [p, tuple(a.lerp(b, .55) + n*g.rng.uniform(-.004, .007))]
    R = .02
    def wave(x, y): return .005*math.sin(x*21+1) + .004*math.sin(y*26 + x*11)
    def place(u, v):
        if abs(v) <= H: a = v/R; return (u, .0 + R*math.cos(a), R + R*math.sin(a) + .4*wave(u, 0)*(.65 + .35*v/H))
        if v > 0: d = v-H; return (u, -d, 2*R + wave(u, d)*min(1, d/.04) + .4*wave(u, 0)*max(0, 1-d/.04) - .02*d)
        d = -v-H; return (u, -d, .3*.4*wave(u, 0)*max(0, 1-d/.04) + .25*wave(u+1, d)*min(1, d/.04))
    folds = [[a] + [(u, a[1]) for u in (-.17, -.1, -.035, .035, .1, .16)] + [b] for a, b in zip([(-.24, -H), (-.24, -.5*H), (-.236, 0), (-.232, .5*H), (-.226, H)], [(.21, -H), (.204, -.5*H), (.202, 0), (.206, .5*H), (.21, H)])]
    inner = [(u+g.rng.uniform(-.012, .012), v+g.rng.uniform(-.012, .012)) for v in (.075, .125, -.09, -.155) for u in (-.15, -.075, 0, .075, .15)]
    def outside(u, v): return dark if -.01 < v < .036 else buff if v > .155 or abs(u) > .19 and v > .05 else hair[(0, 1, 1, 2)[g.rng.randrange(4)]]
    g.sheet(rough, place, lambda u, v, r: skin[0] if g.rng.random() < .7 else skin[1], .009, inner, under=outside, rim=rim, folds=folds)
    g.save(.44, 0)


def antler():
    g = Goods('Z12', 'Antler', 3)
    c = [g.mat('Antler light', (206, 178, 136)), g.mat('Antler', (180, 148, 108)), g.mat('Antler dark', (142, 110, 78))]; tip = [g.mat('Tip', (238, 224, 194)), g.mat('Tip shade', (218, 200, 166))]; burr = g.mat('Burr', (156, 124, 90)); bone = g.mat('Burr end', (226, 208, 174))
    def horn(path, radius, n, pale, sides=6):
        T = [i/n for i in range(n+1)]; R = [radius*(1 - .5*t - .5*t**5)*(1 if i < n else 0) for i, t in enumerate(T)]
        g.tube([along(path, t) for t in T], R, lambda i, j: tip[j % 2] if i >= n-pale else c[(1, 0, 0, 1, 2, 2)[j % 6]], sides, (bone, bone), wob=.07)
    beam = [(0, 0, 0), (.055, -.045, .018), (.14, -.082, .036), (.25, -.086, .044), (.36, -.056, .036), (.45, .002, .016), (.505, .075, -.006)]
    horn(beam, .0235, 11, 2)
    for t, path, r, n in ((.09, [(0, 0, 0), (.012, .055, .012), (.05, .105, .02), (.105, .125, .012)], .015, 6), (.25, [(0, 0, 0), (.018, .05, .018), (.055, .086, .024), (.098, .098, .018)], .013, 5),
                          (.5, [(0, 0, 0), (.004, .06, .0), (.03, .115, -.012), (.075, .145, -.03)], .015, 6), (.75, [(0, 0, 0), (-.004, .045, .012), (.008, .095, .014), (.034, .13, .004)], .013, 5), (.83, [(0, 0, 0), (.045, .008, .01), (.092, .03, .012), (.125, .064, .002)], .012, 5)):
        p = along(beam, t); horn([p+V(q) for q in path], r, n, 2)
    d = V(.055, -.045, .018).normalized(); M = aim(V(0, 0, 0)-d*.004, d)
    P = [V(math.cos(a)*(.035 if k % 2 else .029), y, math.sin(a)*(.035 if k % 2 else .029)) for y in (0, .012) for k in range(10) for a in [math.tau*k/10 + y*20]]
    g.hull(P, lambda n, c_, i: bone if n.y < -.9 else burr, M, 2); g.rest(); g.save(.55, 0)


def fleece():
    g = Goods('Z13', 'Fleece', 12)
    w = g.shades('Wool', (222, 208, 178), (1.08, 1, .89), .95); fold = g.mat('Wool fold', (160, 140, 108), .95); skin = g.mat('Wool inside', (206, 178, 138), .95)
    turns = 1.95; per = 10; n = round(turns*per); S = [-.15, -.132, .132, .15]; phase = -.9
    mid = lambda a: .022 + .043*a/math.tau
    def spot(k, s, i):
        a = math.tau*k/per; r = mid(a) + s*.0165*(.62 if i in (0, 3) else 1)*(.5 if k in (0, n) else 1); out = .012 if k < per else 0
        return V(S[i] + (out if i > 1 else -out), r*math.cos(a+phase), max(r*math.sin(a+phase)*.92, -.09))
    rings = [[spot(k, 1, i) for k in range(n+1)] + [spot(k, -1, i) for k in range(n, -1, -1)] for i in range(4)]
    g.loft(rings, lambda i, j: w[2] if j < n and j >= n-per else skin if j == n else fold, (w[1], w[1]))
    # locks of wool lie over the whole outside
    for row in range(7):
        for i in range(3 + row % 2):
            q = math.radians(-32 + row*38 + g.rng.uniform(-6, 6)); a = (q - phase) % math.tau; a += math.tau*(a + math.tau < turns*math.tau); r = mid(a) + .008
            x = (i - (2 + row % 2)/2)*.083 + g.rng.uniform(-.01, .01); u = V(0, math.cos(q), math.sin(q)*.92)
            k = g.rng.uniform(.9, 1.12); mound(g, aim(V(x, u.y*r, u.z*r), V(1, 0, 0), u), (.05*k, .053*k, .021*g.rng.uniform(.85, 1.3)), w, 11, rough=.16)
    g.save(.34, 0)


def feather():
    g = Goods('Z14', 'Feather', 5)
    c = g.shades('Barbs', (148, 88, 58), (1.18, 1, .78)); quill = g.mat('Quill', (232, 216, 184)); down = g.mat('Down', (214, 190, 156)); under = g.mat('Barbs under', (184, 128, 90))
    bend = lambda x: V(x, .16*x*x + .02*x, .03 - 1.0*(x-.02)**2*.9)
    up = [(-.075, .003), (-.07, .02), (-.045, .034), (-.036, .024), (-.02, .038), (.03, .042), (.043, .024), (.052, .042), (.098, .038), (.13, .026), (.158, .003)]
    lo = [(.15, -.012), (.12, -.022), (.095, -.026), (.083, -.012), (.076, -.028), (.02, -.03), (-.01, -.028), (-.02, -.014), (-.03, -.027), (-.055, -.022), (-.075, -.004)]
    bars = [[(x, .006), (x+.013, .006), (x+.034, .031), (x+.02, .032)] for x in (-.055, .0, .062)] + [[(x, -.006), (x+.02, -.02), (x+.032, -.02), (x+.012, -.006)] for x in (-.05, .025, .09)]
    def place(x, y): p = bend(x); y *= 1.3; return (p.x, p.y + y, p.z - .16*abs(y) - 2*y*y)
    g.sheet(up + lo, place, lambda x, y, r: down if x < -.055 else c[2] if r is not None or x > .125 else c[0] if y > 0 else c[1], .003, [(x, 0) for x in (-.05, -.02, .01, .04, .07, .1, .13)], bars, under)
    T = [-.15, -.115, -.075, -.03, .03, .09, .14]; g.tube([bend(x) + V(0, 0, .0012) for x in T], [.002, .0042, .0044, .0036, .003, .0024, 0], quill, 5)
    for x, y in ((-.082, .018), (-.088, -.016), (-.076, .03)):
        p = bend(-.08); q = V(x, bend(x).y+y, bend(x).z+.002); g.leaf(aim(p, q-p), .032, .011, (down, down), down, under, [(.6, 1)], thick=.0025)
    g.save(.32, 0)
