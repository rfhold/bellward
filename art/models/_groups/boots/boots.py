"""Boot family. The upper is one hollow loft of rings that fan from the shaft, round the ankle, to the toe.
A ring runs from a front point F to a rear point R in side view; h is its half width, sag drops its sides,
foot blends the round shaft section into a flat-bottomed foot section, bow curves the ring towards the heel."""
from craft import *

def section(F, R, h, sag=0, foot=0, bow=0, edge=False, grow=0):
    """12 points, clockwise from the front. edge puts a ridge on the front centre line, otherwise a flat plane."""
    if edge: half = [(0, 0), (.5, .067), (.866, .25), (1, .5), (.866, .75), (.5, .933), (0, 1)]; ft = [(0, 0), (.44, .06), (.82, .26), (.99, .56), (1, .82), (.93, 1), (0, 1)]
    else: half = [(.30, .02), (.74, .15), (1, .38), (1, .63), (.74, .87), (.30, .99)]; ft = [(.27, 0), (.70, .13), (.95, .40), (1, .70), (.94, 1), (.32, 1)]
    P = [lerp(a, b, foot) for a, b in zip(half, ft)]
    P = P + [(-u, v) for u, v in (P[-2:0:-1] if edge else P[::-1])]
    d = Vector((0, R[0]-F[0], R[1]-F[1])); n = d.normalized(); r = []
    for u, v in P:
        q = Vector((u*(h+grow), F[0], F[1])) + d*v + n*grow*(2*v-1)*(1 if v < .5 or not foot else 1-foot)
        q.z += sag*min(1, abs(u))*math.sin(math.pi*min(1, max(0, v)))
        q.y += bow*min(1, abs(u))*math.sin(math.pi*min(1, max(0, v)))
        r.append(tuple(q))
    return r

def boot(tag, D):
    S = Item(tag, D.get('U', .0004), D['y0'], D['zg'] - .1/D.get('U', .0004), D.get('sx', 1))
    for k, v in D['colors'].items(): S.mats[k] = S.mats.pop(S.mat(f"{D['label']} {k}", v))
    ed = D['edge']
    # upper
    sec = lambda r, g=0: section(r[0], r[1], r[2], *(r[3:] or (0, 0)), edge=ed, grow=g)
    shaft, A, heel, Bd, seam, toe = (D[k] for k in ('shaft', 'A', 'heel', 'B', 'seam', 'toe')); up = D['raise']; Bd2 = ((Bd[0][0]-7, Bd[0][1]+7), (Bd[1][0]-9, Bd[1][1])) + Bd[2:]
    def lift(r, g, rear=1):
        """Raised ring; `rear` scales the step behind the ankle."""
        p, q = sec(r), sec(r, g); y = (r[0][0]+r[1][0])/2
        return [lerp(i, j, 1 if i[1] < y else rear) for i, j in zip(p, q)]
    rk = D.get('rear', 1); f0 = Bd[0]; low = up*.45
    h1, h2, h3 = heel; h1, hb, h2, h3 = ((((f0[0]+k, f0[1]-k*1.4),) + tuple(h[1:])) for k, h in ((7, h1), (5, h1), (3.6, h2), (2, h3)))
    hb = (hb[0], (hb[1][0], hb[1][1]+4)) + hb[2:]
    o = [sec(r) for r in shaft] + [sec(A), lift(A, up, rk), lift(h1, up, rk), lift(hb, low, rk), lift(h2, low, rk), lift(h3, low, rk), lift(Bd, low), sec(Bd2)]
    m = ['leather']*len(shaft) + ['edge', 'band', 'seam', 'heel', 'heel', 'heel', 'seam']
    s0 = sec(seam); s2 = sec(D['seam2']); mid = [toward(lerp(a, b, .5), (0, seam[0][0]+60, 860), 4) for a, b in zip(s0, s2)]
    o += [s0, mid, s2] + [sec(r) for r in toe]; m += ['leather', 'seam', 'seam'] + ['toe']*len(toe)
    t = D.get('wall', 17); inner = []
    for r in [shaft[0], shaft[2], A, h3, Bd, seam, toe[-2]]:
        q = sec((r[0], r[1], r[2]) + ((r[3]*.6, r[4], *r[5:]) if len(r) > 3 else ())); k = len(q); cen = tuple(sum(p[i] for p in q)/k for i in range(3)); inner.append([toward(p, cen, t) for p in q])
    n = len(o[0])
    def mats(j, i):
        back = min(i, (n-1 if ed else n-2)-i) >= n//4
        return 'heel' if back and not rk and m[j] in ('band', 'seam', 'edge') and j < len(shaft)+4 else m[j]
    u = Part(S, 'Boot'); u.loft(o, mats, (None, 'toe')); u.loft([o[0]] + inner, ['lining']*len(inner), (None, 'lining')); u.done(D.get('soft', 32), A[0][1]-10)
    # cuff
    C = D['cuff']; f = Part(S, 'Cuff'); y0, y1, h, zt, zb, tilt = (C[k] for k in ('yf', 'yr', 'h', 'top', 'bottom', 'tilt')); w, ch = C['rim'], C['chamfer']
    def ring(g, z, wob=None):
        r = section((y0+g, z+tilt), (y1-g, z), h-g, edge=ed)
        return [(x*(1+wob[i][0]), y + (y-(y0+y1)/2)*wob[i][0], zz+wob[i][1]) for i, (x, y, zz) in enumerate(r)] if wob else r
    foot = D['shaft'][1]; neck = section(foot[0], foot[1], foot[2]-4, edge=ed); neck = [(x, y, zb + tilt*(1-(y-y0)/(y1-y0))) for x, y, z in neck]
    if 'fleece' in C:
        z = C['fleece']; R = [ring(w, zt+34), ring(w-6, zt+8), ring(w*.42, zt, z['rim']), ring(2, zt+26, z['upper']), ring(0, zb-46, z['zig']), ring(17, zb-3, z['low']), neck, ring(w+4, zb-30)]
        f.loft(R + [R[0]], ['lining', 'edge', 'edge', 'cuff', 'cuff low', 'seam', 'lining', 'lining'])
    else:
        R = [ring(w, zt+22), ring(w-5, zt+6), ring(ch+2, zt), ring(0, zt+ch), ring(C.get('flare', 0), zb-ch), ring(ch, zb), neck, ring(w+4, zb-30)]
        f.loft(R + [R[0]], ['lining', 'edge', 'edge', 'cuff', 'edge', 'seam', 'lining', 'lining'])
    f.done()
    # sole: stations (y, half width, top z, bottom z)
    s = Part(S, 'Sole'); st = D['sole']
    def lay(g, top, dz):
        a = [(max(8, x-g), y+g*(1-2*i/(len(st)-1)) if i in (0, len(st)-1) else y, (zt if top else zb)+dz) for i, (y, x, zt, zb) in enumerate(st)]
        return a, [(-x, y, z) for x, y, z in a]
    L = [lay(16, 1, 0), lay(2, 1, 5), lay(0, 1, 15), lay(1, 0, -9), lay(9, 0, 0)]
    k = len(st); loops = [a + b[::-1] for a, b in L]
    s.loft(loops, ['seam', 'sole edge', 'sole', 'seam'])
    for (a, b), mt in ((L[0], 'seam'), (L[-1], 'sole')):
        for i in range(k-1): s.face([a[i], a[i+1], b[i+1], b[i]], mt)
    s.done()
    # fastening at the ankle, both sides
    if 'stud' in D:
        y, z, x, r, kind = D['stud']; b = Part(S, 'Studs')
        for g in (1, -1):
            if kind == 'round': pl = [(math.cos(i*math.pi/4+.39), math.sin(i*math.pi/4+.39)) for i in range(8)]
            else: pl = [(-.55, -.8), (-.35, -1), (.35, -1), (.55, -.8), (.55, .8), (.35, 1), (-.35, 1), (-.55, .8)]
            q = lambda k, xx: [(g*xx, y+p*r*k, z+v*r*k) for p, v in pl]
            b.loft([q(1, x-14), q(1, x+7), q(.68, x+13)], ['band', 'edge'], ('band', 'edge'))
        b.done()
    S.finish(D.get('sep', .1))
