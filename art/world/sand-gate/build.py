"""The gate of Sandgate: two towers, an arch and a banner of the caravans. Its face looks toward -Y."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sand-parts"))
from sand import *

t = Thing('sand-gate', colors)
t.add('full/towers', [b for s in (-1, 1) for b in tower(R, (s*3.05, 0), (1.12, 1.23), -.2, 9, .476, .8, ('Stone', 'Stone', 'Lit', 'Dark'), .02, .4, .04)]+[Solid.box((2.16, 2.36, .14), 'Lit', (s*3.05, 0, 4.06)) for s in (-1, 1)])
# The opening is 4 m wide. Wedges make the arch, courses fill the front above it.
t.add('full/arch', voussoirs(R, 2., 2.52, 0, 1.24, 2.25, 11, ('Lit', 'Stone'), .62, .12))
t.add('full/sun', [disc((0, -.86, 4.12), .3, .1, 'Gilt', n=12, face='Shine')]+[beam((math.cos(a)*.36, -.82, 4.12+math.sin(a)*.36), (math.cos(a)*.5, -.8, 4.12+math.sin(a)*.5), .07, .06, 'Gilt', up=(0, 1, 0)) for a in (k*math.tau/12 for k in range(12))])
t.add('full/over', blocks(-2.05, 2.05, 0, 3.72, 4.5, 1.15, .4)+[Solid.box((4.3, 1.4, .16), 'Lit', (0, 0, 4.5))])
t.add('full/crown', crown(-2., 2., -.35, 4.66, .5, 4)+[c for s in (-1, 1) for c in crown(s*3.05-1.05, s*3.05+1.05, -.6, 4.14, .5, 2)])
t.add('full/banner', banner(-3.05, -1.24, 3.5, .8, 2., 'Red')+banner(3.05, -1.24, 3.5, .8, 2., 'Ochre'))
lamps = []
for s in (-1, 1): lamps += [beam((s*1.75, -.6, 2.75), (s*1.75, -1.15, 2.75), .08, .08, 'Beam')]+lantern(s*1.75, -1.12, 2.28, .8)
t.add('full/lamps', lamps); t.add('full/turf', tufts(R, [(s*R.uniform(2.1, 4.1), q*1.4) for s in (-1, 1) for q in (-1, 1) for _ in range(2)], tall=.36))
t.save()
