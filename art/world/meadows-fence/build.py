"""Split chestnut rails with worn posts and a diagonal stay."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

t = Thing('meadows-fence', {'Oak': (114, 79, 56), 'Rail': (151, 111, 76),
                           'End': (191, 152, 103), 'Ash': (129, 98, 76)})
r = random.Random(39)
parts = []
for x in (-2.86, .07, 2.85):
    parts.append(tube([(x,0,-.15), (x+r.uniform(-.06,.06),0,r.uniform(1.19,1.4))],
                      [.139,.108], 'Oak', 5, cap='End'))
for x1, x2 in ((-3.05,.15),(-.06,3.06)):
    y = .108 if x1 < -1 else -.108
    for z in (.46, .99):
        parts.append(beam((x1,y,z+r.uniform(-.072,.072)),(x2,y,z),.076,.135,
                          'Rail' if z>.7 else 'Ash', rnd=r, end='End', sag=r.uniform(.025,.087)))
parts.append(beam((.16,-.021,.36),(2.73,-.021,1.05),.06,.11,'Rail',rnd=r))
t.add('full/rail', parts)
t.save()
