"""Shin plate shared by the greaves, driven by contours measured from the concept views."""
from forge import *
def thin(I, tol):
    """Row numbers a hidden lining needs to stay within tol pixels of its full profile."""
    def dp(a, b):
        w, k = 0, None
        for j in range(a+1, b):
            for c in range(len(I[0])):
                A, B, Q = I[a][c], I[b][c], I[j][c]; u = (Q[2]-A[2]) / ((B[2]-A[2]) or 1); u = min(1, max(0, u))
                d = math.dist(Q, lerp(A, B, u))
                if d > w: w, k = d, j
        return dp(a, k)[:-1] + dp(k, b) if w > tol else [a, b]
    return dp(0, len(I)-1)
def bridge(P, A, B, mat):
    """Zip two polylines that run down the same edge."""
    i = j = 0
    while i < len(A)-1 or j < len(B)-1:
        if j == len(B)-1 or (i < len(A)-1 and A[i+1][2] <= B[j+1][2]): f = [A[i], A[i+1], B[j]]; d = 0; i += 1
        else: f = [A[i], B[j+1], B[j]]; d = 1; j += 1
        P.face(f, mat, {1, 2} if d == 0 else {0, 2}, {1} if d else ())
def concave(O, c, j):
    """True where row j sits in a groove, so its crease needs no lit bevel."""
    a, b, q = O[j-1][c], O[j+1][c], O[j][c]; u = (q[2]-a[2]) / ((b[2]-a[2]) or 1)
    return math.hypot(q[0], q[1]-500) < math.hypot(*[v - w for v, w in zip(lerp(a, b, min(1, max(0, u)))[:2], (0, 500))])

def shin(S, name, rows, W, K, R, CX, DC, M, SD, IN, DK, ED, p=1.0, cuff=None, t=10, lip=(20, 26), cuffmat=None, bow=.62, width=2.6, stepmat=None, hard=None, mats=None, plain=()):
    """rows: (keel z, edge z, outset or (front, side, rear)). Columns: keel, crease, side, edge, rear lip.
    p shapes the row line across the front (1 = straight V). Rows from cuff on stay creased; hard and mats set rows and gaps directly, plain rows crease without a lit edge."""
    O, I = [], []
    for zk, ze, o in rows:
        f, s, r = o if isinstance(o, tuple) else (o, o, 0)
        def zat(q): return zk + (ze - zk) * q ** p
        zc = zat(CX((zk+ze)/2) / W((zk+ze)/2)); zm = zat(.86); g = s / W(ze)
        def col(a, b, c):
            x1, y1 = CX(zc) * (1 + g) - a * .7, K(min(zc, zk + 40)) - f * .8 + DC(zc) + b
            x3, y3 = W(ze) + s - a, R(ze) + r - lip[1]
            xm, ym = x1 + (x3 - x1) * bow, y1 + (y3 - y1) * (1 - bow) * .92
            return [(0, K(zk) - f + b, zk), (x1, y1, zc), (xm, ym, zm), (x3, y3, ze), (W(ze) + s - max(lip[0], a), R(ze) + r, ze)]
        O.append(col(0, 0, 0)); 
        f, s, r = (v * (1 if v < 0 else k) for v, k in ((f, .45), (s, .45), (r, .8)))
        c = col(t, t, 0); c[4] = (W(ze) + s - max(lip[0], t) - 3, R(ze) + r - 9, ze); I.append(c)
    P = S.part(name); n = len(rows)
    crisp = set(hard) if hard is not None else set(range(cuff - 1, n)) if cuff is not None else set(); crisp |= set(plain)
    gap = mats or [M] * (n - 1) if cuff is None else [M] * (cuff - 1) + [stepmat or M] + [cuffmat or M] * (n - cuff - 2) + [SD]
    for k in range(4):
        for j in range(n - 1):
            q = [O[j][k], O[j+1][k], O[j+1][k+1], O[j][k+1]]; soft, pl = set(), set()
            for e, r in ((3, j), (1, j + 1)):
                if 0 < r < n - 1 and r not in crisp: soft.add(e)
                if r in plain or (0 < r < n - 1 and concave(O, 3, r)): pl.add(e)
            if k == 2: soft.add(0)
            if k == 1: soft.add(2)
            m = gap[j]
            if m == SD: pl |= {0, 2}
            pl |= {2} if k == 0 else {0} if k == 1 else set()
            P.face(q, m, soft, pl)
    keep = thin(I, 2.6)
    for a, b in zip(keep, keep[1:]):
        for k in range(4): P.face([I[a][k], I[a][k+1], I[b][k+1], I[b][k]], IN, {0, 1, 2, 3})
    bridge(P, [r[4] for r in O], [I[j][4] for j in keep], M)
    for k in range(4):
        P.face([O[0][k], O[0][k+1], I[0][k+1], I[0][k]], DK, {1, 3}); P.face([O[-1][k], O[-1][k+1], I[-1][k+1], I[-1][k]], DK, {1, 3})
    P.done(ED, width, dull=(DK, IN)); return O, I

def calf(S, front, W, R, rows, shape, mats, M, IN, DK, ED, p=1.0, hard=(), lap=32, t=9, width=2.4, depth=1.0, soft_keel=False, plain=()):
    """Closed calf plate whose side edges lap over the front plate's rear edge.
    rows: (centre z, side z, outset). shape: (x share, depth share) from the rear keel to the side.
    The rear line is measured from the bare calf in the shin frame, not from the trousers."""
    Y = curve((60,196),(150,206),(260,206),(350,196),(435,180),(540,163),(650,164),(760,168))
    def side(z):
        q = [(ze, *(o[1:] if isinstance(o, tuple) else (o, 0))) for _, ze, o in front]
        if z <= q[0][0]: return 0, 0
        for a, b in zip(q, q[1:]):
            if a[0] <= z <= b[0]: u = (z-a[0]) / max(b[0]-a[0], 1); return tuple(max(0, a[k]+(b[k]-a[k])*u) for k in (1, 2))
        return max(0, q[-1][1]), max(0, q[-1][2])
    O, I = [], []
    for zc, zs, o in rows:
        s, r = side(zs); X, e = W(zs) + s, R(zs) + r; yr = S.y0 + Y(zc - S.z0) * depth + s * .9
        def col(dx, dy):
            c = [(X*0 if u == 0 else (X+dx)*u, e+6 + (yr+dy-e-6)*v, zc + (zs-zc)*u**p) for u, v in shape]
            return c + [(X+dx, e+6, zs), (X+dx, e-lap, zs)]
        O.append(col(9+o, o)); I.append(col(-1.5, -t))
    P = S.part('Calf plate'); n, m = len(rows), len(O[0]) - 1; hard = set(hard)
    for k in range(m):
        for j in range(n-1):
            s = {e for e, r in ((3, j), (1, j+1)) if 0 < r < n-1 and r not in hard}; pl = {e for e, r in ((3, j), (1, j+1)) if 0 < r < n-1 and (r in plain or concave(O, m, r))}
            for e, c in ((0, k), (2, k+1)):
                if c == 0 and not soft_keel: continue
                if c == 1: pl.add(e)
                elif c < m: s.add(e)
            P.face([O[j][k], O[j+1][k], O[j+1][k+1], O[j][k+1]], mats[j], s, pl)
    keep = thin(I, 1.6)
    for a, b in zip(keep, keep[1:]):
        for k in range(m): P.face([I[a][k], I[a][k+1], I[b][k+1], I[b][k]], IN, {0,1,2,3})
    bridge(P, [r[m] for r in O], [I[j][m] for j in keep], M)
    for k in range(m):
        for r in (0, -1): P.face([O[r][k], O[r][k+1], I[r][k+1], I[r][k]], DK, {1,3})
    P.done(ED, width, dull=(DK, IN))
