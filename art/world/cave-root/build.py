"""Roots of a tree far above: they break out of the rock, wind round each other over a spring and grip the ground beside it."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, Bark0=(70, 52, 42), Bark1=(98, 74, 56), Bark2=(128, 98, 72), Bark3=(156, 124, 90), Moss0=(62, 80, 46), Moss1=(84, 106, 58), Moss2=(112, 132, 72), Soil=(82, 62, 48), Soil2=(108, 84, 62), Petal=(240, 226, 236), **{'glow bud': (196, 246, 214)})
t = Thing('cave-root', colors); bark = lit('Bark0', 'Bark1', 'Bark1', 'Bark2', 'Bark3', rough=.05); moss = lit('Moss0', 'Moss1', 'Moss2')
# The great one comes out of the wall, bows over the water and goes into the ground before it.
t.add('full/great', [gnarl([(2.6, 9.4, .3), (2.2, 7.6, 2.3), (1.3, 5.3, 3.5), (-.6, 3.1, 3.75), (-2.6, 1.6, 3.0), (-3.7, .1, 1.5), (-4.0, -.9, .30), (-4.2, -1.5, -.35)], [1.45, 1.40, 1.22, 1.0, .86, .74, .62, .30], bark, 14, 4, .20, .55, 5, .07)])
# It splits where it grips the ground, and near the wall others leave it.
t.add('full/grip', [gnarl([(-3.7, .0, 1.5), P, (Q[0], Q[1], .16), (Q[0]*1.18+.6, Q[1]*1.25, -.15)], [.46, .40, .25, .05], bark, 7, 2, .16, .7, 4, .08) for P, Q in (((-4.7, -.4, .8), (-6.0, -.7)), ((-4.6, -1.2, .7), (-5.6, -2.5)), ((-3.9, -1.5, .7), (-4.0, -3.1)), ((-3.1, -1.1, .7), (-2.5, -2.5)), ((-3.4, .6, .8), (-4.4, 1.6)))]
      +[gnarl(P, r, bark, 8, 3, .18, .6, 4, .08) for P, r in (([(1.8, 7.2, 2.5), (.2, 6.4, 2.6), (-1.5, 6.6, 1.5), (-2.6, 6.2, .3), (-3.4, 5.6, -.2)], [.7, .52, .42, .32, .08]), ([(2.4, 7.4, 2.6), (3.9, 6.4, 2.4), (5.2, 5.6, 1.2), (5.9, 4.6, .2), (6.4, 3.9, -.2)], [.7, .52, .42, .30, .08]), ([(1.0, 5.0, 3.6), (.2, 4.6, 4.5), (-1.2, 4.8, 4.7), (-2.6, 5.6, 4.0), (-3.4, 6.6, 3.0)], [.5, .42, .36, .28, .10]))])
# The second winds round it and leaves it again.
t.add('full/second', [gnarl([(.2, 9.2, .4), (.6, 7.3, 2.0), (2.5, 5.3, 2.75), (1.9, 3.5, 4.2), (-.9, 2.1, 4.35), (-1.9, 2.9, 2.6), (-3.6, 3.2, 1.35), (-5.0, 2.6, .3), (-6.0, 2.0, -.2)], [.6, .64, .6, .56, .5, .46, .42, .34, .1], bark, 9, 2, .2, .7, 4)])
# Others leave them for the other bank and hang down to the water.
t.add('full/third', [gnarl([(1.6, 5.9, 3.0), (3.3, 4.3, 3.1), (4.2, 2.5, 2.0), (4.0, 1.0, .75), (4.7, -.4, .1), (5.6, -1.0, -.2)], [.62, .6, .5, .44, .36, .08], bark, 9, 3, .18, .6, 4),
                     gnarl([(4.1, 2.2, 1.7), (3.3, 1.7, .9), (2.7, 1.5, -.1)], [.26, .2, .06], bark, 6, 2, .1, .6, 3),
                     gnarl([(-3.6, .4, 1.8), (-4.5, .3, .9), (-5.6, .2, .15), (-6.3, .5, -.15)], [.36, .32, .24, .05], bark, 7, 2, .12, .6, 3),
                     gnarl([(-3.7, -.7, .9), (-3.0, -1.9, .35), (-2.2, -2.9, .1), (-1.5, -3.3, -.12)], [.36, .28, .2, .05], bark, 7, 2, .12, .6, 3)])
t.add('full/hair', [gnarl([(x, y, z), (x+R.uniform(-.2, .2), y-.1, z*.7+.3), (x+R.uniform(-.25, .25), y+R.uniform(-.2, .2), R.uniform(.35, 1.3))], [.1, .06, .015], lit('Bark1', 'Bark2'), 5, 1, 0, 0, 3) for x, y, z in ((-1.5, 2.3, 3.1), (-.7, 2.8, 3.2), (.2, 3.6, 3.0), (-2.2, 1.7, 2.6), (.9, 4.4, 2.9), (-2.9, 1.0, 2.1))])
# Moss grows where water runs down.
t.add('full/moss', [lump(R, (w, d, .3), 9).painted(moss).moved(x, y, z) for x, y, z in ((1.5, 5.6, 4.35), (.3, 4.1, 4.62), (-1.0, 2.5, 4.72), (2.4, 4.6, 3.55), (-2.7, 1.7, 3.72), (3.7, 3.6, 3.12), (-3.9, 3.1, 1.75), (-3.75, .1, 2.22)) for w, d in ((R.uniform(.7, 1.1), R.uniform(.6, .9)),)])
# The soil it broke open.
t.add('full/soil', [rock(w, d, h, ('Soil', 'Soil', 'Soil2'), 9).moved(x, y, z) for x, y, z, w, d, h in ((3.6, 7.2, 1.1, 1.5, 1.2, 1.4), (-.8, 7.5, 1.0, 1.4, 1.1, 1.3), (1.2, 7.4, .3, 1.6, 1.0, 1.6), (-4.6, -1.5, -.1, .8, .5, .3), (5.0, .3, -.1, .7, .5, .28))])
fl = []
for x, y in ((-2.6, -1.9), (-1.2, -2.8), (.5, -3.0), (1.9, -2.6), (3.0, -1.4), (3.3, .1), (-3.0, 2.4), (2.3, 2.9), (-.3, -3.3)):
    h = R.uniform(.28, .5)
    fl += [tube([(x, y, 0), (x+.04, y, h)], [.025, .02], 'Moss1', 4), Solid.loft([ring(x+.04, y, h-.02, .05, 6), ring(x+.04, y, h+.09, .15, 6)], 'Petal', cap0='Petal', cap1='glow bud'), lump(R, (.34, .3, .1), 7).painted(moss).moved(x, y, .03)]
t.add('full/flowers', fl)
t.save()
