"""Wand family: carved head, ring, bound grip and pommel. Units are view pixels, 920 per wand."""
from family import *

def helix(it, name, r, d, z0, turns, pitch, seam, band, lead, N=10):
    """Closed sleeve whose cut seam really spirals; the stepped ends sit inside ring and pommel."""
    prof = [(0, 0), (pitch - 7, 0), (pitch - 3.5, -2.6)]; rows = []
    for t in range(turns):
        rows += [(z0 + t * pitch + dz, cut) for dz, cut in prof]
    rows.append((z0 + turns * pitch, 0)); m = len(rows); V, F = [], []
    for z, cut in rows:
        for k in range(N):
            a = lead - 2 * math.pi * k / N   # rises to the right, as in the front view
            V.append((it.x0 + (r + cut) * math.sin(a), -(d + cut) * math.cos(a), z + pitch * k / N))
    q = lambda i, k: i * N + k
    for i in range(m - 1):
        mat = band if i % 3 == 0 else seam
        for k in range(N - 1): F.append(((q(i, k), q(i, k + 1), q(i + 1, k + 1), q(i + 1, k)), mat))
        if i + 4 < m: F.append(((q(i, N - 1), q(i + 3, 0), q(i + 4, 0), q(i + 1, N - 1)), mat))
    top = [q(0, k) for k in range(N)] + [q(3, 0), q(2, 0), q(1, 0)]
    bot = [q(m - 1, k) for k in range(N)] + [q(m - 2, N - 1), q(m - 3, N - 1), q(m - 4, N - 1)]
    for loop, z in ((top, z0 + pitch * .6), (bot, z0 + (turns + .4) * pitch)):
        c = len(V); V.append((it.x0, 0, z)); F += [((loop[i], loop[(i + 1) % len(loop)], c), seam) for i in range(len(loop))]
    return it.part(name, V, F)
