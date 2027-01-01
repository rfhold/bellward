"""A bowl of stone on three horns, with coal in it. The game draws its flame."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'isle-parts'))
from isle import *

t = Thing('isle-brazier', colors)
foot = [Solid.loft([ring(0, 0, -.1, .62, 9), ring(0, 0, .16, .58, 9)], 'rock', cap1='rock').painted(pale), Solid.loft([ring(0, 0, .14, .40, 8), ring(0, 0, .30, .34, 8)], 'rock', cap1='rock').painted(pale)]
horns = [rib([(math.cos(a)*.38, math.sin(a)*.38, .1), (math.cos(a)*.24, math.sin(a)*.24, .55), (math.cos(a)*.52, math.sin(a)*.52, 1.05), (math.cos(a)*.82, math.sin(a)*.82, 1.42)], [.12, .10, .09, .05]) for a in (math.pi*k*2/3+math.pi/6 for k in range(3))]
t.add('full/foot', foot+[p for h in horns for p in h])
t.add('full/bowl', [Solid.loft([ring(0, 0, z, r, 12) for r, z in ((.20, .74), (.50, .84), (.68, 1.04), (.70, 1.14), (.60, 1.14), (.50, 1.02))], 'Gold1', cap0='Gold0', cap1='Deep').painted(lambda P, m: 'Deep' if m == 'Deep' else gold(P, m))])
t.add('full/coal', [lump(R, (R.uniform(.2, .3),)*2+(.16,), 7).painted(lit('Deep', 'P0', rough=.2)).moved(math.cos(q)*r, math.sin(q)*r, 1.06) for q, r in ((0, 0), (.4, .28), (1.7, .27), (2.9, .3), (4.1, .27), (5.3, .28))])
t.add('full/green', tuft(.5, -.45, 0, .8)+tuft(-.6, .2, 0, .7))
t.save()
