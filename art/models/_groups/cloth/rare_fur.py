"""Fur, paws and claws for the rare capes. Lengths and angles as in cape.py."""
from cape import *
import random
def locks(rnd, a, b, w):
    """Uneven lock borders between angles a and b, about w degrees each: [(border, tip angle, next border)]."""
    n = max(2, round((b - a) / w)); q = [rnd.uniform(.6, 1.45) for _ in range(n)]; t = sum(q); x = a; r = []
    for v in q: y = x + (b - a) * v / t; r.append((x, x + (y - x) * rnd.uniform(.3, .7), y)); x = y
    return r
def tier(S, name, rnd, top, bot, w, mats, out=(6, 24, 30), long=(28, 75), thick=13, over=4, wave=26, form=FORM):
    """One closed band of fur round the drape. Every lock has a ridge that ends in a tip; mats(phi, side) picks its tone."""
    k = S.part(name); e0, e1 = edge(top, form), edge(bot, form); st, col = [], []; L = locks(rnd, -1, 1, 2 * w / (e0 + e1)); u = rnd.uniform(0, 6)
    def ring(f, tip, d, ridge, sk):
        q = lambda h, o, s=0: at(h, max(-178, min(178, f * (edge(h, form) + over) + s)), o, form)
        m = top + (bot - top) * .55; b = bot - tip + wave * (math.sin(f * 4.1 + u) + .6 * math.sin(f * 9.3 + 2 * u))
        return [q(top, out[0] + 4), q(m, out[1] + ridge, sk * .4), q(b, out[2] + ridge * .3 + d, sk), q(b + 5, out[2] + ridge * .3 + d - thick * .7, sk), q(m, out[1] - thick - 3, sk * .4), q(top, out[0] - thick)]
    for i, (a, t, b) in enumerate(L):
        sk = rnd.uniform(-2.2, 2.2); st.append(ring(a, rnd.uniform(-26, 16), 0, 0, 0)); st.append(ring(t, rnd.uniform(*long), rnd.uniform(-2, 9), rnd.uniform(8, 16), sk)); f = (a + b) / 2; c = mats(abs(f) * e1, rnd); col += [c[0], c[1]]
    st.append(ring(1, 0, 0, 0, 0)); k.loft(st, lambda j, i: col[j] if i < 2 else mats(-1, rnd)[0], mats(-1, rnd)[0]); return k.done()
def ruff(S, name, rnd, mats, n=17, end=176, long=(14, 46)):
    """Fur collar on the shoulders in place of the rolled one."""
    k = S.part(name); st, col = [], []
    for l, (a, t, b) in enumerate(locks(rnd, -end, end, 2 * end / n)):
        for phi, tip in ((a, 0), (t, 1)): st.append((phi, tip));
        c = mats(abs(a + b) / 2, rnd); col += [c[0], c[1]]
    st.append((end, 0)); R = []
    for phi, tip in st:
        r = math.radians(phi); c = math.cos(r); h = 1512 + (30 if c > 0 else 40) * c; q = []; d = rnd.uniform(*long) * tip; u = rnd.uniform(4, 16) * tip
        for x, z in ((124, -6), (142, 16 + u * .8), (184 + u * .5, 8 + u), (222 + u, -36 + u * .3), (232 + d * .3, -70 - d), (212, -72 - d * .6), (190, -52), (128, -26)):
            y = 98 + (x - 122) * .93; q.append(P(x * math.sin(r), CY + y * c, h + z))
        R.append(q)
    k.loft(R, lambda j, i: col[j] if i in (1, 2, 3) else mats(-1, rnd)[0], mats(-1, rnd)[0]); return k.done()
def tube(k, path, mat, caps, up=(0, -1, 0), sec=8, prof=None):
    """Loft along path [(point, half width, half height)], flat side toward up."""
    U = Vector((up[0], up[1], up[2])); R = []; V = [Vector(p) for p, _, _ in path]
    for i, (p, w, h) in enumerate(path):
        d = (V[min(i + 1, len(V) - 1)] - V[max(i - 1, 0)]).normalized(); s = d.cross(U).normalized(); u = s.cross(d).normalized(); r = []
        for a in range(sec):
            t = 2 * math.pi * (a + .5) / sec; r.append(tuple(V[i] + s * w * math.cos(t) + u * h * math.sin(t)))
        R.append(r)
    k.loft(R, mat, caps); return k
def claw(S, name, p, d, up, l, w, mat, tip):
    """Short curved claw: root p, direction d, bending away from up."""
    p, d, u = Vector(p), Vector(d).normalized(), Vector(up).normalized(); k = S.part(name)
    tube(k, [(tuple(p + d * l * t - u * l * b), w * f, w * f * 1.2) for t, b, f in ((-.3, 0, .9), (.25, -.04, 1), (.7, .12, .62), (1, .36, .12))], lambda j, i: tip if j == 2 else mat, mat, tuple(u), 4); return k.done()
