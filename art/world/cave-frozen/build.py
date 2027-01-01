"""The troll's store: a mammoth that froze in a waterfall. He has cut its head and forelegs free, and its tusks reach far into the hall."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, Frost=(196, 220, 232), Ice1=(112, 160, 194), Ice2=(148, 192, 216), Ice3=(178, 212, 230), Fur=(96, 66, 50), Mane=(74, 50, 42), Wool=(122, 86, 62), Hide=(112, 90, 82), Tusk=(228, 214, 184), Tusk2=(206, 188, 154), Eye=(30, 24, 26), Meat=(150, 62, 58), Fat=(212, 166, 150), Steel=(126, 134, 150), Beam=(104, 78, 62))
t = Thing('cave-frozen', colors)
ice = shade(R, ('Ice1', 'Ice2', 'Ice3'), .35); fur = shade(R, ('Mane', 'Fur', 'Wool')); snow = shade(R, ('Ice3', 'Frost', 'Frost'))
# The beast: hump, head, ears, trunk, forelegs.
t.add('full/beast', [lump(R, (3.0, 3.4, 3.1), 18).painted(fur).moved(0, .9, 2.05), lump(R, (2.1, 1.9, 2.2), 17).painted(fur).moved(0, -1.0, 2.45), lump(R, (1.5, 1.3, 1.1), 13).painted(fur).moved(0, -1.0, 3.45)])
t.add('full/ears', [lump(R, (.36, .95, 1.15), 11, 'Hide').turned(Matrix.Translation((s*1.12, -.75, 2.35)) @ Matrix.Rotation(rad(s*24), 4, 'Z')) for s in (-1, 1)])
t.add('full/trunk', [tube([(0, -1.75, 2.35), (0, -2.35, 1.75), (.08, -2.6, 1.0), (.3, -2.75, .42), (.85, -3.0, .22), (1.25, -3.1, .5)], [.46, .38, .30, .24, .19, .13], 'rock', 9).painted(shade(R, ('Hide', 'Fur', 'Hide')))])
t.add('full/legs', [tube([(s*.85, -.75, 1.7), (s*.92, -.95, .9), (s*.95, -1.0, -.05)], [.58, .46, .50], 'rock', 9).painted(fur) for s in (-1, 1)]+[Solid.box((.17, .1, .2), 'Tusk2', (s*.95+q, -1.5, .1)) for s in (-1, 1) for q in (-.24, 0, .24)])
t.add('full/eyes', [lump(R, (.2, .14, .2), 8, 'Eye').moved(s*.78, -1.72, 2.55) for s in (-1, 1)])
# Tusks that are far too large.
for s in (-1, 1):
    t.add('full/tusks', [tube([(s*.48, -1.7, 2.0), (s*.95, -2.5, 1.35), (s*1.55, -3.5, 1.05), (s*1.85, -4.5, 1.35), (s*1.55, -5.2, 2.05), (s*.95, -5.35, 2.75)], [.27, .29, .27, .22, .15, .04], 'rock', 9).painted(shade(R, ('Tusk2', 'Tusk', 'Tusk')))])
# Mane in broad locks.
t.add('full/mane', [lump(R, (.42, .34, 1.5), 9, m).turned(Matrix.Translation((x, y, z)) @ Matrix.Rotation(rad(a), 4, 'X')) for x, y, z, a, m in ((-1.25, -.1, 1.7, 8, 'Mane'), (1.25, -.1, 1.75, 8, 'Fur'), (-.45, -1.75, 1.35, 14, 'Fur'), (.42, -1.78, 1.3, 14, 'Mane'), (-1.4, .7, 1.5, 0, 'Fur'), (1.42, .75, 1.55, 0, 'Mane'))])
# The fall that holds it: high at the back, open at the front.
b = [(-2.9, 1.0, 2.6, 3.4, 5.6, 1.4), (2.95, 1.1, 2.7, 3.2, 5.0, 1.2), (-4.6, 1.6, 2.2, 2.6, 4.0, .9), (4.6, 1.7, 2.1, 2.4, 3.6, .8), (0, 2.6, 4.4, 2.4, 6.2, 2.0), (-1.7, 2.0, 2.4, 2.2, 6.6, 2.0), (1.8, 2.1, 2.2, 2.2, 6.2, 1.9)]
t.add('full/ice', [lump(R, (w, d, h), 17).painted(ice).moved(x, y, z) for x, y, w, d, h, z in b])
t.add('full/fall', [tube([(x, 1.7, 4.6+h), (x, .75, 4.0+h), (x, .1-d, 2.0), (x, -.25-d, -.1)], [r*.7, r, r*.9, r*1.3], 'rock', 8).painted(ice) for x, r, h, d in ((-3.6, .55, -.2, .1), (-2.6, .62, .35, .25), (-1.85, .38, .5, .1), (1.95, .42, .45, .1), (2.75, .62, .2, .3), (3.7, .52, -.4, .1), (-4.9, .5, -1.2, 0), (4.9, .46, -1.5, 0))])
t.add('full/snow', [lump(R, (w, d, .7), 13).painted(snow).moved(x, y, z) for x, y, z, w, d in ((0, 1.5, 3.75, 2.6, 2.2), (-2.6, 1.7, 4.45, 2.6, 2.2), (2.6, 1.8, 4.15, 2.6, 2.0), (0, -.9, 3.98, 1.2, 1.0), (-4.7, 1.8, 2.95, 2.0, 2.0), (4.7, 1.9, 2.65, 2.0, 1.9))])
t.add('full/foot', [lump(R, (11, 4.4, .5), 17).painted(ice).moved(0, .2, .0)])
t.add('full/shards', [prism(x, y, r, h, l, ('glow ice', 'glow ice pale', 'glow ice deep')) for x, y, r, h, l in ((-2.1, -1.3, .30, 1.9, (-.5, -.5)), (-2.9, -1.2, .24, 1.3, (-.6, -.3)), (2.2, -1.2, .32, 2.1, (.5, -.45)), (3.1, -1.0, .24, 1.2, (.6, -.3)), (-5.3, -.1, .26, 1.5, (-.5, -.2)), (5.3, 0, .24, 1.3, (.5, -.2)))])
# What he cut off lies before it, and his tool still sits in the ice.
t.add('full/cut', [Solid.box((w, d, h), 'rock', (0, 0, -h/2)).turned(Matrix.Translation((x, y, h/2-.05)) @ Matrix.Rotation(rad(a), 4, 'Z')).painted(shade(R, ('Ice2', 'Ice3', 'Frost'))) for x, y, w, d, h, a in ((-3.3, -2.5, 1.0, .8, .7, 20), (-4.2, -2.0, .7, .6, .5, -15), (3.6, -2.4, .9, .9, .8, 35))])
axe = Matrix.Translation((-2.55, -1.15, 2.0)) @ Matrix.Rotation(rad(58), 4, 'X')
t.add('full/axe', [tube([(0, 0, -.1), (0, 0, 2.1)], [.07, .08], 'Beam', 6).turned(axe), Solid.box((.12, .95, .6), 'Steel', (0, .25, -.35)).turned(axe)])
t.save()
