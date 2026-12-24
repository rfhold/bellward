"""G04 Travel book, on the book frame of the shields group. Points are measured on the approved picture at 760 px."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'shields'))
from books import *

class Travel(Book):
    def covers(b):
        b.I.o = ((b.xs+b.fx(706))/2, b.D/2, 920); t = 20; b.rf, b.rb, b.bf = b.xr, b.fx(706), b.fz(657)
        eight = lambda x0, x1, z0, z1, a, c: [(x0, z0+a), (x0+a, z0), (x1-c, z0), (x1, z0+c), (x1, z1-c), (x1-c, z1), (x0+a, z1), (x0, z1-a)]
        for front in (True, False):
            Y, name, piv = b.side(front); P = b.I.part(name, None, piv)
            O = eight(b.xh+1, b.rf if front else b.rb, 0, b.bf if front else 920, 11, 34)
            r = lambda q, y: [(x, Y(y), z) for x, z in q]
            rings = [r(inset(O, 3), b.TC), r(O, b.TC-6), r(O, 13), r(inset(O, 6), 4), r(inset(O, 15), 0)]
            mats = ['Cover', 'Cover', 'Cover edge', 'Cover edge']
            Q = eight(b.fx(214), O[3][0]-b.K*46, b.fz(73), O[5][1]-b.K*46, t*b.K, t*b.K)
            rings += [r(Q, 0), r(inset(Q, 5), 6), r(inset(Q, 11), 0)]; mats += ['Cover', 'Cover line', 'Cover edge']
            P.loft(rings, mats, ('Cover', 'Cover'))
    def pages(b):
        x0, x1, a, z = b.xh-14, b.fx(696), b.TC+1, b.D-b.TC-1; w = z-a; n = 5
        fore = [(x1-(10 if t in (0, n) else 3*(t % 2)), a+w*t/n) for t in range(n+1)]
        plan = [(x0, a)]+fore+[(x0, z)]; P = b.I.part('Page block')
        r = lambda zz, d: [(x-(d if x > x0 else 0), y, zz) for x, y in plan]
        P.loft([r(18, 8), r(30, 0), r(b.fz(704), 0), r(b.fz(714), 8)], 'Page', ('Page shade', 'Page shade'),
               colmat=[None]+['Page' if t % 2 else 'Page shade' for t in range(n)]+[None, None])
    def straps(b):
        xs, D = b.xs, b.D; e = min(46, D*.2); xe, h = b.fx(206), 15
        path = [((xe, -3), (0, -1)), ((b.xh-20, -7), (0, -1)), ((xs+e, -7), (-.35, -1)), ((xs, e*.8), (-1, -.35)), ((xs, D-e*.8), (-1, .35)), ((xs+e, D+7), (-.35, 1)), ((b.xh-20, D+7), (0, 1)), ((xe, D+3), (0, 1))]
        P = b.I.part('Spine bands')
        for t, u in ((b.fz(162), b.fz(245)), (b.fz(423), b.fz(508))):
            sec = [(-8, t), (h-5, t), (h, t+9), (h, u-9), (h-5, u), (-8, u)]
            P.loft([[(p[0]+n[0]*o, p[1]+n[1]*o, z) for o, z in sec] for p, n in path], 'Strap', ('Strap', 'Strap'), colmat=['Strap edge', 'Strap edge', 'Strap', 'Strap deep', 'Strap deep', 'Strap'])
        S = b.I.part('Clasp strap', 'Front cover', b.fp); m, w = b.fz(345), b.K*62; X = b.fx
        st = [((X(478), -14), (X(478), 5), .55), ((X(490), -17), (X(490), 5), .84), ((X(512), -18), (X(512), 5), 1), ((X(664), -18), (X(660), 5), 1), ((X(696), -4), (X(678), 14), 1), ((X(709), 24), (X(698), 34), 1),
              ((X(709), D-20), (X(698), D-26), 1), ((X(702), D+10), (X(696), D-4), 1), ((X(640), D+14), (X(640), D-5), 1)]
        rings = []
        for o, n, k in st:
            q = lerp(o, n, 6/math.dist(o, n)); z0, z1 = m-w*k, m+w*k; rings.append([(*n, z1), (*n, z0), (*q, z0), (*o, z0+8), (*o, z1-8), (*q, z1)])
        S.loft(rings, 'Strap', ('Strap edge', 'Strap deep'), colmat=[None, None, 'Strap edge', None, 'Strap deep', None])

def travel(tag):
    b = Travel(tag, .39, 62, 33, 695, 62, 192, 668, 312, 44, 34, {'Page': (236,212,176), 'Page shade': (218,192,154), 'Cover': (104,64,53), 'Cover edge': (131,84,70), 'Cover line': (70,42,36), 'Spine': (112,72,63), 'Strap': (184,134,88), 'Strap edge': (208,160,112), 'Strap deep': (134,92,58)})
    b.straps(); b.I.save('G04 Travel book')
