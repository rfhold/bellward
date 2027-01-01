"""The tower with the great lantern that gives the place its name."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'watch-parts'))
from watch import *

t = Thing('watch-tower', colors)
def course(z, r, h, n=12, turn=0., m=None):
    out = []
    for q in range(n):
        a, b = (q+turn)*math.tau/n, (q+turn+.97)*math.tau/n
        P = lambda c, e, zz: vec(math.cos(c)*e, math.sin(c)*e, zz)
        out.append(Solid.loft([[P(a, r-.5, zz), P(a, r, zz), P(b, r, zz), P(b, r-.5, zz)] for zz in (z, z+h-.02)], m or R.choice(('Ash', 'Mist', 'Flint', 'Ash')), cap0='Flint', cap1='Chip'))
    return out
wall = []
for i in range(13):
    wall += course(-.12+.44*i, 1.95-.032*i, .44, 12, .5*(i % 2), 'Moss' if i == 0 else None)
t.add('full/wall', wall+[Solid.loft([ring(0, 0, z, 1.35, 12) for z in (0, 5.4)], 'Shade')])
t.add('full/ledge', course(5.58, 2.15, .26, 14, 0, 'Lime')+[Solid.loft([ring(0, 0, 5.6, 1.8, 14), ring(0, 0, 5.8, 1.8, 14)], 'Slate', cap1='Slate')]+H.drum(R, .9, 1.68, 5.79, 5.86, 11, ('Slate', 'Iron', 'Slate')))
t.add('full/crown', [b for q in range(7) for b in [stone(0, 0, 0, .62, .34, .5).turned(Matrix.Rotation(q*math.tau/7+math.pi/2+math.tau/14, 4, 'Z')).moved(math.cos(q*math.tau/7+math.tau/14)*1.92, math.sin(q*math.tau/7+math.tau/14)*1.92, 5.82)]])
t.add('full/door', [Solid.box((1.1, .24, 1.95), 'Pit', (0, -1.88, .1))]+[Solid.box((.25, .14, 1.85), ('Board', 'Plank')[i % 2], (-.39+.26*i, -1.99, .1)) for i in range(4)]+[Solid.box((1.04, .08, .1), 'Iron', (0, -2.08, z)) for z in (.5, 1.5)]+list(arch(0, -1.92, 1.95, .56, .28, .5, .4, 7))+[stone(0, -2.35, -.1, 1.6, .8, .22, 'Lime')])
t.add('full/windows', [s for x, z in ((-.7, 3.4), (.7, 4.3)) for s in (Solid.box((.36, .2, .8), 'glow window', (x, -1.62, z)), Solid.box((.52, .3, .12), 'Lime', (x, -1.66, z-.1)), Solid.box((.52, .3, .14), 'Lime', (x, -1.66, z+.8)))])
G = 5.85
t.add('full/great', [Solid.loft([ring(0, 0, G+a, r) for a, r in ((0, .95), (.18, .95))], 'Iron', cap1='Iron'), Solid.loft([ring(0, 0, G+a, r) for a, r in ((.18, .62), (.8, .82), (1.55, .7))], 'glow fire'), Solid.loft([ring(0, 0, G+a, r) for a, r in ((1.55, 1.16), (1.62, 1.12), (2.33, .26))], 'Iron', cap0='Iron')]+H.cone(R, 0, 0, G+1.6, 1.24, G+2.42, .24, 'Slate', 4, 14)+[Solid.loft([ring(0, 0, G+a, r) for a, r in ((2.34, .3), (2.48, .3), (2.56, .14), (2.66, .2), (2.76, .12), (2.95, .02))], 'Bronze')]+[beam(p, q, .08, .08, 'Iron') for p, q in zip(ring(0, 0, G+.15, .92), ring(0, 0, G+1.6, .92))]+[Solid.loft([ring(0, 0, G+.85, .97), ring(0, 0, G+.93, .97)], 'Bronze')])
t.add('full/flag', flag(0, -2.02, 5.3, .95, 2.))
t.add('full/lamp', [beam((.95, -1.75, 2.3), (.95, -2.2, 2.42), .05, .05, 'Iron')]+lantern(.95, -2.2, 1.72, .7))
t.add('full/ivy', list(ivy(-1.35, -1.52, 3.1, 12)))
t.add('full/turf', H.tufts(R, [(math.cos(a)*2.15, math.sin(a)*2.15) for a in (.2, .9, 1.7, 2.4, 3.2, 3.9, 5.6)])); t.add('full/moss', H.moss(R, [(math.cos(a)*2.0, math.sin(a)*2.0, 5.86, .36) for a in (.5, 2.9, 4.3)]))
t.save()
