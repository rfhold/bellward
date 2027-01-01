"""The gate of North Watch: two piers and a covered gallery over the road. The way through is 5 m wide."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'north-parts'))
from north import *

t = Thing('north-gate', colors)
for s in (-1, 1):
    a, b = sorted((s*2.5, s*3.9))
    t.add('full/pier', rows(a, b, -.12, 3.3, deep=1.8, long=.75)+[stone(s*3.2, 0, 3.28, 1.6, 2., .24, 'Lime')])
    t.add('full/brace', [beam((s*2.55, y, 2.35), (s*1.5, y, 3.5), .16, .16, 'Beam') for y in (-.6, .6)])
t.add('full/floor', [beam((-4., y, 3.62), (4., y, 3.62), .24, .26, 'Beam') for y in (-.85, 0, .85)]+[Solid.box((.36, 2.2, .08), R.choice(('Oak', 'Plank')), (-3.8+i*.38, 0, 3.74)) for i in range(21)])
t.add('full/parapet', planks(-3.9, 3.9, 3.8, 4.75, -1.)+planks(-3.9, 3.9, 3.8, 4.75, 1.)+[beam((-4, y, 4.8), (4, y, 4.8), .16, .12, 'Beam') for y in (-1, 1)])
t.add('full/posts', [Solid.box((.18, .18, 2.2), 'Beam', (x, y, 3.7)) for x in (-3.85, -1.3, 1.3, 3.85) for y in (-1, 1)])
t.add('full/roof', gable(7.9, 2.2, 5.85, 1.35, .4))
t.add('full/flags', flag(-3.2, -.98, 3.1, .85, 2.)+flag(3.2, -.98, 3.1, .85, 2.))
t.add('full/lanterns', [q for s in (-1, 1) for q in [beam((s*1.9, -1., 3.6), (s*1.9, -1.35, 3.6), .06, .06, 'Iron')]+lantern(s*1.9, -1.32, 2.95, .8)])
t.add('full/bell', [beam((0, 0, 5.8), (0, 0, 5.4), .06, .06, 'Iron'), Solid.loft([ring(0, 0, z, r, 10) for z, r in ((4.82, .36), (4.92, .29), (5.2, .22), (5.4, .1))], 'Bronze', cap0='Iron', cap1='Bronze')])
t.add('full/ivy', list(ivy(3.5, -.92, 2.4, 8)))
t.add('full/turf', H.tufts(R, [(-3.9, -1.), (-2.6, -1.05), (2.7, 1.), (4., .6), (3.2, -1.1)])); 
t.save()
