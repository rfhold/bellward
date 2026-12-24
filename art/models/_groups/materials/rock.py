"""U06 stone. Front points from views/0, rear points from views/2 (mirrored back to x), depth targets from views/1."""
from forge import *
I = Item('U06')
c = dict(a=(505, 350), b=(685, 457), c=(847, 421), d=(505, 665), e=(362, 641), f=(200, 572), g=(185, 493), h=(237, 435), k=(412, 826), m=(710, 758), n=(670, 832), q=(178, 738),
         r1=(342, 227), r2=(580, 175), r3=(825, 309), r5=(970, 595), r6=(965, 660), r7=(898, 780), r8=(808, 823), r9=(680, 845), r10=(450, 845), r11=(212, 827), r12=(130, 787), r13=(75, 700), r14=(50, 636), r15=(88, 497))
R = lambda u, z: (1024-u, z)
c |= dict(A=R(375, 387), B=R(545, 283), C=R(235, 420), G=R(868, 495), S=R(262, 728), Q=R(468, 618), T=R(625, 605), W=R(688, 783), X=R(345, 820), Y=R(660, 803), b1=R(360, 845), b2=R(650, 845))
front = ['r1 r2 a h', 'r2 r3 c b a', 'r15 r1 h g', 'a b d e f g h', 'r15 g f r14', 'r14 f e d k q', 'b c r5 m d', 'c r3 r5', 'd m n k', 'm r5 r6 r7 r8 r9 n', 'k n r9 r10', 'q k r10 r11 r12 r13 r14']
rear = ['r2 r1 B A C r3', 'B r1 G T Q A', 'C A Q S r5', 'Q T W Y X S', 'T G r15 r14 W', 'S X b1 r8 r7 r6 r5', 'W r14 r13 r12 r11 b2 Y', 'Y b2 b1 X', 'r1 r15 G', 'r3 C r5']
want = dict(a=-165, b=-215, c=-95, d=-272, e=-250, f=-170, g=-150, h=-135, k=-272, m=-262, n=-262, q=-150, r1=-10, r2=-50, r3=5, r5=30, r6=30, r7=25, r8=20, r9=-262, r10=-268, r11=0, r12=5, r13=5, r14=0, r15=0,
            A=150, B=90, C=75, G=110, S=255, Q=240, T=235, W=235, X=265, Y=262, b1=255, b2=250)
F = [f.split() for f in front + rear]
y0, _ = lift(c, F, {n: (v, 1) for n, v in want.items()}, .5)
X, err, moved = settle({n: (c[n][0], y0[n], c[n][1]) for n in c}, F, (1, .03, 1), 600); print('planarity', round(err, 1), 'moved', round(moved))
stone = I.mat('Stone', (156, 151, 148), .92)
P = I.part('Stone'); floor = 845
# cut the stone from one exact plane per measured facet, so each broad face stays a single flat plane
mid = np.mean(list(X.values()), 0); dual = [np.array((0, 0, 1/(floor - mid[2])))]
# undersides are too thin to fit, so each uses three well-spaced points; the two contact slivers are covered by the floor
UNDER = {'m r5 r6 r7 r8 r9 n': 'm r5 r8', 'q k r10 r11 r12 r13 r14': 'k r14 r11', 'S X b1 r8 r7 r6 r5': 'S r5 r8', 'W r14 r13 r12 r11 b2 Y': 'W r14 r11'}
for f in front + rear:
    if f in ('k n r9 r10', 'Y b2 b1 X'): continue
    Q = np.array([X[n] for n in UNDER.get(f, f).split()]) - mid; m = Q.mean(0); n = np.linalg.svd(Q - m)[2][2]; dual.append(n/(n @ m))
def hull(points):
    b = bmesh.new(); [b.verts.new(p) for p in points]; bmesh.ops.convex_hull(b, input=b.verts)
    return b
def cut_from(planes):
    """Solid bounded by the planes, as a closed mesh centred on mid (duality: hull of the plane points)."""
    D = hull(np.array(planes)*300); C = [np.linalg.solve(np.array([v.co for v in t.verts])/300, np.ones(3)) for t in D.faces]; D.free()
    b = bmesh.new(); [b.verts.new(p) for p in C]; bmesh.ops.remove_doubles(b, verts=b.verts, dist=16)
    h = hull([v.co.copy() for v in b.verts]); b.free()
    bmesh.ops.delete(h, geom=[v for v in h.verts if not v.link_faces], context='VERTS')
    bmesh.ops.dissolve_limit(h, angle_limit=math.radians(6), verts=h.verts, edges=h.edges)
    return h
def soften(planes, width, least):
    """Add one worn plane along every edge sharper than least degrees; sharper edges wear wider."""
    h = cut_from(planes); h.normal_update(); extra = []
    for e in h.edges:
        a, b = (f.normal for f in e.link_faces); t = a.angle(b)
        if t < math.radians(least): continue
        n = (a + b).normalized(); w = width(e, t); d = n.dot(e.verts[0].co) - w/2*math.tan(t/2); extra.append(np.array(n)/d)
    h.free(); return planes + extra
ground = -(floor - mid[2])   # planes live in x, y, z-down space relative to mid
wear = lambda e, t: (135 if all(v.co.z > -ground - 60 for v in e.verts) else 95)*min(1.2, math.degrees(t)/55)
dual = soften(dual, wear, 27)
h = cut_from(dual)
for v in h.verts: v.co = (v.co.x + mid[0], v.co.y + mid[1], -v.co.z - mid[2])
P.bm.free(); P.bm = h
V6 = W6 = 0
for f in h.faces:   # centre of mass, to confirm the stone rests on its base
    q = [v.co for v in f.verts]
    for i in range(1, len(q)-1):
        t = q[0].dot(q[i].cross(q[i+1])); V6 += t; W6 = W6 + (q[0]+q[i]+q[i+1])*t/4 if W6 else (q[0]+q[i]+q[i+1])*t/4
com = W6/V6; base = [v.co for v in h.verts if v.co.z < -floor + 1]
print('mass centre x, y', [round(v) for v in com[:2]], 'height', round(com.z + floor), 'base', [(round(v.x), round(v.y)) for v in base])
P.slot(stone); print('facets', len(P.bm.faces))
I.save('Stone', .30, 0)
