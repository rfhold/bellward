"""Book family. Frame: pixels, 920 tall, z down from the top edge, y 0 on the front cover face."""
from lib import *

class Book:
    def __init__(b, tag, height, x0, z0, zh, spine, hinge, right, D, TC, corner, cols):
        """spine, hinge, right are icon columns; x0/z0/zh place the icon in the frame."""
        b.K = 920/zh; b.fx = lambda x: (x-x0)*b.K; b.fz = lambda z: (z-z0)*b.K
        b.p = lambda q: (b.fx(q[0]), b.fz(q[1]))
        b.xs, b.xh, b.xr, b.D, b.TC, b.c = b.fx(spine), b.fx(hinge), b.fx(right), D, TC, corner
        b.I = I = Item(tag, height/920, ((b.xh+b.xr)/2, D, 660))
        for n, c in cols.items(): I.mat(n, c, .85)
        I.mat('Brass', (194, 146, 84), .6); I.mat('Brass edge', (220, 180, 120), .55); I.mat('Brass deep', (132, 92, 50), .7)
        I.mat('Page', (228, 211, 182), .9); I.mat('Page shade', (212, 195, 165), .9)
        b.fp, b.bp = (b.xh, 0, 460), (b.xh, D, 460)
        b.covers(); b.spine(); b.pages()

    def side(b, front):
        """Depth mapping, parent and pivot for either cover."""
        return ((lambda y: y), 'Front cover', b.fp) if front else ((lambda y: b.D-y), 'Back cover', b.bp)

    def covers(b):
        c, xh, xr = b.c, b.xh+1, b.xr
        O = [(xh, 0), (xr-c, 0), (xr-c*.32, c*.32), (xr, c), (xr, 920-c), (xr-c*.32, 920-c*.32), (xr-c, 920), (xh, 920)]
        def ring(d, y, h):
            q = inset(O, d); q[0], q[-1] = (xh+h, q[0][1]), (xh+h, q[-1][1])
            return [(x, y, z) for x, z in q]
        for front in (True, False):
            Y, name, piv = b.side(front); P = b.I.part(name, None, piv)
            P.loft([ring(3, Y(b.TC), 0), ring(0, Y(b.TC-5), 0), ring(0, Y(15), 0), ring(5, Y(6), 3), ring(18, Y(0), 9)],
                   ['Cover', 'Cover', 'Cover edge', 'Cover'], ('Cover', 'Cover'))

    def spine(b):
        xs, xh, D = b.xs, b.xh, b.D; e = min(46, D*.2); g = min(38, (xh-xs)*.24)
        plan = [(xh, 5), (xh-g, -7), (xs+e, -7), (xs, e*.8), (xs, D-e*.8), (xs+e, D+7), (xh-g, D+7), (xh, D-5)]
        def ring(z, d):
            return [(x + (d if x < xh-g-1 else 0), y + d*.55*(1 if y < D/2 else -1) * (0 if x > xh-1 else 1), z) for x, y in plan]
        P = b.I.part('Spine')
        P.loft([ring(-3, 44), ring(8, 20), ring(50, 0), ring(870, 0), ring(912, 20), ring(923, 44)], 'Spine', ('Spine', 'Spine'))
        for f in P.bm.faces:
            f.normal_update()

    def pages(b):
        x0, x1, a, z = b.xh-14, b.xr-20, b.TC+1, b.D-b.TC-1; w = z-a
        fore = [(x1-(7 if t in (0, 7) else 2*(t % 2)), a+w*t/7) for t in range(8)]
        plan = [(x0, a)] + fore + [(x0, z)]
        P = b.I.part('Page block')
        r = lambda zz, d: [(x-(d if x > x0 else 0), y, zz) for x, y in plan]
        cm = [None] + ['Page' if t % 2 else 'Page shade' for t in range(7)] + [None, None]
        P.loft([r(40, 7), r(50, 0), r(870, 0), r(880, 7)], 'Page', ('Page shade', 'Page shade'), colmat=cm)

    def bands(b, spans, right, h=13):
        """Double brass bands wrapped round the spine: spans are icon (top, split, bottom) rows."""
        xs, D = b.xs, b.D; e = min(46, D*.2); xe = b.fx(right)
        path = [((xe, -4), (0, -1)), ((b.xh-20, -7), (0, -1)), ((xs+e, -7), (-.35, -1)), ((xs, e*.8), (-1, -.35)),
                ((xs, D-e*.8), (-1, .35)), ((xs+e, D+7), (-.35, 1)), ((b.xh-20, D+7), (0, 1)), ((xe, D+4), (0, 1))]
        P = b.I.part('Spine bands')
        for t, s, u in spans:
            t, s, u = b.fz(t), b.fz(s), b.fz(u)
            sec = [(-8, t), (h-6, t), (h, t+8), (h, s-10), (h-8, s-4), (h-8, s+4), (h, s+10), (h, u-8), (h-6, u), (-8, u)]
            rings = [[(p[0]+n[0]*o, p[1]+n[1]*o, z) for o, z in sec] for p, n in path]
            P.loft(rings, 'Brass', ('Brass', 'Brass'),
                   colmat=['Brass', 'Brass edge', 'Brass', 'Brass deep', 'Brass deep', 'Brass edge', 'Brass', 'Brass deep', 'Brass deep', 'Brass'])

    def corners(b, w, h):
        base = [(1, 0), (.24, 0), (.07, .07), (0, .24), (0, 1), (.15, .95), (.28, .78), (.38, .5), (.64, .4), (.82, .24)]
        for front in (True, False):
            Y, name, piv = b.side(front); P = b.I.part(name.split()[0] + ' corners', name, piv)
            for top in (True, False):
                q = [(b.xr+5-u*w*b.K, -5+v*h*b.K if top else 925-v*h*b.K) for u, v in base]
                rg = lambda d, y: [(x, Y(y), z) for x, z in inset(q, d)]
                P.loft([rg(0, b.TC-1), rg(0, 4), rg(3, -1), rg(10, -9)], ['Brass', 'Brass edge', 'Brass'], ('Brass', 'Brass'))

    def leaf(b, P, tip, base, ridge, L, R, light, deep, edge, lo=-5, hi=-17, width=4):
        """Folded leaf: raised midrib, thin edges, closed underside sunk in the cover."""
        n = len(ridge); v = lambda q, y: P.v((*b.p(q)[:1], y, b.p(q)[1]))
        T, B, Tb, Bb = v(tip, lo-1), v(base, lo-2), v(tip, 4), v(base, 4)
        M = [v(q, hi if 0 < i < n-1 or n < 3 else (hi+lo)/2-1) for i, q in enumerate(ridge)]
        ls, rs = [v(q, lo) for q in L], [v(q, lo) for q in R]
        lb, rb = [v(q, 4) for q in L], [v(q, 4) for q in R]
        for S, Sb, m in ((ls, lb, light), (rs, rb, deep)):
            P.f([T, M[0], S[0]], m); P.f([B, S[-1], M[-1]], m); P.f([T, S[0], Sb[0], Tb], edge); P.f([B, Bb, Sb[-1], S[-1]], edge)
            for i in range(n-1): P.f([M[i], M[i+1], S[i+1], S[i]], m); P.f([S[i], S[i+1], Sb[i+1], Sb[i]], edge)
        P.f([Tb] + lb + [Bb] + rb[::-1], deep)
        rib = [T] + M + [B]
        P.ridges.append(([P.bm.edges.get(e) for e in zip(rib, rib[1:])], width, edge))
