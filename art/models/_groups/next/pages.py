"""Torn spell pages. Units are picture pixels (384 px frame): x right, z down, y back."""
import json, math, pathlib, random, sys
import bpy
from mathutils import Vector
from mathutils.geometry import delaunay_2d_cdt, tessellate_polygon
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/'magic')); sys.path.insert(0, str(HERE))
from magic import Item, NAMES, inset, area
from symbols import SYMBOL
TRACE = json.loads((HERE/'traces.json').read_text())
NAMES.update(X01='Inferno page', X02='Strike page', X03='Dome page', X04='Revive page', X05='Vortex page', X06='Lance page')
LIGHT, TAN = ((226,190,138), (196,157,111), (238,212,172)), ((206,167,123), (178,136,95), (224,190,148))
PAPER = dict(X01=LIGHT, X02=TAN, X03=LIGHT, X04=TAN, X05=LIGHT, X06=TAN)
INK = {'Ink fire': (232,140,72), 'Ink storm': (124,170,212), 'Ink gold': (222,170,62), 'Ink gold deep': (182,136,54), 'Ink gold pale': (216,170,84), 'Dome glass': (240,210,156), 'Ink gold light': (248,232,180),
       'Ink life': (168,190,116), 'Ink wind': (152,164,210), 'Ink ice': (178,208,226), 'Ink ice deep': (146,182,208)}
THICK = 11

def wave(tag):
    k = int(tag[2])
    return lambda x, z: 5.5*math.sin((x+38*k)/62+z/190) + 4.5*math.sin((z-27*k)/78-x/260)

def widths(P):
    """Distance from each corner to the far side of the shape, along the inward bisector."""
    out = []; Q = inset(P, .01)
    for i, p in enumerate(P):
        d = (Q[i][0]-p[0], Q[i][1]-p[1]); l = math.hypot(*d); d = (d[0]/l, d[1]/l); best = 1e9
        for j in range(len(P)):
            a, b = P[j], P[(j+1) % len(P)]
            if i in (j, (j+1) % len(P)): continue
            e = (b[0]-a[0], b[1]-a[1]); det = d[0]*-e[1]+d[1]*e[0]
            if abs(det) < 1e-9: continue
            r = (a[0]-p[0], a[1]-p[1]); t = (r[0]*-e[1]+r[1]*e[0])/det; s = (d[0]*r[1]-d[1]*r[0])/det
            if t > 1e-6 and -1e-6 <= s <= 1+1e-6: best = min(best, t)
        out.append(best)
    return out

def cross(a, b, c, d):
    o = lambda p, q, r: (q[0]-p[0])*(r[1]-p[1])-(q[1]-p[1])*(r[0]-p[0])
    return o(a, b, c)*o(a, b, d) <= 0 and o(c, d, a)*o(c, d, b) <= 0

def shrink(P, b, share=.3):
    """Inset that eases off where the shape is narrow and wherever it would cross itself."""
    w = widths(P); n = len(P); w = [min(w[i-1]*1.3, w[i], w[(i+1) % n]*1.3) for i in range(n)]
    full = inset(P, b, limit=2); K = [min(1, share*v/max(math.dist(p, q), 1e-6)) for p, q, v in zip(P, full, w)]
    at = lambda i, k: (P[i][0]+(full[i][0]-P[i][0])*k, P[i][1]+(full[i][1]-P[i][1])*k)
    for _ in range(60):
        Q = [at(i, K[i]) for i in range(n)]; bad = set()
        for i in range(n):
            i2 = (i+1) % n
            if (P[i2][0]-P[i][0])*(Q[i2][0]-Q[i][0])+(P[i2][1]-P[i][1])*(Q[i2][1]-Q[i][1]) <= .02*math.dist(P[i], P[i2])**2: bad |= {i, i2}
            for j in range(n):
                j2 = (j+1) % n
                if len({i, i2, j, j2}) == 4 and (cross(Q[i], Q[i2], Q[j], Q[j2]) or cross(Q[i], Q[i2], P[j], P[j2])): bad |= {i, i2, j, j2}
        if not bad: return Q
        for i in bad: K[i] *= .8
    raise ValueError('inset does not settle')

def sheet(it, tag, y):
    P = [tuple(p) for p in TRACE[tag]['sheet']]; rnd = random.Random(tag); n = len(P)
    inner = shrink(P, 6.5, .22)
    def fill(loop, step, jitter):
        x0, x1 = min(p[0] for p in loop), max(p[0] for p in loop); z0, z1 = min(p[1] for p in loop), max(p[1] for p in loop); pts = []
        def inside(q): return sum((a[1] > q[1]) != (b[1] > q[1]) and q[0] < (b[0]-a[0])*(q[1]-a[1])/(b[1]-a[1])+a[0] for a, b in zip(loop, loop[1:]+loop[:1])) % 2
        gx, gz = round((x1-x0)/step), round((z1-z0)/step)
        for i in range(1, gx):
            for j in range(1, gz):
                q = (x0+(x1-x0)*i/gx+rnd.uniform(-jitter, jitter), z0+(z1-z0)*j/gz+rnd.uniform(-jitter, jitter))
                if inside(q) and min(math.dist(q, p) for p in loop) > 22: pts.append(q)
        m = len(loop); vs = [Vector(p) for p in loop+pts]
        r = delaunay_2d_cdt(vs, [], [list(range(m))], 1, 1e-6); assert len(r[0]) == len(vs), 'triangulation added points'
        back = [o[0] for o in r[3]]
        return pts, [tuple(back[i] for i in f) for f in r[2]]
    V, F = [], []
    def ring(L, dy):
        r = list(range(len(V), len(V)+len(L))); V.extend((x, y(x, z)+dy(k), z) for k, (x, z) in enumerate(L)); return r
    a = ring(inner, lambda k: 0); b = ring(P, lambda k: 4+rnd.uniform(-1, 1)); c = ring(P, lambda k: THICK)
    pts, tri = fill(inner, 78, 16); m = ring(pts, lambda k: rnd.uniform(-1.2, 1.2)); ix = a+m
    F += [(tuple(ix[i] for i in t), 'Paper') for t in tri]
    pts, tri = fill(P, 105, 10); m = ring(pts, lambda k: THICK); ix = c+m
    F += [(tuple(ix[i] for i in t), 'Paper') for t in tri]
    F += [((a[i-1], a[i], b[i], b[i-1]), 'Paper torn') for i in range(n)] + [((b[i-1], b[i], c[i], c[i-1]), 'Paper edge') for i in range(n)]
    it.add('Sheet', V, F, it.col)

def raised(it, name, P, mat, h, b, y, holes=(), sink=4):
    """Chunky symbol set into the paper and following its wave."""
    V, F, tops, lows = [], [], [], []
    for k, L in enumerate([P, *holes]):
        I = shrink(L, b) if k == 0 else inset(L, -b); s = []
        for dy, Q in ((sink, L), (-h*.35, L), (-h, I)):
            s.append(range(len(V), len(V)+len(L))); V += [(x, y(x, z)+dy, z) for x, z in Q]
        for p, q in zip(s, s[1:]): F += [((p[i-1], p[i], q[i], q[i-1]), mat) for i in range(len(L))]
        tops.append(list(s[2])); lows.append(list(s[0]))
    if name == 'Dome wall':   # a wide flat piece needs inner points to follow the wave
        L = [(V[i][0], V[i][2]) for i in tops[0]]; cx, cz = (sum(p[k] for p in L)/len(L) for k in (0, 1)); r = tops[0]; n = len(r)
        m = list(range(len(V), len(V)+n)); V += [(x, y(x, z)-h, z) for x, z in ((cx+(a-cx)*.52, cz+(b-cz)*.52) for a, b in L)]; V.append((cx, y(cx, cz)-h, cz))
        F += [((r[i-1], r[i], m[i], m[i-1]), mat) for i in range(n)]+[((m[i-1], m[i], len(V)-1), mat) for i in range(n)]; tops = []
    for loops in filter(None, (tops, lows)):
        flat = [i for l in loops for i in l]
        F += [(tuple(flat[i] for i in t), mat) for t in tessellate_polygon([[Vector((V[i][0], V[i][2], 0)) for i in l] for l in loops])]
    it.add(name, V, F, it.col)

def crystal(it, name, rim, peaks, faces, h, y, sink=4):
    """Cut ice: a rim, raised inner points and hand-set facets."""
    n = len(rim); V = [(x, y(x, z)+sink, z) for x, z in rim]+[(x, y(x, z)-1.5, z) for x, z in rim]+[(x, y(x, z)-h, z) for x, z in peaks]
    F = [((i, (i+1) % n, n+(i+1) % n, n+i), 'Ink ice') for i in range(n)]+[(tuple(range(n)), 'Ink ice')]
    F += [(tuple(n+i for i in f), m) for f, m in faces]; it.add(name, V, F, it.col)

def page(tag):
    P = TRACE[tag]['sheet']; z = [p[1] for p in P]; x = [p[0] for p in P]
    it = Item(tag, .16/(max(z)-min(z)), ((min(x)+max(x))/2, max(z)))
    a, b, c = PAPER[tag]; it.col = {'Paper': a, 'Paper edge': b, 'Paper torn': c, **INK}; y = wave(tag)
    sheet(it, tag, y)
    if tag == 'X06':
        crystal(it, 'Symbol spear', [(272,66),(217,212),(104,309),(158,170)], [(174,188),(200,172)],
                [((0,5,4,3),'Ink ice'),((0,1,5),'Ink ice deep'),((5,1,4),'Ink ice'),((4,1,2),'Ink ice deep'),((3,4,2),'Ink ice')], 13, y)
        for k, (Q, c) in enumerate((([(150.5,104),(149,140),(120.5,162.5),(125,124)], (137,130)), ([(242,230),(235,267),(204,280.5),(213,246)], (223,254)))):
            crystal(it, f'Symbol chip {k+1}', Q, [c], [((0,4,3),'Ink ice'),((0,1,4),'Ink ice deep'),((4,1,2),'Ink ice deep'),((3,4,2),'Ink ice')], 9, y)
    else:
        for name, (Q, m, h, b, *r) in SYMBOL(tag, TRACE[tag]['symbol']).items(): raised(it, name, [tuple(p) for p in Q], m, h, b, y, *r)
    it.save()
