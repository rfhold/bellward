"""Rune table: worn eight-sided stone top on a carved foot, a deep ring and grooves running to a hollow."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *
R = random.Random(29)
t = Thing('rune-table', {'Table stone': (116, 112, 112), 'Table stone light': (140, 135, 131), 'Table stone dark': (84, 81, 85), 'Table stone deep': (62, 60, 66), 'glow ring': (104, 118, 138)})
S, LI, DK, DP, G = 'Table stone', 'Table stone light', 'Table stone dark', 'Table stone deep', 'glow ring'
TOP, GROOVES = .94, (100, 172, 244, 316, 28)     # degrees; one groove points at no one in particular
HALF = rad(4)

# Angles: groove edges, and enough between them for a round ring.
cuts = []
for i, g in enumerate(sorted(GROOVES)):
    g = rad(g); cuts += [(g - HALF, True), (g + HALF, False)]
    nxt = rad(sorted(GROOVES)[(i + 1) % 5]) + (math.tau if i == 4 else 0)
    cuts += [(g + HALF + (nxt - g - 2 * HALF) * k / 4, False) for k in (1, 2, 3)]
A = [a for a, _ in cuts]; groove = [c for _, c in cuts]; N = len(A)


def octagon(a, r):
    k = math.pi / 4; return r * math.cos(k / 2) / math.cos((a % k) - k / 2)


wear = [R.uniform(-.012, .006) for _ in A]; dip = [R.uniform(-.010, .002) for _ in A]
B = A[:]   # outer angles, moved so that the eight corners stay sharp
for c in range(8):
    c = c * math.pi / 4 + A[0] - A[0] % (math.pi / 4) + math.pi / 4; k = min(range(N), key=lambda k: abs(math.remainder(A[k] - c, math.tau))); B[k] = A[k] + math.remainder(c - A[k], math.tau)
WIDE = .017


def even(k, r):
    """Angle k at radius r, so that a groove has the same width all along."""
    s = 1 if groove[k] else -1 if groove[k - 1] else 0
    return A[k] + s * (HALF - math.asin(WIDE / r))


for k in (7, 8, 19): wear[k] -= .028; dip[k] -= .016
def row(r, z, eight=0., worn=0.): return [ring(a, r * (1 - eight) + octagon(a, r) * eight + wear[i] * worn, z + dip[i] * worn) for i, a in enumerate(B if eight == 1 else [even(k, r) for k in range(N)])]


rows = [row(.40, TOP - .20), row(.54, TOP - .155, .8), row(.605, TOP - .12, 1, .6), row(.61, TOP - .035, 1, 1), row(.575, TOP - .002, 1, 1), row(.465, TOP), row(.450, TOP - .045), row(.385, TOP - .045)]
paint = [DK, DK, S, LI, None, DP, G]
F = [(rows[0][::-1], DK)]
for i, m in enumerate(paint):
    for k in range(N):
        j = (k + 1) % N; F.append(([rows[i][k], rows[i][j], rows[i + 1][j], rows[i + 1][k]], m or (S, S, LI, S, LI)[(k * 7 // 5) % 5]))
# Inner field from the ring wall to the hollow, with the grooves let in.
hi, lo = [row(.370, TOP - .004), row(.140, TOP - .006)], [row(.373, TOP - .026), row(.135, TOP - .026)]
foot = [rows[-1], row(.112, TOP - .048)]
for k in range(N):
    j = (k + 1) % N; before, after = groove[k - 1], groove[j]
    if groove[k]:
        F.append(([lo[0][k], lo[0][j], lo[1][j], lo[1][k]], G))
        F.append(([hi[0][k], hi[1][k], lo[1][k], lo[0][k]], DP)); F.append(([hi[1][j], hi[0][j], lo[0][j], lo[1][j]], DP))
    else:
        F.append(([hi[0][k], hi[0][j], hi[1][j], hi[1][k]], S))
        F.append(([lo[0][k], lo[0][j], hi[0][j], hi[0][k]], DP)); F.append(([hi[1][k], hi[1][j], lo[1][j], lo[1][k]], DP))
    F.append(([foot[0][k], foot[0][j], lo[0][j], lo[0][k]], DP)); F.append(([lo[1][k], lo[1][j], foot[1][j], foot[1][k]], DP))
F.append((foot[1], DP))
t.add('full/top', [Solid(F)], .001)


def drum(rows, turn=math.pi / 8, seed=1):
    r = random.Random(seed)
    return Solid.loft([[ring(turn + k * math.tau / 8, q + r.uniform(-.006, .006), z) for k in range(8)] for q, z, _ in rows], lambda i, k: rows[i][2] if (k + i) % 3 else {S: LI, DK: S}.get(rows[i][2], rows[i][2]), DK)


base = drum([(.50, -.10, DK), (.49, .05, LI), (.455, .085, DK), (.40, .09, S), (.39, .16, LI), (.34, .20, S), (.30, .22, S)], seed=2)
stem = drum([(.29, .20, DK), (.215, .34, S), (.195, .50, DK), (.235, .515, S), (.24, .555, LI), (.20, .575, DK), (.225, .66, S), (.38, .75, S), (.40, .76, S)], seed=3)
t.add('full/foot', [base, stem])
# Four carved ribs carry the top and run out into the base.
ribs = []
for i in range(4):
    a = i * math.tau / 4 + math.pi / 4; out, side = ring(a), ring(a + math.pi / 2); P = []
    for r, z, w, d in ((.40, .12, .062, .10), (.335, .26, .055, .09), (.262, .40, .046, .085), (.262, .54, .044, .085), (.34, .66, .050, .09), (.475, .765, .060, .10), (.50, .80, .058, .10)):
        w += R.uniform(-.004, .004); P.append([out * r + side * -w * .45 + UP * z, out * r + side * w * .45 + UP * z, out * (r - d * .4) + side * w + UP * z, out * (r - d) + side * w + UP * z, out * (r - d) - side * w + UP * z, out * (r - d * .4) - side * w + UP * z])
    ribs.append(Solid.loft(P, lambda i, k: (LI, S, S, DK, DK, S)[k], DK))
t.add('full/ribs', ribs)
t.empty('Work', (0, 0, TOP - .048)); t.empty('Stand', (0, -.95, 0))
t.save()
