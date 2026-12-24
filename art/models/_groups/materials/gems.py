"""Pear cut (W01, W03, W04, W05) and brilliant (W02). Front points are icon pixels, x right and z down."""
from forge import *

RIM = ['TL', 'TR', 'R1', 'R2', 'R3', 'BR', 'B', 'BL', 'L2', 'L1']
FACES = dict(A=['TL', 'b', 'c', 'd', 'e'], T=['TL', 'TR', 'b'], UL=['TL', 'e', 'L1'], L=['L1', 'e', 'd', 'i', 'j', 'L2'],
             UR=['TR', 'R1', 'f', 'c', 'b'], R=['R1', 'R2', 'R3', 'g', 'f'], C=['d', 'c', 'f', 'g', 'k', 'h', 'i'],
             LR=['R3', 'BR', 'k', 'g'], BR=['k', 'BR', 'B', 'h'], BL=['h', 'B', 'BL', 'j', 'i'], LL=['L2', 'j', 'BL'])

def tint(a, b, t): return tuple(p + (q-p)*t for p, q in zip(a, b))

def pear(tag, name, pts, depth, cols, size=.06, edge=.95):
    """cols: glint, light, mid, dark, edge. depth: half thickness in icon pixels."""
    I = Item(tag); g, l, m, d, e = [I.mat(f'{name} {n}', c, .75) for n, c in zip(('glint', 'light', 'mid', 'dark', 'edge'), cols)]
    low, hot = I.mat(f'{name} lower', tint(cols[2], cols[1], .65), .75), I.mat(f'{name} glint edge', tint(cols[0], (255, 255, 255), .3), .7)
    paint = dict(A=g, T=l, UL=l, L=m, UR=m, R=m, C=d, LR=d, BR=low, BL=low, LL=d)
    top = depth*.2
    want = {n: (0, 30) for n in RIM}; want['TL'] = want['TR'] = (top, 30)
    want |= {n: (depth*k, w) for n, k, w in (('d', .97, 2), ('c', .95, 2), ('f', .95, 2), ('g', .98, 2), ('k', .96, 2), ('h', .86, 2), ('i', 1, 2), ('b', .7, .4), ('e', .7, .4), ('j', .7, .4))}
    y, err = lift(pts, list(FACES.values()), want)
    k = depth/np.mean([y[n] for n in ('d', 'c', 'f', 'g', 'i')])          # lifting flattens the cut; restore its depth
    X, err, moved = settle({n: (x, y[n]*k, z) for n, (x, z) in pts.items()}, list(FACES.values()), (1, .1, 1), 300)
    print(tag, 'planarity px', round(err, 2), 'moved', round(moved, 2)); pts = {n: (v[0], v[2]) for n, v in X.items()}; y = {n: v[1] for n, v in X.items()}
    P = I.part(name); V = {}
    for s in (-1, 1):
        for n, (x, z) in pts.items():
            r = n in RIM and n not in ('TL', 'TR')
            V[n, s] = V[n, -1] if r and s > 0 else P.v((x, 0 if r else s*y[n], -z))
    for s in (-1, 1):
        for n, f in FACES.items(): P.f([V[p, s] for p in f], paint[n])
    P.f([V['TL', -1], V['TR', -1], V['TR', 1], V['TL', 1]], l)
    P.f([V['TL', -1], V['TL', 1], V['L1', 1]], l); P.f([V['TR', -1], V['R1', 1], V['TR', 1]], m)
    P.bevels.append((list(P.bm.edges), edge/2, e)); P.recolor = (e, g, hot)
    I.save(name, size, 2)

def brilliant(tag, name, crown, pavilion, table, line, low_line, size=.06):
    """Hexagonal table, six crown facets, six long pavilion facets. Icon pixels: girdle half width 38, table 19, crown 21.5, pavilion 52.
    Every facet carries an inset border in a lighter material, so the edge lines keep their width and the tip stays sharp."""
    I = Item(tag); P = I.part(name)
    C = [I.mat(f'{name} crown {n}', c, .75) for n, c in zip(('light', 'mid', 'dark'), crown)]
    L = [I.mat(f'{name} pavilion {n}', c, .75) for n, c in zip(('light', 'mid', 'dark'), pavilion)]
    t, e, u = I.mat(f'{name} table', table, .75), I.mat(f'{name} edge line', line, .7), I.mat(f'{name} lower edge line', low_line, .7)
    hexa = lambda r, d, z: [P.v((r*math.cos(a), d*math.sin(a), z)) for a in (math.radians(60*i) for i in range(6))]
    T, G, tip = hexa(20, 20, 21.5), hexa(38.5, 38.5, 0), P.v((0, 0, -52))
    def facet(vs, m, edge, w):
        """Border strips of width w around a flat facet m."""
        c = [v.co.copy() for v in vs]; n = (c[1]-c[0]).cross(c[2]-c[0]).normalized(); k = len(c); inner = []
        for i in range(k):
            a, b = (c[i]-c[i-1]).normalized(), (c[(i+1) % k]-c[i]).normalized(); p, q = n.cross(a), n.cross(b)
            inner.append(P.v(c[i] + (p+q)*w/(1 + p.dot(q))))
        for i in range(k): P.f([vs[i], vs[(i+1) % k], inner[(i+1) % k], inner[i]], edge)
        P.f(inner, m)
    facet(T, t, e, 1.35)
    # facet i spans 60 degrees from vertex i; 4 is the front, 3 front-left, 5 front-right
    tone = [2, 1, 0, 0, 1, 2]
    for i in range(6):
        j = (i+1) % 6
        facet([G[i], G[j], T[j], T[i]], C[tone[i]], e, 1.35); facet([G[j], G[i], tip], L[tone[i]], u, 1.35)
    I.save(name, size, 2)
