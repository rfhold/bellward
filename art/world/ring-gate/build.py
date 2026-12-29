"""The gate of the Oath Ring. Its face looks toward -Y, out of the ring."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "ring-parts"))
from ring import *

t = Thing('ring-gate', colors)
piers = []
for s in (-1, 1):
    for i in range(6):
        w = 1.7-.06*i
        piers.append(Solid.box((w, w*1.05, .6), ('Stone', 'Dark', 'Stone')[i % 3], (s*2.35, 0, -.2+i*.61)))
    piers.append(Solid.box((1.75, 1.8, .26), 'Lit', (s*2.35, 0, 3.46)))
    piers.append(Solid.box((1.05, .9, 1.3), 'Stone', (s*3.6, 0, -.1)))
    piers.append(Solid.box((1.15, 1., .18), 'Lit', (s*3.6, 0, 1.2)))
t.add('full/piers', piers)
t.add('full/step', [Solid.box((3., 1.9, .06), 'Lit', (0, 0, -.02)), Solid.box((2.7, .5, .04), 'Stone', (0, -1.25, -.01))])
t.add('full/banners', [b for s in (-1, 1) for b in banner(s*2.35, -.95, 3.2, .84, 2.2)])
poles = [tube([(s*1.62, y, 0), (s*1.62, y, h)], [.09, .08], 'Beam', 7) for s in (-1, 1) for y, h in ((-.72, 4.1), (.75, 4.35))]
t.add('full/poles', poles+[lump(R, (.24, .24, .24), 8, 'Brass').moved(s*1.62, y, h+.08) for s in (-1, 1) for y, h in ((-.72, 4.1), (.75, 4.35))])
t.add('full/cloth', awning(3.24, -.8, .8, 3.72, 4.2, ('Red', 'Red', 'Cream', 'Blue', 'Cream', 'Red', 'Red'), drop=.4))
ringed = [beam((math.cos(a)*.42, -.98, 3.62+math.sin(a)*.42), (math.cos(b)*.42, -.98, 3.62+math.sin(b)*.42), .1, .12, 'Gilt', up=vec(0, 1, 0)) for a, b in ((k*math.tau/10, (k+1)*math.tau/10) for k in range(10))]
t.add('full/oath', ringed)
t.save()
