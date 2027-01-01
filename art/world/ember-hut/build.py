"""A goblin hut of hides and scrap iron on bent ribs."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'ember-parts'))
from ember import *

t = Thing('ember-hut', colors)
def rib(x, k=1., n=10): return [vec(x, math.cos(a)*1.5*k, math.sin(a)*2.1*k*(1-.06*abs(x))-(.06 if i in (0, n) else 0)) for i, a in enumerate(math.pi*i/n for i in range(n+1))]
bays, steps = (-1.7, -.57, .57, 1.7), 4
xs = [a+(b-a)*i/steps for a, b in zip(bays, bays[1:]) for i in range(steps)]+[1.7]
skin = [rib(x, 1-.055*abs(math.sin(math.pi*i/steps))) for i, x in enumerate(xs)]
q = [[R.uniform(.93, 1.07) for _ in range(12)] for _ in xs]
def name(i, k): return tone(('Hide', 'Tan', 'Hide')[i//steps], q[i][k]*(.8 if k in (0, 9) else 1.)*(1.06 if i % steps in (1, 2) else .95))
t.add('full/skin', [Solid.loft(skin, name, cap0=tone('Hide', .9), cap1='Scoria')])
def patch(x0, x1, k0, k1, m):
    A, B = ([rib(x, 1.0, 20)[k] for k in range(k0, k1+1)] for x in (x0, x1))
    grow = lambda P, e: [vec(p.x, p.y*(1+e), p.z*(1+e)) for p in P]
    return Solid.loft([grow(P, .012)+grow(P, -.09)[::-1] for P in (A, B)], tone(m, R.uniform(.95, 1.1)), m, m)
t.add('full/patches', [patch(-.32, .2, 13, 16, 'Rust'), patch(-1.42, -.98, 3, 5, 'Dull'), patch(.85, 1.35, 6, 8, 'Rust'), patch(.9, 1.3, 14, 16, 'Dull')])
t.add('full/ribs', [tube([(p.x, p.y*1.04, p.z*1.03) for p in rib(x)], [.075]+[.06]*9+[.075], lambda i, k: tone('Bone', (1.08, .9)[k % 2]), 5) for x in bays]+[tube([(-1.95, 0, 2.02), (0, 0, 2.2), (1.95, 0, 2.02)], [.045, .055, .045], 'Bone', 5)])
t.add('full/pegs', [p for x in bays[1:3] for s in (-1, 1) for p in (H.rope([(x, s*1.12, 1.45), (x+.1, s*1.98, .05)], .022, 'Cord'), beam((x+.1, s*1.95, -.1), (x+.12, s*2.04, .2), .06, .06, 'Wood'))])
t.add('full/weights', [spoil(R, x, s*1.55, R.uniform(.24, .38)) for x, s in ((-1.3, -1), (-.2, -1), (.9, -1), (1.3, 1), (.1, 1), (-1., 1))])
t.add('full/door', [Solid.box((.08, .9, 1.35), 'Pit', (1.7, 0, -.05)), Solid.box((.06, .7, 1.1), 'glow window', (1.72, .02, .05)), Solid.box((.08, .42, 1.25), 'Tan', (1.77, -.32, .05)), beam((1.75, -.6, 1.36), (1.75, .6, 1.42), .12, .12, 'Bone')])
t.add('full/chimney', [tube([(-.6, .3, 1.8), (-.6, .3, 2.55), (-.45, .3, 2.85)], [.16, .15, .15], 'Iron', 7, cap='Pit')])
t.add('full/clutter', [spoil(R, 1.9, 1.2, .4), Solid.box((.5, .4, .4), 'Wood', (1.95, -1.15, -.05))])
t.save()
