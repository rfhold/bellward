"""A horned lump of basalt that imps feed with coals."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'wild-parts'))
from wild import *

t = Thing('wild-idol', colors)
rock = [stone((1.7, 1.5, .7), (0, 0, .18), ('Basalt', 'Basalt', 'Clinker'), 13), stone((1.05, .95, 1.3), (0, .06, .98), ('Basalt', 'Basalt', 'Clinker'), 14),
        stone((.82, .8, .72), (0, -.02, 1.82), ('Basalt', 'Clinker', 'Clinker'), 14)]
for s in (-1, 1):
    rock.append(tube([(s*.24, 0, 2.02), (s*.62, .05, 2.3), (s*.72, 0, 2.62), (s*.52, -.06, 2.98)], [.13, .11, .075, 0], 'Clinker', 6))
    rock.append(stone((.34, .4, .72), (s*.55, -.28, .82), ('Basalt', 'Basalt', 'Clinker'), 10))
hot = []
for s in (-1, 1):
    hot.append(Solid.loft([[vec(s*.08, -.44, 1.84), vec(s*.25, -.44, 1.94), vec(s*.2, -.44, 1.8)], [vec(s*.08, -.3, 1.84), vec(s*.25, -.3, 1.94), vec(s*.2, -.3, 1.8)]], 'Flame'))
hot += [Solid.box((.07, .16, R.uniform(.07, .15)), 'Ember', (x, -.36, 1.58)) for x in (-.2, -.08, .05, .18)]
coal = [stone((s, s, s*.8), (math.cos(a)*r, -.95+math.sin(a)*r*.6, s*.25), ('Ember', 'Ember', 'Flame') if i % 2 else ('Basalt', 'Clinker', 'Ember'), 9)
        for i, (a, r, s) in enumerate((R.uniform(.9, 1.1)*k, .13+.05*k, R.uniform(.14, .26)) for k in range(9))]
t.add('full/idol', rock)
t.add('full/fire', hot)
t.add('full/coals', coal)
t.save()
