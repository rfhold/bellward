"""A wayside shrine: a small roof over a glowing stone, with gifts before it."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "town-parts"))
from town import *

t = Thing('road-shrine', colors)
S = shade(R, ('Dark', 'Stone', 'Lit'))
t.add('full/step', flags(R, 0, 0, -.1, 2.5, 1.9, 4, 3, .26, ('Dark', 'Stone', 'Dark'))+flags(R, 0, .08, .15, 1.9, 1.35, 3, 2, .21, ('Stone', 'Lit')))
t.add('full/posts', [post(s*.78, y, 2.2, .085, .36) for s in (-1, 1) for y in (-.3, .56)] + [beam((-1., y, 2.2), (1., y, 2.2), .13, .13, 'Beam') for y in (-.3, .56)])
roof = []
for s in (-1, 1):
    a, b = vec(-s*1.2, .13+s*.86, 2.14), vec(s*1.2, .13+s*.86, 2.14); c, d = vec(a.x*.94, .13, 2.84), vec(b.x*.94, .13, 2.84)
    roof += planks(R, (a, b, c, d), 'Oak', .8, .05, (0, s*.7, .8))+shingles(R, tuple(p+vec(0, s*.05, .06) for p in (a, b, c, d)), 'Blue', 4, .32, .05)
t.add('full/roof', roof+[beam((-1.28, .13, 2.94), (1.28, .13, 2.94), .16, .12, 'Beam')])
t.add('full/bound', [w for s in (-1, 1) for w in wound((s*.78, -.3, 1.95), (s*.78, -.3, 2.1), .125, 'Red', 3, .07)]+moss(R, [(-1.1, .5, .16, .34), (1.05, -.7, .16, .26)])+tufts(R, [(-1.35, 0), (1.35, -.3), (.9, 1.05), (-.6, 1.05)]))
t.add('full/chimes', [p for i in range(3) for x in [-.45+i*.45] for p in (Solid.cube((.014, .014, .16), 'Rope', (x, -.3, 1.98)), lump(R, (.1, .1, .11), 7, 'Shine').moved(x, -.3, 1.94))])
t.add('full/stone', [Solid.loft([[vec(math.cos(k*math.tau/7)*r, -.42+math.sin(k*math.tau/7)*r*.7, z) for k in range(7)] for r, z in ((.36, .34), (.4, .8), (.3, 1.3), (.1, 1.55))], 'Stone', cap0='Dark', cap1='Lit')])
t.add('full/rune', [Solid.box((.07, .04, .5), 'glow rune', (0, -.735, .62)), Solid.box((.3, .04, .07), 'glow rune', (0, -.735, .98)), Solid.box((.2, .04, .07), 'glow rune', (0, -.735, .74))])
gifts = [tube([(-.62, -.68, .36), (-.62, -.68, .5), (-.62, -.68, .56)], [.13, .19, .17], 'Brass', 8), lump(R, (.18, .18, .17), 9, 'Apple').moved(-.62, -.68, .62), lump(R, (.34, .22, .18), 9, 'Bread').moved(.5, -.66, .44)]
gifts += [tube([(x, -.62, .34), (x, -.62, .34+h)], [.045, .04], 'Cream', 6) for x, h in ((.82, .26), (.94, .17))] + [Solid.box((.04, .04, .08), 'glow lamp', (x, -.62, .35+h)) for x, h in ((.82, .26), (.94, .17))]
t.add('full/gifts', gifts)
t.add('full/stones', [lump(R, (s, s*.9, s*.7), 9).painted(S).moved(x, y, .05) for x, y, s in ((-1.4, -.5, .4), (1.45, .3, .5), (-1.35, .7, .34))])
t.save()
