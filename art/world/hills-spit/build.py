"""A haunch over banked coals and river stones."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'hills-parts'))
from woods import *

t = Thing('hills-spit', colors)
pit = [tube([(0, 0, -.09), (0, 0, .08)], [1.26, 1.05], 'Smoke', 13)]
for i in range(14):
    p = ring(i*math.tau/14, 1.16, .16)
    pit.append(lump(R, (.61, .54, R.uniform(.39, .61)), 9, R.choice(('Slate', 'Shale', 'Ash'))).moved(p))
for i in range(6):
    a = i*math.pi/3
    pit.append(tube([ring(a, .91, .16), ring(a+.24, .22, .29)],
                    [.143, .12], 'Smoke', 7, cap='Coal'))
    for j in range(3):
        p = ring(a+.55, .17+j*.28, .19+R.uniform(-.03, .062))
        pit.append(lump(R, (.32, .31, .25), 8, 'Ember' if j == 1 else 'Coal').moved(p))
spit = [log((-1.97, 0, 1.34), (2.1, 0, 1.34), .095)]
for s in (-1, 1):
    x = s*1.52
    spit.append(log((x, .06, -.15), (x, .13, 1.71), .116))
    spit.append(log((x, .09, .99), (x, -.25, 1.56), .078))
    spit += lash(x, .08, 1.08, .132)
spit += [tube([(-.96, 0, 1.34), (-.63, 0, 1.33), (-.31, 0, 1.32),
               (.16, 0, 1.31), (.66, 0, 1.33), (.83, 0, 1.34)],
              [.13, .21, .45, .51, .38, .14], lambda j, k: 'Ochre' if k%4 else 'Pelt', 10),
         tube([(-1.14, 0, 1.34), (-1.04, 0, 1.34), (-.76, 0, 1.34)],
              [.17, .134, .13], 'Bone', 7)]
for x, r in ((-.26, .47), (.16, .52), (.48, .45)):
    spit.append(tube([(x, 0, 1.31), (x+.052, 0, 1.31)], [r, r-.006], 'Binding', 10))
t.add('full/pit', pit)
t.add('full/roast', spit)
t.save()
