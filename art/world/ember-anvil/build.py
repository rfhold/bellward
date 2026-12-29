"""An anvil with a hot blade, a quench tub and tools."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'ember-parts'))
from ember import *

t = Thing('ember-anvil', colors)
t.add('full/anvil', anvil(0, 0))
t.add('full/work', [Solid.box((.8, .09, .035), 'glow ember', (.22, 0, .985)), Solid.box((.3, .07, .04), 'Dull', (.7, 0, .985))]+hammer(-.25, -.1, 1.02, .5, .8))
t.add('full/tub', [tube([(1.15, .1, -.1), (1.15, .1, .52)], [.36, .42], 'Wood', 10, cap='Pit'), band(1.15, .1, .08, .4, .07, 'Iron', 10), band(1.15, .1, .38, .43, .07, 'Iron', 10), tube([(1.15, .1, .52), (1.15, .1, .54)], [.36, .36], 'Violet', 10)])
t.add('full/tools', [beam((1.3, .2, .3), (1.62, .3, 1.15), .05, .05, 'Iron')]+[Solid.box((.5, .14, .1), m, (-.85, .35+.02*i, -.02+.1*i)) for i, m in enumerate(('Steel', 'Edge', 'Brass'))])
t.save()
