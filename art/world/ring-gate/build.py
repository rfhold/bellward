"""The gate of the Oath Ring. Its face looks toward -Y, out of the ring."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "ring-parts"))
from ring import *

t = Thing('ring-gate', colors)
piers = []
for s in (-1, 1):
    piers += tower(R, (s*2.35, 0), (.86, .9), -.2, 8, .457, .75, ('Stone', 'Stone', 'Dark', 'Lit'), .018, .36, .04)
    piers += [Solid.box((1.62, 1.68, .1), 'Stone', (s*2.35, 0, 3.72)), Solid.box((.5, .5, .2), 'Lit', (s*2.35, 0, 3.8)), lump(R, (.46, .46, .44), 12, 'Gilt').moved(s*2.35, 0, 4.18)]
    piers.append(Solid.box((1.75, 1.8, .26), 'Lit', (s*2.35, 0, 3.46)))
    piers.append(Solid.box((1.05, .9, 1.3), 'Stone', (s*3.6, 0, -.1)))
    piers.append(Solid.box((1.15, 1., .18), 'Lit', (s*3.6, 0, 1.2)))
t.add('full/piers', piers)
t.add('full/step', [Solid.box((.98, .92, .06), R.choice(('Lit', 'Stone', 'Lit')), ((i-1)*1.0, (k-.5)*.95, -.02)) for i in range(3) for k in range(2)]+[Solid.box((.88, .5, .045), 'Stone', ((i-1)*.9, -1.25, -.01)) for i in range(3)])
t.add('full/banners', [b for s in (-1, 1) for b in banner(s*2.35, -.95, 3.2, .84, 2.2)])
poles = [tube([(s*1.62, y, 0), (s*1.62, y, h)], [.09, .08], 'Beam', 7) for s in (-1, 1) for y, h in ((-.72, 4.1), (.75, 4.35))]
t.add('full/poles', poles+[lump(R, (.24, .24, .24), 8, 'Brass').moved(s*1.62, y, h+.08) for s in (-1, 1) for y, h in ((-.72, 4.1), (.75, 4.35))])
t.add('full/cloth', awning(3.24, -.8, .8, 3.72, 4.2, ('Red', 'Red', 'Cream', 'Blue', 'Cream', 'Red', 'Red'), drop=.4))
t.add('full/oath', [oath(0, -1.08, 3.62, .44, .07)]+[rope([(s*.3, -1.05, 3.98), (s*.55, -.9, 4.02)], .02, 'Rope') for s in (-1, 1)])
t.add('full/turf', tufts(R, [(s*R.uniform(1.6, 4.1), q*R.uniform(1., 1.1)) for s in (-1, 1) for q in (-1, 1) for _ in range(2)]))
t.save()
