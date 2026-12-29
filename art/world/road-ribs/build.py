"""The ribs of something very large."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "road-parts"))
from road import *

t = Thing('road-ribs', colors)
out = []
for i in range(5):
    y, k = -1.5+i*.75, (1.8, 2.3, 2.5, 2.2, 1.7)[i]
    for s in (-1, 1):
        if (i, s) == (1, 1): out.append(tube([(s*.25, y, .12), (s*.9, y-.1, .3), (s*1.25, y-.15, .5)], [.15, .13, .11], 'Old', 7, cap='Bone')); continue
        out.append(tube([(s*.22, y, .1), (s*k*.52, y-.06, k*.42), (s*k*.56, y-.14, k*.85), (s*k*.22, y-.26, k*1.16)], [.16, .15, .12, 0], 'Bone' if (i+s) % 2 else 'Old', 7))
t.add('full/ribs', out)
t.add('full/spine', [lump(R, (.52, .6, .42), 10, 'Bone' if i % 2 else 'Old').moved(0, -1.9+i*.55, .12) for i in range(8)])
t.add('full/skull', [lump(R, (.95, 1.05, .75), 13, 'Bone').moved(.1, -2.7, .3), Solid.box((.6, .7, .32), 'Old', (.1, -3.25, 0))]+[lump(R, (.24, .2, .24), 8, 'Deep').moved(.1+s*.26, -3.08, .45) for s in (-1, 1)]+[tube([(.1+s*.38, -2.6, .55), (.1+s*.8, -2.4, .95), (.1+s*.95, -2.7, 1.4)], [.14, .1, 0], 'Old', 6) for s in (-1, 1)])
t.save()
