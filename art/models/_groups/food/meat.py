"""Raw meat T10 to T17."""
from food import *


def reds(g, col=RAW, steps=(1.14, 1, .82), name='Meat'): return g.shades(name, col, steps, .85)


def face(m, fat, bone, marrow, b=.24, seams=(1, 4, 6), edge=.9):
    """Rings of a cut across a leg: fat edge, muscles with seams of fat, bone."""
    return [(edge, .001, fat), (.54, .003, lambda j: fat if j in seams else m[(j // 2) % 2]), (b*1.15, .004, lambda j: m[(j // 2 + 1) % 2]), (b, .009, bone), (b*.6, .009, bone), (b*.52, .003, marrow)]


def basics(g): return g.mat('Fat', FAT), g.mat('Bone', BONE), g.mat('Marrow', (158, 92, 74))


def tough_meat():
    """Shank: a stubby tapering cut, bone level in both ends, a sheet of sinew on top."""
    g = Food('T10', 'Tough meat', 3)
    m = reds(g, (140, 60, 52)); fat, bone, mar = basics(g); skin = g.mat('Sinew', (184, 136, 116)); far = g.mat('Sinew shade', (156, 106, 92))
    S = [((-.10, 0, .064), .066, .062), ((-.05, 0, .066), .078, .066), ((.0, .006, .058), .068, .056), ((.05, .016, .045), .047, .042), ((.09, .02, .037), .034, .032), ((.118, .018, .036), .033, .030)]
    run = (1, 1, 0, 0, 1, 2, 2, 2, 2, 1)
    def paint(i, j): return (skin if j in (2, 3) else far) if (i > 1 and j in (2, 3, 7)) or i == 4 else m[run[j]]
    g.body(S, paint, 10, face(m, fat, bone, mar, .27), [(.8, .002, far), (.6, .003, m[2]), (.52, .012, bone), (.3, .012, bone), (.27, .007, mar)], .05, lambda i, a: 1 + .1*math.cos(math.radians(3*a+25*i)), jog=.010, slant=(.45, .2))
    g.save(.23, 0)


def venison():
    """Haunch of a deer: broad flat thigh, dark and lean, shin cut short with its tendon."""
    g = Food('T11', 'Venison', 5)
    m = reds(g, (112, 42, 44), (1.2, 1, .8)); fat, bone, mar = basics(g); sil = g.mat('Silver skin', (176, 142, 142)); sil2 = g.mat('Silver skin shade', (142, 104, 106)); ten = g.mat('Tendon', (214, 190, 156))
    S = [((-.15, .03, .042), .060, .036), ((-.115, .02, .046), .092, .045), ((-.05, .0, .050), .108, .050), ((.02, -.008, .047), .092, .046), ((.075, .004, .040), .058, .038), ((.12, .03, .032), .034, .028), ((.165, .062, .026), .022, .020), ((.205, .092, .024), .020, .019)]
    run = (1, 1, 1, 0, 0, 0, 1, 2, 2, 2, 2, 2)
    def paint(i, j):
        if i > 4: return sil if j in (2, 3, 4) else sil2
        if j in (3, 4) and i in (2, 3, 4) or j == 5 and i == 1: return sil if j == 4 else sil2
        return m[run[j]]
    g.body(S, paint, 12, face(m, fat, bone, mar, .26, (2, 7)), [(.7, .004, ten), (.62, .022, bone), (.34, .022, bone), (.3, .016, mar)], .04, lambda i, a: 1 + (.07*math.cos(math.radians(4*a+30*i)) if i < 5 else 0), jog=.012, slant=(.5, .1))
    g.save(.36, 0)


def beef():
    """Rib steak as thick as a fist, on one long bent rib."""
    g = Food('T12', 'Beef', 4)
    m = reds(g, (152, 50, 46)); fat, bone, mar = basics(g); bone2 = g.mat('Bone shade', (204, 184, 148)); cap = g.shades('Fat cap', (218, 188, 150), (1.05, .93)); film = g.mat('Rib skin', (166, 92, 80))
    out = [(-.118, .012), (-.112, -.040), (-.072, -.070), (-.020, -.080), (.036, -.066), (.074, -.030), (.080, .016), (.052, .056), (.004, .080), (-.052, .080), (-.098, .056)]
    eye = [(-.050, -.012), (-.034, -.052), (.010, -.056), (.046, -.032), (.050, .006), (.018, .030), (-.028, .024)]; cover = [(-.100, .010), (-.094, -.036), (-.064, -.054), (-.066, -.006), (-.040, .038), (.012, .046), (.034, .040), (.004, .062), (-.048, .062), (-.086, .044)]
    vein = [(-.026, -.030), (.004, -.022), (.032, .000), (.026, .008), (-.002, -.010)]
    def paint(x, y, r): return fat if r == 0 else m[1] if r == 1 else m[0] if r == 2 else cap[0]
    rim = lambda x, y: g.pick(cap, (1, 1)) if x < .02 else film
    g.slab(out, .060, paint, (rim, rim), [vein, eye, cover], top=lambda x, y: .005*math.sin(x*30+y*18), inset=.94, belly=1.02, under=m[2])
    P = [(-.030, .092), (.024, .078), (.064, .040), (.108, -.008), (.156, -.050), (.208, -.080)]
    g.body([(V(x, y, z), w, h) for (x, y), z, w, h in zip(P, (.030, .032, .032, .031, .029, .028), (.012, .015, .016, .015, .0155, .019), (.022, .026, .026, .023, .022, .024))], lambda i, j: bone2 if j in (4, 5, 6) else bone, 7, end=[(.6, .002, bone), (.52, -.003, mar)], wob=.05)
    g.save(.32, 0)


def goat_meat():
    """Whole slim leg, bent at the knee, with a long bare shin bone."""
    g = Food('T13', 'Goat meat', 8)
    m = reds(g, (176, 86, 74)); fat, bone, mar = basics(g); film = g.mat('Fat film', (212, 172, 144)); film2 = g.mat('Fat film shade', (190, 138, 116))
    S = [((-.13, -.035, .040), .044, .036), ((-.10, -.030, .044), .057, .043), ((-.045, -.012, .044), .058, .043), ((.01, .018, .038), .043, .036), ((.045, .042, .034), .034, .031), ((.075, .040, .031), .031, .027), ((.105, .018, .027), .023, .021), ((.13, -.006, .023), .015, .014)]
    run = (1, 1, 0, 0, 1, 2, 2, 2, 2, 1)
    g.body(S, lambda i, j: film if j in (2, 3) and i in (0, 1, 2) or i == 6 or (j == 4 and i in (3, 4)) else film2 if j in (4, 1) and i in (1, 5) else m[run[j]], 10, face(m, fat, bone, mar, .28, (0, 5)), wob=.04, shape=lambda i, a: 1 + (.07*math.cos(math.radians(3*a+50*i)) if i < 5 else 0), jog=.008, slant=(.5, 0))
    g.body([((.12, .004, .023), .0095, .0095), ((.15, -.026, .021), .0085, .0085), ((.182, -.058, .019), .010, .010), ((.196, -.072, .020), .017, .015), ((.21, -.086, .019), .015, .014)], bone, 7, end=[(.55, .003, bone)], wob=.06)
    g.save(.34, 0)


def bear_meat():
    """Thick block from the loin: dark meat under a heavy rind of fat, a strip of black skin still on it."""
    g = Food('T14', 'Bear meat', 6)
    m = reds(g, (122, 40, 40)); f = g.shades('Fat', (222, 198, 160), (1.05, .97, .86)); skin = g.shades('Bear skin', (62, 50, 46), (1.2, .85)); under = g.mat('Meat under', (88, 32, 34))
    out = [(-.150, .005), (-.146, -.040), (-.112, -.074), (-.060, -.066), (-.010, -.050), (.045, -.062), (.098, -.084), (.140, -.058), (.150, -.010), (.128, .042), (.080, .092), (.015, .108), (-.055, .104), (-.118, .070)]
    big = [(-.118, -.010), (-.112, -.040), (-.090, -.056), (-.050, -.046), (-.030, -.012), (-.050, .024), (-.088, .024)]; small = [(-.014, -.034), (.045, -.048), (.092, -.066), (.124, -.046), (.126, -.012), (.092, .018), (.044, .030), (-.002, .022)]
    vein = [(.030, -.024), (.056, -.020), (.098, -.034), (.060, -.008)]
    rind = lambda x, y: y > .02 or abs(x) > .149
    g.slab(out, .104, lambda x, y, r: f[0] if r is None and y > .03 else f[1] if r in (None, 2) else m[0] if r == 1 and x > .05 else m[1] if r == 1 else m[(x < -.08)*1], (lambda x, y: g.pick(f[:2]) if rind(x, y) else m[1], lambda x, y: g.pick(skin) if rind(x, y) else m[2]), [big, small, vein],
           top=lambda x, y: .010*math.sin(x*16+1) - .28*max(0, y-.02) + .006*math.sin(y*40), inset=.94, belly=1.03, under=under); g.move(turn(z=180))
    g.save(.30, 0)


def crab_meat():
    """One big claw, broken off at the wrist, with the white flesh hanging out."""
    g = Food('T15', 'Crab meat', 7)
    s = g.shades('Shell', (148, 70, 50), (1.18, 1, .78)); tip = g.mat('Claw tip', (70, 46, 42)); pale = g.mat('Shell below', (200, 152, 116)); w = g.shades('Flesh', (232, 216, 196), (1.05, .96, .86)); pink = g.mat('Flesh edge', (214, 142, 112))
    S = [((-.05, 0, .034), .026, .024), ((-.036, .002, .036), .038, .030), ((.0, .006, .040), .052, .036), ((.04, .006, .038), .050, .033), ((.066, .004, .034), .038, .026)]
    g.body(S, lambda i, j: pale if j in (6, 7) else s[(0, 1, 0, 0, 1, 2, 2, 2, 2)[j]], 9, start=[(.86, -.004, pink), (.5, -.010, w[2])], end=[(.5, .003, s[2])], wob=.05, jog=.004)
    def finger(P, R, bump):
        g.body([(p, r, r*.86) for p, r in zip(P, R)], lambda i, j: tip if i >= len(P)-3 else s[(1, 0, 0, 1, 2, 2, 2)[j]], 7, wob=.05)
        for t, side in bump:
            p = along(P, t); g.tube([p, p + V(.002, side*.021*(1.15-t), 0)], [.007, .003], pale, 5)
    finger([(.045, -.022, .036), (.085, -.040, .036), (.125, -.036, .032), (.152, -.018, .028), (.168, .002, .026)], [.024, .022, .016, .010, 0], ((.38, 1), (.58, 1)))
    finger([(.050, .032, .040), (.080, .052, .044), (.118, .054, .042), (.146, .038, .036), (.160, .020, .032)], [.017, .018, .014, .009, 0], ((.42, -1), (.62, -1)))
    for p, z, r in (((-.064, .002, .032), (.026, .023, .022), 0), ((-.084, -.010, .024), (.027, .017, .018), 25), ((-.086, .014, .022), (.026, .015, .016), -20), ((-.110, .0, .016), (.018, .013, .011), 0)): g.lump(p, z, w, 12, .12, turn(z=r))
    g.save(.28, 0)


def crocodile_meat():
    """Slice through the tail: pale meat round the backbone, hide and two rows of horny scales on the edge."""
    g = Food('T16', 'Crocodile meat', 9)
    m = [g.mat('Pale meat light', (222, 164, 146)), g.mat('Pale meat', (206, 140, 124)), g.mat('Pale meat shade', (184, 116, 104))]; fat, bone, mar = basics(g); h = g.shades('Hide', (84, 92, 58), (1.2, 1, .74)); bel = g.mat('Belly hide', (190, 176, 126))
    out = [(-.066, -.098), (0, -.106), (.066, -.098), (.098, -.05), (.104, .005), (.088, .055), (.052, .094), (0, .104), (-.052, .094), (-.088, .055), (-.104, .005), (-.098, -.05)]
    k = .82; quarter = lambda sx, sy, P: [(sx*x, sy*y) for x, y in (P if sx*sy > 0 else P[::-1])]
    up = [(.010, .030), (.036, .014), (.076, .012), (.070, .044), (.040, .074), (.010, .080)]; low = [(.010, .032), (.036, .012), (.080, .010), (.076, .044), (.052, .080), (.010, .086)]
    spine = [(math.cos(a)*r, math.sin(a)*r) for i in range(8) for a, r in [(math.tau*i/8+.39, .024 if i % 2 else .019)]]
    reg = [quarter(1, 1, up), quarter(-1, 1, up), quarter(1, -1, low), quarter(-1, -1, low), spine]
    def paint(x, y, r): return fat if r is None else bone if r == 4 else m[0] if r == 0 else m[1] if r in (1, 2) else m[2]
    side = lambda x, y: g.pick(h)
    g.slab(out, .062, paint, (side, side), reg, top=lambda x, y: .006*(1 - (x*x+y*y)/.011), inset=.93, under=m[2])
    g.tube([V(0, 0, .058), V(0, 0, .076)], [.018, .015], bone, 7, (bone, mar), wob=.06)
    for x, y, a, s in ((0, .104, 90, 1.15), (.044, .096, 72, 1.05), (-.044, .096, 108, 1.05), (.080, .064, 48, .8), (-.080, .064, 132, .8)):   # scales
        d = pol(a); t = V(-d.y, d.x, 0); p = V(x, y, .033) - d*.012
        g.hull([p + t*u*s + V(0, 0, z*s) for u in (-.020, .020) for z in (-.026, .026)] + [p + d*.040*s + t*u*s + V(0, 0, z*s) for u, z in ((-.010, -.017), (-.010, .017), (.006, -.014), (.006, .014))], lambda n, c, i: h[0] if n.z > .4 else h[2] if n.z < -.2 else h[1])
    g.save(.24, 0)


def dragon_meat():
    """Huge cut from the thigh: meat nearly black, a bone as thick as an arm, black scales on the back."""
    g = Food('T17', 'Dragon meat', 11)
    m = reds(g, (98, 28, 34), (1.3, 1, .74)); fat = g.mat('Dark fat', (176, 130, 92)); bone = g.mat('Bone', (206, 186, 150)); mar = g.mat('Marrow', (120, 44, 34)); h = g.shades('Black scale', (50, 48, 54), (1.36, 1, .74)); hide = g.mat('Hide edge', (84, 72, 70))
    S = [((-.17, 0, .092), .112, .088), ((-.10, .0, .098), .128, .096), ((-.01, .006, .092), .122, .090), ((.08, .016, .076), .092, .074), ((.15, .022, .062), .062, .056), ((.19, .022, .058), .048, .046)]
    shape = lambda i, a: 1 + .06*math.cos(math.radians(3*a+20*i)); back = range(3, 8)
    end = [(.93, .002, lambda j: hide if j in back else fat), (.86, .003, lambda j: fat), (.55, .006, lambda j: fat if j in (2, 8) else m[(j//2) % 2]), (.28, .008, lambda j: m[(j//3+1) % 2]), (.24, .026, bone), (.14, .026, bone), (.12, .014, mar)]
    on = g.body(S, lambda i, j: h[2] if j in back else m[(1, 0, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 1)[j]], 13, end, [(.84, .002, hide), (.6, .004, m[1]), (.5, .03, bone), (.3, .03, bone), (.26, .02, mar)], .03, shape, jog=.012, slant=(.4, .1))
    for r, t in enumerate((4.45, 3.7, 2.95, 2.2, 1.45, .7)):   # rows overlap toward the wide end
        for a in ((92, 128, 164, 200) if r % 2 else (110, 146, 182)):
            p = on(t, a, -.004); f = (on(t-.4, a) - on(t+.4, a)).normalized(); u = (on(t, a, .05) - on(t, a)).normalized(); k = (.62, .8, .95, 1.05, 1.05, 1)[r]; M_ = aim(p, f, u); c = h[(r*2 + a//36) % 3 if r % 2 else (r + a//36) % 2]; e = h[0]
            g.add([(-.034*k, -.030*k, 0), (.034*k, -.030*k, 0), (.032*k, .020*k, .006), (0, .050*k, .010), (-.032*k, .020*k, .006), (0, -.028*k, .012), (0, .018*k, .022)],
                  [((0, 4, 3, 2, 1), h[2]), ((0, 1, 5), h[2]), ((1, 2, 6, 5), c), ((0, 5, 6, 4), h[1] if c != h[1] else h[2]), ((2, 3, 6), e), ((3, 4, 6), h[1])], M_)
    g.save(.44, 0)
