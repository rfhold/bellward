"""A clutch of egg sacs, sunk in silk."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'wild-parts'))
from wild import *

t = Thing('wild-eggs', colors)
eggs = []
for i in range(9):
    a = i*2.4
    d = .17 + .27*math.sqrt(i)
    s = R.uniform(.34, .56) * (1.25 - .07*i)
    eggs.append(lump(R, (s, s, s*1.25), 15, 'rock').painted(shade(R, ('Husk', 'Yolk', 'Silk'))).moved(math.cos(a)*d, math.sin(a)*d, s*.45))
silk = []
for i in range(9):
    a = i*.698 + .2
    silk.append(tube([ring(a, .55, .3), ring(a+.08, .95, .07), ring(a+.02, 1.35, .01)], [.03, .022, 0], 'Web', 4))
t.add('full/eggs', eggs)
t.add('full/silk', silk)
t.save()
