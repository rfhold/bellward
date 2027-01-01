"""A skin that the queen of the spiders shed: a shell that burst open on its back, on folded legs."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, Skin=(206, 186, 152), Dry=(172, 148, 122), Fold=(120, 98, 90), Hollow=(40, 30, 40))
pale = shade(R, ('Fold', 'Dry', 'Skin'), .62)
t = Thing('cave-husk', colors)
cloth(t, 'full/shell', ribs(0, 1.05, .95, 1.0, 1.2, .78, 6, 22)+ribs(0, -.35, .9, .62, .62, .45, 4, 14))
t.add('full/fangs', [tube([(s*.2, -.85, .8), (s*.26, -1.15, .6), (s*.16, -1.25, .25)], [.13, .1, .02], 'rock', 5).painted(pale) for s in (-1, 1)])
for s in (-1, 1):
    for i, (a, far) in enumerate(((-58, 2.4), (-20, 2.2), (18, 2.2), (52, 2.5))):
        d = vec(math.cos(rad(a))*s, math.sin(rad(a))*1.05, 0); p = vec(s*.4, -.6+.16*i, .85); high = 1.15-.12*i+R.uniform(-.1, .1)
        P = [p, p+d*far*.40+UP*high, p+d*far*.76+UP*.2, p+d*far-UP*.9]
        t.add('full/legs', [tube(P, [.13, .16, .10, .03], 'rock', 6).painted(pale)])
        k = (P[2]-P[1]).normalized(); t.add('full/joints', [tube([P[1]-k*.13, P[1], P[1]+k*.13], [.13, .19, .13], 'rock', 6).painted(shade(R, ('Fold', 'Dry', 'Dry')))])
t.save()
