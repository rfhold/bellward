"""Dishes T30 to T46, on boards, in bowls, on a spit or in a crust."""
from food import *
from fish import Fish, coil, DARK
from plants import mound

WOOD, CLAY = (136, 94, 62), (150, 92, 64)


class Dish(Fish):
    def board(self, w, d, t=.018, handle=0, col=WOOD, round_=.3, seed=1, M=None, name='Board'):
        """Hand-cut board with a few darker boards of grain; handle: length of a grip on the right."""
        m = self.shades(name, col, (1.12, 1, .8)); hole = self.mat(f'{name} groove', shade(col, .62)); r = random.Random(seed); c = round_*min(w, d)
        O = [(-w/2, -d/2+c), (-w/2+c*.35, -d/2+c*.3), (-w/2+c, -d/2), (0, -d/2-.003), (w/2-c, -d/2), (w/2-c*.35, -d/2+c*.3), (w/2, -d/2+c)]
        if handle: O += [(w/2+.012, -.022), (w/2+handle-.010, -.019), (w/2+handle, -.008), (w/2+handle, .010), (w/2+handle-.010, .020), (w/2+.012, .021)]
        O += [(w/2, d/2-c), (w/2-c*.35, d/2-c*.3), (w/2-c, d/2), (0, d/2+.002), (-w/2+c, d/2), (-w/2+c*.35, d/2-c*.3), (-w/2, d/2-c)]
        O = [(x + r.uniform(-.0015, .0015), y + r.uniform(-.0015, .0015)) for x, y in O]
        G = [[(-w*.40, y-.0016), (w*.38, y-.0022+k), (w*.38, y+.0008+k), (-w*.40, y+.0014)] for y, k in ((-d*.20, .004), (d*.21, -.004))]
        self.slab(O, t, lambda x, y, q: hole if q is not None else m[1] if abs(y) < d*.2 else m[0], (m[1], m[2]), G, inset=.975, under=m[2], M=M); return t

    def bowl(self, r, h, m, foot=.55, wall=.010, n=14, M=None, wob=.012, squash=1, belly=.86):
        """m: light, mid, dark, inside. Returns the radius inside at a share of the height."""
        P = [(r*foot, 0), (r*foot*1.03, h*.10), (r*belly, h*.42), (r*.99, h*.84), (r, h), (r-wall, h), (r*belly-wall, h*.5), (r*foot*.8, h*.22)]
        self.turned(P, lambda i, j: m[0] if i == 4 else m[3] if i > 4 else m[2] if i == 0 else m[(1, 0, 1, 2, 1)[(j*2+i) % 5]], n, wob, M, squash)
        return lambda t: (r*belly-wall) + (r*(1-belly))*max(0, (t-.5)/.5)

    def soup(self, r, z, m, n=14, bump=.002, M=None, squash=1):
        """Surface of the soup with a paler ring at the wall."""
        q = [self.rng.uniform(-bump, bump) for _ in range(n)]
        R = [[V(math.cos(math.tau*j/n)*r*k, math.sin(math.tau*j/n)*r*k*squash, z+dz+(q[j] if 0 < i < 3 else 0)) for j in range(n)] for i, (k, dz) in enumerate(((.8, -.016), (1, 0), (.72, .001), (.36, .002)))]
        self.loft(R, lambda i, j: m[0] if i == 1 else m[1 + (j//2+i) % 2], (m[2], m[1]), M)

    def carrot(self, p, r, m, tilt=20, way=0): self.tube([at(*p) @ turn(tilt, 0, way) @ V(0, 0, z) for z in (-r*.30, r*.30)], [r, r*.95], lambda i, j: m[1], 7, (m[2], m[0]), wob=.05)

    def twine(self, pts, r, m): self.tube(pts, [r]*len(pts), m, 4)

    def hoop(self, c, r, w, m, n=8):
        """Closed ring lying flat."""
        P = [V(c) + pol(360*i/n, r + w*x) + V(0, 0, w*z) for i in range(n) for x, z in ((-1, 0), (0, -1), (1, 0), (0, 1))]
        self.add(P, [((i*4+j, i*4+(j+1) % 4, (i+1) % n*4+(j+1) % 4, (i+1) % n*4+j), m[j % len(m)]) for i in range(n) for j in range(4)])

    def sprig(self, p, way, l, m, stem, n=3, up=8, w=.016):
        d = V(math.cos(math.radians(way)), math.sin(math.radians(way)), math.tan(math.radians(up))); p = V(p); self.tube([p, p + d*l*.55, p + d*l], [.0026, .0022, 0], stem, 3)
        for k in range(n):
            for s in (-1, 1): self.leaf(aim(p + d*l*(.25 + .55*k/max(1, n-1)), d @ Matrix.Rotation(math.radians(-s*52), 3, 'Z') + V(0, 0, .1)), l*.42, w, (m[0], m[1]), m[0], m[2], [(.5, 1)], droop=.2, thick=.0025)

    def crossed(self, on, t0, t1, a, m, out=.0004, r=.0022): self.tube([on(t0 + (t1-t0)*k/3, a[0] + (a[1]-a[0])*k/3, out) for k in range(4)], [r*.5, r, r, r*.5], m, 3)


def cooked(g, col=(128, 74, 46), name='Roast', steps=(1.24, 1, .74)): return g.shades(name, col, steps, .85)


def greens(g, col=(84, 112, 62), name='Herb'): return g.shades(name, col, (1.2, 1, .78))


def skewer():
    """Two sharpened sticks, laid across each other, with browned meat, onion and mushroom."""
    g = Dish('T30', 'Skewer', 4)
    w = g.shades('Stick', (168, 128, 82), (1.12, .86)); tip = g.mat('Burnt tip', (66, 50, 42)); m = cooked(g, (112, 70, 46)); on_ = g.shades('Onion', (214, 188, 140), (1.08, .92)); mu = g.shades('Mushroom', (150, 112, 74), (1.15, 1, .82)); ch = g.mat('Char', (54, 40, 36))
    for y, a, z, k in ((.030, 10, .024, 0), (-.034, -8, .024, 1)):
        M_ = at(0, y, z) @ turn(z=a); X = (-.185, -.16, .0, .165, .205); g.tube([M_ @ V(x, 0, .002*math.sin(x*20)) for x in X], [.0048, .0050, .0046, .0042, 0], lambda i, j: tip if i == 3 else w[j % 2], 5)
        x = -.095
        for q in range(6):
            kind = (q + 2*k) % 3; l = (.023, .009, .021)[1 if kind == 1 else 0]
            if kind == 1: g.tube([M_ @ V(x-l*.5, 0, 0), M_ @ V(x+l*.1, 0, .001), M_ @ V(x+l*.7, 0, 0)], [.018, .0215, .016], lambda i, j: on_[(i+j) % 2], 7, wob=.08); x += l*.5 + .018
            elif q == 2 + k: g.solid(ball(g.rng, 13, (.016, .021, .020), .10), lambda n, c, i: mu[0] if n.z > .5 else mu[2] if n.z < -.2 else mu[1], M_ @ at(x+.012, 0, 0), .04); x += .034
            else:
                r = g.rng.uniform(-14, 14); s = g.rng.uniform(.94, 1.1); P = [V(sx*.0185*g.rng.uniform(.85, 1.08), sy*.0225*s*g.rng.uniform(.8, 1.1), sz*.021*s*g.rng.uniform(.8, 1.1)) for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)] + [V(0, 0, .024*s), V(0, -.026*s, .002), V(0, .026*s, 0)]
                g.hull(P, lambda n, c, i: m[0] if n.z > .8 else ch if n.z > .2 and i % 5 == 0 else m[2] if n.z < 0 else m[1], M_ @ at(x+.012, 0, 0) @ turn(x=r), 5); x += .037
    g.rest_flat(); g.save(.38, 0)


def roast():
    """Rolled joint tied with string, two slices cut off and pink inside, on an oval board."""
    g = Dish('T31', 'Roast', 5)
    t = g.board(.31, .185, .018, seed=2, round_=.46); m = cooked(g, (122, 66, 40)); pink = g.shades('Pink inside', (156, 88, 70), (1.1, .95)); edge = g.mat('Browned edge', (104, 58, 38)); fat = g.mat('Crisp fat', (188, 132, 78)); s = g.mat('String', (214, 194, 152)); h = greens(g); st = g.mat('Herb stem', (108, 92, 60))
    end = [(.92, .001, edge), (.58, .002, lambda j: pink[(j//3) % 2]), (.2, .003, lambda j: pink[(j//2) % 2])]
    S = [((-.040, .018, t+.044), .052, .045), ((-.012, .018, t+.046), .055, .048), ((.030, .018, t+.046), .056, .049), ((.070, .020, t+.044), .051, .045), ((.098, .022, t+.040), .034, .032)]
    on = g.body(S, lambda i, j: fat if j in (2, 3) and i % 2 else m[(1, 1, 0, 0, 1, 1, 2, 2, 2, 2, 1)[j]], 11, end, (), .05, lambda i, a: 1 + .05*math.cos(math.radians(3*a+40*i)), jog=.004, slant=(.12, 0))
    for q in (.55, 1.45, 2.35): g.twine([on(q, a, .0014) for a in range(-16, 201, 36)], .0024, s)
    g.twine([on(q, 78, .0012) for q in (.1, 1, 1.9, 3, 3.6)], .0022, s)
    for x, y, tip, z in ((-.074, .004, 62, 12), (-.106, -.006, 74, 20)):   # slices leaning down
        O = blob(.050, .046, 11, .06, 3 + int(-x*100)); I = [(a*.86, b*.86) for a, b in O]; g.slab(O, .012, lambda u, v, r: edge if r is None else pink[0] if u*.5+v > 0 else pink[1], (edge, m[2]), [I], inset=.98, under=pink[1], M=at(x, y, t+.018) @ turn(z=z) @ turn(y=-(90-tip)) )
    g.sprig((.02, -.066, t+.006), -8, .085, h, st, 3)
    g.save(.31, 0)


def smoked_venison():
    """Dark strips dried over smoke, hung over a stick and tied in the middle."""
    g = Dish('T32', 'Smoked venison', 7)
    m = g.shades('Smoked meat', (86, 46, 36), (1.34, 1, .74)); fat = g.mat('Dried fat', (146, 98, 66)); w = g.shades('Stick', (120, 88, 60), (1.15, .85)); cut = g.mat('Stick cut', (194, 160, 112)); s = g.mat('Cord', (194, 164, 112))
    g.tube([V(-.170, .062, .030), V(-.08, .066, .033), V(.02, .062, .032), V(.10, .066, .034), V(.170, .060, .031)], [.0085, .0095, .0085, .009, .008], lambda i, j: w[(i+j) % 2], 6, (cut, cut), wob=.08)
    for k, (x, l, b, wd) in enumerate(((-.118, .180, -.020, .019), (-.064, .225, .012, .022), (-.006, .195, -.010, .020), (.050, .235, .018, .021), (.106, .185, .024, .018))):
        P = [(x-.004, .105, .006), (x-.002, .088, .022), (x, .066, .046), (x+b*.1, .036, .034), (x+b*.35, -l*.18, .016), (x+b*.7, -l*.45, .011), (x+b, -l*.66, .013), (x+b*.7, -l*.80, .007)]
        g.body([(V(p), wd*q, h) for p, q, h in zip(P, (.5, .85, .95, 1, .9, 1.08, .85, .3), (.004, .0062, .0066, .0066, .0065, .007, .006, .004))], lambda i, j: fat if j == 1 and (i+k) % 3 == 0 or j == 3 and (i+k) % 4 == 1 else m[(1, 0, 1, 1, 2, 2)[j]] if (i+j+k) % 3 else m[0 if j < 4 else 2], 6, wob=.12, jog=.006, roll=.5)
        if k in (0, 2, 4): g.tube([V(x-.026, .066, .038), V(x-.027, .052, .032), V(x-.026, .056, .020), V(x-.027, .074, .020), V(x-.026, .080, .034), V(x-.026, .067, .043)], [.0032]*6, s, 4)
    g.save(.34, 0)


def bear_stew():
    """Deep hewn bowl with two ears, thick brown stew with lumps, a marrow bone and a carrot stand out of it."""
    g = Dish('T33', 'Bear stew', 6)
    w = [*g.shades('Bowl', (128, 86, 56), (1.16, 1, .78)), g.mat('Bowl inside', (92, 62, 44))]; r = .098; h = .078; f = g.bowl(r, h, w, .56, .013, 14, wob=.03)
    for s in (0, 180): g.hull([turn(z=s) @ V(x, y, z) for x, y, z in ((r*.92, -.030, h*.98), (r*.92, .030, h*.98), (r*.90, -.026, h*.66), (r*.90, .026, h*.66), (r+.030, -.020, h*.99), (r+.030, .020, h*.99), (r+.024, -.016, h*.78), (r+.024, .016, h*.78))], lambda n, c, i: w[0] if n.z > .7 else w[2] if n.z < -.2 else w[1])
    st = g.shades('Stew', (112, 62, 36), (1.25, 1, .85), .8); g.soup(f(.82), h*.82, st, 14, .003)
    m = g.shades('Meat', (92, 50, 36), (1.35, 1, .74)); c = g.shades('Carrot', (196, 104, 44), (1.12, 1, .82)); po = g.shades('Turnip', (212, 184, 130), (1.06, 1, .86)); b = g.shades('Bone', (222, 204, 168), (1.03, .88)); mar = g.mat('Marrow', (150, 96, 70)); hb = greens(g)
    for x, y, a, s in ((-.046, -.030, 20, .026), (.004, -.054, 60, .021), (-.056, .024, 0, .020), (.050, .038, 30, .022), (.012, -.004, 0, .018)): g.lump((x, y, h*.86), (s, s*.8, s*.75), m, 12, .14, turn(z=a))
    for x, y, a in ((.050, -.026, 20), (-.018, .052, 140)): g.lump((x, y, h*.86), (.019, .016, .016), po, 11, .1, turn(z=a))
    for x, y, t, a in ((.026, -.026, 24, 0), (-.022, -.012, 30, 120), (-.030, -.062, 18, 200)): g.carrot((x, y, h*.93), .0155, c, t, a)
    d = V(.42, .30, .72).normalized(); p = V(.006, .028, h*.80); g.body([(p, .013, .013), (p+d*.050, .0105, .0105), (p+d*.082, .013, .013), (p+d*.098, .020, .015), (p+d*.110, .016, .012)], lambda i, j: b[j in (3, 4, 5)], 7, end=[(.55, .001, b[0]), (.45, -.005, mar)], wob=.07, up=(0, 1, 0))
    for x, y, a in ((-.006, .022, 40), (.062, .004, 160), (-.066, -.008, 250)): g.leafy(V(x, y, h*.9), a, 24, .026, .014, hb, hb[0], prof=((.5, 1),), thick=.003)
    g.save(.255, 0)


def crocodile_steak():
    """Round steak with grill marks and a dark scaly edge, on a square board with a grip."""
    g = Dish('T34', 'Crocodile steak', 8)
    t = g.board(.225, .195, .018, .075, (124, 88, 62), .12, 4); m = [g.mat('Steak light', (204, 146, 96)), g.mat('Steak', (184, 122, 76)), g.mat('Steak shade', (158, 98, 62))]; seam = g.mat('Browned seam', (214, 174, 122)); ch = g.mat('Grill mark', (72, 46, 36)); b = g.mat('Bone', (218, 200, 164)); mar = g.mat('Marrow', (118, 74, 54)); hd = g.shades('Hide', (70, 70, 48), (1.28, 1, .74))
    out = [(-.052, -.072), (0, -.080), (.052, -.072), (.076, -.036), (.080, .006), (.068, .044), (.040, .072), (0, .080), (-.040, .072), (-.068, .044), (-.080, .006), (-.076, -.036)]; M_ = at(-.006, .002, t) @ turn(z=-24)
    H = .036; top = lambda x, y: .005*(1 - (x*x+y*y)/.0064)
    Q = lambda sx, sy: [(sx*x, sy*y) for x, y in ([(.008, .024), (.028, .010), (.062, .008), (.056, .036), (.032, .058), (.008, .064)][::1 if sx*sy > 0 else -1])]
    g.slab(out, H, lambda x, y, r: seam if r is None else m[r % 2], (lambda x, y: g.pick(hd), lambda x, y: g.pick(hd)), [Q(1, 1), Q(-1, 1), Q(-1, -1), Q(1, -1)], top=top, inset=.94, under=m[2], M=M_)
    g.tube([M_ @ V(0, 0, H-.004), M_ @ V(0, 0, H+.013)], [.015, .0125], b, 7, (b, mar), wob=.06)
    for c in (-.046, -.020, .020, .046):   # marks of the grate
        L = [(-.050 + abs(c)*.35, c), (.050 - abs(c)*.35, c + .004)]; P = [V(x + (a-x)*0, y, H + top(x, y)) for (x, y), (a, _) in zip([L[0], ((L[0][0]+L[1][0])/2, c+.002), L[1]], [L[0]]*3)]; g.hull([M_ @ (p + V(0, s*.0036, z)) for p in P for s in (-1, 1) for z in (-.003, .0016)], lambda *a: ch)
    for x, y, a, s in ((0, .078, 90, 1), (.036, .072, 72, .95), (-.036, .072, 108, .95), (.062, .048, 46, .8), (-.062, .048, 134, .8)):
        d = pol(a); u = V(-d.y, d.x, 0); p = V(x, y, H*.5) - d*.010; g.hull([M_ @ q for q in [p + u*k*s + V(0, 0, z*s) for k in (-.016, .016) for z in (-.015, .015)] + [p + d*.030*s + u*k*s + V(0, 0, z*s) for k in (-.006, .006) for z in (-.008, .008)]], lambda n, c, i: hd[0] if n.z > .4 else hd[2] if n.z < -.2 else hd[1])
    hb = greens(g); g.sprig((.040, -.082, t+.004), 34, .070, hb, hb[2], 3)
    g.save(.30, 0)


def fried_perch():
    """The perch in a rough golden crust, cut three times in the flank, on a long paddle with onion rings."""
    g = Dish('T35', 'Fried perch', 9)
    c = g.shades('Crust', (166, 110, 60), (1.2, 1, .76)); dk = g.mat('Crust dark', (112, 66, 36)); fl = g.mat('White flesh', (232, 212, 174)); eye = g.mat('Cooked eye', (228, 218, 196)); f = g.shades('Crisp fin', (144, 84, 42), (1.15, 1, .78))
    R = [(-.128, -.004, .010, .009), (-.108, -.002, .024, .017), (-.074, .003, .041, .026), (-.040, .005, .049, .030), (-.004, .004, .046, .028), (.032, .002, .034, .021), (.064, 0, .020, .012), (.086, 0, .016, .009)]
    g.fish(R, lambda i, k: g.pick(c, (3, 5, 2)) if k < 3 else c[2], dk, bend=.8)
    g.shells[-1][0][:] = [p + V(g.rng.uniform(-.0016, .0016), g.rng.uniform(-.0016, .0016), g.rng.uniform(-.0016, .0016)) for p in g.shells[-1][0]]
    for x in (-.044, -.014, .018): g.line([(x+.012, .62), (x+.004, .25), (x-.002, -.15), (x-.010, -.52)], .0042, fl); g.line([(x+.0165, .60), (x+.0085, .25), (x+.0025, -.15), (x-.0055, -.50)], .0026, dk)
    g.line([(-.086, .8), (-.074, .25), (-.078, -.35), (-.092, -.8)], .0028, dk); g.spot(-.104, .32, .0062, eye, 1, 0, .003)
    g.ridge([-.064, -.046, -.024, -.002, .018], [.012, .026, .028, .020, .006], 1, f, cut=.4); g.ridge([.026, .038, .054], [.018, .020, .004], -1, f); g.ridge([-.050, -.040, -.026], [.014, .020, .004], -1, f, lean=.018); g.tail(.083, .048, .038, .22, f)
    lift = -min(p.z for P, _ in g.shells for p in P); g.move(at(.0, .012, .016+lift-.003) @ turn(z=4)); g.board(.305, .135, .018, .070, (146, 102, 66), .34, 5, at(0, 0, 0))
    o = g.shades('Onion', (222, 200, 156), (1.06, .9))
    for x, y, r, z in ((-.070, -.060, .019, .021), (.088, -.044, .017, .021)): g.hoop((x, y, z), r, .0042, o)
    g.save(.36, 0)


def smoked_eel():
    """Golden brown eel bent double on a narrow board, two pieces cut from its end with pale flesh."""
    g = Dish('T36', 'Smoked eel', 10)
    t = g.board(.36, .150, .016, 0, (112, 78, 56), .16, 6); b = g.shades('Smoked skin', (130, 82, 42), (1.16, 1, .74), .8); y = g.mat('Skin below', (190, 136, 66)); fl = g.shades('Eel flesh', (228, 196, 146), (1.05, .92)); bone = g.mat('Eel bone', (170, 124, 86)); s = g.mat('Cord', (198, 172, 122)); eye = g.mat('Dull eye', (62, 44, 34)); fin = g.shades('Eel fin', (104, 62, 32), (1.1, .9))
    P = [(-.150, .022, t), (-.100, .044, t), (-.035, .047, t), (.030, .047, t), (.092, .046, t), (.138, .008, t), (.092, -.030, t), (.040, -.032, t), (-.006, -.030, t)]; n = 14; tap = lambda q: (.48, .82, .98)[round(q*n)] if q*n < 2.5 else 1
    cut = [(.90, .001, fl[1]), (.42, .002, fl[0]), (.16, .003, bone)]
    Q = [along(P, k/n) for k in range(n+1)]; on = g.body([(V(p.x, p.y, p.z + .0215*tap(i/n)), .0225*tap(i/n), .0215*tap(i/n)) for i, p in enumerate(Q)], lambda i, j: y if j in (4, 7) and i % 2 else b[2] if j > 3 else b[(0, 0, 1, 1)[j] if i % 3 else 1], 8, end=cut, wob=.04, roll=.5)
    for x, a in ((-.052, 10), (-.098, -16)):
        d = pol(180+a); p = V(x, -.036, t+.0215); g.body([(p + d*k, .0215, .021) for k in (0, .030)], lambda i, j: b[(j+1)//2 % 2] if j < 4 else b[2], 8, cut, cut, wob=.04, roll=.5)
    for q in (4.8,): g.twine([on(q, a, .0010) for a in range(-30, 215, 35)], .0024, s)
    for a in (40, 140): p, o = on(1.35, a, -.0015), on(1.35, a, .02); g.disc(aim(p, on(2, a)-on(1, a), o-p), .0044, .003, eye, 6)
    g.tube([on(q, 90, -.001) for q in (2, 3, 4.2)], [.0015, .0045, .0015], fin[0], 3); g.tube([on(q, 90, -.001) for q in (9.6, 11, 12.4, 13.7)], [.0015, .0045, .0045, .0030], fin[1], 3)
    g.save(.36, 0)


def trout_herbs():
    """Trout roasted in broad green leaves: the belly full of herbs, tied twice, no board."""
    g = Dish('T37', 'Trout with herbs', 11)
    top = g.shades('Roast back', (102, 72, 44), (1.2, 1)); side = g.shades('Roast flank', (176, 124, 74), (1.12, 1)); low = g.mat('Roast belly', (212, 170, 112)); dk = g.mat('Dark', (58, 40, 32)); f = g.shades('Fin', (112, 72, 42), (1.15, 1, .8)); eye = g.mat('Cooked eye', (228, 218, 196)); s = g.mat('String', (216, 196, 152)); L = g.shades('Broad leaf', (70, 100, 56), (1.22, 1, .76)); rib = g.mat('Broad leaf rib', (146, 162, 100)); h = greens(g, (104, 128, 66)); st = g.mat('Herb stem', (112, 98, 62))
    R = [(-.165, -.003, .008, .007), (-.146, -.002, .019, .014), (-.110, .0, .029, .021), (-.060, .002, .035, .024), (-.005, .002, .035, .023), (.045, .001, .030, .019), (.090, 0, .020, .012), (.122, 0, .015, .007)]
    g.fish(R, lambda i, k: (top[i % 2], side[(i+1) % 2], side[1] if i % 2 else low, low)[k], dk, bend=.45)
    g.line([(-.104, .85), (-.092, .3), (-.096, -.3), (-.112, -.8)], .0024, dk); g.line([(-.163, -.15), (-.148, -.35), (-.134, -.45)], .0018, dk); g.spot(-.136, .32, .0062, eye, 1, 0, .003)
    g.ridge([-.018, -.006, .010, .024], [.018, .022, .014, .004], 1, f); g.ridge([.058, .068, .082], [.015, .017, .004], -1, f); g.tail(.119, .044, .034, .16, f)
    for x in (-.040, .040): g.twine([g.at_(x, k, .0012) for k in (-.96, -.7, -.3, .15, .55, .82, .97)], .0026, s)
    lift = -min(p.z for P, _ in g.shells for p in P); g.move(at(0, 0, lift+.012))
    for x, way, l in ((-.074, -112, .058), (-.050, -84, .064), (-.022, -98, .060), (.004, -72, .062), (.026, -60, .050)): p = V(x, -.020, .024); g.sprig(p, way, l, h, st, 2, -4, .018)
    for x, y, way, l, w, up in ((.165, .008, 176, .350, .150, 2), (-.150, -.020, 14, .250, .120, 1)): g.leafy((x, y, .008 if l > .3 else .004), way, up, l, w, L, rib, 0, ((.12, .55), (.38, 1), (.66, .88), (.86, .45)), .10, .04, .005, .05)
    g.save(.36, 0)


def crab_soup():
    """Wide flat clay dish, red-brown soup, a claw and three legs reaching over the rim."""
    g = Dish('T38', 'Crab soup', 12)
    w = [*g.shades('Clay', (146, 90, 64), (1.16, 1, .8)), g.mat('Clay inside', (112, 70, 52))]; r = .118; h = .050; f = g.bowl(r, h, w, .52, .011, 15, belly=.84); so = g.shades('Crab soup', (164, 92, 48), (1.14, 1, .88), .8); g.soup(f(.8), h*.8, so, 15)
    s = g.shades('Cooked shell', (150, 64, 44), (1.2, 1, .76)); tip = g.mat('Claw tip', (74, 46, 40)); pale = g.mat('Shell below', (216, 158, 112)); fl = g.shades('Flesh', (234, 214, 190), (1.03, .94, .86)); h_ = greens(g, (96, 124, 64))
    M_ = at(.010, -.002, h+.004) @ turn(z=38) @ turn(y=-24)   # claw
    g.body([((-.030, 0, 0), .014, .012), ((-.012, 0, .002), .027, .020), ((.020, .002, .004), .034, .024), ((.046, .002, .004), .024, .017)], lambda i, j: s[(1, 0, 0, 1, 2, 2, 2, 2)[j]], 8, wob=.05, M=M_)
    for P, R_ in (([(.030, -.014, .004), (.062, -.028, .003), (.092, -.022, .0), (.112, -.004, -.002)], (.016, .0145, .010, 0)), ([(.034, .020, .006), (.060, .034, .006), (.088, .032, .002), (.106, .014, .0)], (.012, .012, .009, 0))): g.body([(p, q, q*.85) for p, q in zip(P, R_)], lambda i, j: tip if i == 2 else s[(1, 0, 0, 1, 2, 2)[j]], 6, wob=.05, M=M_)
    for a, l, b in ((150, .078, 16), (178, .086, 4), (208, .076, -12)):   # legs over the rim
        p, q = pol(a, .050) + V(0, 0, h*.78), pol(a, .098) + V(0, 0, h+.030); e = pol(a+b*.5, .098+l*.45) + V(0, 0, h+.012); z = pol(a+b, .100+l*.72) + V(0, 0, h-.022); g.tube([p, q, e, z], [.0085, .0100, .0070, 0], lambda i, j: tip if i == 2 and False else s[(0, 1, 2, 2, 1)[j]] if i < 2 else pale if j < 2 else s[2], 5, wob=.06)
    for x, y, a in ((-.020, -.058, 20), (.030, -.064, 100), (-.056, -.034, 60), (-.012, .060, 0)): g.lump((x, y, h*.82), (.016, .012, .010), fl, 10, .12, turn(z=a))
    for x, y, a in ((.006, -.076, 200), (.058, -.040, 300), (-.040, .044, 80), (-.040, -.066, 250)): g.leafy(V(x, y, h*.86), a, 14, .026, .014, h_, h_[0], prof=((.5, 1),), thick=.003)
    g.save(.275, 0)


def grilled_lava_eel():
    """Lava eel threaded in waves on an iron spit, its crust burst open over dull red flesh."""
    g = Dish('T39', 'Grilled lava eel', 13)
    b = g.shades('Grilled crust', (78, 66, 62), (1.32, 1, .76)); red = g.shades('Lava flesh', (158, 62, 38), (1.2, .92)); ir = g.shades('Iron spit', (126, 122, 120), (1.15, .88)); ash = g.mat('Ash', (128, 118, 110)); eye = g.mat('Dull eye', (156, 126, 96)); n = 20
    P = [(-.150, -.028, .010), (-.122, .014, .010), (-.086, .030, .010), (-.052, -.002, .012), (-.018, -.032, .010), (.016, -.001, .012), (.050, .030, .010), (.084, .001, .012), (.116, -.026, .010), (.146, -.010, .008), (.168, .020, .004)]
    tap = lambda q: (.5, .92, 1.08)[round(q*n)] if q*n < 2.5 else (1.06 if round(q*n) % 2 else .97)*max(.22, 1 - max(0, (q-.6)/.4)**1.5*.8)
    Q = [along(P, k/n) for k in range(n+1)]; on = g.body([(V(p.x, p.y, p.z + .018*tap(i/n)), .0205*tap(i/n), .0195*tap(i/n)) for i, p in enumerate(Q)], lambda i, j: b[2] if j > 3 else ash if (i*7+j*3) % 17 == 0 else g.pick(b, (3, 5, 2)), 8, wob=.05, roll=.5)
    for t0, a0 in ((3, 112), (5.6, 70), (8.2, 108), (10.8, 72), (13.4, 106), (15.8, 80)):   # burst skin
        k = tap(t0/n); C = [on(t0+q, a0 + s*w, .0010) for q, w in ((0, 3), (.45, 21), (1.05, 24), (1.5, 4)) for s in (-1, 1)]; g.hull(C + [p + (on(t0+.7, a0, -.012)-on(t0+.7, a0, .001)).normalized()*.005 for p in C], lambda n_, c, i: red[0] if n_.z > .85 else red[1], flat=1)
    X = (-.215, -.205, -.10, .0, .10, .215, .240); g.tube([V(x, 0, .031) for x in X], [.0045, .0052, .0052, .0052, .0052, .0050, 0], lambda i, j: ir[(j//2) % 2], 6)
    g.hoop((-.229, 0, .031), .016, .0044, ir)
    for a in (38, 142): p, o = on(1.5, a, -.0014), on(1.5, a, .02); g.disc(aim(p, on(2, a)-on(1, a), o-p), .0044, .003, eye, 6)
    g.rest_flat(); g.save(.42, 0)


def loaf(g, S, c, cut, sides=11, end=(), slant=(0, 0), start=()):
    """Bread body: brown on top, paler at the foot."""
    return g.body(S, lambda i, j: c[0] if 2 <= j <= 3 else c[2] if j in (7, 8, 9) else c[1] if (i+j) % 3 else c[0], sides, start, end, wob=.03, shape=lambda i, a: 1 if a < 200 or a > 340 else .72, jog=.004, slant=slant)


def bread():
    """Long country loaf with three slashes, the end cut off, one slice lying in front."""
    g = Dish('T40', 'Bread', 14)
    c = g.shades('Bread crust', (150, 100, 58), (1.18, 1, .76), .95); sl = g.mat('Slash', (222, 184, 124), .95); cr = g.shades('Crumb', (232, 206, 156), (1.02, .93), .95); hole = g.mat('Crumb hole', (196, 160, 108), .95)
    face_ = [(.93, .001, cr[1]), (.5, .002, lambda j: cr[(j//3) % 2]), (.2, .002, lambda j: hole if j % 4 == 0 else cr[0])]
    S = [((-.085, .020, .036), .057, .047), ((-.050, .020, .038), .063, .052), ((.0, .022, .040), .066, .055), ((.050, .020, .038), .063, .052), ((.095, .018, .033), .050, .043), ((.125, .016, .027), .026, .026)]
    on = loaf(g, S, c, cr, 11, slant=(.10, 0), start=face_)
    for t in (.8, 1.9, 3.0):   # a slash opens in the middle
        for d, m_, o1 in ((.20, sl, .0030), (-.10, c[2], .0042)):
            w = .15 if m_ == sl else .07; g.hull([on(t + d + k*.30 + s*w*(1-abs(k)), 92 - k*34, o) for k in (-1, -.4, .4, 1) for s in (-1, 1) for o in (-.006, o1)], lambda n, c_, i: m_, flat=1)
    O = [(-.060, -.026), (-.040, -.036), (.040, -.036), (.060, -.026), (.062, .006), (.046, .036), (.016, .050), (-.018, .050), (-.046, .036), (-.062, .006)]; I = [(x*.90, y*.88) for x, y in O]
    H = [[(x+.006, y), (x, y+.004), (x-.006, y), (x, y-.004)][::-1] for x, y in ((-.022, .010), (.018, -.012), (.024, .020), (-.012, -.020))]
    g.slab(O, .019, lambda x, y, r: c[1] if r is None else hole if r < 4 else cr[0], (lambda x, y: c[0] if y > 0 else c[2], c[1]), H + [I], inset=.98, under=cr[1], M=at(-.086, -.078, .002) @ turn(6, -4, 24))
    g.save(.30, 0)


def honey_cake():
    """Square cake cut in lozenges, honey running down the sides, nuts on top, one corner gone, on a board."""
    g = Dish('T41', 'Honey cake', 15)
    t = g.board(.240, .200, .016, 0, (118, 80, 56), .14, 7); c = g.shades('Cake', (196, 138, 72), (1.08, .95, .82), .95); cr = g.mat('Cake crust', (140, 82, 42), .95); h = g.shades('Honey glaze', (166, 100, 42), (1.16, 1, .84), .75); nut = g.shades('Nut', (216, 178, 122), (1.06, .88)); H = .052
    O = [(-.084, -.066), (.022, -.070), (.026, -.010), (.084, -.008), (.086, .062), (.0, .068), (-.080, .066), (-.086, .0)]
    g.loft([[V(x*k + g.rng.uniform(-.0015, .0015), y*k + g.rng.uniform(-.0015, .0015), z) for x, y in O] for k, z in ((.97, t-.001), (1, t+.008), (1.0, t+.026), (1.0, t+.031), (.99, t+H-.006), (.97, t+H))], lambda i, j: cr if i == 0 or i == 4 else h[2] if i == 2 else c[1 + (i//3+j) % 2] if j not in (1, 2) else c[0], (cr, cr))
    I = [(x*.985, y*.985) for x, y in O]; line = [[(a*1.0, b), (a+.004, b), (a2+.004, b2), (a2, b2)] for a, b, a2, b2 in ((-.066, -.050, .012, .054), (-.026, -.056, .054, .050), (-.072, .012, -.040, .054))]
    g.slab(I, .008, lambda x, y, r: h[2] if r is not None else h[0] if (x*7 + y*5) % .5 > .22 else h[1], (h[1], h[2]), line, inner=[(-.05, .0), (.0, .02), (.05, .03), (-.03, -.03)], inset=.96, under=h[2], top=lambda x, y: .0016*math.sin(x*60+y*40), M=at(0, 0, t+H-.002))
    for x, y, l in ((-.062, -.0685, .034), (-.030, -.070, .020), (.002, -.0705, .040), (.027, -.034, .024), (.060, -.0095, .034)):   # runs of honey
        w = .0068; d = V(0, -1, 0) if y < -.05 or x > .05 else V(1, 0, 0); p = V(x, y, t+H+.002) - d*.002; g.tube([p - d*.004 + V(0, 0, .003), p + d*.0015, p + d*.002 - V(0, 0, l*.55), p + d*.0035 - V(0, 0, l*.86), p + d*.001 - V(0, 0, l)], [.005, w, w*.72, w*1.05, w*.4], lambda i, j: h[(0, 1, 2, 1, 0)[j]], 5)
    for x, y, a in ((-.046, .030, 20), (-.050, -.030, 70), (-.006, -.004, -30), (.030, .040, 10), (-.014, -.046, 120), (.062, .020, 60)): g.solid(ball(g.rng, 9, (.013, .008, .006), .08), lambda n, c_, i: nut[n.z < .5], at(x, y, t+H+.009) @ turn(z=a), .04)
    g.lump((.060, -.052, t+.004), (.010, .008, .007), c, 9, .2); g.lump((.044, -.036, t+.003), (.006, .006, .005), c, 8, .2)
    g.save(.24, 0)


def meat_pie():
    """Round raised pie: pinched rim, a slit and leaves of dough on the lid, one wedge taken so the filling shows."""
    g = Dish('T42', 'Meat pie', 16)
    c = g.shades('Pie crust', (172, 124, 76), (1.18, 1, .78), .95); rim = g.shades('Pinched rim', (164, 104, 54), (1.22, .95), .95); ins = g.mat('Crust inside', (224, 188, 128), .95); m = g.shades('Filling', (108, 58, 40), (1.32, 1, .76)); ca = g.shades('Carrot', (198, 108, 46), (1.12, 1, .82)); dk = g.mat('Slit', (76, 42, 32)); gr = g.mat('Gravy', (92, 50, 32), .8)
    n = 17; A = [-52 + 296*k/(n-1) + 0 for k in range(n)]   # open from 244 to 308 degrees, to the front
    prof = [(0, 0), (.082, 0), (.096, .040), (.108, .050), (.107, .060), (.092, .059), (.060, .070), (0, .076)]; P, F = [], []; rows = []
    for i, (r, z) in enumerate(prof):
        if r == 0: rows.append([len(P)]*n); P.append(V(0, 0, z)); continue
        q = []
        for j, a in enumerate(A): k = 1 + g.rng.uniform(-.008, .008) + (.030*(1 if j % 2 else -1) if i in (3, 4) else 0); q.append(len(P)); P.append(pol(a, r*k) + V(0, 0, z + (.004*(1 if j % 2 else -1) if i in (3, 4) else 0)))
        rows.append(q)
    for i in range(len(prof)-1):
        for j in range(n-1):
            f = []
            for v in (rows[i][j], rows[i][j+1], rows[i+1][j+1], rows[i+1][j]):
                if v not in f: f.append(v)
            F.append((f, c[2] if i == 0 else rim[j % 2] if i in (2, 3, 4) else c[(j//2+i) % 2] if i < 6 else c[(j//3) % 2]))
    cutf = lambda e: [rows[i][e] for i in range(len(prof))]
    F.append((cutf(0)[::-1], ins)); F.append((cutf(-1), ins)); g.shells.append((P, F))
    for a, s in ((-52, -1), (244, 1)):   # the cut faces: filling between the crusts
        d = pol(a); u = pol(a+90*s); q = [(.004, .012), (.078, .012), (.088, .042), (.088, .050), (.056, .058), (.004, .063)]; o = [d*r + V(0, 0, z) for r, z in q]; g.hull([p + u*k for p in o for k in (-.003, .0035)], lambda n_, c_, i: gr, flat=1)
        for r, z, w in ((.022, .034, .013), (.046, .026, .014), (.068, .034, .011), (.040, .046, .009)): g.lump(d*r + u*.003 + V(0, 0, z), (w, w*.8, w*.8), m if z != .026 else m, 10, .14, turn(z=a))
        g.carrot(d*.058 + u*.005 + V(0, 0, .044), .009, ca, 84, a+90)
    g.lump((-.004, -.050, .008), (.020, .014, .009), m, 11, .16); g.lump((.026, -.078, .006), (.011, .009, .007), m, 9, .16); g.carrot((.004, -.076, .005), .010, ca, 10, 0); g.solid(ball(g.rng, 9, (.012, .008, .005), .15), lambda *a: c[1], at(-.026, -.086, .004), .04)
    for a in (40, 96, 152): p = pol(a, .058) + V(0, 0, .0695); g.leafy(p - pol(a, .036) + V(0, 0, .006), a, -7, .052, .026, rim+[c[2]], c[2], 0, ((.3, .9), (.65, .9)), .15, .10, .005, .10)
    p = pol(196, .040) + V(0, 0, .0735); g.hull([p + pol(286, k*.017) + pol(196, s*.004*(1-abs(k))) + V(0, 0, z) for k in (-1, 0, 1) for s in (-1, 1) for z in (-.004, .0016)], lambda *a: dk, flat=1)
    g.save(.220, 0)


def milk_soup():
    """Small dipper bowl with one long grip, white soup, torn bread and berries in it, a wooden spoon."""
    g = Dish('T43', 'Milk soup', 17)
    w = [*g.shades('Birch', (182, 142, 94), (1.12, 1, .8)), g.mat('Birch inside', (146, 108, 70))]; r = .074; h = .056; f = g.bowl(r, h, w, .5, .009, 13, wob=.018); s = g.shades('Milk soup', (238, 226, 200), (1.02, .98, .92), .8); g.soup(f(.84), h*.84, s, 13, .0012)
    g.body([((.062, 0, h-.012), .020, .010), ((.092, 0, h-.004), .017, .008), ((.128, 0, h+.004), .013, .0075), ((.158, 0, h+.006), .019, .008), ((.176, 0, h+.004), .010, .006)], lambda i, j: w[(1, 0, 0, 1, 2, 2)[j]], 6, wob=.05, roll=.5)
    c = g.shades('Bread crust', (160, 102, 56), (1.15, 1, .8)); cr = g.shades('Crumb', (226, 196, 142), (1.04, .95, .86)); be = g.shades('Berry', (128, 38, 48), (1.25, 1, .76))
    for x, y, a, k in ((-.034, .020, 20, 1), (-.030, -.026, 80, .9), (.010, .040, 130, .85)): g.hull([at(x, y, h*.9) @ turn(16, -12, a) @ (V(u*.017, v*.013, z*.009)*k*g.rng.uniform(.85, 1.1)) for u in (-1, 1) for v in (-1, 1) for z in (-1, 1)], lambda n, c_, i: cr[0] if n.z > .6 else c[1] if i % 3 == 0 else cr[1])
    for x, y in ((.014, -.040), (-.004, -.046), (.006, -.028), (-.052, -.002), (.034, .026)): g.solid(ball(g.rng, 8, (.0075, .0075, .007), .04), lambda n, c_, i: be[0] if n.z > .6 else be[1], at(x, y, h*.88), .04)
    sp = g.shades('Spoon', (134, 92, 60), (1.15, 1, .82)); d = V(.40, .62, .52).normalized(); p = V(.006, .002, h*.82); g.body([(p, .009, .0045), (p+d*.030, .0055, .0045), (p+d*.085, .0050, .0042), (p+d*.120, .0075, .0048), (p+d*.132, .0050, .0036)], lambda i, j: sp[(0, 0, 1, 2, 2, 1)[j]], 6, wob=.05)
    g.save(.235, 0)


def herb_broth():
    """Tall clay beaker with an ear, clear green broth, a sprig and a stalk with small flowers standing in it."""
    g = Dish('T44', 'Herb broth', 18)
    c = g.shades('Dark clay', (112, 88, 78), (1.18, 1, .8)); gl = g.shades('Green glaze', (98, 116, 86), (1.14, .94)); inn = g.mat('Beaker inside', (74, 60, 54)); b = g.shades('Broth', (156, 142, 62), (1.16, 1, .88), .75); n = 13
    g.turned([(.040, 0), (.043, .008), (.040, .020), (.049, .058), (.052, .092), (.050, .112), (.055, .126), (.048, .126), (.043, .110), (.043, .095)], lambda i, j: inn if i > 6 else gl[0] if i == 6 else gl[(i+j) % 2] if i > 3 or (i == 3 and j % 3 == 0) else c[(j*2+i) % 3], n, .018); g.soup(.0445, .112, b, n, .001)
    P = [V(.046, 0, .104), V(.078, 0, .102), V(.086, 0, .070), V(.070, 0, .044), V(.044, 0, .040)]; g.body([(along(P, k/6), .010, .0062) for k in range(7)], lambda i, j: c[(0, 0, 1, 2, 2, 1)[j]], 6, wob=.05, up=(0, 1, 0), roll=.5)
    h = greens(g, (78, 112, 62)); st = g.mat('Herb stem', (118, 124, 70)); wh = g.shades('Flower', (222, 212, 176), (1.03, .9))
    for x, y, d, l, k in ((-.014, .010, V(-.42, .22, .9), .088, 3), (-.004, -.012, V(-.62, -.24, .62), .072, 2)):
        d = d.normalized(); p = V(x, y, .104); g.tube([p, p+d*l*.6, p+d*l], [.0030, .0026, 0], st, 3)
        for q in range(k):
            for s in (-1, 1): u = d.cross(V(0, -.6, .8)).normalized()*s; g.leaf(aim(p + d*l*(.42 + .22*q), d*.8 + u, V(0, -.6, .8)), .042*(1-.12*q), .021, (h[0], h[1]), h[0], h[2], [(.45, 1)], droop=.2, thick=.003)
    p = V(.016, .012, .104); d = V(.26, .22, .9).normalized(); g.tube([p, p+d*.082], [.0028, .0022], st, 3)
    for u, v, l in ((-.012, 0, .088), (.012, .004, .092), (0, -.012, .082), (.002, .012, .086)): e = p + d*l + V(u, v, 0); g.tube([p + d*.060, e], [.0020, .0018], st, 3); g.solid(ball(g.rng, 7, (.0080, .0080, .0055), .1), lambda n_, c_, i: wh[n_.z < .5], at(*e), .05)
    for x, y, a in ((-.022, -.020, 220), (.020, -.022, 320)): g.leafy(V(x, y, .114), a+180, 4, .024, .012, h, h[0], prof=((.5, 1),), thick=.003)
    g.save(.150, 0)


def hunters_stew():
    """Small iron camp pot on three feet with a hoop handle and a ladle; game, whole mushrooms, a rib."""
    g = Dish('T45', "Hunter's stew", 19)
    c = g.shades('Iron pot', (74, 72, 74), (1.28, 1, .76)); inn = g.mat('Pot inside', (46, 42, 42)); s = g.shades('Stew', (124, 58, 34), (1.22, 1, .86), .8); n = 12; z0 = .016
    g.turned([(.040, z0), (.066, z0+.010), (.090, z0+.036), (.092, z0+.060), (.080, z0+.082), (.080, z0+.088), (.092, z0+.094), (.092, z0+.101), (.076, z0+.101), (.071, z0+.084), (.078, z0+.066)], lambda i, j: inn if i > 7 else c[0] if i in (6, 7) else c[2] if i in (0, 5) else c[(j*2+i) % 3 if j % 2 else 1], n, .012); g.soup(.0745, z0+.088, s, n, .003)
    for a in (30, 150, 270): p = pol(a, .058); g.tube([p + V(0, 0, z0+.018), p*1.12 + V(0, 0, .010), p*1.22], [.013, .010, .009], lambda i, j: c[1 + j % 2], 4)
    for sx in (-1, 1): g.hull([V(sx*x, y, z0+z) for x, z in ((.084, .062), (.098, .070), (.101, .092), (.088, .092)) for y in (-.009, .009)], lambda n_, c_, i: c[n_.z < .3])
    H = [V(math.cos(a)*.098, .102*math.sin(a), z0+.082 + math.sin(a)*.040) for a in (math.pi*k/7 for k in range(8))]; g.tube(H, [.0046]*8, lambda i, j: c[j % 2], 4)
    zt = z0+.092; m = g.shades('Game', (98, 52, 38), (1.35, 1, .74)); ca = g.shades('Carrot', (196, 104, 44), (1.12, 1, .82)); mc = g.shades('Mushroom cap', (146, 100, 62), (1.18, 1, .8)); ms = g.mat('Mushroom stem', (220, 200, 160)); bo = g.shades('Rib', (222, 204, 168), (1.02, .86))
    for x, y, a, k in ((-.034, -.032, 20, .020), (.014, -.046, 60, .017), (.046, .010, 30, .018)): g.lump((x, y, zt), (k, k*.8, k*.7), m, 11, .14, turn(z=a))
    for x, y, a in ((-.008, -.018, 10), (.040, -.028, 140)):
        M_ = at(x, y, zt+.004) @ turn(58, 0, a); g.tube([M_ @ V(0, 0, -.014), M_ @ V(0, 0, .002)], [.0055, .0062], ms, 6); g.loft([[M_ @ (pol(60*k, q) + V(0, 0, z)) for k in range(6)] for q, z in ((.013, .0), (.0155, .003), (.009, .011))], lambda i, j: mc[2] if i == 0 else mc[1 - (j in (1, 2))], (ms, mc[0]))
    for x, y, t, a in ((.016, .018, 22, 160), (-.006, -.058, 20, 250)): g.carrot((x, y, zt+.001), .012, ca, t, a)
    g.body([((-.020, .026, zt-.006), .008, .005), ((-.046, .038, zt+.030), .008, .005), ((-.080, .046, zt+.056), .0085, .005), ((-.100, .046, zt+.064), .010, .006)], lambda i, j: bo[j in (3, 4, 5)], 6, wob=.05)
    w = g.shades('Ladle', (148, 104, 66), (1.15, .85)); d = V(.52, .34, .62).normalized(); p = V(.026, .034, zt-.006); g.tube([p, p+d*.05, p+d*.112, p+d*.132], [.0070, .0056, .0056, .0078], lambda i, j: w[j % 2], 5)
    g.save(.225, 0)


def burnt_meal():
    """A shrunken charred lump with ash on it, stuck to a scorched board."""
    g = Dish('T46', 'Burnt meal', 20)
    t = g.board(.225, .165, .016, 0, (112, 82, 60), .24, 8); k = g.shades('Char', (42, 37, 37), (1.55, 1, .7), .95); br = g.mat('Burnt brown', (84, 52, 38), .95); ash = g.shades('Ash', (132, 124, 118), (1.1, .9), .95); sc = g.mat('Scorched wood', (58, 44, 38), .95)
    O = blob(.082, .058, 13, .16, 5); g.slab(O, .0022, lambda *a: sc, (sc, sc), inset=.97, M=at(.002, -.002, t-.0004))
    for p, s, n, a in (((-.016, .006, t+.020), (.054, .038, .028), 26, 15), ((.034, -.004, t+.016), (.036, .032, .024), 20, -30), ((-.046, -.018, t+.012), (.026, .022, .017), 16, 40), ((.010, .030, t+.012), (.030, .018, .018), 14, 0)): g.solid(ball(g.rng, n, s, .24), lambda n_, c, i: br if i % 7 == 3 else k[0] if n_.z > .6 else k[2] if n_.z < 0 else g.pick(k), at(*p) @ turn(z=a), .03)
    d = V(.75, -.35, .42).normalized(); p = V(.040, -.008, t+.022); g.body([(p, .007, .007), (p+d*.030, .006, .006), (p+d*.046, .0095, .008), (p+d*.053, .007, .006)], lambda i, j: k[1] if i == 0 else br if i == 1 else k[0], 6, wob=.1)   # the end of a bone
    for x, y, s in ((-.072, .038, .010), (.070, .036, .008), (.058, -.052, .011), (-.036, -.056, .008), (-.080, -.030, .006)): g.lump((x, y, t+.003), (s, s*.8, s*.6), k, 9, .2)
    trees = [BVHTree.FromPolygons(P, [f for f, _ in F]) for P, F in g.shells]
    for x, y, r in ((-.024, .002, .018), (.030, -.010, .014), (-.060, -.022, .011), (.074, .010, .013)):   # ash on whatever lies there
        z = max(h[0].z for h in (T.ray_cast(V(x, y, 1), V(0, 0, -1)) for T in trees) if h[0]); mound(g, (x, y, z - .001), (r, r*.8, .0055), ash+[ash[1]], 11, rough=.2)
    g.save(.225, 0)
