"""First Bell: the great bell that newcomers ring when they are done."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "town-parts"))
from town import *

t = Thing('town-bell', colors)
step = [Solid.loft([[vec(math.cos(k*math.tau/8+math.pi/8)*r, math.sin(k*math.tau/8+math.pi/8)*r, z) for k in range(8)] for z in (lo, hi)], m, cap1=top) for r, lo, hi, m, top in ((3.1, -.15, .14, 'Dark', 'Stone'), (2.6, .14, .28, 'Stone', 'Lit'))]
frame = []
for s in (-1, 1):
    for y in (-1, 1): frame.append(beam((s*2., y*1.15, .2), (s*1.62, y*.18, 4.7), .3, .3, 'Beam', up=(1, 0, 0)))
    frame.append(beam((s*1.86, -.95, 1.5), (s*1.86, .95, 1.5), .2, .24, 'Oak'))
    frame.append(beam((s*1.72, 0, 3.1), (s*.75, 0, 4.55), .18, .2, 'Oak', up=(0, 1, 0)))
frame.append(beam((-2.3, 0, 4.75), (2.3, 0, 4.75), .36, .4, 'Beam'))
roof = []
for s in (-1, 1):
    for i in range(6):
        x0, x1 = -2.55+i*.85, -2.55+(i+1)*.85-.01
        P = [vec(x0, s*1.35, 4.75), vec(x1, s*1.35, 4.75), vec(x1, 0, 5.75), vec(x0, 0, 5.75)]
        V = P+[p+vec(0, s*.06, .12) for p in P]
        F = [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]
        roof.append(Solid.mesh(V, F if s < 0 else [f[::-1] for f in F], ('Blue', 'Dark')[(i+(s > 0)) % 2]))
prof = ((1.06, 2.05), (1.12, 2.16), (.93, 2.42), (.76, 2.95), (.68, 3.5), (.5, 3.86), (.2, 4.02))
bell = [Solid.loft([[vec(math.cos(k*math.tau/14)*r, math.sin(k*math.tau/14)*r, z) for k in range(14)] for r, z in prof],
                   lambda i, k: 'Shine' if i in (0, 3) else 'Brass', cap0='Deep', cap1='Brass'),
        tube([(0, 0, 3.98), (0, 0, 4.6)], [.13, .13], 'Iron', 6), tube([(0, 0, 2.3), (0, 0, 1.92)], [.07, .06], 'Iron', 6), lump(R, (.34, .34, .32), 10, 'Iron').moved(0, 0, 1.82)]
for k in range(8):
    a = k*math.tau/8
    bell.append(Solid.box((.17, .05, .24), 'glow rune').turned(Matrix.Rotation(a+math.pi/2, 4, 'Z')).moved(math.cos(a)*.79, math.sin(a)*.79, 2.98))
rope = [tube([(0, 0, 1.72), (.05, -.05, 1.2), (0, 0, .75)], [.035, .035, .035], 'Rope', 5), lump(R, (.15, .15, .24), 8, 'Red').moved(0, 0, .68)]
t.add('full/step', step); t.add('full/frame', frame); t.add('full/roof', roof); t.add('full/bell', bell); t.add('full/rope', rope)
t.save()
