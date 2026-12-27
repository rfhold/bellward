"""P11 cinder ring: burnt, scaled iron round a dull ember."""
import sys, pathlib, random
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/jewelry"))
from rings import *
from rare_kit import *

I = Rare('P11', 'P11 Cinder ring'); g = random.Random(3)
iron, side, bore, lit = I.mat('Burnt iron', (86, 78, 74), .9), I.mat('Burnt iron edge', (64, 57, 55), .92), I.mat('Burnt iron bore', (54, 49, 48), .9), I.mat('Burnt iron worn', (112, 101, 94), .88)
rust = I.mat('Fire scale', (108, 70, 52), .92)
em = [I.mat('Ember '+n, c, .85) for n, c in (('light', (206, 116, 62)), ('mid', (176, 82, 46)), ('deep', (128, 54, 36)))]; ash = I.mat('Ash', (150, 134, 118), .95)
# rough hammered band: every facet has its own width and height
B = I.part('Band'); n = 15; rings = []
for k in range(2*n):
    a = k*180/n; u = abs((a+180) % 360-180); w = interp([(0, 4.4), (55, 3.7), (180, 2.9)], u)*g.uniform(.94, 1.06); r = interp([(0, 13.2), (55, 12.9), (180, 12.5)], u)+g.uniform(-.28, .28)
    rings.append([wrap(a, y, q) for y, q in ((-w+.5, HOLE), (-w, HOLE+.5), (-w*.96, r-.8), (-w*.66, r), (w*.66, r), (w*.96, r-.8), (w, HOLE+.5), (w-.5, HOLE))])
hue = [g.choice((iron, iron, lit, rust, side)) for _ in range(2*n)]
B.loft(rings, lambda i, j: bore if j == 7 else hue[i//2*2] if j == 3 else side if j in (0, 6, 1, 5) else iron, torus=True, smooth=(7,))
# broken crust that holds the ember
q = [ellipse(a, b, z, 10, .2) for a, b, z in ((5.2, 4.4, 11.0), (6.9, 5.9, 12.6), (7.2, 6.1, 14.6), (6.3, 5.3, 15.9), (5.0, 4.1, 15.5), (4.8, 3.9, 13.8))]
j0 = [g.uniform(-1.0, .8) for _ in range(10)]
q = [[(x*g.uniform(.95, 1.05), y*g.uniform(.95, 1.05), z+(j0[k] if i in (2, 3, 4) else 0)) for k, (x, y, z) in enumerate(r)] for i, r in enumerate(q)]
K = I.part('Crust'); K.loft(q, lambda i, j: [side, iron if j % 3 else rust, lit if j % 4 else iron, lit if j % 2 else rust, side][i], (side, side))
E = I.part('Ember'); rows = [(5.15, 4.25, 14.0), (5.0, 4.1, 15.2), (3.7, 3.1, 17.0), (1.7, 1.3, 17.7)]
E.loft([[(x*g.uniform(.96, 1.04), y*g.uniform(.96, 1.04), z+g.uniform(-.2, .2)) for x, y, z in ellipse(*r, 9, i*.35)] for i, r in enumerate(rows)], lambda i, j: em[2] if i == 0 else ash if (i, j) in ((1, 2), (2, 7)) else em[(j+i) % 3 if (j+i) % 3 < 2 else 1], (em[2], em[0]))
I.save()
