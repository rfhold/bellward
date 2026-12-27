"""Limp and long cloth for the rare capes. Lengths and angles as in cape.py."""
from cape import *
import random
def limp(S, name, rows, cols, hem, wave, mats, t=.004, form=FORM):
    """Cape body without mirror. cols: shares -1..1 of the way to the front edges; hem[i]: lowest height of column i;
    wave(h, i): how far column i stands out in mm. mats: (outer(row, column), inner, rim)."""
    k = S.part(name); G = []; I = {}; lo, last = rows[-1], rows[-3]
    for h in rows:
        G.append([])
        for i, f in enumerate(cols):
            y = h if h >= last else last - (last - h) * (last - hem[i]) / (last - lo); a = f * edge(h, form); p = at(y, a, wave(h, i), form); q = at(y, a, wave(h, i) - t * 1000 - 3, form); G[-1].append(p); I[p] = (q[0], q[1], p[2])
    k.grid(G, mats[0], run=lambda j, i: ('fold', i) if j < len(rows) - 3 else None); k.out = P(0, CY, 1150); k.shell(t, mats[1], mats[2], over=I); return k.done()
def bunch(S, name, rnd, mats, n=26, end=177, prof=((120, -4), (138, 20), (168, 16), (194, -8), (206, -40), (212, -66), (194, -62), (128, -28)), wob=9):
    """Loose cowl: a roll of cloth with creases that run a little askew."""
    k = S.part(name); R = []
    for i in range(n + 1):
        phi = -end + 2 * end * i / n; r = math.radians(phi); c = math.cos(r); h = 1512 + (30 if c > 0 else 40) * c; q = []; s = wob * (1 if i % 2 else -1) * rnd.uniform(.4, 1.3)
        for j, (x, z) in enumerate(prof):
            u = s * math.sin(j * 1.1 + i * .7) * (1 if 0 < j < 6 else 0); y = 98 + (x + u - 122) * .93; q.append(P((x + u) * math.sin(r), CY + y * c, h + z + (s * .8 if j in (1, 2, 5) else 0)))
        R.append(q)
    k.loft(R, lambda j, i: mats[i], mats[1]); return k.done()
def sag(S, name, pts, mat, caps):
    """Flat strip through [(point, half width, half thickness, turn)]: 6-sided."""
    k = S.part(name); V = [Vector(p[0]) for p in pts]; R = []
    for i, (p, w, h, a) in enumerate(pts):
        d = (V[min(i + 1, len(V) - 1)] - V[max(i - 1, 0)]).normalized(); s = d.cross(Vector((0, -1, 0))).normalized(); u = s.cross(d); a = math.radians(a); s, u = s * math.cos(a) + u * math.sin(a), u * math.cos(a) - s * math.sin(a)
        R.append([tuple(V[i] + s * w * x + u * h * y) for x, y in ((1, 0), (.55, 1), (-.45, .8), (-1, 0), (-.5, -1), (.5, -.9))])
    k.loft(R, mat, caps); return k.done()
