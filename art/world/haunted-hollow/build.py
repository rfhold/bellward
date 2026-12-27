"""Lightning-split bole with a hollow high enough for an owl."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

t = Thing('haunted-hollow', {
    'Bark': (49, 43, 50), 'Coal': (32, 30, 38), 'Ridge': (68, 59, 60),
    'Split': (108, 85, 68), 'Rot': (56, 42, 39), 'Hole': (13, 11, 19)})
R = random.Random(381)
parts = []
for i in range(7):
    a = i*.9
    parts.append(tube([ring(a,.38,1.17),ring(a+.15,.95,.24),ring(a,R.uniform(1.5,2.15),-.08)],
                      [.32,.23,.05], 'Bark' if i%2 else 'Coal', 4))
parts.append(tube([(.1,0,-.16),(.1,0,.53),(-.16,0,1.94),(.18,.08,3.23),
                   (.01,.17,4.48),(.46,.36,5.13),(.33,.29,6.67)],
                  [1.12,.86,.73,.67,.54,.39,.14],
                  lambda i,k: ['Coal','Bark','Ridge','Bark'][k%4], 11, cap='Split',
                  ragged=lambda i,k: R.uniform(.88,1.11)))
for a, h, reach in [(0,3.2,3.2),(2.95,3.8,2.76),(1.72,3.45,2.63),(-.82,4.94,1.83)]:
    fork = ring(a+.14,reach*.63,h+.84)
    parts.append(tube([ring(a,0,h),ring(a-.19,1.14,h+.31),fork,
                       ring(a,reach*.8,h+1.62),ring(a+.16,reach,h+2.25)],
                      [.34,.24,.17,.12,.044], 'Bark', 4, cap='Split'))
    parts.append(tube([fork,ring(a+.46,reach*.89,h+1.08),ring(a+.49,reach,h+1.71)],
                      [.147,.084,.022], 'Coal', 4))
parts.append(Solid.loft([[vec(.03+math.cos(a)*r,y,2.68+math.sin(a)*r*1.44)
                          for a in [k*math.tau/10 for k in range(10)]]
                         for r,y in [(.6,-.26),(.51,-.81),(.35,-.88),(.28,-.73)]],
                        lambda i,k: ('Bark','Split','Rot')[i], cap1='Hole'))
t.add('full/snag', parts)
t.save()
