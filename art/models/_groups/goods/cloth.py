"""Linen Z20 and parchment Z21."""
from shapes import *


def linen():
    g = Goods('Z20', 'Linen', 4)
    c = g.shades('Linen', (204, 184, 148), (1.1, 1, .88)); edge = g.mat('Linen fold edge', (222, 206, 174)); hem = g.mat('Linen hem', (168, 144, 108)); deep = g.mat('Linen inside', (142, 122, 92))
    gap, half, thick = .029, .105, .019; S = [-.15, -.142, -.08, -.01, .06, .142, .15]; line = []   # one cloth laid in four layers
    for k in range(4):
        z = k*gap; way = -1 if k % 2 == 0 else 1; a, b = -way*half, way*half
        for t in ((0, .12, .5, .88, 1) if k in (0, 3) else (.0, .5, 1)): line.append((a+(b-a)*t, z, k, 'flat'))
        if k < 3: line.append((b + way*gap*.55, z+gap/2, k, 'bend'))
    line[-1] = (half*.93, 3*gap, 3, 'flat')
    n = len(line); rings = []
    for i, x in enumerate(S):
        end = i in (0, len(S)-1); T = thick*(.6 if end else 1); up, lo = [], []
        for k, (y, z, l, kind) in enumerate(line):
            a, b = V(line[max(k-1, 0)][:2]), V(line[min(k+1, n-1)][:2]); d = (b-a).normalized(); m = V(-d.y, d.x)*T/2
            dy = .005*math.sin(x*17+l*2.1); dx = .006*math.sin(l*1.9+y*14)*(abs(x)/.15); soft = (.0022*math.sin(x*24+y*20) - .0025*(abs(x)/.15)**3)*(l == 3)
            up.append(V(x+dx, y+m.x+dy, z+m.y+soft)); lo.append(V(x+dx, y-m.x+dy, z-m.y+soft))
        rings.append(up + lo[::-1])
    def paint(i, j):
        k = j if j < n else 2*n-2-j
        if j == n-1 or j == 2*n-1: return hem
        kind = 'bend' if 'bend' in (line[k][3], line[min(k+1, n-1)][3]) else 'flat'
        if kind == 'bend': return edge
        if line[k][2] == 3 and k == n-2: return hem
        return c[0] if line[k][2] == 3 and k > n-4 else c[1] if line[k][2] == 3 else c[2]
    g.loft(rings, paint, (c[1], c[1]))
    # one corner of the top layer is turned over
    g.add([V(-.147, -.112, .098), V(-.147, -.03, .099), V(-.068, -.112, .1), V(-.085, -.05, .103), V(-.147, -.112, .091), V(-.147, -.03, .091), V(-.068, -.112, .091), V(-.085, -.05, .096)],
          [((0, 2, 3, 1), edge), ((4, 5, 7, 6), c[2]), ((0, 4, 6, 2), hem), ((2, 6, 7, 3), hem), ((3, 7, 5, 1), hem), ((1, 5, 4, 0), edge)])
    g.save(.30, 0)


def parchment():
    g = Goods('Z21', 'Parchment', 7)
    a = [g.mat('Parchment light', (234, 208, 152)), g.mat('Parchment', (222, 190, 132)), g.mat('Parchment dark', (198, 160, 104))]; rim = g.mat('Parchment edge', (164, 122, 76)); back = g.mat('Parchment back', (208, 172, 116))
    def ragged(w, h, extra=()):
        P = [V(-w, -h), V(w, -h), V(w, h), V(-w, h)]; out = []
        for i in range(4):
            p, q = P[i], P[(i+1) % 4]; d = (q-p).normalized(); n = V(-d.y, d.x); k = 6 if i % 2 == 0 else 4
            T = [(t + (g.rng.uniform(-.25, .25) if t else 0))/k for t in range(k)]
            if i % 2 == 0 and extra: T = [t for t in T if (p + (q-p)*t).x < extra[0]-.01] + [(u+w)/2/w for u in extra]; T = sorted(T) if i == 0 else [0] + sorted(1-t for t in T if t)
            out += [tuple(p + (q-p)*t + n*(g.rng.uniform(-.001, .005) if t else 0)) for t in T]
        return out
    paint = lambda u, v, r: a[1] if g.rng.random() < .55 else a[0]
    grid = lambda xs, ys: [(x, y) for x in xs for y in ys]
    g.sheet(ragged(.14, .1), lambda u, v: (u, v, .003 + .06*max(0, -u-.07)**1.5*2 + .7*max(0, v-.05)**2), lambda u, v, r: a[2] if g.rng.random() < .3 else a[1], .0035, grid((-.09, -.03, .03, .09), (-.05, 0, .05)), under=back, rim=rim, at=turn(z=-13) @ Matrix.Translation(V(-.012, .012, 0)))
    us = (-.1, -.04, .01, .045, .06, .075, .09, .105, .12, .132)
    R = .021; s = .045
    def roll(u, v):   # flat, then curling up over itself at the right end
        z = .014 + .004*math.sin(u*20) + .5*max(0, -u-.08)**1.5*2
        if u <= s: return (u, v, z)
        q = (u-s)/R; r = R*(1 - .045*q); return (s + r*math.sin(q), v + .02*(u-s)*v/.1, .014 + .004*math.sin(s*20) + R - r*math.cos(q))
    g.sheet(ragged(.142, .098, us[3:]), roll, paint, .0035, grid(us, (-.055, .0, .055)) + [(u, y) for u in us[3:] for y in (-.085, .085)], under=lambda u, v: back if u < .1 else a[1], rim=rim, at=turn(z=9))
    g.save(.31, 0)
