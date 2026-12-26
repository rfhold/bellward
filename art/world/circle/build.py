"""Teleport circle: seven hewn rune stones round a floor of broken flags, a flat round stone in the middle.
The game cuts the sigil of the place into every face named `Rune ...`, so one model serves every circle.
The floor lies in a bed of earth that the game digs 3 cm deep, so its upper faces are level with the turf."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *
t = Thing('circle', {'Stone': (117, 111, 104), 'Stone light': (141, 134, 124), 'Stone dark': (89, 85, 83), 'Rune inner': (124, 118, 110), 'Rune outer': (110, 105, 100), 'Rune floor': (121, 115, 107),
                     'Flag': (107, 101, 95), 'Flag light': (123, 116, 107), 'Flag dark': (90, 85, 82), 'Flag side': (76, 72, 70), 'Moss': (86, 101, 60), 'Moss light': (105, 119, 71), 'Moss dark': (64, 78, 51)})
spin = lambda a, axis='Z': Matrix.Rotation(rad(a), 4, axis)
stone = lambda s, n: s.painted(shade(random.Random(n), ('Stone dark', 'Stone', 'Stone light'), .55))
green = lambda s, n: s.painted(shade(random.Random(n), ('Moss dark', 'Moss', 'Moss light'), .5))
RING, COUNT = 3.2, 7


def chip(s, n, cut, m='rock'):
    """Knock off the corner that looks toward n."""
    n = vec(*n).normalized(); return s.clip(n, s.reach(n) - cut, m)


def menhir(seed, size, inner, outer, sides, crown, chips=()):
    """Its inner face looks along -Y and leans back, so that it is seen from above. The two rune faces stay whole."""
    rnd = random.Random(seed); w, d, h = size; s = Solid.box((w + .3, d + .2, h + .6), 'rock', (0, 0, -.14)); j = lambda a: rnd.uniform(-a, a)
    s = s.clip((inner[0], -1, inner[1]), d / 2, 'Rune inner').clip((outer[0], 1, outer[1]), d / 2, 'Rune outer')
    for side, (lean, turn) in zip((-1, 1), sides):
        # Split along two planes, so that no plain sheet is left.
        s = s.clip((side, turn, lean), w / 2, 'rock').clip((side, turn + (.8 if turn < 0 else -.8), lean * .3), w / 2 + .05, 'rock')
    for n, high in crown: s = s.clip((*n, 1), high, 'rock')
    for side in (-1, 1):
        for front, slopes in ((-1, (.34, -.26, .05)), (1, (.40, -.20, .02))):
            for slope in slopes: s = chip(s, (side, front * .9 + j(.25), slope + j(.09)), rnd.uniform(.026, .052))
    for n, cut in ((-.25, -1, 1.1), .035), ((.45, -1, .9), .03), ((.2, 1, 1), .05), ((-.5, 1, .8), .04): s = chip(s, (n[0] + j(.2), n[1], n[2]), cut)
    for n, cut in chips: s = chip(s, n, cut)
    return s


# size, inner and outer face (turn, lean), left and right side (lean, turn), planes of the crown, chips
STONES = [
    ((1.02, .60, 1.12), (.03, .17), (-.05, .20), ((.10, .16), (.07, -.10)), (((.34, .10), 1.06), ((-.75, -.1), 1.27), ((.1, .9), 1.32)), (((1, -.3, 1.1), .07),)),
    ((.90, .56, 1.04), (-.04, .20), (.04, .15), ((.05, -.12), (.13, .14)), (((-.24, .14), 1.00), ((1.3, .1), 1.44), ((-.9, -.3), 1.31)), (((-1, .5, 1), .07),)),
    ((1.10, .62, 1.00), (.05, .19), (.03, .22), ((.12, .10), (.10, .12)), (((.12, -.10), .97), ((-.8, .2), 1.21), ((1.2, .3), 1.44), ((0, 1.1), 1.31)), (((-1, -.6, 1.4), .05),)),
    ((.92, .60, 1.16), (-.02, .16), (-.04, .18), ((.08, -.10), (.09, -.14)), (((.62, .10), 1.16), ((-.50, .15), 1.14), ((-1.7, 0), 1.62)), (((1, .7, .7), .07),)),
    ((1.00, .58, 1.08), (.04, .18), (.06, .17), ((.13, .12), (.05, .10)), (((-.46, .08), 1.07), ((.9, .2), 1.32), ((.1, -.8), 1.21)), (((1, -.7, 1), .06), ((-1, .3, 1.2), .05))),
    ((.94, .60, 1.02), (-.05, .21), (.02, .19), ((.06, .14), (.12, -.12)), (((.18, .12), .98), ((-1.5, .1), 1.52), ((.95, -.1), 1.33)), (((-1, .2, 1), .11),)),
    ((.96, .62, 1.10), (.02, .17), (-.03, .21), ((.11, -.14), (.06, .12)), (((.28, -.14), 1.05), ((-1.0, .2), 1.36), ((.1, 1), 1.38)), (((1, .3, .9), .09),)),
]
TURN = [2, -3, 4, -2, 3, -4, 1]      # none stands quite straight
LEAN = [(-2, 1), (3, -2), (-1, 3), (2, 2), (-3, -1), (1, -3), (-2, 2)]
AWAY = [.02, -.05, .06, -.02, .04, -.04, .03]
# Moss over a plane of the crown: which stone and plane, how far it hangs down, and the side it leaves bare
COATS = {0: (0, .10, (-.9, -.5), .22), 2: (0, .13, (-1, .3), .30), 3: (1, .09, (1, .2), .10), 5: (0, .12, (.9, -.6), .24), 6: (0, .08, (-.7, -.9), .16)}
packing, moss = [], []
for i, shape in enumerate(STONES):
    rnd = random.Random(300 + i); w, d = shape[0][0] / 2, shape[0][1] / 2
    a = -90 + (i + .5) * 360 / COUNT + TURN[i] * .8; at = ring(rad(a), RING + AWAY[i])
    foot = Matrix.Translation(at) @ spin(a - 90 + TURN[i]); m = foot @ spin(LEAN[i][0], 'X') @ spin(LEAN[i][1], 'Y')
    body = menhir(40 + i, *shape); t.add(f'full/stone {i + 1}', [stone(body, i).turned(m)])
    if i in COATS:
        plane, deep, bare, k = COATS[i]; n, high = shape[4][plane]; c = vec(0, 0, high - .3)
        coat = body.turned(Matrix.Translation(c) @ Matrix.Scale(1.11, 4) @ Matrix.Translation(-c)).painted(lambda P, m: 'rock')
        coat = coat.clip((-n[0], -n[1], -1), deep - high, 'rock').clip((*bare, .3), k + .3 * high, 'rock')
        for n in (bare[1], -bare[0], .9), (-bare[1], bare[0], .7), (-bare[0], -bare[1], 1.2): coat = chip(coat, n, .018)
        moss.append(green(coat, 60 + i).turned(m))
    # Smaller stones hold it upright, and moss has grown over some of them.
    for k, (x, y) in enumerate(((-w, -d * .8), (w * .8, d * 1.05), (w * 1.05, -d * .35), (-w * .5, d * 1.2))[:rnd.choice((3, 3, 4))]):
        s = rnd.uniform(.17, .27); p = vec(x + rnd.uniform(-.05, .05), y + rnd.uniform(-.04, .04), .02)
        body = lump(rnd, (s * 1.25, s, s * .72), 9).turned(spin(rnd.uniform(0, 180))).moved(p)
        (packing if k % 4 != i % 4 else moss).append((stone if k % 4 != i % 4 else green)(body, 80 + 9 * i + k).turned(foot))
t.add('full/packing', packing)


def slab(P, top, seed, cap, rim=.024, tilt=.010):
    """A flag with a worn rim. P: its outline, counterclockwise."""
    rnd = random.Random(seed); mid = sum(P, Vector()) / len(P); lean = ring(rnd.uniform(0, math.tau), rnd.uniform(0, tilt))
    up = lambda p, z: vec(p.x, p.y, z + (p - mid).dot(lean))
    inner = [p + (mid - p).normalized() * rim * rnd.uniform(.7, 1.7) for p in P]
    return Solid.loft([[vec(p.x, p.y, -.10) for p in P], [up(p, top - rim * .75) for p in P], [up(p, top) for p in inner]], 'Flag side', 'Flag side', cap)


def trim(P, n, d):
    """The part of an outline with n.p <= d."""
    out = []
    for a, b in zip(P, P[1:] + P[:1]):
        s, u = a.dot(n) - d, b.dot(n) - d
        if s <= 0: out.append(a)
        if s * u < 0: out.append(a.lerp(b, s / (s - u)))
    return [p for k, p in enumerate(out) if (p - out[k - 1]).length > .03]


def cracked(P, a, off, gap):
    """Both halves of an outline that has split."""
    n = ring(rad(a)); d = n.dot(sum(P, Vector()) / len(P)) + off
    return [trim(P, n, d - gap / 2), trim(P, -n, -d - gap / 2)]


def wedge(a0, a1, r0, r1, rnd):
    """Outline between two angles and two radii, as broken by hand."""
    j = lambda v, k=.03: v + rnd.uniform(-k, k); n = 3 if (a1 - a0) * r1 > .95 else 2
    out = [ring(j(a0 + (a1 - a0) * k / n, .010), j(r1, .055)) for k in range(n + 1)]
    return out + [ring(j(a1, .010), j(r0, .02)), ring((a0 + a1) / 2, r0 + .012), ring(j(a0, .010), j(r0, .02))]


rnd = random.Random(12); n = 16; worn = {3: -.10, 4: -.05, 10: -.075, 13: -.05}
t.add('full/middle', [slab([ring(k * math.tau / n + rnd.uniform(-.05, .05), 1.185 + rnd.uniform(-.03, .03) + worn.get(k, 0)) for k in range(n)], .003, 3, 'Rune floor', .032, 0)])
tone = lambda k: ('Flag', 'Flag light', 'Flag dark', 'Flag')[k % 4]
floor = []
# A row fitted to the middle stone, then flags as they were found, fewer and fewer.
rnd = random.Random(74); n = 9; cuts = [(k + rnd.uniform(-.2, .2)) * math.tau / n for k in range(n)]
for k in range(n):
    a0, a1 = cuts[k], cuts[(k + 1) % n] + (math.tau if k == n - 1 else 0); P = wedge(a0 + .014, a1 - .014, 1.255, 1.93 + rnd.uniform(-.07, .09), rnd); high, m = rnd.uniform(-.018, -.002), tone(rnd.randrange(4))
    for q, part in enumerate(cracked(P, math.degrees((a0 + a1) / 2) + (62, 98)[k % 2], .05, .020) if k in (2, 6) else [P]): floor.append(slab(part, high - q * .007, 90 + 9 * k + q, m, tilt=.009))
rnd = random.Random(31); seeds = []
while len(seeds) < 34:
    p = ring(rnd.uniform(0, math.tau), rnd.uniform(1.95, 3.25))
    if all((p - q).length > .50 for q in seeds): seeds.append(p)
for k, p in enumerate(seeds):
    r = p.length; way = p / r; P = [p + ring(rad(45 + 90 * c), .62) for c in range(4)]
    for q in seeds:
        if q is not p: P = trim(P, (q - p).normalized(), (q - p).normalized().dot((p + q) / 2) - .020)
    for side in (-14, 0, 14): P = trim(P, -(spin(side) @ way), -2.045)
    for side in (-16, 0, 16): P = trim(P, spin(side) @ way, 2.80)
    area = sum(a.x * b.y - a.y * b.x for a, b in zip(P, P[1:] + P[:1])) / 2 if len(P) > 2 else 0
    if area < .075 or rnd.random() < (r - 2.15) * .75: continue
    high = rnd.uniform(-.020, -.004); m = tone(rnd.randrange(4))
    for q, part in enumerate(cracked(P, rnd.uniform(0, 180), 0, .018) if area > .27 and k % 3 == 0 else [P]): floor.append(slab(part, high - q * .006, 400 + 5 * k + q, m, tilt=.012))
t.add('full/floor', floor, .001)

# Moss fills joints and the places of lost flags. Pieces of stone lie about.
for i, (a, r, x, y) in enumerate(((22, 1.98, .34, .16), (96, 1.99, .42, .15), (171, 2.02, .30, .18), (246, 1.97, .38, .15), (318, 2.01, .36, .17), (57, 2.52, .40, .27), (140, 2.58, .36, .30), (208, 2.50, .44, .26), (287, 2.55, .34, .24), (350, 2.60, .38, .28), (118, 1.24, .24, .09), (262, 1.23, .22, .08))):
    r_ = random.Random(500 + i); moss.append(green(lump(r_, (x, y, .10), 9), 520 + i).turned(spin(a + 90 + r_.uniform(-14, 14))).moved(ring(rad(a), r, -.030)))
t.add('full/moss', moss)
bits = []
for i, (a, r, size) in enumerate(((78, 2.74, .24), (84, 2.52, .13), (232, 2.76, .20), (226, 2.60, .12), (8, 3.72, .19), (163, 3.78, .16), (268, 3.74, .21), (308, 2.76, .15))):
    r_ = random.Random(200 + i); bits.append(stone(lump(r_, (size, size * r_.uniform(.6, .9), size * .5), 9), 220 + i).turned(spin(r_.uniform(0, 360))).moved(ring(rad(a), r, .02 if r > 2.8 else -.015)))
t.add('full/rubble', bits)
t.save()
