"""The largest skin of the queen hangs beside a way. Its legs reach over the way, far enough apart that nobody disappears behind them."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, Skin=(206, 186, 152), Dry=(172, 148, 122), Fold=(120, 98, 90), Hollow=(40, 30, 40), Silk=(200, 190, 190), **{'glow egg': (212, 122, 42), 'glow egg pale': (250, 194, 108), 'glow egg deep': (150, 70, 26)})
pale = shade(R, ('Fold', 'Dry', 'Skin'), .62); dark = shade(R, ('Hollow', 'Fold', 'Fold'))
t = Thing('cave-legs', colors)


cloth(t, 'full/shell', ribs(.3, 7.7, 3.1, 2.3, 2.7, 1.75, 7, 20)+ribs(0, 4.6, 3.2, 1.35, 1.35, .95, 5, 12))
# Her eggs lie in the empty shell and light the way under it.
t.add('full/eggs', [lump(R, (r*1.7, r*1.7, r*2.1), 16).painted(glowing(R)).moved(x, y, z) for x, y, z, r in ((-.35, 6.6, 3.2, .52), (.75, 7.3, 3.3, .58), (-.3, 7.9, 3.35, .62), (.75, 8.6, 3.25, .50), (0, 9.2, 3.1, .36), (.9, 6.2, 3.0, .32))])
t.add('full/fangs', [tube([(s*.42, 3.6, 3.0), (s*.55, 3.0, 2.6), (s*.35, 2.75, 1.9)], [.26, .2, .04], 'rock', 6).painted(pale) for s in (-1, 1)])
for x0, xk, xf, k in ((-.9, -4.2, -4.9, 5.0), (-.4, -1.6, -1.9, 5.7), (.4, 1.7, 1.9, 5.6), (.9, 4.3, 4.8, 4.9)):
    P = [(x0, 4.7, 3.4), (x0+(xk-x0)*.45, 3.7, 4.5), (xk, 2.0, k), (xk+(xf-xk)*.35, -.6, k*.86), (xk+(xf-xk)*.75, -2.9, 2.5), (xf, -3.75, -.15)]
    t.add('full/legs', [tube(P, [.30, .34, .26, .21, .15, .05], 'rock', 7).painted(pale)])
    for q, r in ((2, .37), (4, .23)):
        a, b = vec(*P[q]), vec(*P[q+1]); d = (b-a).normalized()
        t.add('full/joints', [tube([a-d*.28, a, a+d*.28], [r*.7, r, r*.7], 'rock', 7).painted(shade(R, ('Fold', 'Dry', 'Dry')))])
for x in (-3.3, 3.4):
    t.add('full/near', [tube([(x*.3, 5.2, 3.0), (x*.85, 5.0, 4.0), (x*1.15, 4.1, 2.6), (x*1.2, 3.6, -.15)], [.3, .26, .17, .05], 'rock', 6).painted(pale)])
# Silk in rags at the knees.
for x, y, z, w, h in ((-4.2, 1.9, 4.9, .5, 1.3), (1.7, 2.2, 5.4, .45, .9), (4.3, 1.9, 4.8, .5, 1.5)):
    a, b = vec(x-w, y, z), vec(x+w, y+.25, z-.1)
    cloth(t, 'full/rags', [([a, b, b-UP*h*.6, a.lerp(b, .6)-UP*h, a-UP*h*.4], 'Silk')])
t.save()
