"""Shared pieces of the Oath Ring: worn sandstone, striped cloth and bowls of fire.
The ring has twelve sides. One side is 6.43 m wide 12 m from the middle, where the seats begin."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'town-parts'))
from town import *

colors = dict(colors, Stone=(172, 124, 98), Lit=(204, 156, 120), Dark=(130, 88, 74), Joint=(104, 70, 64), Gilt=(214, 166, 74), Sand=(212, 172, 132),
              **{'glow fire': (255, 150, 60)})
T = math.tan(math.pi/12)


def slab(r0, r1, z0, z1, m='Stone', top='Lit', a=-1., b=1., gap=.02):
    """A piece of a side from r0 to r1 metres off the middle of the ring; the middle lies toward -Y,
    and y 0 is 14 m from it. `a` and `b` say how much of the side, from -1 to 1."""
    def p(r, k, z): return vec(r*T*k+(gap if k == a else -gap), r-14, z)
    V = [p(r0, a, z0), p(r0, b, z0), p(r1, b, z0), p(r1, a, z0), p(r0, a, z1), p(r0, b, z1), p(r1, b, z1), p(r1, a, z1)]
    F = [((3, 2, 1, 0), 'Dark'), ((4, 5, 6, 7), top), ((0, 1, 5, 4), m), ((1, 2, 6, 5), m), ((2, 3, 7, 6), m), ((3, 0, 4, 7), m)]
    return Solid.mesh(V, F)


STEPS = [(12., 13., .5), (13., 14., .95), (14., 15., 1.4)]


def seats(t, stairs=False):
    rows = []
    for i, (r0, r1, z) in enumerate(STEPS):
        n = 4+i % 2
        cuts = [-1+2*k/n for k in range(n+1)]
        for k in range(n):
            if stairs and abs(cuts[k]+cuts[k+1]) < .01: pass
            rows.append(slab(r0, r1, -.2, z+R.uniform(-.012, .012), R.choice(('Stone', 'Stone', 'Dark')), R.choice(('Lit', 'Lit', 'Stone')), cuts[k], cuts[k+1]))
    t.add('full/rows', rows)
    if stairs:
        t.add('full/stairs', [Solid.box((1.1, .5, z), 'Lit', (0, -2.1+k*.5, .02)) for k, z in enumerate((.26, .74, .98, 1.2, 1.44, 1.62))])
    n = 5
    t.add('full/wall', [slab(15., 15.75, -.2, 1.95+R.uniform(-.03, .03), R.choice(('Stone', 'Dark')), 'Stone', -1+2*k/n, -1+2*(k+1)/n) for k in range(n)])
    t.add('full/cap', [slab(14.92, 15.85, 1.99, 2.16, 'Lit', 'Lit', -1+2*k/4, -1+2*(k+1)/4) for k in range(4)])
    rugs = [('Red', -2.1, -1.45, .5), ('Blue', 1.7, -.5, .95), ('Cream', -.9, .5, 1.4)]
    t.add('full/cushions', [Solid.loft([[vec(x+a*.3*k, y+b*.24*k, z+h) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for h, k in ((.0, .85), (.07, 1.), (.15, .7))], m, cap1=m) for m, x, y, z in (rugs if not stairs else rugs[:1])])


def cover(t, names):
    """Cloth over the seats on four poles."""
    poles = [tube([(s*x, y, .4), (s*x, y, h)], [.09, .075], 'Beam', 7) for s in (-1, 1) for x, y, h in ((2.9, -1.0, 3.5), (3.75, 1.35, 4.5))]
    knobs = [lump(R, (.24, .24, .24), 8, 'Brass').moved(s*x, y, h+.08) for s in (-1, 1) for x, y, h in ((2.9, -1.0, 3.5), (3.75, 1.35, 4.5))]
    t.add('full/poles', poles+knobs)
    n, rows, out = 9, 5, []
    def p(i, k):
        u, v = i/n*2-1, k/(rows-1)
        x = u*(2.9+.85*v)
        return vec(x, -1.05+2.4*v, 3.42+v*1.0-.34*(1-u*u)*(1-.5*abs(v-.5))-.18*math.sin(math.pi*v))
    for i in range(n):
        top = [p(i+d, k) for k in range(rows) for d in (0, 1)]
        V = top+[q-vec(0, 0, .05) for q in top]
        m = len(top)
        F = [(2*k, 2*k+1, 2*k+3, 2*k+2) for k in range(rows-1)]+[(m+2*k+2, m+2*k+3, m+2*k+1, m+2*k) for k in range(rows-1)]
        F += [(2*k+2, m+2*k+2, m+2*k, 2*k) for k in range(rows-1)]+[(2*k+1, m+2*k+1, m+2*k+3, 2*k+3) for k in range(rows-1)]
        F += [(1, 0, m, m+1), (m-2, m-1, 2*m-1, 2*m-2)]
        out.append(Solid.mesh(V, F, names[min(i, n-1-i) % len(names)]))
    t.add('full/cloth', out)


def banner(x, y, z, w=.8, h=2.1, m='Red'):
    """Cloth with a gilt ring, seen from -Y."""
    P = [vec(x-w/2, y, z), vec(x+w/2, y, z), vec(x+w/2, y, z-h*.84), vec(x, y, z-h), vec(x-w/2, y, z-h*.84)]
    V = P+[p+vec(0, .05, 0) for p in P]
    mark = [Solid.box((.1, .04, .1), 'Gilt', (x+math.cos(k*math.tau/8)*w*.26, y-.03, z-h*.42+math.sin(k*math.tau/8)*w*.26)) for k in range(8)]
    return [Solid.mesh(V, [(4, 3, 2, 1, 0), (5, 6, 7, 8, 9)]+[(k, (k+1) % 5, 5+(k+1) % 5, 5+k) for k in range(5)], m),
            beam((x-w*.65, y, z+.03), (x+w*.65, y, z+.03), .09, .09, 'Beam')]+mark


def fire(x, y, z, k=1.):
    """A bowl of fire: bowl and rim, then coals and flames."""
    bowl = Solid.loft([[vec(x+math.cos(a*math.tau/12)*r*k, y+math.sin(a*math.tau/12)*r*k, z+h*k) for a in range(12)] for r, h in ((.24, 0), (.46, .14), (.56, .36), (.48, .36), (.36, .26))], 'Iron', cap0='Iron', cap1='glow fire')
    out = []
    for a, r, h, lean in ((0, 0, .85, .06), (1.2, .2, .55, .1), (2.9, .22, .62, -.08), (4.5, .2, .48, .05), (5.5, .24, .4, -.04)):
        bx, by = x+math.cos(a)*r*k, y+math.sin(a)*r*k
        out.append(Solid.loft([[vec(bx+math.cos(c*math.tau/5+a)*q*k+lean*s, by+math.sin(c*math.tau/5+a)*q*k, z+(.26+h*s)*k) for c in range(5)] for q, s in ((.12, 0), (.15, .3), (.08, .65))]+[[vec(bx+lean*1.6, by, z+(.26+h)*k)]], 'glow fire' if r else 'glow lamp', cap0='glow fire'))
    return [bowl], out
