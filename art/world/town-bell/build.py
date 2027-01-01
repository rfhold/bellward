"""First Bell: the great bell that newcomers ring when they are done."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "town-parts"))
from town import *

t = Thing('town-bell', colors)
step = [Solid.loft([[vec(math.cos(k*math.tau/8+math.pi/8)*r, math.sin(k*math.tau/8+math.pi/8)*r, z) for k in range(8)] for z in (lo, hi)], 'Dark') for r, lo, hi in ((2.95, -.15, .1), (2.45, .1, .24))]
step += drum(R, 2.5, 3.1, -.15, .14, 16, ('Stone', 'Dark', 'Stone'), start=math.pi/16)+drum(R, 1.75, 2.6, .12, .28, 14, ('Stone', 'Lit', 'Lit'))+drum(R, .8, 1.72, .12, .27, 9, ('Lit', 'Stone'))
step.append(disc((0, 0, .1), .78, .19, 'Dark', 'Z', 10, 'Stone'))
frame = []
for s in (-1, 1):
    for y in (-1, 1): frame.append(beam((s*2., y*1.15, .2), (s*1.62, y*.18, 4.7), .3, .3, 'Beam', up=(1, 0, 0)))
    frame.append(beam((s*1.86, -.95, 1.5), (s*1.86, .95, 1.5), .2, .24, 'Oak'))
    frame.append(beam((s*1.72, 0, 3.1), (s*.75, 0, 4.55), .18, .2, 'Oak', up=(0, 1, 0)))
frame.append(beam((-2.3, 0, 4.75), (2.3, 0, 4.75), .36, .4, 'Beam'))
roof, tiles = [], []
for s in (-1, 1):
    a, b = (vec(-2.6, s*1.42, 4.72), vec(2.6, s*1.42, 4.72)) if s < 0 else (vec(2.6, s*1.42, 4.72), vec(-2.6, s*1.42, 4.72))
    c, d = vec(a.x*.94, 0, 5.72), vec(b.x*.94, 0, 5.72)
    roof += planks(R, (a, b, c, d), 'Oak', .8, .05, (0, s*.5, .8))
    up = vec(0, s*.07, .1)
    tiles += shingles(R, (a+up, b+up, c+up, d+up), 'Blue', 5, .4, .07)
    for x in (a.x, b.x): roof.append(beam((x*1.02, s*1.5, 4.7), (x*.98, -s*.12, 5.92), .12, .2, 'Beam'))
roof += [beam((-2.62, 0, 5.84), (2.62, 0, 5.84), .22, .2, 'Beam', end='End')]+[lump(R, (.2, .2, .26), 9, 'Brass').moved(s*2.45, 0, 6.02) for s in (-1, 1)]
prof = ((1.04, 2.02), (1.13, 2.1), (1.12, 2.17), (.95, 2.4), (.93, 2.46), (.8, 2.8), (.77, 3.14), (.76, 3.2), (.68, 3.5), (.5, 3.86), (.2, 4.02))
bell = [Solid.loft([[vec(math.cos(k*math.tau/14)*r, math.sin(k*math.tau/14)*r, z) for k in range(14)] for r, z in prof],
                   lambda i, k: tone('Shine' if i in (0, 3, 6) else 'Brass', (1.08, 1., .92, .98)[k % 4]), cap0='Deep', cap1='Brass'),
        tube([(0, 0, 3.98), (0, 0, 4.6)], [.13, .13], 'Iron', 6), tube([(0, 0, 2.3), (0, 0, 1.92)], [.07, .06], 'Iron', 6), lump(R, (.34, .34, .32), 10, 'Iron').moved(0, 0, 1.82)]
for k in range(8):
    a = k*math.tau/8
    bell.append(Solid.box((.17, .05, .24), 'glow rune').turned(Matrix.Rotation(a+math.pi/2, 4, 'Z')).moved(math.cos(a)*.8, math.sin(a)*.8, 2.86))
rope = [tube([(0, 0, 1.72), (.05, -.05, 1.2), (0, 0, .75)], [.035, .035, .035], 'Rope', 5), lump(R, (.15, .15, .24), 8, 'Red').moved(0, 0, .68)]
t.add('full/step', step); t.add('full/frame', frame); t.add('full/tiles', tiles); t.add('full/roof', roof); t.add('full/bound', [p for s in (-1, 1) for p in wound((s*.62, 0, 4.75), (s*.98, 0, 4.75), .27, 'Rope', 5, .07)]); t.add('full/turf', tufts(R, [(math.cos(a)*3.15, math.sin(a)*3.15) for a in (.4, .9, 2.2, 2.9, 3.6, 5.1)])); t.add('full/bell', bell); t.add('full/rope', rope)
t.save()
