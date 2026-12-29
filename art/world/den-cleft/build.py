"""A cleft between leaning slabs of dark rock, with snow on their backs."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "wild-parts"))
from wild import *

t = Thing('den-cleft', colors)


def slab(foot, top, wide, deep, snow=.16):
    """A shard from its foot to its slanting top, with a drift on the upper side."""
    a, b = Vector(foot), Vector(top)
    k = [(-1, -1), (1, -1.1), (1.15, .2), (.7, 1), (-.8, 1.05), (-1.1, .1)]
    ring_ = lambda c, w, d, tilt=0.: [vec(c.x+x*w, c.y+y*d, c.z+tilt*x) for x, y in k]
    m = a.lerp(b, .55)
    body = Solid.loft([ring_(a, wide, deep), ring_(m, wide*.86, deep*.9), ring_(b, wide*.5, deep*.62, .32*(1 if b.x > a.x else -1))],
                      lambda i, j: ('Dark', 'Stone', 'Lit', 'Stone', 'Dark', 'Stone')[(j+i) % 6], cap1='Lit')
    top_ = ring_(b, wide*.56, deep*.68, .32*(1 if b.x > a.x else -1))
    cap = Solid.loft([[p+vec(0, 0, -.06) for p in top_], [p+vec(0, 0, snow) for p in top_], [b.lerp(p, .6)+vec(0, 0, snow*2) for p in top_]], 'Snow', cap1='Snow')
    return body, cap


rock, snow = [], []
for foot, top, w, d in (((-2.75, -.2, -.2), (-.75, .1, 5.7), 1.05, 1.9), ((2.8, .1, -.2), (.95, .5, 4.5), 1., 1.8),
                        ((-4.35, .5, -.2), (-3.35, .7, 3.1), .85, 1.3), ((4.3, .6, -.2), (3.3, .9, 2.4), .8, 1.25),
                        ((-1.2, 2.7, -.2), (-1.5, 2.5, 4.3), 1.5, .8), ((1.5, 2.7, -.2), (1.7, 2.4, 3.3), 1.4, .8)):
    b, c = slab(foot, top, w, d)
    rock.append(b); snow.append(c)
for x, y, s in ((-3.6, -1.8, .9), (3.7, -1.6, 1.1), (-5.1, -.6, .7), (4.9, -.8, .6)):
    rock.append(stone((s*1.3, s*1.1, s), (x, y, s*.2)))
for x, y, a, b in ((-3.2, -2.1, 2.2, .7), (3.1, -2., 2.4, .8), (-.4, 3.6, 5.5, 1.2)):
    snow.append(lump(R, (a, 1.3, b), 13, 'Snow').painted(lambda P, m: 'Shade' if sum(p.z for p in P)/len(P) < .1 else 'Snow').moved(x, y, 0))
ice = [tube([(x, -1.35+abs(x)*.1, z), (x, -1.4+abs(x)*.1, z-h)], [.1, 0], 'Shade', 5) for x, z, h in ((-.75, 3.55, .9), (-.35, 3.7, .55), (.1, 3.75, 1.05), (.5, 3.6, .6), (.85, 3.4, .8))]
lintel = [stone((3., 2.6, .9), (.05, .1, 3.75))]
floor = [Solid.box((3.4, 3.2, .05), 'Deep', (0, .1, -.02)), Solid.box((3.6, .1, 3.3), 'Deep', (0, 1.72, 0))]
t.add('full/rock', rock); t.add('full/snow', snow); t.add('full/ice', ice); t.add('full/lintel', lintel); t.add('full/floor', floor)
t.save()
