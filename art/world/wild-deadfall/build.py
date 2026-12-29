"""A tree that fell long ago, with its roots in the air."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'wild-parts'))
from wild import *

t = Thing('wild-deadfall', colors)
log_ = [tube([(-2.1, 0, .42), (-.6, .06, .38), (1.1, -.05, .33), (2.5, .1, .27)], [.42, .36, .3, .22], lambda i, k: 'Moss' if k in (2, 3) and i != 1 else 'Bark', 9, turn=-.2, cap='Sap')]
for x, y, z, w in ((.7, -.85, .75, .09), (1.7, .75, .95, .075), (-.4, .7, .8, .08)):
    log_.append(tube([(x, 0, .42), (x+.2, y*.6, z*.8), (x+.45, y, z)], [w, w*.7, 0], 'Knot', 5))
root = []
for i in range(9):
    a = i*.698
    r = R.uniform(.75, 1.2)
    root.append(tube([(-2.0, 0, .5), (-2.25, math.cos(a)*r*.6, .55+math.sin(a)*r*.6), (-2.1-R.uniform(0, .35), math.cos(a)*r, max(.0, .55+math.sin(a)*r))], [.17, .1, .02], 'Knot' if i % 2 else 'Bark', 5))
root.append(lump(R, (.5, 1.2, 1.1), 13, 'Soil').painted(lambda P, m: R.choice(('Soil', 'Soil', 'Clod'))).moved(-2.25, 0, .5))
cap = []
for x, z, s in ((-1.2, .42, .2), (-.9, .52, .15), (.1, .36, .18), (.35, .45, .12), (1.45, .32, .14)):
    cap.append(Solid.loft([[vec(x+math.cos(a)*s*f, -.27-abs(math.sin(a))*s*f*1.2 if math.sin(a) < 0 else -.27+.05*f, z+h) for a in [k*math.tau/8 for k in range(8)]]
                           for h, f in ((0, .75), (.035, 1), (.075, .7))], 'Fungus', cap1='Cap'))
t.add('full/log', log_)
t.add('full/root', root)
t.add('full/fungus', cap)
t.save()
