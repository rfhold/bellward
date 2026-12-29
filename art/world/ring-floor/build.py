"""The line of the Oath Ring: flat stones 9.5 m from the middle, and two places to begin."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "ring-parts"))
from ring import *

t = Thing('ring-floor', colors)
def flat(r0, r1, a0, a1, m, h=.03, at=(0, 0)):
    p = lambda r, a, z: vec(at[0]+math.cos(a)*r, at[1]+math.sin(a)*r, z)
    V = [p(r0, a0, -.05), p(r1, a0, -.05), p(r1, a1, -.05), p(r0, a1, -.05), p(r0, a0, h), p(r1, a0, h), p(r1, a1, h), p(r0, a1, h)]
    return Solid.mesh(V, [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], m)
n = 60
t.add('full/line', [flat(9.5, 9.98+R.uniform(-.05, .05), k*math.tau/n+.006, (k+1)*math.tau/n-.006, R.choice(('Stone', 'Lit', 'Dark'))) for k in range(n)])
for s, m in ((-1, 'Red'), (1, 'Blue')):
    t.add('full/mark', [flat(.62, .86, k*math.tau/12+.02, (k+1)*math.tau/12-.02, 'Lit', at=(s*4.5, 0)) for k in range(12)]+[disc((s*4.5, 0, -.05), .56, .075, m, 'Z', 12)])
t.add('full/oath', [flat(1.15, 1.42, k*math.tau/16+.015, (k+1)*math.tau/16-.015, 'Gilt', .02) for k in range(16)])
t.save()
