"""I01 wood axe: flared bit through a riveted steel eye on a bound haft."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/staves'))
from family import *
it = Item('I01', 1112.5, 880, SHEET)
B, BG, BL, W = 'Brass', 'Brass groove', 'Brass light', 'Pale wood'
nick = [0, 2.2, -.4, 1.6, 0, 1.8, 0, 1.2]
rows = [(604.5, 11.5, W), (607.5, 16, W), (614, 20.4, W, 19.6, nick), (640, 20.8, W), (666, 19, BG), (667, 19.6, BL), (669.5, 22, B), (681.5, 22, BG), (684, 19.6, BG), (686.2, 19.6, BL), (688.5, 21.6, B), (699.5, 21.6, B), (703, 18, BG)]
rows += wrap(703.4, 1042, 17.6, [729, 763, 800, 834, 866, 898, 931, 963, 1006], seed=5)
rows += [(1042.4, 19, BL), (1044.5, 21.6, B), (1053.5, 21.6, BG), (1056, 19.8, BG), (1058, 19.8, BL), (1060, 22.2, B), (1068, 22.2, B), (1071, 19.4, BG), (1071.4, 18.8, W), (1078, 18.4, W), (1083, 15.5, W), (1086.7, 10.5, W)]
it.lathe('haft', rows, cap=W)
SD, SL, S, SP = 'Steel dark', 'Steel light', 'Steel', 'Steel deep'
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
