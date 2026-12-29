"""The chaplain's niche: an altar with candles, a stone lantern bearer and a roof of slate."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'watch-parts'))
from watch import *

t = Thing('watch-shrine', colors)
t.add('full/back', rows(-1.7, 1.7, -.12, 2.5, .75, .5)+[s for q in (-1, 1) for s in [b.turned(Matrix.Rotation(rad(90), 4, 'Z')).moved(q*1.5, .15, 0) for b in rows(-.6, .5, -.12, 2.5, 0, .42)]])
t.add('full/roof', [beam((0, .3, 3.55), (s*2.05, .3, 2.42), 1.75, .16, 'Slate') for s in (-1, 1)]+[beam((0, -.58, 3.48), (s*1.95, -.58, 2.4), .12, .2, 'Oak') for s in (-1, 1)]+[beam((0, -.6, 3.68), (0, 1.2, 3.68), .3, .14, 'Lime')]+[Solid.box((.34, .3, .34), 'Gold', (0, -.66, 2.86))])
t.add('full/steps', [stone(0, -.55, -.12, 3.3, 1.7, .26, 'Lime')])
t.add('full/altar', rows(-.95, .95, .14, .92, -.05, .62)+[stone(0, -.05, .92, 2.15, .82, .14, 'Lime'), Solid.box((.62, .86, .03), 'Blue', (0, -.06, 1.06)), Solid.box((.62, .03, .5), 'Blue', (0, -.48, .57))])
t.add('full/bearer', [Solid.loft([ring(0, .36, z, r, 8) for z, r in ((1.05, .3), (1.5, .24), (1.85, .27), (2.02, .1))], 'Mist', cap1='Mist'), lump(R, (.27, .27, .32), 8, 'Mist').moved(0, .34, 2.14)]+[beam((s*.24, .34, 1.82), (s*.12, .02, 1.6), .1, .1, 'Mist') for s in (-1, 1)]+lantern(0, -.04, 1.45, .55))
t.add('full/candles', [c for x, y, z, h in ((-.8, -.2, 1.06, .24), (-.62, .06, 1.06, .32), (-.45, -.24, 1.06, .16), (.5, -.2, 1.06, .2), (.7, .04, 1.06, .34), (.86, -.22, 1.06, .17), (-1.3, -1., .14, .2), (-1.12, -1.18, .14, .13), (1.28, -1.02, .14, .24)) for c in candle(x, y, z, h)])
t.save()
