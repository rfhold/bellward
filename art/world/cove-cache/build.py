"""Crates and casks under a tarred cloth, half in the sand."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cove-parts'))
from cove import *

t = Thing('cove-cache', colors)
box = lambda x, y, z, w, d, h, m: [Solid.box((w, d, h), m, (x, y, z)), Solid.box((w+.05, .07, h*.98), 'Hull', (x, y-d/2, z)), Solid.box((.09, d+.05, .09), 'Hull', (x-w/2+.05, y, z+h-.06)), Solid.box((.09, d+.05, .09), 'Hull', (x+w/2-.05, y, z+h-.06))]
t.add('full/crates', box(-.75, .1, -.06, 1.05, .9, .85, 'Oak')+box(.4, .2, -.06, 1.1, .95, .9, 'Plank')+box(-.2, .2, .82, .95, .8, .7, 'Oak'))
t.add('full/casks', cask(1.35, -.15, -.05, 1.)+[p.turned(Matrix.Rotation(math.pi/2, 4, 'X')).moved(-1.5, -.1, .3) for p in cask(0, 0, 0, .9, 'Oak')])
C = [[(-1.45, .85, -.05), (-1.3, .7, .95), (-.6, .72, 1.62), (.3, .72, 1.62), (1.05, .75, .98), (1.15, .9, -.05)], [(-1.42, .25, .5), (-1.3, .2, .92), (-.66, .2, 1.6), (.28, .2, 1.6), (1.02, .2, .96), (1.12, .2, .45)], [(-1.35, -.45, .72), (-1.25, -.4, .86), (-.62, -.28, 1.46), (.24, -.28, 1.5), (.98, -.36, .92), (1.06, -.42, .7)]]
def cloth(u, v):
    a, b = min(int(u*5), 4), min(int(v*2), 1); f, g = u*5-a, v*2-b; P = lambda i, k: vec(*C[i][k])
    return P(b, a).lerp(P(b, a+1), f).lerp(P(b+1, a).lerp(P(b+1, a+1), f), g)+vec(0, 0, .035+.035*math.sin(u*23+v*3)+(.05*math.sin(u*31) if v == 1 else 0))
t.add('full/cloth', [sheet(cloth, 10, 4, lambda i, j: tone('Plum' if j == 3 else 'Night', (1.3, 1.12, 1.4, 1.2)[(i*3+j) % 4]*(.8 if j == 3 else 1)), .05, (0, 0, 1))])
t.add('full/rope', [tube([(-1.38, -.1, .8), (-.65, -.05, 1.6), (.28, -.05, 1.62), (1.08, -.1, .86)], [.03]*4, 'Rope', 5)])
t.save()
