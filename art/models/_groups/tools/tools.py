"""Tools and loose arrowheads in five metals. Axe and pickaxe use concept pixels, the rest millimetres."""
import pathlib, runpy, sys, types
MODELS = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(MODELS / '_groups/staves'))
from family import *
from mathutils.bvhtree import BVHTree

# base, light, dark and deep shade: the bars V04 to V08, for adamant the blade of A05
METALS = {
    'Bronze': ((192, 147, 106), (222, 182, 138), (153, 108, 72), (110, 76, 50)),
    'Iron': ((123, 116, 119), (150, 143, 146), (86, 82, 82), (60, 57, 58)),
    'Steel': ((192, 189, 193), (222, 219, 223), (158, 152, 153), (112, 108, 110)),
    'Mithril': ((169, 182, 156), (208, 220, 193), (127, 139, 110), (92, 102, 78)),
    'Adamant': ((138, 103, 160), (191, 166, 198), (104, 79, 111), (62, 47, 69)),
}
for _m, _c in METALS.items():
    PALETTE.update({_m + n: (c, r) for n, c, r in zip(('', ' light', ' dark', ' deep'), _c, (.6, .55, .7, .75))})
PALETTE.update({'Thread': ((172, 52, 46), .9), 'Thread shade': ((132, 38, 38), .9)})


def tones(metal):
    return metal, metal + ' light', metal + ' dark', metal + ' deep'


def trim(metal):
    """Fittings of the haft: brass on the bronze tools, else the metal of the head."""
    if metal == 'Bronze': return 'Brass', 'Brass groove', 'Brass light', 'Pale wood'
    return metal, metal + ' dark', metal + ' light', 'Pale wood'


def axe(tag, metal):
    it = Item(tag, 1112.5, 880, SHEET)
    B, BG, BL, W = trim(metal)
    nick = [0, 2.2, -.4, 1.6, 0, 1.8, 0, 1.2]
    rows = [(604.5, 11.5, W), (607.5, 16, W), (614, 20.4, W, 19.6, nick), (640, 20.8, W), (666, 19, BG), (667, 19.6, BL), (669.5, 22, B), (681.5, 22, BG), (684, 19.6, BG), (686.2, 19.6, BL), (688.5, 21.6, B), (699.5, 21.6, B), (703, 18, BG)]
    rows += wrap(703.4, 1042, 17.6, [729, 763, 800, 834, 866, 898, 931, 963, 1006], seed=5)
    rows += [(1042.4, 19, BL), (1044.5, 21.6, B), (1053.5, 21.6, BG), (1056, 19.8, BG), (1058, 19.8, BL), (1060, 22.2, B), (1068, 22.2, B), (1071, 19.4, BG), (1071.4, 18.8, W), (1078, 18.4, W), (1083, 15.5, W), (1086.7, 10.5, W)]
    it.lathe('haft', rows, cap=W)
    S, SL, SD, SP = tones(metal)
    it.prism('eye', 1112.6, [(629, 23.5, 21.5), (635.5, 26.6, 24.6), (660, 26, 24.4), (668, 22.4, 21)], 8, [S, SD, SP], S, SP)
    for y in (-24.5, 24.5): it.rivet('rivet front' if y < 0 else 'rivet back', 1107.5, 646, y, 5, 3, [S, SL])

    top = [(1093, 634), (1075, 633), (1058, 629.8), (1041, 624), (1024.5, 616)]
    bot = [(1093, 666.5), (1075, 670.5), (1060, 677.5), (1046, 690), (1035.5, 708)]
    arc = [(1024.5, 616), (1018.3, 629), (1015, 644), (1014.4, 660), (1017.5, 676), (1024.5, 692), (1035.5, 708)]
    edge = [(1007.3, 596), (995.5, 613), (988.5, 631), (986.2, 651), (988.5, 673), (996.5, 695), (1010, 715), (1028.6, 732.5)]
    thick = [10.5, 9.6, 8.8, 8, 7.4]
    n, V, F, st = len(arc), [], [], []
    lip = 3.4
    for i in range(5):
        t, b = top[i], bot[i]; L = math.dist(t, b); half = []
        for k in range(n):
            u = k / (n - 1); u = lip / L + u * (1 - 2 * lip / L)
            lin = (t[0] + (b[0] - t[0]) * u, t[1] + (b[1] - t[1]) * u)
            s0 = min(int(u * (n - 1)), n - 2); f = u * (n - 1) - s0
            cur = tuple(p + (q - p) * f for p, q in zip(arc[s0], arc[s0 + 1])); w = (i / 4) ** 1.6
            base = (cur[0] + (t[0] + (b[0] - t[0]) * u - (arc[0][0] + (arc[-1][0] - arc[0][0]) * u)), lin[1]) if i < 4 else cur
            half.append((lin[0] + (base[0] - lin[0]) * w, lin[1] + (base[1] - lin[1]) * w))
        th, c = thick[i], thick[i] * .5
        ring = [(t[0], -c, t[1])] + [(x, -th, z) for x, z in half] + [(b[0], -c, b[1]), (b[0], c, b[1])] + [(x, th, z) for x, z in reversed(half)] + [(t[0], c, t[1])]
        st.append([len(V) + j for j in range(len(ring))]); V += ring
    m = 2 * n + 4
    for a, c in zip(st, st[1:]):
        for j in range(m):
            q = (j + 1) % m
            mat = S if j in (0, m - 2) else SL if j == m - 1 else SP if j in (n, n + 1, n + 2) else SD
            F.append(((a[j], a[q], c[q], c[j]), mat))
    F.append((tuple(st[0]), SP))
    # bit: honed bevel from the cheek arc to a thin edge
    def resample(P, k):
        L = [0]
        for p, q in zip(P, P[1:]): L.append(L[-1] + math.dist(p, q))
        out = []
        for i in range(k):
            t = L[-1] * i / (k - 1); j = min(next((x for x in range(len(L) - 1) if L[x + 1] >= t - 1e-9), len(P) - 2), len(P) - 2)
            u = (t - L[j]) / (L[j + 1] - L[j]); out.append(tuple(p + (q - p) * u for p, q in zip(P[j], P[j + 1])))
        return out
    k = n + 2; E = resample(edge, k); last = st[-1]
    front = last[:k]; back = [last[m - 1 - j] for j in range(k)]
    def row(depth, inset):
        r = []
        for j in range(k):
            p = V[front[j]]; d = math.dist((p[0], p[2]), E[j]); u = 1 - min(inset / d, .3)
            r.append((p[0] + (E[j][0] - p[0]) * u, depth * (.55 if j in (0, k - 1) else 1), p[2] + (E[j][1] - p[2]) * u))
        return r
    hf = len(V); V += [(x, -y, z) for x, y, z in row(1.7, 3.6)]
    hb = len(V); V += row(1.7, 3.6)
    ed = len(V); V += [(x, 0, z) for x, z in E]
    for j in range(k - 1):
        F += [((front[j], front[j + 1], hf + j + 1, hf + j), S), ((back[j], back[j + 1], hb + j + 1, hb + j), S),
              ((hf + j, hf + j + 1, ed + j + 1, ed + j), SL), ((hb + j, hb + j + 1, ed + j + 1, ed + j), SL)]
    for j, mm in ((0, SL), (k - 1, SP)):
        F += [((front[j], back[j], hb + j, hf + j), mm), ((hf + j, hb + j, ed + j), mm)]
    it.part('bit', V, F)
    it.save()


def pickaxe(tag, metal):
    it = Item(tag, 1313, 880, SHEET)
    B, BG, BL, W = trim(metal)
    rows = [(578.3, 9.5, W), (580.5, 14.5, W), (586, 18.6, W, None, [0, 1.6, -.3, 1.2]), (605, 19.4, W), (633, 19.2, BG), (633.6, 19.8, BL), (636, 22, B), (647.5, 22, BG), (650, 20, BL), (651.6, 21, B), (655, 21, BG), (656.8, 19.8, BL),
            (658.6, 20.8, B), (668.5, 20.8, B), (671, 17.6, BG)]
    rows += wrap(671.4, 1042, 16.9, [695, 729, 763, 800, 832, 867, 907, 939, 978, 1011], seed=8)
    rows += [(1042.4, 18.4, BL), (1044.5, 20.6, B), (1053.5, 20.6, BG), (1056, 19, BG), (1058, 19, BL), (1060, 21.3, B), (1068, 21.3, B), (1071, 18.6, BG), (1071.4, 18.2, W), (1078, 17.8, W), (1083, 14.8, W), (1086.7, 10, W)]
    it.lathe('haft', rows, cap=W)
    S, SL, SD, SP = tones(metal)
    it.prism('eye', 1313.3, [(590.3, 21.8, 21.5), (594.5, 25, 24.8), (612, 24.6, 24.5), (620.5, 21, 21)], 6.5, [S, SD, SP], S, SP)
    for y in (-24.7, 24.7): it.rivet('rivet front' if y < 0 else 'rivet back', 1313.4, 603.5, y, 4.2, 3, [S, SL])
    # stations along each arm: x offset from the eye, top row, ridge row, bottom row, half depth
    arm = [(0, 591, 601.5, 624.5, 11.5), (25, 592.3, 602.5, 624.8, 11), (47, 595.6, 606, 625.6, 10), (72, 604, 613.6, 628.4, 8), (93, 615.5, 623.6, 633.4, 5.6), (110, 628.8, 634.6, 640, 3.2)]
    def sect(s, a, drop=0):
        x, t, r, b, d = a; X = 1313 + s * x
        return [(X, -d * .30, t), (X, -d, r), (X, -d * .34, b), (X, d * .34, b), (X, d, r), (X, d * .30, t)]
    R = [[(1183, 0, 647)]] + [sect(-1, a) for a in reversed(arm[1:])] + [sect(1, a) for a in arm] + [[(1437.2, 0, 648.5)]]
    R[1:6] = [[(1313 + (x - 1313) * 1.03, y, z) for x, y, z in r] for r in R[1:6]]
    it.loft('picks', R, [[S, SD, SP, SD, S, SL]] * len(R), SD)
    it.save()


class Tool(Item):
    """Millimetres, z up from the grip centre."""
    def __init__(self, tag): super().__init__(tag, 0, 0, .001)

    def part(self, name, verts, faces): return super().part(name, [(x, y, -z) for x, y, z in verts], faces)


def sickle(tag, metal):
    it = Tool(tag); S, SL, SD, SP = tones(metal); W, WS = 'Wood', 'Wood shade'
    it.lathe('handle', [(-88, 13, WS, 11.5), (-84, 20, W, 17.5, [0, 1.6, -.9, 1.2]), (-70, 22.5, W, 19.5), (-59, 19.4, WS, 17.2)]
             + wrap(-58.5, 42, 18.6, [-40, -22, -5, 12, 27], seed=11, depth=16.4, gap=3.6, cut=1.7)
             + [(42.5, 17.8, W, 15.8), (55, 16.4, WS, 14.6)], cap=WS)
    it.lathe('ferrule', [(52, 17.2, SD, 15.4), (54, 19.2, S, 17.2), (66, 17.6, SL, 15.8), (69, 14, SD, 12.4)], cap=SD)
    # stations: middle of the tang or edge of the blade, outward direction in degrees, reach inward and outward, half thickness
    cx, cz, rad = -12, 236, 104
    st = [(0, 58, 0, 8.5, 8.5, 7), (1, 80, -6, 8.5, 8.5, 7), (12, 98, -36, 9, 9, 7), (31, 111, -52, 9, 10, 6.8)]
    arc = [(-46, -4, 25), (-33, -3, 33), (-16, -2, 38), (3, -1, 41.5), (22, 0, 43), (42, 0, 42), (62, 0, 39), (83, 0, 34), (104, 1, 27), (124, 4, 19.5), (143, 8, 11.5)]
    for a, d, w in arc:
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        st.append((cx + (rad + d) * c, cz + (rad + d) * 1.04 * s, a, 0, w, 6.6 - 2.6 * max(0, a - 40) / 103))
    R = []
    for i, (x, z, a, lo, hi, t) in enumerate(st):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a)); w = lo + hi
        # tang: flat bar; blade: thin inner edge, honed strip, flat, raised spine
        if i < 4: prof = [(-lo, .62), (-lo + w * .3, 1), (hi - w * .3, 1), (hi, .62)]; edge = (-lo, 0)
        else: prof = [(w * .30, .52), (w * .66, .62), (w * .76, 1), (w, .72)]; edge = (0, 0)
        R.append([(x + r * c, y * t, z + r * s) for r, y in [edge] + [(r, -y) for r, y in prof] + [(r, y) for r, y in reversed(prof)]])
    a = math.radians(158); R.append([(cx + 117 * math.cos(a), 0, cz + 119 * math.sin(a))])
    it.loft('blade', R, [[SD, SD, S, SD, SP, SD, S, SD, SD]] * 3 + [[SL, S, SL, SD, SP, SD, SL, S, SL]] * (len(R) - 4), SD)
    it.save()


def hammer(tag, metal):
    it = Tool(tag); S, SL, SD, SP = tones(metal); W, WS, WD = 'Wood', 'Wood shade', 'Wood dark'
    it.lathe('handle', [(-102, 13, WD, 11), (-97, 21, WS, 17.5, [0, 1.6, -.8, 1.3]), (-80, 23.5, WS, 19.5), (-48, 21.5, WS, 18), (0, 19, WS, 16), (62, 15.6, WS, 13.4),
                        (132, 14, WS, 12), (205, 15, WS, 13), (246, 17.5, WD, 15.5), (306, 17.5, W, 15.5, [0, .9, -.6, .7]), (311, 14, W, 12.6)], cap=W)
    z = 274
    def ring(x, h, d, cut, dz=0): return [(x, -d + cut, z + dz - h), (x, d - cut, z + dz - h), (x, d, z + dz - h + cut), (x, d, z + dz + h - cut),
                                          (x, d - cut, z + dz + h), (x, -d + cut, z + dz + h), (x, -d, z + dz + h - cut), (x, -d, z + dz - h + cut)]
    rows = [ring(-82, 23, 23, 4.5), ring(-77, 27.5, 27.5, 7), ring(-53, 28, 28, 7.5), ring(-43, 22, 22, 7.5), ring(-28, 23.5, 26, 7.5), ring(-19, 26, 30.5, 8),
            ring(19, 26, 30.5, 8), ring(28, 23.5, 26, 7.5), ring(52, 15.5, 25.5, 5.5, -.5), ring(74, 7.5, 25.5, 3.2, -2), ring(81, 3.4, 23.5, 1.7, -2.5)]
    side = [SP, SD, S, SL, SL, SL, S, SD]
    it.loft('head', rows, [SL, side, [SP, SP, SD, SD, S, SD, SD, SP], side, side, side, side, side, side, [SL] * 8], SL, SL)
    it.prism('wedge', 0, [(292, 11.5, 2.8), (314.5, 11.5, 4), (316.5, 10, 3)], 1.2, [SD, SL], SD, S)
    it.save()


def chisel(tag, metal):
    it = Tool(tag); S, SL, SD, SP = tones(metal); W, WS, WD = 'Wood', 'Wood shade', 'Wood dark'
    it.lathe('handle', [(-80, 15, W), (-77, 19.5, W, None, [0, 1.5, -.9, 1.1]), (-70, 19.8, WS), (-52, 18.4, WS), (-32, 22, WS), (-8, 21.4, WS), (20, 17.4, WD), (23, 16.4, WD), (26, 17.2, WS), (37, 16, WD)], cap=W)
    it.lathe('ring', [(-71, 21, SD), (-69, 23.4, S), (-58, 22.6, SL), (-55.5, 20, SD)], cap=SD)
    it.lathe('ferrule', [(33, 16.6, SD), (35, 18.6, S), (48, 17.4, SL), (50, 15, SD)], cap=SD)
    def ring(z, w, f, b, c): return [(-w + c, -f, z), (w - c, -f, z), (w, -f + c, z), (w, b - c, z), (w - c, b, z), (-w + c, b, z), (-w, b - c, z), (-w, -f + c, z)]
    rows = [ring(46, 12, 10, 10, 3), ring(51, 20.5, 14, 14, 5), ring(59, 20, 13.6, 13.6, 5), ring(65, 11.4, 9.4, 9.4, 3), ring(82, 10.6, 8.8, 8.8, 2.8), ring(101, 20.5, 7.8, 8, 3), ring(149, 23.5, 6.6, 7, 2.6), ring(184, 24.5, -5.2, 7, .6)]
    side = [S, S, SD, SD, SD, S, SL, SL]
    it.loft('blade', rows, [SD, S, SL, side, side, side, [SL, SL, SD, SD, S, S, SL, SL]], SD, SL)
    it.save()


def needle(tag, metal):
    it = Tool(tag); S, SL, SD, SP = tones(metal)
    facet = [SD, SD, S, SD, SL, S]
    it.lathe('shaft', [(-15, 3.2, facet, 3.4), (-5, 7.9, facet, 6.9), (30, 7.2, facet, 6.4), (78, 5.2, facet, 5), (118, 0, SL)], sides=6, cap=SD)
    # flattened eye: a closed band around the hole
    band = [(0, -62, 0, -51.5), (9.5, -57, 4, -48), (14, -42, 5.8, -39), (13, -25, 5.2, -26), (10.4, -10, 3, -20), (0, 8, 0, -15)]
    loop = band + [(-a, b, -c, d) for a, b, c, d in band[-2:0:-1]]; V, F, n = [], [], len(loop)
    for ox, oz, ix, iz in loop:
        mx, mz = ox * .55 + ix * .45, oz * .55 + iz * .45
        V += [(ox, 0, oz), (mx, -5.6, mz), (ix, 0, iz), (mx, 5.6, mz)]
    for i in range(n):
        for k, m in enumerate((S, SD, SD, SD)):
            a, b, j = 4 * i, 4 * ((i + 1) % n), (k + 1) % 4
            F.append(((a + k, a + j, b + j, b + k), SL if k == 0 and i >= n // 2 else m))
    it.part('eye', V, F)
    path = [(-40, -4, -82), (-30, -9, -67), (-16, -11, -50), (0, 0, -40), (16, 10, -40), (34, 8, -34), (47, 2, -16), (47, -4, 6), (33, -9, 23), (12, -12.5, 27), (-10, -12.5, 19), (-28, -7, 9), (-42, -3, 9)]
    C = [(*p, 2.9) for p in spline(path, 9.5)]
    it.loft('thread', tube_rings(C, 5), [['Thread', 'Thread', 'Thread shade', 'Thread shade', 'Thread']] * len(C), 'Thread shade')
    it.save()


def arrow_shape(tag):
    """Rows of the head and socket, straight from the build script of the arrow."""
    got = {}; fake = types.ModuleType('arrows'); fake.build = lambda t, m, **k: got.update(k)
    real, sys.modules['arrows'] = sys.modules.get('arrows'), fake
    try: runpy.run_path(str(MODELS / tag / 'build.py'))
    finally: sys.modules.pop('arrows') if real is None else sys.modules.update(arrows=real)
    return got['head'], got['socket']


def arrowheads(tag, metal, arrow):
    it = Tool(tag); S, SL, SD, SP = tones(metal); head, sock = arrow_shape(arrow); u = 3.9
    oct_ = [(math.cos(a), math.sin(a)) for a in (math.pi + math.tau * i / 8 for i in range(8))]
    rows = [[(0, 0, .9)]] + [[(-ex, 0, ez), (-cx, -cy, cz), (0, -ry, rz), (cx, -cy, cz), (ex, 0, ez), (cx, cy, cz), (0, ry, rz), (-cx, cy, cz)] for ex, ez, cx, cz, cy, rz, ry in head]
    end = sock[-1][1]
    rows += [[(r * x, r * y, z) for x, y in oct_] for r, z in (sock[0], (sock[1][0], sock[1][1]), (3.7, sock[1][1] + .8), (3.6, end), (2.4, end), (2.1, end - 6))]
    apex = max(range(len(head)), key=lambda i: head[i][6]); k = len(head)
    face = [S, S, SL, S, SD, SD, S, SD]
    mats = [face] * (1 + apex) + [SD] * (k - 1 - apex) + [SD, S, SL, SL, S, SP]
    mid = end / 2; laid, heap = [], []
    # each head sinks until it touches the ground or the heads below it
    for i, (px, py, roll, lean, turn) in enumerate(HEAP):
        q = Quaternion((0, 0, 1), math.radians(turn)) @ Quaternion((0, 1, 0), math.radians(lean)) @ Quaternion((0, 0, 1), math.radians(roll))
        P = [[q @ Vector((x * u, y * u, (mid - z) * u)) + Vector((px, py, 0)) for x, y, z in r] for r in rows]
        dz = -min(p.z for r in P for p in r); up = 0
        F = [(j, (j + 1) % 8, (j + 1) % 8 + 8, j + 8) for j in range(8)]
        def solid(lift):
            R = [r * 8 if len(r) == 1 else r for r in P]; V = [p + Vector((0, 0, dz + lift)) for r in R for p in r]
            return BVHTree.FromPolygons(V, [tuple(a + 8 * n for a in f) for n in range(len(R) - 1) for f in F])
        for lift in range(160, 0, -1):
            if any(solid(lift - 1).overlap(t) for t in laid): up = lift; break
        laid.append(solid(up))
        heap.append([[p + Vector((0, 0, dz + up)) for p in r] for r in P])
    cx, cy = ((min(v) + max(v)) / 2 for v in ([p[a] for R in heap for r in R for p in r] for a in (0, 1)))
    for i, R in enumerate(heap): it.loft(f'arrowhead {i + 1}', [[(p.x - cx, p.y - cy, p.z) for p in r] for r in R], mats, SP)
    it.save()


# middle, roll about its own axis, lean of the tip from upright, turn on the ground
HEAP = [(4, 44, -66, -84, 14), (14, -34, -64, 85, -16), (-14, 6, -40, 66, 38)]
