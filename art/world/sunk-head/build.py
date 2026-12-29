"""The head of a stone king, up to the chin in sand. It looks toward -Y."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sunk-parts"))
from sunk import *

t = Thing('sunk-head', colors)
def ring8(w, d, z, y=0.):
    return [vec(math.cos(math.tau*(i+.5)/8)*w, y+math.sin(math.tau*(i+.5)/8)*d, z) for i in range(8)]
P = [Solid.loft([ring8(.62, .62, -.5, -.1), ring8(.78, .8, .3, -.12), ring8(.9, .86, 1., -.05), ring8(.86, .82, 1.7), ring8(.62, .6, 2.1, .05)], 'Lit', cap0='Dark', cap1='Lit')]
# The cloth over the head falls to both sides in stripes.
for i in range(6):
    z = -.45+i*.36
    for s in (-1, 1):
        w = 1.42-.1*i
        P.append(Solid.box((.62, 1.1, .33), 'Ochre' if i % 2 else 'Stone', (s*(w-.36), .28, z)))
P.append(Solid.loft([ring8(1.12, 1.02, 1.68, .14), ring8(1.08, 1., 2., .16), ring8(.78, .74, 2.4, .2)], 'Stone', cap0='Dark', cap1='Stone'))
P.append(Solid.box((1.9, .16, .2), 'Gilt', (0, -.82, 1.66)))
P += [Solid.box((.16, .3, .5), 'Gilt', (0, -.9, 1.78)), Solid.loft([[vec(a*.2, -.76+b*.12, .85) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))], [vec(a*.1, -.76+b*.1, 1.45) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]], 'Stone', cap0='Dark', cap1='Lit')]
for s in (-1, 1): P += [Solid.box((.4, .12, .17), 'Gloom', (s*.4, -.8, 1.22)), Solid.box((.5, .16, .1), 'Stone', (s*.4, -.82, 1.42))]
P += [Solid.box((.56, .14, .1), 'Dark', (0, -.86, .56)), Solid.box((.34, .3, .8), 'Teal', (0, -.9, -.45))]
tilt = Matrix.Rotation(.2, 4, 'Y') @ Matrix.Rotation(-.1, 4, 'X')
t.add('full/head', [p.turned(tilt) for p in P])
t.add('full/dune', [dune(-1.9, 1.9, -1.9, -.75, lambda x: .42+.12*x), dune(-1.8, 1.8, 2., .9, .75)])
t.save()
