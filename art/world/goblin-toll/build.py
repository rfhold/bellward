"""A lookout on stilts where goblins take toll, with a beam that bars the way and a lamp."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, T0=(70, 50, 38), T1=(104, 74, 50), T2=(142, 104, 68), T3=(178, 138, 92), Bone=(222, 208, 176), Hide0=(70, 44, 34), Hide1=(98, 64, 46), Hide2=(132, 94, 66), Stripe=(120, 46, 38), Paint=(178, 58, 44), White=(204, 192, 168), Rope=(170, 140, 96), Coin=(236, 186, 74))
t = Thing('goblin-toll', colors); hide = shade(R, ('Hide0', 'Hide1', 'Hide2', 'Hide1', 'Stripe'))
def pole(a, b, r=.13, m=('T0', 'T1', 'T2')): return tube([a, b], [r, r*.85], 'rock', 6).painted(shade(R, m))
t.add('full/stilts', [pole((x*1.15, y*1.0, -.1), (x*.85, y*.75, 2.75), .15) for x in (-1, 1) for y in (-1, 1)]+[pole((-1.1, -.95, .5), (.9, -.78, 2.4), .08), pole((1.1, .95, .5), (-.9, .78, 2.4), .08), pole((1.1, -.9, .6), (.9, .78, 2.3), .08), pole((-1.1, .9, .6), (-.9, -.78, 2.3), .08)])
t.add('full/floor', [Solid.box((2.5, .34, .12), ('T1', 'T2', 'T3')[i % 3], (R.uniform(-.08, .08), -.95+.38*i, 2.66)) for i in range(6)])
t.add('full/rail', [pole((x, y, 2.7), (x*1.04, y*1.04, 3.65), .08) for x in (-1.1, 1.1) for y in (-.9, .9)]+[pole((-1.2, y, 3.35), (1.2, y, 3.3), .07) for y in (-.92,)]+[pole((x, -.95, 3.3), (x, .95, 3.4), .07) for x in (-1.12, 1.12)])
# A roof of hides on crooked poles.
t.add('full/poles', [pole((x, y, 2.7), (x*.95, y, 4.75-(.35 if y > 0 else 0)), .08) for x in (-1.05, 1.05) for y in (-.85, .85)]+[pole((0, -1.35, 5.05), (0, 1.4, 4.65), .08)])
t.add('full/roof', [Solid.loft([[vec(s*x, y, z-.05*k) for x, z in ((0, top+.10), (.55, top-.16), (1.05, top-.38), (1.55+.14*(k % 2), top-.70), (1.5, top-.80), (.65, top-.32), (0, top-.02))] for k, (y, top) in enumerate(((-1.5, 5.14), (-1.05, 5.0), (-.6, 5.1), (-.1, 4.88), (.4, 4.94), (.9, 4.74), (1.45, 4.78)))], 'rock', cap0='rock', cap1='rock').painted(hide) for s in (1,)]+[Solid.loft([[vec(-x, y, z-.05*k) for x, z in ((0, top+.10), (.55, top-.16), (1.05, top-.38), (1.55+.14*(k % 2), top-.70), (1.5, top-.80), (.65, top-.32), (0, top-.02))][::-1] for k, (y, top) in enumerate(((-1.5, 5.14), (-1.05, 5.0), (-.6, 5.1), (-.1, 4.88), (.4, 4.94), (.9, 4.74), (1.45, 4.78)))], 'rock', cap0='rock', cap1='rock').painted(hide)])
t.add('full/ladder', [pole((x, 1.75, -.05), (x, .98, 2.85), .06, ('T2', 'T3', 'T2')) for x in (-.3, .3)]+[pole((-.32, 1.75-.265*z, z), (.32, 1.75-.265*z, z), .045, ('T2', 'T3', 'T2')) for z in (.35, .75, 1.15, 1.55, 1.95, 2.35)])
# The striped beam points up: the way is open.
t.add('full/beam', [pole((-1.75, -1.0, -.1), (-1.75, -1.0, 1.5), .16)]+[tube([vec(-1.75, -1.22, 1.15).lerp(vec(-3.1, -1.22, 5.0), k/7), vec(-1.75, -1.22, 1.15).lerp(vec(-3.1, -1.22, 5.0), (k+1)/7)], [.12, .115], ('Paint', 'White')[k % 2], 7) for k in range(7)]+[rock(.7, .55, .5, ('Flint', 'Rock', 'Ledge'), 8).moved(-1.45, -1.22, .45)])
t.add('full/sign', [lump(R, (.52, .5, .5), 9).painted(lit('White', 'Bone')).moved(0, -1.12, 3.0)]+[Solid.box((.13, .1, .14), 'T0', (s*.11, -1.36, 3.22)) for s in (-1, 1)]+[gnarl([(s*.2, -1.12, 3.4), (s*.55, -1.15, 3.55), (s*.7, -1.15, 3.9)], [.09, .07, .01], lit('Bone', 'Bone'), 6, 1, 0, 0, 3) for s in (-1, 1)])
t.add('full/lamp', [pole((1.1, -.9, 3.6), (1.75, -1.35, 3.8), .05)]+lantern(1.7, -1.32, 3.0, .95))
t.add('full/chest', [Solid.box((.8, .5, .42), 'T1', (.45, -1.35, -.03)), Solid.box((.86, .56, .10), 'Rust', (.45, -1.35, .32)), lump(R, (.6, .36, .22), 8).painted(shade(R, ('Coin', 'Coin', 'Bone'))).moved(.45, -1.35, .38)]+[lump(R, (.12, .12, .05), 6).painted(lambda P, m: 'Coin').moved(x, y, 0) for x, y in ((1.05, -1.5), (.1, -1.75), (.75, -1.8))])
t.save()
