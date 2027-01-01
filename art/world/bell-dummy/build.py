"""A straw figure on a post, to practise on."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "bell-parts"))
from bell import *

t = Thing('bell-dummy', colors)
t.add('full/post', [post(0, .03, 1.05, .08), beam((-.55, 0, 0), (.55, 0, 0), .14, .14, 'Beam'), beam((0, -.55, 0), (0, .55, 0), .14, .14, 'Beam'), beam((-.72, 0, 1.4), (.72, 0, 1.4), .09, .09, 'Oak')])
t.add('full/straw', [Solid.loft([[vec(math.cos(k*math.tau/9)*a, math.sin(k*math.tau/9)*b, z) for k in range(9)] for a, b, z in ((.2, .17, .72), (.27, .22, .95), (.3, .23, 1.35), (.14, .13, 1.56))], 'Straw', cap0='Straw', cap1='Straw'), lump(R, (.36, .36, .4), 11, 'Straw').moved(0, 0, 1.76)] + [tube([(s*.26, 0, 1.4), (s*.66, 0, 1.4)], [.12, .09], 'Straw', 7) for s in (-1, 1)])
t.add('full/ties', [Solid.loft([[vec(math.cos(k*math.tau/9)*a, math.sin(k*math.tau/9)*b, z) for k in range(9)] for z in (z0, z0+.06)], 'Rope', cap0='Rope', cap1='Rope') for a, b, z0 in ((.28, .23, .9), (.31, .25, 1.24), (.16, .15, 1.53))])
t.add('full/wisps', [blade((s*.64, 0, 1.4), (s*1., q*.35, -.2+.3*p), (0, -1, .3), .22, .05, 'Straw') for s in (-1, 1) for q in (-1, 0, 1) for p in (0, 1)]+[blade((math.cos(a)*.17, math.sin(a)*.15, .76), (math.cos(a)*.5, math.sin(a)*.5, -1), (math.cos(a), math.sin(a), .1), .26, .07, 'Straw') for a in (k*math.tau/9 for k in range(9))]+tufts(R, [(-.5, .1), (.45, -.15)]))
t.add('full/mark', [disc((0, -.29, 1.12), .15, .06, 'Red', n=12), disc((0, -.31, 1.12), .07, .06, 'Cream', n=10)])
t.save()
