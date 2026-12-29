"""A stone knight who lost the head. It lies in the grass before the plinth."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "road-parts"))
from road import *

t = Thing('road-knight', colors)
def box4(w, d, z, x=0, y=0): return [vec(x+a*w, y+b*d, z) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
t.add('full/plinth', [Solid.box((1.7, 1.4, .3), 'Dark', (0, 0, -.12)), Solid.loft([box4(.7, .56, .18), box4(.6, .48, .95)], 'Stone', cap1='Lit'), Solid.box((1.36, 1.1, .14), 'Lit', (0, 0, .95))])
t.add('full/plate', [Solid.box((.62, .04, .34), 'Brass', (0, -.55, .42))])
legs = [Solid.loft([box4(.15, .2, 1.09, s*.2), box4(.12, .14, 1.5, s*.19), box4(.17, .18, 1.95, s*.16)], 'Stone', cap1='Stone') for s in (-1, 1)]
body = [Solid.loft([box4(.36, .24, 1.9), box4(.31, .21, 2.2), box4(.46, .28, 2.65), box4(.36, .2, 2.82)], 'Stone', cap0='Dark', cap1='Dark')]
arms = [tube([(s*.46, 0, 2.66), (s*.56, -.1, 2.25), (s*.12, -.36, 2.02)], [.13, .11, .09], 'Lit', 6) for s in (-1, 1)]
t.add('full/knight', legs+body+arms+[lump(R, (.34, .34, .26), 9, 'Lit').moved(s*.46, 0, 2.72) for s in (-1, 1)])
t.add('full/sword', [Solid.box((.13, .06, 1.), 'Lit', (0, -.4, 1.08)), Solid.box((.5, .08, .09), 'Stone', (0, -.4, 2.04))])
t.add('full/head', [lump(R, (.44, .48, .46), 12, 'Stone').turned(Matrix.Rotation(.7, 4, 'Y')).moved(.95, -.85, .18), Solid.box((.3, .06, .07), 'Deep', (.93, -1.09, .16))])
t.add('full/moss', [lump(R, (.5, .3, .1), 8, 'Moss').moved(-.4, -.45, 1.1)]+tuft(-1.05, -.4, .36)+tuft(.5, -1.05, .3)+tuft(1.05, .35, .34))
t.save()
