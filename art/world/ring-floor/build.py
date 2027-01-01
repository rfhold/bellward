"""The line of the Oath Ring: flat stones 9.5 m from the middle, two places to begin, and between the line
and the seats a paved sun, red on the side of the red mark and blue on the other."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "ring-parts"))
from ring import *

t = Thing('ring-floor', dict(colors, Sun=(226, 142, 62)))
def flat(r0, r1, a0, a1, m, h=.03, at=(0, 0)):
    p = lambda r, a, z: vec(at[0]+math.cos(a)*r, at[1]+math.sin(a)*r, z)
    V = [p(r0, a0, -.05), p(r1, a0, -.05), p(r1, a1, -.05), p(r0, a1, -.05), p(r0, a0, h), p(r1, a0, h), p(r1, a1, h), p(r0, a1, h)]
    return Solid.mesh(V, [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], m)
n = 60
t.add('full/line', [flat(9.5, 9.98+R.uniform(-.05, .05), k*math.tau/n+.006, (k+1)*math.tau/n-.006, R.choice(('Stone', 'Lit', 'Dark'))) for k in range(n)])
for s, m in ((-1, 'Red'), (1, 'Blue')):
    t.add('full/mark', [flat(.62, .86, k*math.tau/12+.02, (k+1)*math.tau/12-.02, 'Lit', at=(s*4.5, 0)) for k in range(12)]+[disc((s*4.5, 0, -.05), .56, .075, m, 'Z', 12)])
t.add('full/oath', [flat(1.15, 1.42, k*math.tau/16+.015, (k+1)*math.tau/16-.015, 'Gilt', .02) for k in range(16)])
# The duel ends 10.4 m from the middle and the seats begin at 12 m.
def tile(points, m, h=.03):
    k = len(points)
    return Solid.mesh([vec(x, y, z) for z in (-.05, h) for x, y in points], [tuple(range(k))[::-1], tuple(range(k, 2*k))]+[(i, (i+1) % k, k+(i+1) % k, k+i) for i in range(k)], m)
def at(r, a): return (math.cos(a)*r, math.sin(a)*r)
rays, step, g = 48, math.tau/48, .0022
sun = []
for k in range(rays):
    a = (k+.5)*step
    side = 'Sun' if k % 24 in (11, 12) else 'Blue' if math.cos(a) > 0 else 'Red'
    q = R.uniform(.9, 1.12)*(1 if side == 'Sun' else 1.4)
    if R.random() > .05: sun.append(tile([at(10.84, a-g), at(10.84, a+g), at(11.62, a+step/2-g*2), at(11.62, a-step/2+g*2)][::-1], tone(side, q)))
    if R.random() > .05: sun.append(tile([at(10.84, a+g*3), at(10.84, a+step-g*3), at(11.60, a+step/2+g), at(11.60, a+step/2-g)][::-1], tone(R.choice(('Lit', 'Sand', 'Lit')), R.uniform(1.12, 1.24))))
t.add('full/sun', sun)
t.add('full/kerb', [flat(r0, r1, k*math.tau/n+.005, (k+1)*math.tau/n-.005, R.choice(('Stone', 'Dark', 'Stone'))) for r0, r1 in ((10.6, 10.8), (11.66, 11.88)) for k in range(n)])
t.save()
