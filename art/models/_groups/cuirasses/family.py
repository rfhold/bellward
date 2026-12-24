"""Shared construction for the bronze, iron and steel cuirasses. Each build supplies its own planes, hems and rims."""
from cuir import *
PLANW = [(0,-1),(.36,-.93),(.68,-.78),(.92,-.36),(1,.05),(.93,.45),(.66,.78),(.33,.93),(0,1)]
YM = 565

def hoop(X, yf, yr, zs, d=0, dz=0):
    """Half ring at the waist plan, nine columns front to rear; d grows it outward, dz lowers it."""
    dz = dz if hasattr(dz, '__len__') else [dz] * 9
    return [((X + d) * u, YM + v * ((YM - yf + d) if v < 0 else (yr - YM + d)), z + q) for (u, v), z, q in zip(PLANW, zs, dz)]

class Kit:
    """Scene plus the material names of one metal family."""
    def __init__(k, tag, main, side, rim, shade, lining, edge):
        k.S = Scene(tag, .00066, 580, 650); k.main, k.side, k.rim, k.shade, k.lining, k.edge = [k.S.mat(*m) for m in (main, side, rim, shade, lining, edge)]
        k.dull = (k.lining, k.shade)
    def close(k, p, axis, t=9, thick=None, width=2.6, over=None):
        k.calm(p); p.shell(t, k.lining, k.shade, axis=axis, thick=thick, over=over); p.done(k.edge, width, dull=k.dull)
    def calm(k, p):
        """Keep lit bevels on the centre crease and where materials change; other creases stay plain folds."""
        for e in p.bm.edges:
            m = {p.slots[f.material_index] for f in e.link_faces}
            if (len(m) == 1 or m == {k.main, k.side}) and not all(abs(v.co.x) < 1e-6 for v in e.verts): p.edge.discard(frozenset(e.verts))
    def hem(k, p, h, band, proud=6, lip=8, creases=(), rim=None):
        """Raised rim below ring h, then the visible underside. Returns the inner wall points that keep the thin rim solid."""
        sx = lambda d, q: [(x * (1 + d / 290), y + d * (y - YM) / 290 * 1.0, z + e) for (x, y, z), e in zip(h, q)]
        R = [h, sx(proud, [min(6, b * .3) for b in band]), sx(proud * .8, band), sx(-7, [b + lip for b in band])]
        p.lathe(R, [rim or k.rim, rim or k.rim, k.shade], rows=(0,), lit=(1, 2), ribs=creases, lit_ribs=())
        I = sx(-7 - 8, [b + lip - 1 for b in band]); return {q[i]: I[i] for q in R[1:] for i in range(9)}
    def lame(k, name, top, hem, band, creases=(2, 6), proud=6, lip=8, front=True, back=True, rim=None, mat=None):
        p = k.S.part(name); r = tuple(c for c, on in ((0, front), (8, back)) if on)
        p.lathe([top, hem], [mat or k.main], lit=(), ribs=creases, lit_ribs=r); ov = k.hem(p, hem, band, proud, lip, creases, rim)
        k.close(p, (0, YM, sum(q[2] for q in hem) / 9), over=ov); return p
    def neck(k, P, top, height, wide=1.0):
        t = [(*p, z) for p, z in zip(P, top)]; b = [(x * 1.03, YM + (y - YM) * 1.03 - 3, z + h) for (x, y), z, h in zip(P, top, height)]
        i = [(x * .91, YM + (y - YM) * .91, z - 5) for x, y, z in t]; j = [(x * .93, YM + (y - YM) * .93, z - 3) for x, y, z in b]
        p = k.S.part('Neck rim'); p.lathe([b, t, i, j, b], [k.rim, k.rim, k.lining, k.shade], rows=(0, 3, 4), lit=(1, 2), lit_ribs=(0,)); p.done(k.edge, 2.2, dull=k.dull)
        return [(x * .95, YM + (y - YM) * .95, z - 6) for x, y, z in b]
    def back(k, t, N, R, HB, F1, H0, h, Y0, Y1, V, W0, W1, crease):
        """Rear half of the breastplate: shoulder, blade panel, hexagonal back panel and side."""
        R1, R2, R3, R4 = R; m, s = k.main, k.side; c = set() if crease else {4}
        t.face([N[4], N[5], R1, H0], m, {0, 1, 3}); t.face([N[5], N[6], Y1, R2, R1], m, {0, 1, 2, 4}); t.face([N[6], N[7], Y0, Y1], m, {0, 1} if crease else {0, 1})
        t.face([Y1, V, R3, R2], s, {1, 3}); t.face([Y0, Y1, V, W1, W0], m, c); t.face([V, R3, R4, h[5], h[6], W1], s, {0, 2, 4})
        t.face([W1, h[6], h[7]], s, {0, 2}); t.face([W0, W1, h[7], h[8]], s, {1, 3} if not crease else {1}); t.face([HB, R4, h[5], h[4]], s, {1, 3})
    def shoulder(k, t, N, B0, B1, H0, F1, F2):
        """Upper front planes from the neck to the chest break."""
        m = k.main; Bm = lerp(B0, B1, .5)
        t.face([N[0], N[1], Bm, B0], m, {0, 1}); t.face([N[1], N[2], B1, Bm], m, {0, 1, 3}); t.face([N[2], N[3], F1, F2, B1], m, {0, 1, 4})
        t.face([N[3], N[4], H0, F1], m, {0, 1, 3}); return Bm
    def pauldrons(k, up, cap, bulge=6, rimf=.1, capmat=None, cap_rear=None):
        """Rimmed upper lame over a plain sleeve cap, as two closed shells in one object per shoulder.
        up and cap: (inner, outer) edge points from the front lobe to the centre; the rear mirrors them
        unless cap_rear lists the rear cap columns, centre to rear lobe."""
        mir = lambda p: (p[0], 1140 - p[1], p[2])
        def cols(q): return q + [tuple(mir(p) for p in c) for c in reversed(q if q[-1][0][1] != 570 else q[:-1])]
        for side, n in ((1, 'L'), (-1, 'R')):
            p = k.S.part(f'Pauldron.{n}', False, side, JOINT)
            C = cols(up); c0, c1 = C[0], C[1]; ins = lambda a, b, f: tuple(lerp(u, v, f) for u, v in zip(a, b))
            C = [C[0], ins(C[0], C[1], rimf * 3.2)] + C[1:-1] + [ins(C[-1], C[-2], rimf * 3.2), C[-1]]
            def sec(c, row):
                a, b = c; r = []
                for f in (0, rimf, .5, 1 - rimf, 1):
                    q = lerp(a, b, f); s = bulge * 4 * f * (1 - f); m = 0 if f in (0, 1) or row in (0, len(C) - 1) else 5
                    w = min(1, abs(q[1] - 570) / 170) * (1 if q[1] < 570 else -1)
                    r.append((q[0], q[1] - (s - m) * w, q[2] - (s - m) * (1 - .6 * abs(w))))
                return r
            G = [sec(c, i) for i, c in enumerate(C)]; n0 = len(G) - 1
            hard = {len(up) - 1 + (0 if up[-1][0][1] == 570 else 0)}
            for i in range(n0):
                for j in range(4):
                    rim = i in (0, n0 - 1) or j in (0, 3); s = set()
                    if j == 1: s.add(1)
                    if j == 2: s.add(3)
                    keep = i in k.folds or n0 - i in k.folds, i + 1 in k.folds or n0 - i - 1 in k.folds
                    if i and not (keep[0]) and not (i == 1 and j in (1, 2)): s.add(0)
                    if i < n0 - 1 and not (keep[1]) and not (i == n0 - 2 and j in (1, 2)): s.add(2)
                    p.face([G[i][j], G[i][j+1], G[i+1][j+1], G[i+1][j]], k.rim if rim else k.main, s)
            k.calm(p); p.shell(9, k.lining, k.shade, axis=(270, 570, 380))
            q = k.S.part('tmp', False, side); D = cols(cap) if cap_rear is None else cap + cap_rear
            D = [[lerp(a_, b_, f) for f in (0, .5, 1)] for a_, b_ in D]
            for c in D[1:-1]: c[1] = (c[1][0] + 4, c[1][1] - 9 * max(-1, min(1, (570 - c[1][1]) / 120)), c[1][2] - 5)
            for i in range(len(D) - 1):
                for j in (0, 1): q.face([D[i][j], D[i][j+1], D[i+1][j+1], D[i+1][j]], capmat or k.side, ({1} if j == 0 else {3}) | ({0} if i and i not in k.folds2 and len(D)-1-i not in k.folds2 else set()) | ({2} if i < len(D) - 2 and i + 1 not in k.folds2 and len(D)-2-i not in k.folds2 else set()))
            k.calm(q); q.shell(8, k.lining, k.shade, axis=(270, 570, 420))
            k.merge(p, q); p.done(k.edge, 2.6, dull=k.dull)
    folds, folds2 = (3,), (1,)
    def merge(k, p, q):
        m = {}
        for v in q.bm.verts: m[v] = p.bm.verts.new(v.co)
        for f in q.bm.faces:
            name = q.slots[f.material_index]
            if name not in p.slots: p.slots.append(name)
            g = p.bm.faces.new([m[v] for v in f.verts]); g.material_index = p.slots.index(name)
        for src, dst in ((q.hard, p.hard), (q.edge, p.edge)):
            for e in src: dst.add(frozenset(m[v] for v in e))
        q.bm.free()
