"""A fan of marsh sedge among the exposed knees of a cypress."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

t = Thing('swamp-knees', {'Sedge': (117,128,65), 'Ochre': (151,143,74), 'Wet': (67,63,49),
                          'Bark': (98,87,62), 'Lichen': (123,128,84)})
r = random.Random(666)
knees, sedge = [], []
for x,y,h in [(-.42,.24,.68),(.22,.44,.87),(.59,.3,.51),(-.62,-.17,.38)]:
    knees.append(tube([(x,y,-.47),(x,y,.16),(x-.049,y,h*.86),(x+.034,y,h)],
                      [.19,.151,.094,.041],lambda i,k: ('Wet','Bark','Lichen')[i],6))
for x,y in [(.18,-.16),(.67,-.05),(-.16,.37)]:
    for i in range(13):
        a = i*2.4
        sedge.append(leaf((x,y,-.06), ring(a,1,r.uniform(.68,3.2)),UP,r.uniform(.56,1.12),
                          .089,r.choice(('Sedge','Sedge','Ochre')),droop=.33))
t.add('full/knees',knees)
t.add('full/sedge',sedge)
t.save()
