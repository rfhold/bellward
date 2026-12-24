"""M04 steel boots: hollow faceted boot with turned cuff, instep strap into heel counter, toe cap, separate sole and heel."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/greaves'))
from forge import *
from mathutils import Vector
S = Scene('M04', .00042, 655, 972, 1.08)
M = S.mat('Steel boot', (134, 131, 132), .72); BD = S.mat('Steel boot plate', (146, 143, 144), .7); ED = S.mat('Steel boot edge', (178, 175, 174), .6)
DK = S.mat('Steel shade', (78, 77, 79), .84); IN = S.mat('Steel lining', (62, 63, 68), .9); SO = S.mat('Steel sole', (116, 113, 114), .8)

F = curve((222,488),(300,496),(480,507),(600,503),(625,498),(690,440),(720,402),(742,358),(765,288),(800,222),(845,182),(897,172))
B = curve((222,830),(480,782),(640,776),(740,782),(897,794))
H = curve((222,150),(300,140),(480,118),(620,122),(700,134),(745,146),(800,156),(850,162),(897,162))
T = curve((600,0),(700,.45),(760,.9),(800,1))           # 0 shaft plan, 1 foot plan
SH = [(0,0),(.09,.50),(.27,.90),(.52,1),(.76,.86),(.94,.50),(1,0)]
FT = [(0,0),(.055,.58),(.20,.94),(.40,1),(.66,.80),(.93,.58),(1,0)]
import bisect
def shape(P, i):
    k = min(int(i), 5); u = i - k; return lerp(P[k], P[k+1], u)
def surf(i, z, out=0):
    """Boot surface at plan station i (0 front keel .. 6 heel), offset outward."""
    def f(i, z):
        a, b = shape(SH, i), shape(FT, i); t = T(z); s, w = a[0]+(b[0]-a[0])*t, a[1]+(b[1]-a[1])*t
        return Vector((H(z)*w, F(z)+(B(z)-F(z))*s, z))
    p = f(i, z)
    if not out: return tuple(p)
    i0, i1 = max(i-.3, 0), min(i+.3, 6); n = (f(i1, z)-f(i0, z)).cross(f(i, z+6)-f(i, z-6)).normalized()
    if i == 0 or i == 6: n.x = 0; n.normalize()
    c = Vector((0, (F(z)+B(z))/2, z))
    if n.dot(p - c) < 0: n = -n
    q = p + n*out
    if i in (0, 6): q.x = 0
    return tuple(q)
Z = [897,848,804,768,742,712,672,622,480,300]
ring_ = lambda z, o=0: [surf(i, z, o) for i in range(7)]
def cuff(dx, yf, yr, z): return [(dx*w, yf+(yr-yf)*s, z) for s, w in SH]
def inn(z, fx=.87, d=11):
    q = ring_(z); y0, y1 = q[0][1], q[-1][1]; c = (y0+y1)/2; k = 1 - 2*d/(y1-y0); return [(x*fx, c+(y-c)*k, z) for x, y, z in q]
inner = [cuff(142,500,816,56), cuff(134,508,812,220), inn(480), inn(622), inn(700, .85, 14), inn(742, .85, 16), inn(800, .88, 16), inn(880, .88, 18)]
R = [ring_(z) for z in Z] + [cuff(152,485,832,224), cuff(178,454,866,206), cuff(179,454,866,84), cuff(167,466,854,55)] + inner
b = S.part('Boot'); mats = [M]*9 + [M, DK, BD, BD, BD] + [IN]*7
nZ = len(Z)
b.lathe(R, mats, rows=(nZ,nZ+3,nZ+4), lit=(nZ+1,nZ+2), ribs=(0,1,2,4,5,6), lit_ribs=(0,))
for i in range(6):   # sole-side cap and inner floor, fanned across the centre line
    pass
b.face(R[0], M, {len(R[0])-1}, range(7)); b.face(R[-1], IN, {len(R[0])-1}, range(7))
b.done(ED, 2.2, dull=(DK, IN))

def patch(name, G, mat, out=9, sink=7, crease=()):
    p = S.part(name); o = [[surf(i, z, out) for i, z in c] for c in G]; n = [[surf(i, z, -sink) for i, z in c] for c in G]
    p.wall(o, n, mat, DK, mat, creases=crease); p.done(ED, 2.2, dull=(DK,))
def st(y, z):
    """Station whose side position is y at height z."""
    lo, hi = 0, 6
    for _ in range(30):
        m = (lo+hi)/2
        if surf(m, z)[1] < y: lo = m
        else: hi = m
    return round(m, 3) if m > .01 else 0
def band(t): return [(st(499+165*t, 618+124*t) if t else 0, 618+124*t), (st(469+163*t, 654+122*t) if t else 0, 654+122*t), (st(438+162*t, 690+120*t) if t else 0, 690+120*t)]
patch('Instep strap', [band(t) for t in (0,.12,.28,.46,.64,.82,1.06)], BD, 12)
fr = curve((744,662),(800,612),(846,598),(894,596)); ZH = (744, 796, 846, 894)
E0 = [st(fr(z), z) for z in ZH]
patch('Heel counter', [[(e+(5-e)*k if k <= 1 else 6, z) for e, z in zip(E0, ZH)] for k in (0,.5,1,2)], M, 9, crease=(1,2))
seam = curve((752,350),(772,378),(800,408),(846,442),(894,466)); ZT = (752,772,800,846,894)
patch('Toe cap', [[(st(seam(z), z)*k/5, z) for z in ZT] for k in range(6)], BD, 15)

def plan(o, z, y0=None, y1=None):
    r = [];
    for k, (s, w) in enumerate(FT):
        y = 172-o + (794-172+2*o)*s; r.append((w*(162+o), y, z(y) if callable(z) else z))
    return r
arch = lambda y: 972 if y < 470 else 972 - 34*min(1, (y-470)/110)
s = S.part('Sole'); A = [plan(4,893), plan(12,902), plan(13,lambda y: arch(y)-10), plan(6,arch)]
s.lathe(A, [SO]*3, rows=(), lit=(1,2), ribs=()); s.face(A[0], SO, {6}, range(7)); s.face(A[-1], DK, {6}, range(7)); s.done(ED, 2, dull=(DK,))
h = S.part('Heel'); D = [(0,600),(118,600),(136,640),(138,700),(104,790),(0,808)]
A = [[(x, y, z) for x, y in D] for z in (930, 964)] + [[(x*.96, 704+(y-704)*.96, 972) for x, y in D]]
h.lathe(A, [SO]*2, lit=(1,), ribs=range(6)); h.face(A[0], SO, {5}, range(6)); h.face(A[-1], DK, {5}, range(6)); h.done(ED, 2, dull=(DK,))
S.finish(.11)
