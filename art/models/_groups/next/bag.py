"""R08 Rune bag. Units are the approved picture at 760 px: x right from the centre, z down, y back."""
import math, pathlib, sys
G = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(G/'magic')); import shapes
sys.path.insert(0, str(G/'shields')); from lib import Item, inset, interp
from mathutils.geometry import tessellate_polygon
from mathutils import Vector
N, Q = 16, .82
OUT = [(118,728),(236,717),(290,665),(302,590),(286,500),(248,415),(210,356),(224,336),(213,308),(232,266),(264,226),(262,212)]
IN = [(246,218),(212,262),(192,310),(176,350)]
FOLD = [(212,16),(308,11),(356,10),(415,8),(500,4),(590,0),(728,0)]

def ring(r, z, rim=0, f=1):
    P = []
    for t in range(N):
        a = t*math.tau/N; k = r+f*interp(FOLD, z)*(1 if t % 2 else -1)+(3*math.sin(3*a+1) if z > 360 else 0)
        P.append((k*math.sin(a), -Q*k*math.cos(a), z+rim*(13*math.cos(5*a+math.pi)+5*math.sin(2*a+.6))))
    return P

def dp(P, e):
    if len(P) < 3: return P
    a, b = P[0], P[-1]; L = math.dist(a, b)
    D = [abs((b[0]-a[0])*(p[1]-a[1])-(b[1]-a[1])*(p[0]-a[0]))/L if L else math.dist(a, p) for p in P]; i = max(range(len(P)), key=D.__getitem__)
    return [a, b] if D[i] <= e else dp(P[:i+1], e)[:-1]+dp(P[i:], e)

def tube(p, C, r, mat, n=6, caps=True, torus=False):
    """Round cord through the points C; r is a radius or one per point."""
    R = []; m = len(C); r = r if isinstance(r, list) else [r]*m; up = Vector((0, 1, 0)); last = None
    for i in range(m):
        d = Vector(C[(i+1) % m] if torus else C[min(i+1, m-1)])-Vector(C[i-1] if torus else C[max(i-1, 0)]); d.normalize()
        u = up.cross(d).normalized() if last is None else (last-d*last.dot(d)).normalized(); last = u; v = d.cross(u)
        R.append([tuple(Vector(C[i])+(u*math.cos(k*math.tau/n)+v*math.sin(k*math.tau/n))*r[i]) for k in range(n)])
    p.loft(R, mat, (mat, mat) if caps else (None, None), torus=torus)

def bag(tag):
    it = Item(tag, .24/696, (0, 0, 728))
    for n, c in {'Cloth': (108,83,74), 'Cloth rim': (130,102,92), 'Cloth fold': (96,74,67), 'Cloth inside': (58,45,41), 'Cord': (198,168,120), 'Cord end': (178,148,102),
                 'Rune stone': (112,107,108), 'Rune stone edge': (121,115,116), 'Glyph ice': (156,193,250), 'Glyph arcane': (212,155,226), 'Glyph fire': (255,174,102)}.items(): it.mat(n, c, .85)
    B = it.part('Bag'); rim = {266: .35, 226: 1, 212: 1, 218: 1, 262: .4}
    rings = [ring(r, z, rim.get(z, 0)) for r, z in OUT]+[ring(r, z, rim.get(z, 0)) for r, z in IN]
    B.loft(rings, ['Cloth']*5+['Cloth fold', 'Cloth', 'Cloth fold', 'Cloth', 'Cloth', 'Cloth rim', 'Cloth rim', 'Cloth inside', 'Cloth inside', 'Cloth inside'], ('Cloth', 'Cloth inside'))
    front = lambda x, z, o: -Q*math.sqrt(max(0, interp([(212,262),(266,232),(308,215),(336,222),(356,212),(415,248),(500,286),(590,300)], z)**2-x*x))-o
    P = lambda x, z, o: (x, front(x, z, o), z)
    C = it.part('Cord')
    for x in (-118, 122):
        c = Vector(P(x, 323, 9)); tilt = math.atan2(x, 190)
        tube(C, [tuple(c+Vector((26*math.cos(a)*math.cos(tilt), 26*math.cos(a)*math.sin(tilt), 26*math.sin(a)))) for a in (k*math.tau/9 for k in range(9))], 9, 'Cord', 5, False, True)
    K = it.part('Cord tie')
    tube(K, [P(-118,323,-6), P(-104,336,16), P(-64,350,19), P(-12,358,20), P(26,358,20)], 14, 'Cord')
    tube(K, [P(122,323,-6), P(110,336,16), P(80,350,19), P(46,357,20)], 14, 'Cord')
    for side, C2 in zip(('left', 'right'), ([(40,372,20),(56,410,19),(63,452,18),(64,480,18)], [(56,368,22),(92,402,19),(118,440,18),(128,470,18)])):
        L = [P(*c) for c in C2]; tube(it.part('Cord end '+side), L, 13, 'Cord'); a, b = Vector(L[-2]), Vector(L[-1]); d = (b-a).normalized()
        tube(it.part('Cord cap '+side), [tuple(b+d*s) for s in (-10, -4, 52, 58)], [20, 25, 25, 20], 'Cord end', 8)
    for side, x, t in (('left', 22, -.16), ('right', 48, .12)):
        c = Vector(P(x, 360, 22)); tube(it.part('Knot '+side), [tuple(c+Vector((t*s, 0, s))) for s in (-34, -22, 0, 22, 34)], [13, 20, 23, 20, 13], 'Cord', 7)
    for name, g, cx, top, w, low, y, k in (('Ice', 'R03', -152, 65, 160, 318, 2, 2.15), ('Arcane', 'R01', 2, 32, 212, 350, -98, 2.95), ('Fire', 'R02', 166, 80, 146, 318, 2, 2.25)):
        S = it.part(name+' stone'); h = low-top; mid = top+h*.56; pts = 14
        slim = lambda a, b: (a*(1-.42*min(1, max(0, (b-212)/60))), b)
        E = [(cx+w/2*math.sin(a)*(1 if abs(math.cos(a)) > .3 else 1.02), mid-(mid-top)*math.cos(a) if math.cos(a) > 0 else mid-(low-mid)*math.cos(a)) for a in (i*math.tau/pts for i in range(pts))]; E = [slim(*e) for e in E]
        r = lambda d, yy: [(a, yy, b) for a, b in inset(E, d)]; j = [4*math.sin(i*2.4+cx) for i in range(pts)]
        f = r(w*.1, y); S.loft([f, [(a, y+15+q, b) for (a, b), q in zip(E, j)], [(a, y+68+q, b) for (a, b), q in zip(E, j)], r(w*.13, y+88)], 'Rune stone edge', ('Rune stone', 'Rune stone edge'))
        gx, gz = (41.5, 42) if g == 'R01' else (39.3, 40.6) if g == 'R03' else (39.8, 41)
        zc = {'Ice': 147, 'Arcane': 143, 'Fire': 168}[name]; Y = it.part(name+' glyph')
        for part in shapes.GLYPH[g].values():
            L = part[0]; L = dp(L+L[:1], .95)[:-1]; L = [(cx+(a-gx)*k, zc+(b-gz)*k) for a, b in L]; mat = part[1]
            lo = [Y.v((a, y+4, b)) for a, b in L]; hi = [Y.v((a, y-5, b)) for a, b in L]; n = len(L)
            for i in range(n): Y.f([lo[i-1], lo[i], hi[i], hi[i-1]], mat)
            for t in tessellate_polygon([[Vector((a, b, 0)) for a, b in L]]): Y.f([hi[i] for i in t], mat); Y.f([lo[i] for i in t[::-1]], mat)
    it.save('R08 Rune bag')
