"""The brood of the Spider Queen: eggs in a nest of silk below stone teeth, and two who did not leave."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, Silk=(206, 206, 214), Web=(178, 182, 198), Husk=(150, 146, 152), Egg=(214, 200, 176), Egg2=(186, 164, 150), **{'glow egg': (122, 158, 84)})
t = Thing('cave-brood', colors)
teeth = [(-2.1, .9, 3.6, .5, .25), (-1.0, 1.75, 4.4, .6, .12), (.45, 1.95, 3.9, .55, -.05), (1.75, 1.2, 4.7, .62, -.22), (2.45, .1, 2.7, .42, -.2)]
tips, body = [], []
for x, y, h, r, lean in teeth:
    rows = [ring(x+lean*k*2.2, y-k*k*.6, -.15+h*k, r*w, 7, R.random()) for k, w in ((0, 1.25), (.25, .9), (.55, .6), (.85, .3), (1., .06))]
    body.append(Solid.loft(rows, lambda i, k: R.choice(('Rock', 'Cliff', 'Ledge')), cap1='Ledge'))
    tips.append([vec(x+lean*k*2.2, y-k*k*.6-r*.5*(1-k), -.15+h*k) for k in (.25, .45, .65, .82)])
t.add('full/teeth', body)
silk = []
for a, b in zip(tips, tips[1:]):
    for k in range(4):
        p, q = a[k], b[(k*3+1) % 4 if k % 2 else k]
        silk.append(tube([p, p.lerp(q, .5)-vec(0, 0, .16+.05*k), q], [.022, .016, .022], 'Silk', 4))
    m = [a[k].lerp(b[k], .5)-vec(0, 0, .16) for k in range(4)]
    silk += [tube([m[k], m[k+1]], [.014, .014], 'Web', 3) for k in range(3)]
for a in tips: silk.append(tube([a[1], vec(a[0].x*.55, -.3, .25)], [.024, .03], 'Web', 4))
t.add('full/silk', silk)
t.add('full/nest', [lump(R, (4.3, 3., .75), 18, 'Husk').painted(shade(R, ('Husk', 'Web', 'Silk'))).moved(0, .25, .08)])
eggs = []
for i in range(17):
    a, r = i*2.4, .33*math.sqrt(i)
    x, y, s = math.cos(a)*r*1.35, .2+math.sin(a)*r*.9, R.uniform(.42, .62)
    m = 'glow egg' if i in (2, 7, 12) else R.choice(('Egg', 'Egg', 'Egg2'))
    eggs.append(lump(R, (s, s*.95, s*1.3), 14, m).moved(x, y, .48-.05*r+s*.2))
t.add('full/eggs', eggs)
S = shade(R, ('Husk', 'Silk', 'Silk'))
prey = [lump(R, (.5, .46, 1.35), 15, 'Silk').painted(S).moved(-1.55, .55, 1.75), lump(R, (.44, .42, 1.2), 15, 'Silk').painted(S).moved(1.3, .8, 2.1)]
prey += [tube([(-1.55, .55, 2.35), (-1.45, .9, 3.2)], [.03, .02], 'Silk', 4), tube([(1.3, .8, 2.65), (1.2, 1.1, 3.6)], [.03, .02], 'Silk', 4)]
prey += [Solid.box((.12, .3, .1), 'Red', (-1.5, .25, 1.35)), tube([(1.95, -.9, .05), (2.6, -1.3, .05)], [.05, .05], 'Lime', 6), lump(R, (.3, .32, .28), 11, 'Lime').moved(-2.0, -1.0, .14)]
t.add('full/prey', prey)
t.save()
