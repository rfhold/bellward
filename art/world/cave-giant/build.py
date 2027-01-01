"""The head of a king for Deepgate, taller than two men, which the masons never finished. One half of his face is done; the other is still a stack of raw blocks behind a scaffold."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, Stone=(170, 156, 130), Face=(194, 180, 152), Cut=(150, 135, 112), Raw=(156, 142, 122), Dim=(126, 114, 102), Groove=(82, 72, 66), Pole=(134, 98, 66), Plank=(168, 128, 86), Rope=(176, 148, 104))
t = Thing('cave-giant', colors); done = shade(R, ('Stone', 'Face', 'Face'), .6); cut = shade(R, ('Cut', 'Stone', 'Face')); raw = shade(R, ('Dim', 'Raw', 'Cut'))
# He looks up a little, for one looks down on him.
M = Matrix.Translation((0, .55, .75)) @ Matrix.Rotation(rad(-24), 4, 'X')


def oval(rows, m, n=14, p=.72):
    """Rows of a rounded box: (z, half width, half depth, y)."""
    f = lambda c: math.copysign(abs(c)**p, c)
    return Solid.loft([[vec(f(math.cos(a))*w, y+f(math.sin(a))*d, z) for a in [q*math.tau/n for q in range(n)]] for z, w, d, y in rows], 'rock', cap0='rock', cap1='rock').painted(m)


t.add('full/head', [oval([(-.3, 1.15, 1.2, .3), (.5, 1.65, 1.55, .15), (1.5, 1.95, 1.8, .05), (2.5, 2.0, 1.9, .05), (3.3, 1.95, 1.9, .05)], done).turned(M)])
t.add('full/crown', [oval([(3.0, 2.15, 2.1, .05), (3.12, 2.24, 2.2, .05), (3.7, 2.24, 2.2, .05), (3.8, 2.12, 2.1, .05)], cut).turned(M)])
t.add('full/points', [Solid.loft([[vec(a*w, b*.34, z) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for z, w in ((0, .42), (.55, .46), (.95, .16))], 'rock', cap1='rock').painted(done).turned(M @ Matrix.Translation((math.sin(rad(q))*1.95, .05-math.cos(rad(q))*1.9, 3.68)) @ Matrix.Rotation(rad(q), 4, 'Z')) for q in (-150, -100, -50, 0, 50)])
f = [beam((-.25, -1.98, 2.62), (-1.35, -1.72, 2.48), .52, .42, 'Face'), beam((.25, -1.98, 2.62), (1.2, -1.78, 2.5), .52, .42, 'Stone')]
f += [Solid.box((.86, .26, .34), 'Groove', (s*.82, -1.78, 2.02)) for s in (-1, 1)]+[lump(R, (.66, .4, .32), 11, 'Face').moved(s*.82, -1.8, 2.12) for s in (-1, 1)]
f += [Solid.loft([[vec(-w, -1.7, z), vec(w, -1.7, z), vec(w*.6, -1.75-d, z), vec(-w*.6, -1.75-d, z)] for z, w, d in ((1.05, .50, .62), (1.25, .56, .82), (1.9, .30, .52), (2.6, .30, .28))], 'rock', cap0='rock', cap1='rock').painted(done)]
f += [lump(R, (.95, .5, .8), 12).painted(done).moved(s*1.12, -1.55, 1.35) for s in (-1, 1)]
t.add('full/face', [q.turned(M) for q in f])
# Moustache and beard in broad locks that end in the block below.
b = [tube([(s*.1, -2.05, .95), (s*.75, -2.05, .8), (s*1.35, -1.75, .25), (s*1.5, -1.6, -.3)], [.26, .30, .24, .10], 'rock', 7).painted(done) for s in (-1, 1)]
b += [tube([(x, -1.65, .55), (x*1.05, -2.0, -.3), (x*.9, -2.1, -1.1), (x*.7, -1.95, -1.8)], [.36, .40, .34, .2], 'rock', 7).painted(done) for x in (-1.15, -.6, 0, .6, 1.1)]
t.add('full/beard', [q.turned(M) for q in b])
# The raw half: blocks that wedges have not split yet.
t.add('full/raw', [Solid.box((w, d, h), 'rock', (x, y, z)).painted(raw) for x, y, z, w, d, h in ((2.1, .5, .5, 1.5, 3.4, 1.5), (2.0, .9, 2.0, 1.4, 2.8, 1.2), (1.75, 1.3, 3.2, 1.35, 2.3, 1.0), (2.75, -.5, .4, .9, 1.4, .9), (-.4, 2.6, .4, 4.2, 1.2, 2.3), (.9, 2.4, 2.7, 1.7, 1.1, .8))])
t.add('full/wedges', [Solid.box((.09, .14, .3), 'Rust', (2.86, y, 1.9)) for y in (-.7, -.2, .3, .8, 1.3)]+[Solid.box((.14, .09, .3), 'Rust', (x, -.52, 3.05)) for x in (1.55, 1.95, 2.35)])
t.add('full/bed', [Solid.box((7.4, 6.4, .45), 'rock', (0, .3, -.1)).painted(raw), Solid.box((6.4, 5.4, .5), 'rock', (0, .4, .3)).painted(raw)])
# Poles, two floors of planks and a ladder on that side.
P = [(3.3, -1.9), (3.3, .4), (3.3, 2.6), (4.35, -1.9), (4.35, .4), (4.35, 2.6)]
t.add('full/scaffold', [tube([(x, y, -.1), (x+R.uniform(-.05, .05), y, h)], [.09, .075], 'Pole', 6) for (x, y), h in zip(P, (4.3, 4.5, 4.1, 3.6, 4.4, 3.5))]+[beam((3.82, -2.2, z), (3.82, 2.9, z), .10, 1.15, 'Plank') if 0 else Solid.box((.36, 5.1, .08), m, (3.42+.39*k, .35+.1*k, z)) for z in (1.75, 3.2) for k, m in enumerate(('Plank', 'Pole', 'Plank'))]+[beam((x, -2.1, z-.08), (x, 2.8, z-.08), .1, .1, 'Pole') for x in (3.3, 4.35) for z in (1.72, 3.17)]+[beam((4.4, -1.9, .3), (4.4, .4, 1.7), .08, .08, 'Pole')])
t.add('full/ladder', [beam((3.55+q*.5, -3.1, -.05), (3.55+q*.5, -2.25, 2.4), .08, .08, 'Pole') for q in (0, 1)]+[beam((3.5, -3.0+.85*k/7*1.05, .25+.29*k), (4.1, -3.0+.85*k/7*1.05, .25+.29*k), .06, .06, 'Plank') for k in range(7)])
t.add('full/knots', [lump(R, (.26, .26, .2), 8, 'Rope').moved(x, y, z) for (x, y) in P for z in (1.68, 3.12)])
t.add('full/chips', [lump(R, (a, a*.8, a*.6), 8).painted(cut).moved(x, y, a*.2) for x, y, a in ((-2.6, -3.1, .5), (-1.4, -3.4, .32), (.3, -3.5, .42), (2.0, -3.3, .6), (-3.9, -1.2, .4), (-4.0, 1.4, .55))])
t.save()
