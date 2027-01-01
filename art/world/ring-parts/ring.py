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
    and y 0 is 14 m from it. `a` and `b` say how much of the side, from -1 to 1. Its upper edges are worn."""
    c = min(.05, (z1-z0)*.2); q = R.uniform(.94, 1.06)
    def row(z, d):
        def p(r, k, s): return vec(r*T*k+s*(gap+d), r-14, z)
        return [p(r0+d, a, 1), p(r0+d, b, -1), p(r1-d, b, -1), p(r1-d, a, 1)]
    return Solid.loft([row(z0, 0), row(z1-c, 0), row(z1, c)], lambda i, k: tone(top, 1.12) if i else tone(m, q), 'Dark', tone(top, q))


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
    t.add('full/cushions', [Solid.loft([[vec(x+a*.3*k, y+b*.24*k, z+h) for a, b in ((-1, -1), (0, -.9), (1, -1), (.9, 0), (1, 1), (0, .9), (-1, 1), (-.9, 0))] for h, k in ((.02, .8), (.08, 1.), (.15, .8), (.19, .35))], lambda i, k, m=m: tone(m, (.8, 1., 1.12)[i]), cap1=tone(m, 1.06)) for m, x, y, z in (rugs if not stairs else rugs[:1])])


def cover(t, names):
    """Cloth over the seats on four poles."""
    poles = [tube([(s*x, y, .4), (s*x, y, h)], [.09, .075], 'Beam', 7) for s in (-1, 1) for x, y, h in ((2.9, -1.0, 3.5), (3.75, 1.35, 4.5))]
    knobs = [lump(R, (.24, .24, .24), 8, 'Brass').moved(s*x, y, h+.08) for s in (-1, 1) for x, y, h in ((2.9, -1.0, 3.5), (3.75, 1.35, 4.5))]
    t.add('full/poles', poles+knobs)
    n, rows, out = 9, 7, []
    def p(i, k):
        u, v = i/n*2-1, k/(rows-1)
        x = u*(2.9+.85*v)
        return vec(x, -1.05+2.4*v-.1*(1-u*u)*(1-2*v), 3.42+v*1.0-.36*(1-u*u)*(1-.5*abs(v-.5))-.2*math.sin(math.pi*v)+.03*math.sin(i*2.1+v*5))
    for i in range(n):
        top = [p(i+d, k) for k in range(rows) for d in (0, 1)]
        V = top+[q-vec(0, 0, .05) for q in top]
        m = len(top)
        F = [(2*k, 2*k+1, 2*k+3, 2*k+2) for k in range(rows-1)]+[(m+2*k+2, m+2*k+3, m+2*k+1, m+2*k) for k in range(rows-1)]
        F += [(2*k+2, m+2*k+2, m+2*k, 2*k) for k in range(rows-1)]+[(2*k+1, m+2*k+1, m+2*k+3, 2*k+3) for k in range(rows-1)]
        F += [(1, 0, m, m+1), (m-2, m-1, 2*m-1, 2*m-2)]
        name = names[min(i, n-1-i) % len(names)]
        out.append(Solid.mesh(V, F, name))
        def flap(u, v, i=i): return p(i+.015+.97*u, 0)+vec(0, -.02-.03*v, -.04-.3*v*(.5+.5*math.sin(math.pi*u)))
        out.append(sheet(lambda u, v: flap(u, (0, .76, 1.)[round(v*2)]), 4, 2, lambda a, b, name=name: tone('Gilt' if b else name, .92), .03))
    t.add('full/cloth', out)
    # Ropes that hold the poles, and their windings.
    ends = [((s*2.9, -1.0, 3.42), (s*3.25, -1.75, .6)) for s in (-1, 1)]+[((s*3.75, 1.35, 4.4), (s*3.95, 1.8, 2.1)) for s in (-1, 1)]
    t.add('full/ropes', [rope([a, Vector(a).lerp(Vector(b), .5)-vec(0, 0, .08), b], .022, 'Rope') for a, b in ends]+[w for s in (-1, 1) for x, y, h in ((2.9, -1.0, 3.2), (3.75, 1.35, 4.2)) for w in wound((s*x, y, h), (s*x, y, h+.2), .095, 'Rope', 3, .06)])


def oath(x, y, z, r, thick=.05):
    """The gilt ring of the oath, seen from -Y."""
    n = 14
    return Solid.mesh([vec(x+math.cos(k*math.tau/n)*(r+thick*math.cos(q)), y+thick*.7*math.sin(q), z+math.sin(k*math.tau/n)*(r+thick*math.cos(q))) for k in range(n) for q in (.8, 2.4, 3.9, 5.5)],
                      [((k*4+j, k*4+(j+1) % 4, (k+1) % n*4+(j+1) % 4, (k+1) % n*4+j), tone('Gilt', (1., .9, 1., 1.15)[j])) for k in range(n) for j in range(4)])


def banner(x, y, z, w=.8, h=2.1, m='Red'):
    """Cloth with a gilt ring, seen from -Y."""
    return drape(R, x, y-.03, z, w, h, m)+[oath(x, y-.12, z-h*.42, w*.26, .035)]


def fire(x, y, z, k=1.):
    """A bowl of fire: bowl and rim, then coals and flames."""
    bowl = Solid.loft([[vec(x+math.cos(a*math.tau/12)*r*k, y+math.sin(a*math.tau/12)*r*k, z+h*k) for a in range(12)] for r, h in ((.24, 0), (.46, .14), (.56, .36), (.48, .36), (.36, .26))], 'Iron', cap0='Iron', cap1='glow fire')
    out = [lump(R, (.2*k, .18*k, .14*k), 7, ('Dark', 'glow fire')[i % 2]).moved(x+math.cos(i*1.25)*.24*k, y+math.sin(i*1.25)*.24*k, z+.35*k) for i in range(5)]
    for a, r, h in ((0, 0, 1.25), (1.2, .2, .8), (3.4, .2, .7), (5.2, .19, .6)): out += flame(x+math.cos(a)*r*k, y+math.sin(a)*r*k, z+.3*k, h*k)
    return [bowl], out
