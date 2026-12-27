"""Fish T18 to T24 and mussels T25. A fish lies on its side: head left, back away from the viewer."""
from food import *


class Fish(Food):
    """One fish from numbers. rows: (x, middle y, half height, half thickness) from the snout to the root of the tail.
    skin(i, k): material of a facet; k counts from the back (0) over the flank (1, 2) to the belly (3)."""
    N = 10

    def fish(self, rows, skin, mouth, gill=None, bend=0, start=(), end=()):
        self.rows, self.bend = rows, bend; K = (3, 2, 1, 0, 0, 0, 0, 1, 2, 3)   # facets counted from the belly over the upper side
        L = [(V(x, y + self.curve(x), 0), t, h) for x, y, h, t in rows]
        # up is y: angle 90 points to the back, 0 to the upper side
        return self.body(L, lambda i, j: skin(i, self.band(j)), self.N, start, end, wob=.02, up=(0, 1, 0), roll=.5)

    def curve(self, x): return self.bend*x*x

    def band(self, j):
        a = (j+1)*360/self.N; h = math.sin(math.radians(a)); return 0 if h > .75 else 1 if h > .1 else 2 if h > -.7 else 3

    def at_(self, x, h, out=0):
        """Point on the upper flank at x and height h (-1 belly, 1 back)."""
        R = self.rows; i = next((i for i in range(len(R)-2) if x <= R[i+1][0]), len(R)-2); a, b = R[i], R[i+1]; f = (x-a[0])/(b[0]-a[0]); y, H, T = (p+(q-p)*f for p, q in zip(a[1:], b[1:]))
        c = math.sqrt(max(0, 1-h*h)); return V(x, y + self.curve(x) + h*H, c*T + out)

    def tail(self, x, reach, spread, fork, m, thick=.005, root=.4):
        y = self.curve(x) + self.rows[-1][1]; r = self.rows[-1][2]*.8; s = spread
        O = [(-.012, -r), (reach*.45, -s*.72), (reach, -s), (reach*(1-fork)+.004, -s*.42), (reach*(1-fork), 0), (reach*(1-fork)+.003, s*.42), (reach*1.03, s*1.03), (reach*.45, s*.72), (-.012, r)]
        k = math.degrees(math.atan(2*self.bend*x)); self.fin(O, thick, m, M=at(x, y, 0) @ turn(z=k), folds=[[(0, 0), (reach*(1-fork)*.9, 0)], [(.0, r*.4), (reach*.8, s*.66)], [(.0, -r*.4), (reach*.8, -s*.66)]], wave=.002)

    def ridge(self, xs, highs, side, m, thick=.004, lean=.012, sink=.12, cut=0):
        """Fin along the back (side 1) or belly (-1). cut: depth of the notches between spines."""
        base = [self.at_(x, side*(1-sink)) for x in xs]; B = [(p.x, p.y) for p in base]; T = []
        for i, (x, h) in enumerate(zip(xs, highs)):
            p = self.at_(x, side); T.append((p.x + lean*(h > 0), p.y + side*h))
            if cut and i < len(xs)-1: q = self.at_((x+xs[i+1])/2, side); n = min(h, highs[i+1]); T.append((q.x + lean, q.y + side*n*(1-cut)))
        O = B + T[::-1]; O = O if side < 0 else O[::-1]; O = O if sum(a[0]*b[1]-b[0]*a[1] for a, b in zip(O, O[1:]+O[:1])) > 0 else O[::-1]
        self.fin(O, thick, m)

    def paddle(self, x, h, way, l, w, m, up=14, thick=.004):
        """Fin on the flank, pointing back."""
        p = self.at_(x, h, -.002); d = V(math.cos(math.radians(way)), math.sin(math.radians(way)), math.tan(math.radians(up)))
        self.fin([(-.12*w, 0), (.12*w, 0), (.5*w, .72*l), (.2*w, l), (-.28*w, .93*l), (-.5*w, .6*l)], thick, m, M=aim(p, d))

    def eye(self, x, h, r, ring, pupil):
        p = self.at_(x, h); n = V(0, h*.6, 1); M_ = aim(p - n.normalized()*r*.45, (1, 0, 0), n)
        self.disc(M_, r, r*.75, ring, 7); self.disc(M_ @ at(0, 0, r*.5), r*.58, r*.42, pupil, 6)

    def disc(self, M_, r, h, m, n=6, long=1):
        P = [pol(360*k/n, r*q) + V(0, 0, z) for q, z in ((1, 0), (.8, h)) for k in range(n)]; P = [V(p.x*long, p.y, p.z) for p in P]
        self.loft([P[:n], P[n:]], m, at=M_)

    def spot(self, x, h, r, m, long=1, turn_=0, thick=.0022):
        p = self.at_(x, h); q = self.at_(x, h-.1); a = (self.at_(x+.004, h)-self.at_(x-.004, h)).normalized(); n = a.cross((p-q).normalized()); n = n if n.z > 0 else -n
        self.disc(aim(p - n*.0015, V(-n.y*a.z+a.y*n.z, 0, 0)+a.cross(n)*-1, n) @ turn(z=turn_), r, thick+.0015, m, 5, long)

    def line(self, pts, r, m, sides=3):
        """Thin raised or dark line on the flank through (x, h)."""
        self.tube([self.at_(x, h, -r*.25) for x, h in pts], [r*.5] + [r]*(len(pts)-2) + [r*.5], m, sides)

    def lay(self, tip=0): self.move(turn(x=tip)); self.rest_flat()

    def rest_flat(self): self.move(at(0, 0, -min(p.z for P, _ in self.shells for p in P)))


DARK = (34, 30, 32)


def perch():
    """Deep body with dark bars, high spiny fin, red lower fins."""
    g = Fish('T18', 'Perch', 3)
    top = g.shades('Back', (76, 82, 52), (1.15, 1)); side = g.shades('Flank', (144, 134, 80), (1.12, 1)); bel = g.mat('Belly', (214, 200, 158)); bar = g.mat('Bar', (52, 58, 40)); red = g.shades('Red fin', (172, 74, 46), (1.12, 1, .8)); fin = g.shades('Spiny fin', (104, 100, 68), (1.2, 1, .8)); jaw = g.mat('Jaw', (120, 116, 70)); dark = g.mat('Dark', DARK); gold = g.mat('Eye ring', (196, 156, 72))
    R = [(-.150, -.004, .007, .006), (-.132, -.003, .018, .013), (-.100, .002, .034, .021), (-.083, .004, .041, .024), (-.068, .005, .046, .026), (-.040, .006, .050, .027), (-.026, .006, .050, .027), (.004, .005, .046, .025), (.018, .004, .043, .023), (.046, .002, .033, .018), (.058, .001, .028, .015), (.092, 0, .015, .008), (.112, 0, .014, .006)]
    g.fish(R, lambda i, k: bel if k == 3 else jaw if i < 2 and k else top[i % 2] if k == 0 else side[(i+k) % 2], dark, bend=.5)
    for x, w in ((-.060, .0055), (-.030, .0062), (.000, .006), (.030, .0055), (.060, .0045)):   # bars taper down the flank
        P = [g.at_(x + s*w*q + .004*(1-h), h, o) for s in (-1, 1) for h, q in ((.93, 1.1), (.55, 1.05), (.1, .8), (-.35, .15)) for o in (-.003, .0016)]
        g.hull(P, lambda *a: bar, flat=1)
    g.line([(-.084, .82), (-.074, .3), (-.076, -.3), (-.090, -.8)], .0022, bar); g.line([(-.149, -.2), (-.136, -.35), (-.126, -.5)], .0016, dark); g.eye(-.118, .3, .0078, gold, dark)
    g.ridge([-.072, -.058, -.042, -.026, -.010, .008, .022], [.018, .032, .038, .036, .030, .020, .008], 1, fin, cut=.32); g.ridge([.030, .040, .056, .072], [.022, .026, .018, .004], 1, fin)
    g.ridge([.026, .038, .056], [.020, .024, .006], -1, red); g.ridge([-.062, -.050, -.040], [.020, .026, .004], -1, red, lean=.02); g.paddle(-.066, -.15, -14, .040, .028, fin); g.tail(.108, .046, .034, .24, red)
    g.lay(); g.save(.27, 0)


def trout():
    """Slim body, dark and red spots, small fins and the little fat fin before the tail."""
    g = Fish('T19', 'Trout', 5)
    top = g.shades('Back', (80, 78, 54), (1.14, 1)); side = g.shades('Flank', (112, 108, 72), (1.12, 1)); low = g.mat('Lower flank', (174, 148, 102)); bel = g.mat('Belly', (222, 206, 170)); fin = g.shades('Fin', (142, 108, 70), (1.15, 1, .8)); dark = g.mat('Dark', DARK); spot = g.mat('Spot', (58, 48, 42)); red = g.mat('Red spot', (174, 66, 48)); gold = g.mat('Eye ring', (200, 164, 84)); gill = g.mat('Gill', (122, 100, 66))
    R = [(-.185, -.003, .006, .006), (-.168, -.002, .016, .013), (-.135, .0, .026, .019), (-.105, .001, .031, .021), (-.060, .002, .035, .023), (-.005, .002, .035, .022), (.045, .001, .030, .019), (.090, 0, .021, .013), (.122, 0, .014, .008), (.142, 0, .015, .006)]
    g.fish(R, lambda i, k: (top[i % 2], side[(i+1) % 2], low, bel)[k], dark, bend=-.55)
    g.line([(-.112, .85), (-.100, .3), (-.102, -.3), (-.118, -.8)], .0020, gill); g.line([(-.184, -.15), (-.166, -.3), (-.150, -.42)], .0016, dark); g.eye(-.150, .32, .0066, gold, dark)
    for i, (x, h) in enumerate(((-.082, .58), (-.060, .16), (-.042, .62), (-.018, .30), (-.002, .70), (.020, .14), (.034, .60), (.056, .30), (.076, .64), (.100, .20), (-.078, -.12), (-.036, -.16), (.002, -.22), (.044, -.14))):
        r = i > 9; g.spot(x, h, .0052 if r else .0060*g.rng.uniform(.8, 1.1), red if r else spot, 1.15)
    g.ridge([-.022, -.010, .008, .026], [.022, .026, .017, .004], 1, fin); g.ridge([.090, .097, .106], [.010, .012, .003], 1, fin, lean=.008); g.ridge([.060, .070, .086], [.019, .021, .004], -1, fin); g.ridge([-.006, .004, .016], [.017, .020, .003], -1, fin, lean=.016)
    g.paddle(-.100, -.45, -16, .036, .018, fin); g.tail(.138, .046, .036, .16, fin)
    g.lay(); g.save(.34, 0)


def sea_bass():
    """Large silver body, high shoulders, two separate fins on the back, forked tail."""
    g = Fish('T21', 'Sea bass', 7)
    top = g.shades('Back', (66, 76, 88), (1.16, 1)); side = g.shades('Flank', (126, 132, 134), (1.1, 1)); low = g.mat('Lower flank', (166, 168, 162)); bel = g.mat('Belly', (206, 202, 188)); fin = g.shades('Fin', (88, 94, 98), (1.18, 1, .8)); dark = g.mat('Dark', DARK); ring = g.mat('Eye ring', (206, 190, 138)); gill = g.mat('Gill', (108, 112, 118)); ln = g.mat('Side line', (112, 118, 122))
    R = [(-.225, -.006, .010, .009), (-.198, -.002, .027, .020), (-.155, .006, .048, .033), (-.118, .010, .059, .038), (-.060, .011, .065, .040), (.005, .008, .061, .037), (.062, .004, .048, .029), (.112, .001, .031, .018), (.150, 0, .020, .011), (.176, 0, .021, .008)]
    g.fish(R, lambda i, k: (top[i % 2], side[(i*3+1) % 2], low if i % 3 else side[0], bel)[k], dark, bend=.28)
    g.line([(-.132, .88), (-.112, .35), (-.112, -.25), (-.140, -.82)], .0032, gill); g.line([(-.166, .3), (-.156, -.15), (-.172, -.6)], .0022, gill); g.line([(-.224, -.35), (-.200, -.42), (-.178, -.55)], .0024, dark); g.eye(-.182, .30, .0105, ring, dark)
    g.line([(-.104, .52), (-.040, .50), (.030, .40), (.100, .22), (.165, .05)], .0017, ln)
    g.ridge([-.100, -.082, -.062, -.040, -.018, .004], [.020, .042, .046, .038, .026, .008], 1, fin, cut=.35, lean=.018); g.ridge([.022, .036, .062, .090], [.036, .036, .024, .006], 1, fin, lean=.018)
    g.ridge([.040, .054, .084], [.030, .032, .008], -1, fin, lean=.02); g.ridge([-.086, -.070, -.054], [.024, .032, .004], -1, fin, lean=.026); g.paddle(-.106, -.2, -10, .062, .034, fin, 10); g.tail(.170, .076, .062, .42, fin, .006)
    g.lay(); g.save(.44, 0)


def ice_fish():
    """Pale thin body like a needle, long flat jaws, a long low fin, blood vessels showing at the gill."""
    g = Fish('T22', 'Ice fish', 9)
    top = g.shades('Back', (150, 172, 182), (1.1, 1)); side = g.shades('Flank', (188, 204, 206), (1.08, 1)); bel = g.mat('Belly', (222, 226, 218)); fin = g.shades('Fin', (164, 184, 194), (1.12, 1, .85)); dark = g.mat('Dark', (44, 50, 62)); ring = g.mat('Eye ring', (206, 212, 206)); red = g.mat('Gill', (176, 112, 108)); band = g.mat('Cross band', (122, 146, 162))
    R = [(-.190, -.004, .004, .005), (-.160, -.003, .008, .009), (-.128, .0, .016, .013), (-.098, .001, .021, .015), (-.050, .001, .021, .014), (.010, .001, .018, .012), (.070, 0, .013, .009), (.115, 0, .008, .006), (.140, 0, .008, .004)]
    g.fish(R, lambda i, k: (top[i % 2], side[i % 2], side[(i+1) % 2], bel)[k], dark, bend=1.0)
    for x in (-.070, -.030, .010, .050, .088): g.hull([g.at_(x + s*.0045*q + .006*(1-h), h, o) for s in (-1, 1) for h, q in ((.9, 1), (.35, .8), (-.05, .2)) for o in (-.002, .0011)], lambda *a: band, flat=1)
    g.line([(-.104, .75), (-.094, .1), (-.106, -.75)], .0024, red); g.line([(-.189, -.1), (-.160, -.2), (-.132, -.3)], .0015, dark); g.eye(-.122, .42, .0068, ring, dark)
    g.ridge([-.080, -.068, -.054], [.020, .024, .006], 1, fin, cut=.3); g.ridge([-.038, -.024, .010, .050, .090], [.013, .019, .017, .013, .003], 1, fin, lean=.008); g.ridge([-.010, .010, .050, .090], [.011, .016, .012, .003], -1, fin, lean=.008)
    g.paddle(-.090, -.3, -24, .050, .030, fin, 8); g.tail(.136, .040, .026, .10, fin, .004)
    g.lay(); g.save(.34, 0)


def cave_fish():
    """White, blunt head without eyes, feelers at the mouth, long torn fins."""
    g = Fish('T23', 'Blind cave fish', 12)
    top = g.shades('Back', (208, 194, 180), (1.04, .95)); side = g.shades('Flank', (224, 214, 200), (1.03, .97)); bel = g.mat('Belly', (238, 228, 214)); fin = g.shades('Fin', (212, 186, 172), (1.08, 1, .88)); mouth = g.mat('Mouth', (150, 92, 88)); gill = g.mat('Gill', (204, 138, 128)); scar = g.mat('Blind spot', (204, 178, 168)); feel = g.mat('Feeler', (212, 182, 168))
    R = [(-.118, -.004, .014, .012), (-.106, .0, .026, .021), (-.078, .004, .035, .027), (-.050, .005, .037, .027), (-.015, .003, .033, .023), (.022, .001, .025, .017), (.056, 0, .016, .010), (.080, 0, .010, .006)]
    g.fish(R, lambda i, k: (top[i % 2], side[i % 2], side[(i+1) % 2], bel)[k], mouth, bend=-1.4)
    g.line([(-.062, .8), (-.050, .3), (-.052, -.3), (-.070, -.8)], .0030, gill); g.line([(-.117, -.1), (-.106, -.28), (-.094, -.36)], .0024, mouth); g.spot(-.090, .34, .0062, scar, 1.2, 0, .0012)
    for h, dy, up in ((-.30, -.030, .004), (-.05, -.012, .016), (.25, .016, .012)): p = g.at_(-.112, h); g.tube([p + V(.004, 0, -.002), p + V(-.018, dy*.4, up), p + V(-.036, dy, up*.3 - .012)], [.0026, .0020, 0], feel, 3)
    g.ridge([-.040, -.026, -.004, .014], [.022, .034, .026, .008], 1, fin, lean=.026); g.ridge([.006, .018, .036], [.024, .030, .008], -1, fin, lean=.024); g.ridge([-.044, -.034, -.022], [.018, .030, .004], -1, fin, lean=.028); g.paddle(-.050, -.35, -22, .054, .028, fin, 10); g.tail(.077, .058, .044, .36, fin, .004)
    g.lay(); g.save(.25, 0)


def coil(g, P, n, wide, high, skin, taper, sides=8):
    """Long round body along a curve on the ground. taper(t): share of the thickness."""
    Q = [along(P, t/n) for t in range(n+1)]
    return Q, g.body([(V(p.x, p.y, p.z + high*taper(i/n)), wide*taper(i/n), high*taper(i/n)) for i, p in enumerate(Q)], skin, sides, wob=.025, roll=.5)


def crest(g, on, n0, n1, high, m, a=90):
    """Low fin along the back."""
    P = [on(t, a, -.002) for t in range(n0, n1+1)]; H = [0] + [high]*(len(P)-2) + [high*.8]; rings = []
    for i, p in enumerate(P):
        d = (P[min(i+1, len(P)-1)] - P[max(i-1, 0)]).normalized(); s = d.cross(V(0, 0, 1)).normalized()*.0022; rings.append([p - s, p + s, p + V(0, 0, H[i]) if H[i] else p + V(0, 0, .003)])
    g.loft(rings, lambda i, j: m[(i+j) % 2])


EEL = [(-.02, -.075, 0), (.045, -.080, 0), (.092, -.040, 0), (.086, .030, 0), (.030, .072, 0), (-.050, .070, 0), (-.098, .020, 0), (-.090, -.045, 0), (-.130, -.090, 0), (-.180, -.088, 0)]


def eel():
    """Curled on itself, dark olive above and pale below, one low fin to the tip of the tail."""
    g = Fish('T20', 'Eel', 4)
    b = g.shades('Eel back', (98, 92, 64), (1.2, 1, .82)); y = g.mat('Eel belly', (190, 168, 112)); fin = g.shades('Eel fin', (104, 94, 62), (1.12, .9)); dark = g.mat('Dark', DARK); eye = g.mat('Eye ring', (196, 164, 88)); mouth = g.mat('Mouth', (128, 96, 66))
    n = 22; tap = lambda t: (.46, .78, .92, .96)[round(t*n)] if t*n < 2.6 else 1.0 if t < .5 else max(.10, 1 - ((t-.5)/.5)**1.5*.92)
    P = [(-.030, -.012, .010), (.022, -.034, .004), (.070, -.012, 0), (.074, .044, 0), (.022, .076, 0), (-.052, .066, 0), (-.090, .012, 0), (-.074, -.052, 0), (-.012, -.088, 0), (.062, -.092, 0), (.120, -.064, 0), (.158, -.074, 0)]
    Q, on = coil(g, P, n, .020, .019, lambda i, j: y if j in (4, 7, 5, 6) else b[(i*2+j) % 3] if j in (1, 2) else b[1 if i % 2 else 2], tap)
    crest(g, on, 7, 21, .010, fin)
    for a in (38, 142):
        p = on(.75, a, -.001); q = on(.75, a, .02); g.disc(aim(p, on(1, a)-on(.5, a), q-p), .0042, .0032, eye, 6); g.disc(aim(p, on(1, a)-on(.5, a), q-p) @ at(0, 0, .002), .0026, .0026, dark, 5)
        g.tube([on(.02, a-22 if a < 90 else a+22, -.0005), on(.6, a-34 if a < 90 else a+34, -.0005), on(1.15, a-38 if a < 90 else a+38, -.0008)], [.0012, .0016, .0009], mouth, 3)
        g.fin([(-.003, 0), (.005, 0), (.011, .022), (.004, .030), (-.006, .020)], .0032, fin, M=aim(on(2.9, a - (24 if a < 90 else -24), -.002), (on(3.5, a, .012)-on(2.9, a, -.002))))
    g.save(.28, 0)


def lava_eel():
    """Thick eel with a hide like cooled lava: uneven black plates, one dull red crack wandering down the back with side cracks."""
    g = Fish('T24', 'Lava eel', 6)
    b = g.shades('Crust', (76, 68, 66), (1.32, 1, .76)); red = g.mat('Crack', (176, 62, 38)); low = g.mat('Crack deep', (112, 40, 34)); eye = g.mat('Eye', (150, 104, 66)); dark = g.mat('Dark', (22, 20, 22)); fin = g.shades('Fin', (66, 54, 52), (1.2, 1, .8))
    n = 18; P = [(-.185, -.052, .004), (-.130, -.072, 0), (-.070, -.046, 0), (-.030, .014, 0), (.024, .056, 0), (.088, .040, 0), (.112, -.022, 0), (.146, -.072, 0), (.200, -.070, 0)]
    head = (.50, .92, 1.10, .96); tap = lambda t: head[round(t*n)] if t*n < 3.5 else (1.07 if round(t*n) % 2 else .97)*max(.13, 1 - max(0, (t-.45)/.55)**1.4*.88)
    Q = [along(P, t/n) for t in range(n+1)]
    on = g.body([(V(p.x, p.y, p.z + .026*tap(i/n)), .028*tap(i/n), .025*tap(i/n)) for i, p in enumerate(Q)], lambda i, j: b[2] if j in (4, 5, 6, 7) else g.pick(b, (3, 5, 3)), 8, wob=.05, roll=.5, jog=.004)
    main = []
    for i in range(3, 17):   # the long crack; every point sits on the skin
        a = 88 + (-1)**i*g.rng.uniform(8, 26); main.append((i + g.rng.uniform(-.1, .1), a))
    g.tube([on(t, a, -.0004) for t, a in main], [.0018] + [.0036*tap(t/n)+.0006 for t, _ in main[1:-1]] + [.0010], red, 4, flat=.7)
    for k, (t, a) in enumerate(main[:-3]):   # side cracks, not on every plate
        if k % 4 == 3: continue
        s = -1 if k % 2 else 1; f = .0026*tap(t/n); g.tube([on(t, a, -.0008), on(t+.34, a+s*24, -.0006), on(t+.18, a+s*46, -.0006), on(t+.52, a+s*74, -.0012)], [f, f, f*.8, f*.4], red if k % 3 else low, 3)
    for t, k in ((4.5, 1), (6.4, 1.1), (8.5, 1), (10.4, .9), (12.5, .7)):   # broken edges of plates stand up
        g.tube([on(t-.2, 118, -.004), on(t+.3, 112, .004*k), on(t+.9, 106, .010*k)], [.006*k, .0066*k, 0], b[1], 4)
    for a in (42, 138):
        p = on(1.45, a, -.0018); o = on(1.45, a, .02); M_ = aim(p, on(2, a)-on(1, a), o-p); g.disc(M_, .0050, .0032, eye, 6); g.disc(M_ @ at(0, 0, .002), .0028, .0024, dark, 5)
        s = -1 if a < 90 else 1
        g.fin([(-.005, 0), (.006, 0), (.015, .024), (.006, .036), (-.008, .024)], .005, fin, M=aim(on(3.0, a+s*30, -.002), on(3.6, a+s*26, .016)-on(3.0, a+s*30, -.002)))
    g.save(.40, 0)


def mussels():
    """A handful of closed shells, one open."""
    g = Food('T25', 'Mussels', 8)
    c = g.shades('Shell', (48, 52, 70), (1.34, 1, .74)); b = g.shades('Shell brown', (84, 72, 76), (1.25, 1, .75)); rim = g.mat('Shell rim', (142, 134, 138)); nac = g.mat('Nacre', (206, 202, 204)); meat = g.shades('Mussel', (208, 146, 92), (1.1, 1, .84)); weed = g.shades('Weed', (82, 92, 54), (1.15, .85))
    O = [(-.052, 0), (-.036, -.017), (-.008, -.025), (.024, -.027), (.046, -.016), (.050, .004), (.034, .020), (.004, .023), (-.032, .015)]
    def ring(k, z, off=0): return [V((x+.02)*k - .02 + off, y*k, z) for x, y in O]
    def closed(M_, m, k=1):
        g.loft([[V(-.012, 0, -.017)], ring(.62, -.014), ring(.96, -.003), ring(1, 0), ring(.96, .003), ring(.62, .014), [V(-.012, .002, .0175)]], lambda i, j: rim if i in (2, 3) else m[2] if i < 2 else m[(0, 1, 1, 0, 1, 0, 1, 1, 0)[j]] if i == 4 else m[(1, 1, 0, 0, 1, 1, 2, 1, 1)[j]], at=M_ @ Matrix.Scale(k, 4))
    def half(M_, m): g.loft([[V(-.012, 0, -.017)], ring(.62, -.014), ring(1, 0), ring(.92, .0005), ring(.55, -.009), [V(-.010, 0, -.011)]], lambda i, j: rim if i == 2 else nac if i > 2 else m[(j+i) % 3], at=M_)
    for x, y, z, a, t, r, m, k in ((-.070, .030, .020, 28, 12, 8, c, 1.08), (.010, .058, .020, -20, -10, 6, b, 1.0), (.078, .040, .021, 58, 10, -8, c, 1.05), (-.082, -.030, .020, -50, -8, 10, b, .92), (-.014, .012, .046, 12, 14, -6, c, 1.12)): closed(at(x, y, z) @ turn(t, r, a), m, k)
    # the open one lies in front, both halves up
    for y, m, s in ((-.046, c, 1), (-.100, c, -1)): half(at(.034, y, .019) @ turn(-10*s, 0, 6) @ Matrix.Diagonal((1.05, s, 1, 1)), m)
    g.hull([V(x*.68, y*.60, z) for x, y in O for z in (-.013, -.007)] + [V(-.012, 0, -.001), V(.016, -.003, -.002)], lambda n, c_, i: meat[0] if n.z > .9 else meat[1] if n.z > .3 else meat[2], at(.036, -.047, .019) @ turn(-10, 0, 6))
    for p in ([(-.02, .05, .012), (-.05, .080, .012), (-.092, .092, .004)], [(-.05, -.05, .006), (-.03, -.078, .007), (-.062, -.104, .003)]): g.tube(p, [.004, .0062, .002], lambda i, j: weed[j % 2], 4, flat=.5)
    g.save(.24, 0)
