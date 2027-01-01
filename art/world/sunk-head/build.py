"""The head of a stone king, up to the chin in sand. It looks toward -Y."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sunk-parts"))
from sunk import *

t = Thing('sunk-head', colors)
def ring8(w, d, z, y=0.):
    return [vec(math.cos(math.tau*(i+.5)/12)*w, y+math.sin(math.tau*(i+.5)/12)*d, z) for i in range(12)]
P = [Solid.loft([ring8(.62, .62, -.5, -.1), ring8(.78, .8, .3, -.12), ring8(.9, .86, 1., -.05), ring8(.86, .82, 1.7), ring8(.62, .6, 2.1, .05)], 'Lit', cap0='Dark', cap1='Lit')]
# The cloth over the head falls to both sides in stripes.
for i in range(7):
    z, k = -.45+i*.31, 1.5-.055*i
    for q, s in enumerate(drum(R, k-.42, k, z, z+.3, 16, ('Ochre' if i % 2 else 'Stone'), (0, .16))):
        a = (q+.5)*math.tau/16
        if math.sin(a) > -.32: P.append(s)
P.append(Solid.loft([ring8(1.12, 1.02, 1.68, .14), ring8(1.08, 1., 2., .16), ring8(.78, .74, 2.4, .2)], 'Stone', cap0='Dark', cap1='Stone'))
P += [q for k, q in enumerate(drum(R, .95, 1.17, 1.62, 1.86, 16, 'Gilt', (0, .12))) if math.sin((k+.5)*math.tau/16) < .3]
P += [tube([(0, -1.02, 1.72), (0, -1.2, 1.96), (0, -1.06, 2.2), (0, -1.24, 2.36)], [.08, .12, .1, .03], 'Gilt', 7), Solid.loft([[vec(a*.2, -.76+b*.12, .85) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))], [vec(a*.1, -.76+b*.1, 1.45) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]], 'Stone', cap0='Dark', cap1='Lit')]
for s in (-1, 1): P += [Solid.box((.4, .12, .17), 'Gloom', (s*.4, -.8, 1.22)), Solid.box((.5, .16, .1), 'Stone', (s*.4, -.82, 1.42))]
P += [Solid.box((.56, .14, .1), 'Dark', (0, -.86, .56)), Solid.loft([oct4(.13, .13, -.45, 0, -.98), oct4(.17, .15, .3, 0, -.9), oct4(.14, .12, .42, 0, -.86)], lambda i, k: tone('Teal', (1.1, .92)[k % 2]))]
tilt = Matrix.Rotation(.2, 4, 'Y') @ Matrix.Rotation(-.1, 4, 'X')
t.add('full/head', [p.turned(tilt) for p in P])
t.add('full/turf', tufts(R, [(-1.5, 1.6), (1.6, 1.4), (1.4, -1.5)], tall=.34)); t.add('full/dune', [dune(-1.9, 1.9, -1.9, -.75, lambda x: .42+.12*x), dune(-1.8, 1.8, 2., .9, .75)])
t.save()
