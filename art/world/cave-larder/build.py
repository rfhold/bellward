"""The troll's larder: a knight in a block of ice, ribs on a hook and a chopping stone."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, Beam=(104, 78, 62), Bark=(82, 62, 54), Bone=(214, 204, 180), Old=(176, 164, 142), Meat=(146, 62, 58), Fat=(206, 158, 142), Steel=(126, 134, 150), Tabard=(58, 84, 142), Skin=(172, 176, 186), Rope=(150, 126, 90))
t = Thing('cave-larder', colors)
# The ice opens at the front, so that one sees who is in it.
ice = [lump(R, (1.7, .6, 2.7), 13, 'rock').painted(shade(R, ('glow ice deep', 'glow ice', 'glow ice'))).moved(-1.35, .75, 1.25)]
ice += [prism(-2.2, .45, .3, 1.9, (-.18, -.05), ('glow ice', 'glow ice pale', 'glow ice deep')), prism(-.5, .4, .28, 1.6, (.16, -.05), ('glow ice', 'glow ice pale', 'glow ice deep')), prism(-1.75, .15, .24, .75, (-.05, -.2), ('glow ice pale', 'glow ice', 'glow ice deep')), prism(-.95, .1, .22, .6, (.06, -.2), ('glow ice pale', 'glow ice', 'glow ice deep'))]
t.add('full/ice', ice)
k = [Solid.box((.62, .3, .72), 'Steel', (-1.35, .42, .95)), Solid.box((.44, .06, .95), 'Tabard', (-1.35, .25, .62)), Solid.box((.24, .24, .75), 'Steel', (-1.52, .42, .28)), Solid.box((.24, .24, .75), 'Steel', (-1.18, .42, .28)),
     lump(R, (.36, .36, .42), 13, 'Steel').moved(-1.35, .38, 1.9), Solid.box((.22, .05, .07), 'Skin', (-1.35, .19, 1.86)), tube([(-1.68, .4, 1.6), (-1.95, .25, 1.95), (-1.8, .1, 2.3)], [.11, .1, .08], 'Steel', 6), tube([(-1.02, .4, 1.6), (-.85, .2, 1.25), (-1.05, .05, 1.0)], [.11, .1, .08], 'Steel', 6)]
t.add('full/knight', k)
t.add('full/rack', [tube([(.35, .85, -.1), (.42, .8, 2.7)], [.12, .09], 'Beam', 7), tube([(2.35, .75, -.1), (2.25, .8, 2.75)], [.12, .09], 'Beam', 7), tube([(.15, .8, 2.5), (2.55, .78, 2.6)], [.09, .08], 'Bark', 7, cap='Fat')])
meat = []
for x, w in ((.95, 1.), (1.75, .85)):
    meat += [Solid.box((.04, .04, .45), 'Rope', (x, .78, 2.12)), lump(R, (.62*w, .36, 1.2*w), 14, 'Meat').moved(x, .76, 1.6)]
    meat += [tube([(x-.3*w, .7, z), (x, .54, z-.03), (x+.3*w, .7, z)], [.035, .045, .035], 'Bone', 5) for z in (1.3, 1.5, 1.7, 1.9)]
t.add('full/meat', meat)
t.add('full/block', [rock(1.5, .95, .85).moved(1.15, -.75, .3), Solid.box((1.2, .72, .05), 'Red', (1.15, -.75, .68)), lump(R, (.6, .4, .26), 11, 'Fat').moved(1.0, -.72, .82)])
cleave = Matrix.Translation(vec(1.55, -.75, .98)) @ Matrix.Rotation(.5, 4, 'Y')
t.add('full/cleaver', [Solid.box((.06, .5, .42), 'Steel', (0, 0, -.3)).turned(cleave), tube([(0, .2, .05), (0, .75, .1)], [.05, .05], 'Beam', 6).turned(cleave)])
b = [lump(R, (.36, .4, .34), 12, 'Bone').moved(x, y, z) for x, y, z in ((-.55, -.85, .15), (-.9, -.7, .15), (-.72, -.98, .16), (-.72, -.82, .42))]
b += [tube([(x, y, .06), (x+dx, y+dy, .07)], [.06, .05], 'Old', 6) for x, y, dx, dy in ((-1.6, -.9, .5, .2), (-.3, -1.3, .55, -.1), (.1, -.4, -.4, .3), (2.2, -.4, .3, -.5))]
t.add('full/bones', b)
t.save()
