"""The counter in the mouth of the smugglers' cave."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cove-parts'))
from cove import *

t = Thing('cove-counter', colors)
t.add('full/casks', cask(-.8, 0, 0, 1.05)+cask(.8, 0, 0, 1.05))
t.add('full/top', [Solid.box((2.3, .23, .08), ('Oak', 'Grey', 'Plank')[i], (0, -.25+i*.25, .84)) for i in range(3)])
fall = ((.37, .935), (.02, .94), (-.4, .935), (-.44, .8), (-.43, .56), (-.45, .47))
t.add('full/cloth', [sheet(lambda u, v: vec(.35+(u-.5)*(1.12+.06*v), fall[round(v*5)][0]-(.035*math.sin(u*14) if v > .5 else 0), fall[round(v*5)][1]+(.012*math.sin(u*9) if v < .5 else 0)), 8, 5, lambda i, j: tone('Brass' if j == 4 else 'Plum', (1.2, 1.02, 1.1)[i % 3]), .035, (0, -.6, .8))])
t.add('full/goods', [Solid.loft([ring(.1, 0, z, r) for z, r in ((.95, .1), (1.06, .15), (1.2, .05), (1.3, .06))], 'Brass', cap1='Ink'), Solid.box((.36, .24, .18), 'Tar', (.6, .05, .95)), Solid.box((.38, .26, .05), 'Shine', (.6, .05, 1.05)), beam((.35, -.22, .97), (.82, -.26, .97), .05, .03, 'Bright'), beam((.24, -.21, .97), (.36, -.22, .97), .06, .05, 'Plum')]+[lump(R, (.09, .09, .08), 7, m).moved(x, -.1, .99) for x, m in ((-.1, 'Red'), (-.02, 'Blue'), (.06, 'Green'))])
t.add('full/lamp', shaded(-.8, .05, .98, .8))
t.save()
