"""An old web between three fangs of ice, white with frost, with icicles on its threads."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, Frost=(236, 244, 248), Frost2=(206, 224, 234), I0=(30, 62, 96), I1=(48, 90, 128), I2=(78, 128, 164), I3=(150, 196, 220), Husk=(74, 82, 100))
t = Thing('ice-web', colors); ice = lit('I0', 'I1', 'I2', 'I3')
fang = lambda x, y, h, r, lx, ly: Solid.loft([ring(x+lx*k*h, y+ly*k*h, z*h-.1, r*q, 7, R.random()) for z, q, k in ((0, 1.15, 0), (.3, .9, .02), (.65, .62, .07), (.88, .36, .13), (1., .05, .17))], 'rock', cap0='rock', cap1='rock').painted(ice)
F = [(-2.6, 1.9, 4.8, .8, .35, -.3), (0, -.7, 4.3, .8, 0, .35), (2.6, 1.8, 5.1, .85, -.35, -.3)]
t.add('full/fangs', [fang(*f) for f in F]+[fang(x, y, h, r, 0, 0) for x, y, h, r in ((-3.2, 2.3, 1.7, .4), (-1.9, 2.3, 1.3, .35), (3.3, 2.2, 1.6, .4), (.5, -1.2, 1.1, .32), (-.5, -.9, 1.5, .36), (.3, 2.3, 1.9, .5))])
# Two wheels, one between each pair of fangs.
for mx, my, wx, wy, z, r in ((-1.22, .68, .70, -.71, 2.45, 1.62), (1.22, .64, .71, .70, 2.45, 1.62)):
    at = lambda a, k: vec(mx+wx*math.cos(a)*r*k, my+wy*math.cos(a)*r*k-.18*(1-k)**2, z+math.sin(a)*r*k*1.05)
    S = [i*math.tau/9+R.uniform(-.09, .09) for i in range(9)]
    t.add('full/web', [tube([at(a, 0), at(a, 1.12)], [.05, .06], 'Frost', 4) for a in S])
    for k in (.26, .46, .66, .84, 1.0):
        for a, b in zip(S, S[1:]+[S[0]+math.tau]):
            if R.random() < .10: continue
            m = at((a+b)/2, k*.90); t.add('full/web', [tube([at(a, k), m, at(b, k)], [.045, .045, .045], ('Frost', 'Frost2')[R.random() < .4], 4)])
            if k > .4 and R.random() < .42:
                h = R.uniform(.18, .5); t.add('full/drops', [Solid.loft([ring(m.x, m.y, m.z+.03, .05, 5), ring(m.x, m.y, m.z-h, .008, 5)], 'I3', cap0='I3')])
# What it caught hangs in it, wrapped and frozen.
t.add('full/prey', [lump(R, (.62, .5, 1.25), 11).painted(lit('Husk', 'Frost2', 'Frost')).moved(-1.25, .55, 1.75), lump(R, (.4, .34, .7), 9).painted(lit('Husk', 'Frost2', 'Frost')).moved(1.5, .85, 1.55)])
t.save()
