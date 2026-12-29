"""A lookout of scrap iron with a fire basket."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'ember-parts'))
from ember import *

t = Thing('ember-tower', colors)
t.add('full/foot', [column(R, x, y, .62, h, 0.) for x, y, h in ((-.8, -.8, 1.25), (.8, -.75, 1.4), (-.75, .8, 1.35), (.8, .8, 1.2), (0, 0, 1.3), (0, -1., 1.05), (-1., 0, 1.15), (1., .05, 1.2))])
t.add('full/legs', [beam((sx*1.05, sy*1.05, .4), (sx*.95, sy*.95, 4.35), .18, .18, 'Iron') for sx in (-1, 1) for sy in (-1, 1)]+[beam((-1.02, y, 1.5), (1.02, y, 3.6), .1, .1, 'Rust') for y in (-1., 1.)]+[beam((x, 1.02, 1.5), (x, -1.02, 3.6), .1, .1, 'Rust') for x in (-1., 1.)])
t.add('full/deck', [Solid.box((.4, 2.5, .12), R.choice(('Wood', 'Char')), (-1.05+.42*i, 0, 3.7)) for i in range(6)])
t.add('full/guard', plate(-.62, -1.22, 4.25, 1.15, .85, .05, 'Rust')+plate(.6, -1.24, 4.2, 1.2, .8, -.05, 'Plate')+[p.turned(Matrix.Rotation(rad(90*s), 4, 'Z')) for s in (-1, 1) for p in plate(0, -1.22, 4.22, 2.2, .8, .03*s, 'Dull')]+[spike(x, -1.24, 4.5, .6, (0, -.12)) for x in (-1., -.35, .35, 1.)])
t.add('full/fire', bowl(.35, .35, 3.75, .95))
t.add('full/ladder', [beam((s*.25-.4, 1.75, -.1), (s*.25-.4, 1.2, 3.8), .08, .08, 'Wood') for s in (-1, 1)]+[beam((-.68, 1.75-.55*k/8, .3+.42*k), (-.12, 1.75-.55*k/8, .3+.42*k), .05, .05, 'Heart') for k in range(8)])
t.save()
