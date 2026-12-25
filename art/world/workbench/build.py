"""Workbench: heavy timber table, wooden vise at the left end, tool rack along the back."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *
R = random.Random(41)
t = Thing('workbench', {
    'Bench wood': (134, 90, 60), 'Bench wood light': (160, 112, 76), 'Bench wood dark': (92, 60, 43), 'Bench wood end': (182, 134, 92),
    'Vise wood': (116, 72, 48), 'Vise screw': (170, 122, 82), 'Steel': (150, 148, 152), 'Steel light': (196, 193, 196), 'Tool grip': (120, 58, 48),
    'Linen': (206, 192, 164), 'Linen shade': (172, 156, 128), 'Leather': (146, 84, 56), 'Leather edge': (108, 58, 42), 'Arrow shaft': (200, 158, 108), 'Shaving': (222, 184, 132)})
TOP = .90
W, L, D, E = 'Bench wood', 'Bench wood light', 'Bench wood dark', 'Bench wood end'

# Three planks of unequal width, length and height.
planks = []
for y, w, a, b, z, m in ((-.275, .245, -.91, .88, 0, L), (-.005, .285, -.88, .92, -.004, W), (.275, .255, -.92, .89, .003, L)):
    s = beam((a, y, TOP - .05 + z), (b, y, TOP - .05 + z), w, .10, m, cut=.12, end=E)
    n = vec(R.choice((-1, 1)), -1, .3 * R.random()).normalized(); s = s.clip(n, s.reach(n) - .035, E)
    planks.append(s.painted(lambda P, k, m=m: k if k == E else m if all(p.z > TOP - .03 + z for p in P) else D if sum(p.z for p in P) / len(P) < TOP - .08 else W))
t.add('full/top', planks)
legs = [beam((sx * .74, sy * .30, -.10), (sx * .68, sy * .25, TOP - .09), .13, .12, W, (0, 1, 0), rnd=R, end=D) for sx in (-1, 1) for sy in (-1, 1)]
legs += [beam((sx * .69, -.36, TOP - .16), (sx * .69, .36, TOP - .16), .10, .12, D, rnd=R, end=E) for sx in (-1, 1)]
legs += [beam((sx * .725, -.35, .24), (sx * .725, .35, .24), .08, .10, D, rnd=R, end=E) for sx in (-1, 1)]
legs += [beam((-.90, .02, .245), (.90, -.01, .25), .11, .085, W, rnd=R, end=E), beam((-.60, .27, TOP - .17), (.60, .27, TOP - .17), .06, .12, D, rnd=R)]
for sx in (-1, 1): legs.append(beam((sx * .835, .0, .16), (sx * .83, .005, .35), .035, .05, L, (0, 1, 0), end=E))   # wedges
t.add('full/frame', legs)

# Vise on the left end: fixed cheek, moving jaw, two guides, screw with a bar.
vise = [beam((-.955, -.33, TOP - .115), (-.955, .10, TOP - .115), .07, .25, 'Vise wood', cut=.2, end=D),
        beam((-1.085, -.35, TOP - .105), (-1.085, .12, TOP - .105), .085, .28, 'Vise wood', cut=.3, rnd=R, end=D)]
t.add('full/vise', vise)
screw = tube([(-.80, -.115, TOP - .13), (-1.14, -.115, TOP - .13)], [.032, .032], 'Vise screw', 8)
head = tube([(-1.13, -.115, TOP - .13), (-1.145, -.115, TOP - .13), (-1.20, -.115, TOP - .13), (-1.215, -.115, TOP - .13)], [.045, .058, .058, .045], 'Vise wood', 8)
bar = tube([(-1.172, -.265, TOP - .225), (-1.172, .035, TOP - .035)], [.014, .014], 'Vise screw', 6)
knobs = [tube([(-1.172, y - k, z - k * .63), (-1.172, y + k, z + k * .63)], [.022, .022], D, 6) for y, z, k in ((-.265, TOP - .225, .013), (.035, TOP - .035, .013))]
guides = [beam((-.85, y, TOP - .17), (-1.16, y, TOP - .17), .03, .04, L) for y in (-.28, .05)]
t.add('full/vise screw', [screw, head, bar, *knobs, *guides])

# Rack: two posts, a slotted board, tools hanging handle up.
post = [beam((x, .375, TOP - .16), (x + d, .385, TOP + h + .08), .055, .05, D, (0, 1, 0), rnd=R, end=E) for x, d, h in ((-.62, .006, .37), (.30, -.008, .34))]
board = [beam((-.68, .35, TOP + .33), (.36, .355, TOP + .32), .095, .035, W, rnd=R, end=E), beam((-.655, .392, TOP + .17), (.335, .392, TOP + .165), .025, .11, L, rnd=R, end=E)]
t.add('full/rack', post + board)


def flat(x, y, rows, m, depth, edge=None):
    """Blade seen from the front: rows of (z, left, right), wedge section toward the left."""
    return Solid.loft([[vec(x + a, y, z), vec(x + (a + b) / 2, y - depth, z), vec(x + b, y - depth, z), vec(x + b, y + depth, z), vec(x + (a + b) / 2, y + depth, z)] for z, a, b in rows], lambda i, k: (edge or m) if k in (0, 4) else m)


def grip(x, y, z0, z1, r, m, n=6): return tube([(x, y, z0), (x, y, z0 + .015), (x, y, (z0 + z1) / 2), (x, y, z1 - .02), (x, y, z1)], [r * .7, r, r * .82, r * 1.08, r * .7], m, n)


y = .312; z = TOP + .33
tools = [flat(-.44, y, [(z - .29, .016, .026), (z - .23, -.022, .028), (z - .08, -.034, .028), (z - .015, -.030, .028)], 'Steel light', .007), grip(-.44, y, z - .018, z + .15, .030, 'Tool grip'),
         flat(-.18, y, [(z - .28, -.036, .036), (z - .21, -.034, .034), (z - .16, -.016, .016), (z - .01, -.016, .016)], 'Steel light', .010), grip(-.18, y, z - .015, z + .17, .034, 'Vise screw'),
         tube([(.08, y, z - .26), (.08, y, z - .04), (.08, y, z + .035)], [.0, .013, .015], 'Steel light', 5)]
eye = [vec(.08 + math.cos(a) * r, 0, z + .065 + math.sin(a) * r * 1.6) for r in (.026, .011) for a in [k * math.tau / 6 + .5 for k in range(6)]]
F = []
for k in range(6):
    j = (k + 1) % 6
    F += [(k, j, 6 + j, 6 + k), (12 + j, 12 + k, 18 + k, 18 + j), (j, k, 12 + k, 12 + j), (6 + k, 6 + j, 18 + j, 18 + k)]
tools.append(Solid.mesh([p + vec(0, y + s * .005, 0) for s in (-1, 1) for p in eye], F, 'Steel light'))
t.add('full/tools', tools, .002)
loops = [beam((x - .035, .292, z - .0), (x + .035, .292, z - .0), .018, .03, 'Leather edge') for x in (-.44, -.18, .08)]
t.add('full/tool loops', loops, .002)

# Linen roll with its loose end, leather scrap, shaft in work, shavings.
def curl(a, b, r, turns, thick, m, side, n=9):
    """Strip rolled up along the axis a-b."""
    a, b = Vector(a), Vector(b); d = (b - a).normalized(); u = UP.cross(d).normalized(); P = []
    for sign in (1, -1):
        row = []
        for k in range(n + 1):
            q = k / n * turns * math.tau; rr = r * (1 - .55 * k / n) + sign * thick / 2; row.append((u * math.cos(q) + UP * math.sin(q)) * rr)
        P += row if sign == 1 else row[::-1]
    return Solid.loft([[a + p for p in P], [b + p for p in P]], m, side)


roll = Solid.loft([[p + vec(0, math.cos(k * math.tau / 10) * r, math.sin(k * math.tau / 10) * r) for k in range(10)] for p, r in ((vec(.42, .16, TOP + .078), .062), (vec(.435, .16, TOP + .078), .076), (vec(.60, .165, TOP + .079), .080), (vec(.78, .16, TOP + .078), .077), (vec(.79, .16, TOP + .078), .060))], lambda i, k: 'Linen' if k not in (2, 6) else 'Linen shade', 'Linen shade')
core = tube([(.405, .16, TOP + .078), (.805, .16, TOP + .078)], [.022, .022], 'Linen', 6)
sheet = Solid.loft([[vec(.44, y, z), vec(.775, y + .01, z), vec(.775, y + .01, z + .009), vec(.44, y, z + .009)] for y, z in ((.15, TOP - .001), (.06, TOP - .001), (.0, TOP + .001), (-.045, TOP - .001))], 'Linen')
t.add('full/linen', [roll, core, sheet], .003)
O = [(-.01, .0), (.08, .015), (.17, .005), (.25, -.03), (.27, .02), (.255, .09), (.285, .16), (.20, .165), (.10, .15), (.01, .18), (-.03, .14), (-.005, .07)]
hide = [vec(.54, -.30, TOP - .001) + Matrix.Rotation(rad(12), 3, 'Z') @ vec(x, y, 0) for x, y in O]
n = len(O); V = hide + [p + UP * R.uniform(.009, .022) for p in hide] + [sum(hide, Vector()) / n + UP * .012]
F = [(tuple(reversed(range(n))), 'Leather edge')] + [((k, (k + 1) % n, n + (k + 1) % n, n + k), 'Leather edge') for k in range(n)] + [((n + k, n + (k + 1) % n, 2 * n), 'Leather') for k in range(n)]
t.add('full/leather', [Solid.mesh(V, F)], .002)
t.add('full/shaft', [tube([(-.52, .10, TOP + .012), (.24, .19, TOP + .013)], [.0105, .0095], 'Arrow shaft', 6), beam((-.36, .11, TOP + .008), (-.30, .16, TOP + .008), .035, .018, D)], .002)
shave = [curl((x, y, TOP + r * .9), (x + math.cos(a) * w, y + math.sin(a) * w, TOP + r * .9), r, .92, .004, 'Shaving', 'Shaving', 7) for x, y, a, w, r in ((-.66, -.18, .4, .05, .020), (-.70, .06, 2.0, .045, .017), (-.50, -.02, -.6, .055, .019), (-.60, .18, 1.0, .04, .016))]
shave += [curl((x, y, r * .8), (x + math.cos(a) * w, y + math.sin(a) * w, r * .8), r, .92, .005, 'Shaving', 'Shaving', 6) for x, y, a, w, r in ((-.98, -.44, .8, .06, .024), (-.80, -.50, 2.2, .05, .02), (-1.08, -.20, 0, .06, .022))]
t.add('full/shavings', shave, .001)
t.empty('Work', (0, -.20, TOP)); t.empty('Stand', (0, -.78, 0))
t.save()
