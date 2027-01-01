"""The black wheel that lifts slag to the volcanic shaft, with a bucket on its chain."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, Black0=(46, 40, 44), Black1=(70, 60, 62), Black2=(98, 86, 86), Iron0=(74, 74, 86), Iron1=(118, 116, 124), Coal=(44, 42, 52), **{'glow slag': (255, 118, 44)})
t = Thing('cave-hoist', colors)
Z, W = 3.3, 2.35
at = lambda a, r, y: vec(math.cos(a)*r, y, Z+math.sin(a)*r)
N = 14; A = [math.tau*k/N for k in range(N+1)]
for y in (-.42, .42):
    t.add('full/rim', [beam(at(a, W, y), at(b, W, y), .20, .34, ('Black1', 'Black2')[k % 2], up=(0, 1, 0)) for k, (a, b) in enumerate(zip(A, A[1:]))])
    t.add('full/hoop', [beam(at(a, W+.19, y), at(b, W+.19, y), .24, .06, 'Iron1', up=(0, 1, 0)) for a, b in zip(A, A[1:])])
    t.add('full/spokes', [beam(at(a, .2, y), at(a, W-.1, y), .16, .20, 'Black1', up=(0, 1, 0)) for a in A[:-1:2]])
# Boards between both rims, on which somebody walks to turn it.
t.add('full/treads', [beam(at(a, W-.10, -.42), at(a, W-.10, .42), .46, .08, 'Black2') for a in A[:-1]])
t.add('full/axle', [tube([(0, -1.35, Z), (0, 1.35, Z)], [.20, .20], 'Iron1', 8), tube([(0, -.55, Z), (0, .55, Z)], [.42, .42], 'Iron0', 8)])
for y in (-1.05, 1.05):
    t.add('full/trestle', [beam((s*1.75, y*1.15, -.1), (s*.08, y, Z+.35), .34, .34, 'Black0', up=(0, 1, 0)) for s in (-1, 1)]+[beam((-1.1, y*1.08, 1.05), (1.1, y*1.08, 1.05), .22, .22, 'Black1', up=(0, 1, 0)), Solid.box((.7, .5, .3), 'Iron0', (0, y, Z-.12))])
# The arm carries the chain out over the pit, and a bucket with hot slag hangs from it.
t.add('full/arm', [beam((-.2, 1.05, Z+.4), (-3.0, 1.05, Z+1.75), .26, .30, 'Black1', up=(0, 1, 0)), beam((-1.7, 1.05, -.05), (-2.35, 1.05, Z+1.4), .22, .22, 'Black0', up=(0, 1, 0)), tube([(-2.9, 1.05, Z+1.65), (-2.9, 1.05, 1.95)], [.05, .05], 'Iron1', 5)])
t.add('full/bucket', [Solid.loft([ring(-2.9, 1.05, z, r, 9) for z, r in ((.95, .34), (1.1, .46), (1.65, .56))], 'Iron0', cap0='Iron0', cap1='Coal'), Solid.loft([ring(-2.9, 1.05, z, r, 9) for z, r in ((1.55, .62), (1.70, .62))], 'Iron1', cap0='Iron1', cap1='Coal'), lump(R, (.85, .85, .42), 9).painted(shade(R, ('glow slag', 'Coal', 'glow slag'))).moved(-2.9, 1.05, 1.58)]+[beam((-2.9+s*.5, 1.05, 1.68), (-2.9, 1.05, 2.0), .06, .06, 'Iron1') for s in (-1, 1)])
t.add('full/slag', [rock(w, d, h, ('Coal', 'Black1', 'Coal'), 9).moved(x, y, -.05) for x, y, w, d, h in ((-3.1, .4, 1.2, 1.0, .6), (-3.7, 1.4, .8, .7, .4), (2.3, .3, .8, .7, .45))]+[lump(R, (.3, .28, .2), 6).painted(shade(R, ('glow slag', 'Coal', 'glow slag'))).moved(x, y, .0) for x, y in ((-2.6, .1), (-3.6, .3), (-3.2, 1.9))])
t.save()
