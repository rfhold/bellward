"""Necklace parts. World frame of cords.json (body mm) is moved so the back-of-neck point is the origin."""
from lib import *
CORDS = json.loads((HERE/'cords.json').read_text())
R = 8.0

class Neck(Item):
    def __init__(self, tag, name, tilt):
        super().__init__(tag, name); C = [Vector(c) for c in CORDS[tag]]
        self.back = C[0]; self.C = [c-C[0] for c in C]; self.tilt = tilt

    def cord(self, col, shade, m=7):
        P = self.part('Cord'); n = len(self.C); rings = []; mid = sum(self.C, Vector())/n
        cu, sh = self.mat('Cord', col, .9), self.mat('Cord shade', shade, .9)
        for i, c in enumerate(self.C):
            t = (self.C[(i+1) % n]-self.C[i-1]).normalized(); out = c-mid; out = (out-t*out.dot(t)).normalized(); b = t.cross(out)
            rings.append([c + (out*math.cos(a)+b*math.sin(a))*R for a in (k*math.tau/m+.22 for k in range(m))])
        P.loft(rings, lambda i, j: cu, torus=True)
        return P

    def at(self, x):
        """Front cord centre and tangent at a given x."""
        F = sorted((c for i, c in enumerate(self.C) if 7 <= i <= 21), key=lambda c: c.x)
        for a, b in zip(F, F[1:]):
            if a.x <= x <= b.x: return a.lerp(b, (x-a.x)/(b.x-a.x)), (b-a).normalized()

    def frame(self, x):
        """Axes at the cord: X along the cord, Z up and square to it."""
        c, t = self.at(x); z = (Vector((0, 0, 1))-t*t.z).normalized(); y = z.cross(t)
        return c, Matrix((t, y, z)).transposed().to_4x4()

    def collar(self, name, x, w, ro, mats, ri=R+.35, n=10, ends=.8, parent=None):
        """Bead or strap ring with a true hole around the cord."""
        c, M = self.frame(x); P = self.part(name, parent, c); P.M = M
        prof = [(-w/2, ri), (-w/2, ri+(ro-ri)*ends*.7), (-w*.28, ro), (w*.28, ro), (w/2, ri+(ro-ri)*ends*.7), (w/2, ri)]
        a, b, s = mats
        P.loft([[(u, r*math.sin(k*math.tau/n), r*math.cos(k*math.tau/n)) for u, r in prof] for k in range(n)], [b, a, a, a, b, s], torus=True)
        return P, c

    def link(self, c, wx, mats, depth, drop, t, n=10):
        """Long open link in the YZ plane: rounded over the cord above and the pendant below."""
        P = self.part('Bail', None, c, self.tilt); hy = depth/2-t/2; path = []
        for k in range(n):
            a = math.pi*k/(n/2-1) if k < n/2 else math.pi*(k-n/2)/(n/2-1)+math.pi
            path.append((hy*math.cos(a), (0 if k < n/2 else -drop) + hy*math.sin(a), math.cos(a), math.sin(a)))
        a, b, s = mats
        sec = [(-wx/2, -t/2), (-wx/2, t*.22), (-wx*.3, t/2), (wx*.3, t/2), (wx/2, t*.22), (wx/2, -t/2)]
        P.loft([[(x, y+ny*q, z+nz*q) for x, q in sec] for y, z, ny, nz in path], [b, a, a, a, b, s], torus=True)
        return P

def seed(P, top, L, a, b, mats, splay=0):
    """Almond seed hanging below the pivot with paired grooves front and back."""
    ang = [0, 27, 35, 43, 90, 137, 145, 153, 180, 207, 215, 223, 270, 317, 325, 333]; dip = [i in (2, 6, 10, 14) for i in range(16)]
    P.M = Matrix.Rotation(rad(splay), 4, 'Y')
    rows = [(.06, .3), (.2, .68), (.42, .99), (.6, .97), (.8, .62), (.93, .24)]
    ring = lambda u, k: [(a*k*(.9 if d else 1)*math.sin(rad(t)), -b*k*(.8 if d else 1)*math.cos(rad(t)), -top-L*u) for t, d in zip(ang, dip)]
    lit, body, deep = mats
    P.loft([[(0, 0, -top)]] + [ring(*r) for r in rows] + [[(0, 0, -top-L)]], lambda i, j: deep if j in (1, 2, 5, 6, 9, 10, 13, 14) else lit if j in (0, 15) else body)

def blade(P, rows, mats, t, ridge, M=None, rw=2.6, vw=1.5):
    """Leaf hanging along -Z. rows: (distance down, left half width, right half width, bend forward)."""
    P.M = M or Matrix(); rim, lit, dark, vein, back = mats; rings = []
    for d, l, r, f in rows:
        k = min(1, min(l, r)/9); w = min(rw, l*.35, r*.35); v = min(vw, l*.25, r*.25); h = ridge*k
        rings.append([(-l, -f, -d), (-l+w, -f-t*k, -d), (-v, -f-t*k-h, -d), (v, -f-t*k-h, -d), (r-w, -f-t*k, -d), (r, -f, -d), (r-w, -f+t*.8*k, -d), (0, -f+t*k, -d), (-l+w, -f+t*.8*k, -d)])
    P.loft(rings, [rim, lit, vein, dark, rim, back, back, back, back], (back, back))

def bell(P, top, H, r, mats, splay, n=12):
    """Hollow bell with a rolled lip and an open mouth, hanging along -Z."""
    P.M = Matrix.Rotation(rad(splay), 4, 'Y'); lit, body, lip, inside = mats
    rows = [(0, .22), (.06, .46), (.2, .68), (.42, .78), (.76, .86), (.80, 1), (.93, 1.02), (1, .93), (.985, .80), (.72, .72), (.3, .58), (.12, .3)]
    m = [lit, lit, body, body, lip, lip, lip, lip, inside, inside, inside]
    P.loft([[(0, 0, -top)]] + [ellipse(r*k, r*k, -top-H*u, n) for u, k in rows] + [[(0, 0, -top-H*.1)]], lambda i, j: lit if i == 0 else m[i-1] if i <= 11 else inside)

def vein(P, a, b, m, w=1.3, h=1.3):
    """Thin raised strip between two surface points."""
    a, b = Vector(a), Vector(b); s = (b-a).normalized().cross(Vector((0, 1, 0))).normalized()
    P.loft([[p+s*w*k+Vector((0, 1.2, 0)), p-s*w*k+Vector((0, 1.2, 0)), p-Vector((0, h*k, 0))] for p, k in ((a, 1), (b, .45))], m, (m, m))

GOLD = dict(lit=(212, 166, 100), body=(196, 148, 86), deep=(158, 113, 65), edge=(174, 126, 70))
def golds(I): return [I.mat('Gold '+k, c) for k, c in GOLD.items()]
def leaves(I): return [I.mat(n, c) for n, c in (('Leaf rim', (150, 157, 110)), ('Leaf light', (130, 137, 92)), ('Leaf shade', (114, 121, 79)), ('Leaf vein', (164, 169, 122)), ('Leaf back', (92, 99, 63)))]
TILT = json.loads((HERE/'tilts.json').read_text()) if (HERE/'tilts.json').exists() else {}
CORD = (150, 96, 76)
