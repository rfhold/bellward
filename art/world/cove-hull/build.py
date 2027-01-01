"""The bow of a cutter that smugglers pulled in and never finished, on props, with a lamp under its figurehead."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, H0=(66, 48, 42), H1=(100, 72, 54), H2=(138, 102, 72), H3=(176, 136, 96), Blue0=(40, 74, 92), Blue1=(62, 106, 122), Rope=(170, 140, 96), Gold=(206, 198, 180), Beak=(196, 128, 54), Sail=(190, 178, 154), Cask=(126, 86, 56), Iron2=(92, 94, 104))
t = Thing('cove-hull', colors)
# The keel lies along x with the bow at the left.
W = [(-4.0, .05, 1.5, 3.3), (-3.1, .62, .9, 2.75), (-1.9, 1.08, .62, 2.45), (-.4, 1.32, .5, 2.3), (1.2, 1.38, .5, 2.25), (2.6, 1.32, .55, 2.3)]
for s in (-1, 1):
    for i in range(len(W)-1):
        (x0, w0, l0, t0), (x1, w1, l1, t1) = W[i], W[i+1]
        for j in range(5):
            if i == 4 and j > 1+(s > 0) or i == 3 and j > 3: continue
            at = lambda x, w, l, t, k: vec(x, s*w*(.18+.82*math.sin(k*1.5708)**.75), l+(t-l)*k)
            p, q = j/5, (j+1)/5+.012; P = [at(x0, w0, l0, t0, p), at(x1, w1, l1, t1, p), at(x1, w1, l1, t1, q), at(x0, w0, l0, t0, q)]; I = [v-vec(0, s*.10, 0) for v in P]
            c = Solid.mesh(P+I, [(0, 1, 2, 3), (7, 6, 5, 4), (4, 5, 1, 0), (3, 2, 6, 7), (5, 6, 2, 1), (4, 0, 3, 7)] if s < 0 else [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (7, 6, 2, 3), (1, 2, 6, 5), (7, 3, 0, 4)], 'rock')
            t.add('full/hull', [c.painted(shade(R, ('Blue0', 'Blue1', 'Blue0') if j > 2 else ('H1', 'H2', 'H1')))])
t.add('full/keel', [beam((-3.0, 0, .66), (3.6, 0, .42), .24, .30, 'H0'), tube([(-2.9, 0, .7), (-3.75, 0, 1.4), (-4.15, 0, 2.4), (-4.25, 0, 3.6)], [.16, .16, .15, .12], 'H1', 6)])
t.add('full/ribs', [tube([(x, -w, h), (x, -w*.86, .5+(h-.5)*.4), (x, 0, .55), (x, w*.86, .5+(h-.5)*.4), (x, w, h)], [.07, .09, .10, .09, .07], 'H3', 5) for x, w, h in ((-1.2, 1.12, 2.5), (-.2, 1.26, 2.45), (.8, 1.32, 2.5), (1.8, 1.30, 2.55), (2.7, 1.26, 2.6), (3.4, 1.15, 2.5))])
# The figurehead: a gilded gull with raised wings.
t.add('full/gull', [Solid.loft([[vec(-4.35+dx, math.cos(a)*r, 3.5+dz+math.sin(a)*r) for a in [q*math.tau/8 for q in range(8)]] for dx, dz, r in ((.45, -.25, .08), (.15, -.05, .24), (-.25, .15, .22), (-.5, .38, .14), (-.72, .42, .03))], 'Gold', cap0='Gold', cap1='Gold')]+[beam((-4.25+.16*k, s*.15, 3.62), (-3.9+.34*k, s*(1.05-.12*k), 4.45-.22*k), .20, .07, ('Gold', 'Sail', 'Blue1')[k]) for s in (-1, 1) for k in range(3)]+[Solid.loft([ring(-5.02, 0, 3.86, .07, 6), ring(-5.10, 0, 3.96, .06, 6)], 'Beak', cap0='Beak', cap1='Beak'), beam((-4.95, 0, 3.93), (-5.32, 0, 3.82), .10, .09, 'Beak')])
t.add('full/props', [beam((x, s*1.95, -.05), (x, s*1.12, 1.35), .16, .16, 'H2') for x in (-1.6, .2, 2.0) for s in (-1, 1)]+[Solid.box((.34, 1.2, .48), 'H0', (x, 0, -.05)) for x in (-1.6, .2, 2.0)])
t.add('full/lamp', [beam((-3.9, 0, 2.3), (-4.75, -.25, 2.45), .09, .09, 'H0')]+lantern(-4.7, -.24, 1.6, 1.0))
def cask(x, y, z, r=.34, h=.8): return [Solid.loft([ring(x, y, z+h*k, r*q, 9) for k, q in ((0, .82), (.25, 1.), (.75, 1.), (1., .82))], 'Cask', cap0='H2', cap1='H2')]+[Solid.loft([ring(x, y, z+h*k, r*1.04, 9), ring(x, y, z+h*(k+.08), r*1.04, 9)], 'Iron2', cap0='Iron2', cap1='Iron2') for k in (.22, .70)]
t.add('full/casks', cask(-2.7, -1.35, -.03)+cask(-3.4, -1.2, -.03)+cask(3.4, -.9, -.03)+[tube([(math.cos(a)*.42+2.9, -1.55+math.sin(a)*.42, .06+.15*(a/6.28)) for a in [k*.55 for k in range(24)]], [.06]*24, 'Rope', 4)])
t.save()
