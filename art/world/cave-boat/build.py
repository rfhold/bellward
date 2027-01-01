"""A river boat that lay here when the water went. One side is gone, and its ribs and mast still stand."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, H0=(84, 58, 46), H1=(120, 84, 62), H2=(158, 116, 82), H3=(188, 146, 106), Paint=(126, 58, 50), Sail=(178, 164, 140), Sail2=(146, 130, 110), Rope=(170, 140, 96), Mud=(112, 98, 82), Mud2=(136, 120, 100))
t = Thing('cave-boat', colors); wood = lit('H0', 'H1', 'H2', 'H3', rough=.3)
roll = Matrix.Rotation(rad(-13), 4, 'X')
W = [(-3.7, .06, 1.15, 2.35), (-2.9, .62, .55, 1.75), (-1.6, 1.05, .16, 1.38), (0, 1.18, .05, 1.25), (1.6, 1.05, .10, 1.32), (2.8, .78, .28, 1.55), (3.3, .62, .45, 1.8)]
def side(s, a=0, b=len(W)-1, high=1.):
    """One wall of the hull, in strakes."""
    out = []
    for i in range(a, b):
        (x0, w0, l0, t0), (x1, w1, l1, t1) = W[i], W[i+1]
        for j in range(4):
            if high < 1 and j > 1 and i in (2, 3): continue
            at = lambda x, w, l, t, k, o=0.: vec(x, s*(w*(.35+.65*math.sin(k*1.5708)**.7)+o), l+(t-l)*k)
            p, q = j/4, (j+1)/4+.015; P = [at(x0, w0, l0, t0, p), at(x1, w1, l1, t1, p), at(x1, w1, l1, t1, q), at(x0, w0, l0, t0, q)]; I = [v-vec(0, s*.09, 0) for v in P]
            c = Solid.mesh(P+I, [(0, 1, 2, 3), (7, 6, 5, 4), (4, 5, 1, 0), (3, 2, 6, 7), (5, 6, 2, 1), (4, 0, 3, 7)] if s < 0 else [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (7, 6, 2, 3), (1, 2, 6, 5), (7, 3, 0, 4)], 'rock')
            out.append(c.painted((lambda P, m: 'Paint') if j == 3 else shade(R, ('H1', 'H2', 'H1'))).turned(roll))
    return out
t.add('full/hull', side(1)+side(-1, high=.5)+[Solid.loft([[vec(x, y*w*.42, l+z) for y, z in ((-1, 0), (1, 0), (1, .1), (-1, .1))] for x, w, l, _ in W], 'H0', cap0='H0', cap1='H0').turned(roll)])
# Its ribs show where the planks are gone.
t.add('full/ribs', [tube([(x, -w*1.02, h+.15), (x, -w*.85, l+(h-l)*.45), (x, 0, l+.12), (x, w*.85, l+(h-l)*.45), (x, w*.98, h)], [.07, .09, .10, .09, .07], 'H3', 5).turned(roll) for x, w, l, h in ((-2.2, .85, .3, 1.5), (-1.3, 1.0, .12, 1.35), (-.4, 1.05, .08, 1.3), (.5, 1.05, .08, 1.3), (1.4, .98, .1, 1.35), (2.2, .85, .2, 1.45))])
t.add('full/stem', [tube([(-3.6, 0, .9), (-3.95, 0, 1.9), (-4.05, 0, 2.7), (-3.7, 0, 3.05)], [.13, .13, .12, .06], 'H2', 6).turned(roll), beam((3.3, -.65, 1.75), (3.3, .65, 1.75), .14, .16, 'H2').turned(roll)])
# The mast leans, and a rag of its sail hangs from the yard.
t.add('full/mast', [tube([(.3, .1, .1), (.55, .75, 2.4), (.7, 1.25, 4.3)], [.15, .12, .08], 'H1', 7), tube([(-1.1, 1.0, 3.75), (.65, 1.1, 3.7), (2.2, 1.15, 3.2)], [.06, .08, .05], 'H2', 6), tube([(.7, 1.25, 4.2), (-3.6, .3, 2.6)], [.025, .025], 'Rope', 4), tube([(.7, 1.25, 4.2), (3.2, .5, 1.7)], [.025, .025], 'Rope', 4)])
cloth(t, 'full/sail', [f for a, b, la, lb, m in ((-1.0, -.3, 1.0, 1.5, 'Sail'), (-.3, .4, 1.5, 1.1, 'Sail2'), (.4, 1.2, 1.1, 1.7, 'Sail'), (1.2, 2.0, 1.7, .7, 'Sail2')) for z in (lambda x: 3.75 if x < .65 else 3.70-.32*(x-.65),) for P in ([vec(a, 1.0, z(a)), vec(b, 1.0, z(b)), vec(b, .86, z(b)-lb), vec(a, .86, z(a)-la)],) for f in ((P, m), ([p+vec(0, .02, 0) for p in reversed(P)], m))])
t.add('full/mud', [lump(R, (w, d, .5), 10).painted(shade(R, ('Mud', 'Mud2', 'Mud'))).moved(x, y, -.2) for x, y, w, d in ((-2.6, -.8, 1.8, 1.2), (.2, -1.1, 2.6, 1.1), (2.6, -.7, 1.8, 1.2), (1.2, 1.0, 2.8, 1.2), (-1.7, 1.0, 2.4, 1.1))]+[beam((1.6, -1.9, .06), (3.9, -1.4, .12), .10, .10, 'H2'), Solid.box((.5, .26, .05), 'H3', (3.9, -1.4, .08))])
t.save()
