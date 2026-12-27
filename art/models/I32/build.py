"""I32 lasso: a few turns of hemp rope held together, and the open noose with its knotted eye. The turns run through the grip along Z and hang toward -X."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/tools'))
from isle_tools import *
it = Tool('I32'); g = random.Random(32)
def even(f, n):
    """n even steps on a closed curve f(0..1)."""
    D = [f(i/360) for i in range(361)]; L = [0]
    for a, b in zip(D, D[1:]): L.append(L[-1]+math.dist(a, b))
    out, j = [], 0
    for i in range(n):
        t = L[-1]*i/n
        while L[j+1] < t: j += 1
        u = (t-L[j])/(L[j+1]-L[j]); out.append(tuple(p+(q-p)*u for p, q in zip(D[j], D[j+1])))
    return out
def turn(a, b, x, y, lean, wave=0, ph=0, shift=0):
    """Hanging ring: half width a along Z, half length b along X, its top at x."""
    def f(t):
        w = math.tau*t; s = 1 + .035*math.sin(3*w+ph)
        return (x - b + b*math.cos(w)*s, y + lean*math.cos(w) + wave*math.sin(2*w+ph), shift*(1-math.cos(w))/2 + a*math.sin(w)*s)
    return f
r = 14
for i, (a, b, x, y, lean, ph, sh) in enumerate(((104, 112, 6, 25, 2, .4, 6), (112, 124, -5, -1, -5, 2.1, -10), (100, 116, 7, -20, 6, 4, 14))):
    laid(it, f'turn {i+1}', [(*p, r) for p in even(turn(a, b, x, y, lean, 3, ph, sh), 20)], pitch=118, closed=True, body='Rope light' if i == 0 else 'Rope')
noose = even(turn(158, 214, -30, -46, 4, 7, 1, 60), 28)
laid(it, 'noose', [(*p, r) for p in noose], pitch=118, closed=True, body='Rope light')
# the knot and its eye on the noose, and the loose end
k = 9; c, d = Vector(noose[k]), (Vector(noose[k+1])-Vector(noose[k-1])).normalized(); n = Vector((0, 1, 0)).cross(d).normalized()
def lump(name, at, size, l):
    C = [(*(at + d*l*t), size*w) for t, w in ((-1, .55), (-.72, .98), (-.1, .84), (.1, .98), (.75, .92), (1, .5))]
    tube(it, name, C, lambda i, k: 'Rope groove' if i == 2 else 'Rope', 7, .8, [1, .9, 1.05, .95, 1, .92, 1.04])
lump('knot', c, 27, 27)
P = [c + d*20 + n*8, c + d*36 + n*30, c + d*28 + n*62, c - d*4 + n*82, c - d*34 + n*104]
laid(it, 'tail', [(*p[:3], 11.5) for p in spline([tuple(p) for p in P], 26)], pitch=100)
# cord round the turns at the grip
it.lathe('grip', [(-30, 26, 'Cord shade', 40), (-26, 31, 'Cord', 45), (-12, 31.5, 'Cord shade', 45), (-10, 29, 'Cord shade', 43), (-8, 32, 'Cord', 46), (8, 32, 'Cord shade', 46), (10, 29.5, 'Cord shade', 43), (12, 32, 'Cord', 45), (26, 31, 'Cord shade', 45), (30, 26, 'Cord', 40)], cap='Cord shade')
it.save()
