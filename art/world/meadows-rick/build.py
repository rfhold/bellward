"""Hay dried around a pole, capped with a forkful of straw."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

t = Thing('meadows-rick', {'Gold': (207, 162, 82), 'Straw': (221, 186, 111),
                          'Dry': (179, 137, 74), 'Wet': (136, 103, 62), 'Pole': (108, 75, 50)})
r = random.Random(312)
parts = [tube([(0,0,-.1),(.11,0,3.68)], [.093,.07], 'Pole')]
for z, radius, height, mat in [(-.15,1.49,1.69,'Dry'),(1.06,1.53,1.34,'Gold'),(2.09,1.15,1.27,'Straw')]:
    rows = [[ring(k*math.tau/14, radius*w*r.uniform(.93,1.04), z+h*height+r.uniform(-.088,.088))
             for k in range(14)] for h,w in [(0,.95),(.28,1),(.73,.79),(1,.67 if z<2 else .26)]]
    q = [r.uniform(.86, 1.12) for _ in range(14)]
    parts.append(Solid.loft(rows, lambda i,k: tone('Wet' if i==0 and z<0 else mat, q[k]*(.8 if i==0 else (1., 1.06)[i-1]))))
    for i in range(19):
        a = i*2.4
        p = ring(a,radius*.77,z+height*.63)
        parts.append(blade(p,ring(a,r.uniform(.31,.55),-1),ring(a),height*r.uniform(.45,.81),r.uniform(.09,.28),
                           r.choice(('Dry','Gold','Straw'))))
t.add('full/hay', parts)
t.save()
