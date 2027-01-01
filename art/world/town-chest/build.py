"""The magical chest: the same one stands in every town and opens on your own things."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "town-parts"))
from town import *

t = Thing('town-chest', colors)
base = [Solid.box((2.44, 1.84, .13), 'Dark', (0, 0, -.06)), Solid.box((2.1, 1.5, .14), 'Stone', (0, 0, .1))]
base += [Solid.box((.6, .3, .17), R.choice(('Dark', 'Stone')), (-.945+.63*i, s*.82, -.06)) for i in range(4) for s in (-1, 1)]
body = []
for i in range(5):
    body.append(Solid.box((.316, .96, .62), ('Oak', 'Plank')[i % 2], (-.64+i*.32, 0, .24)))
# The lid is a half barrel of staves.
lid = []
n = 7
for i in range(n):
    a0, a1 = math.pi*i/n, math.pi*(i+1)/n
    P = lambda a, r, x: vec(x, -math.cos(a)*r*1.02, .9+math.sin(a)*r*.86)
    V = [P(a0, .5, -.8), P(a1, .5, -.8), P(a1, .5, .8), P(a0, .5, .8), P(a0, .36, -.8), P(a1, .36, -.8), P(a1, .36, .8), P(a0, .36, .8)]
    lid.append(Solid.mesh(V, [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (2, 3, 7, 6), (1, 2, 6, 5), (3, 0, 4, 7)], ('Plank', 'Oak')[i % 2]))
body += [Solid.box((.1, .1, .5), 'Beam', (s*.79, y, .3)) for s in (-1, 1) for y in (-.47, .47)]
ends = [Solid.loft([[vec(x, -math.cos(math.pi*k/8)*.44, .88+math.sin(math.pi*k/8)*.38) for k in range(9)] for x in (s*.72, s*.785)][::1 if s > 0 else -1], 'Beam') for s in (-1, 1)]
iron = []
for x in (-.66, 0, .66):
    iron.append(Solid.box((.13, 1.04, .68), 'Brass' if x == 0 else 'Iron', (x, 0, .22)))
    for i in range(n):
        a0, a1 = math.pi*i/n, math.pi*(i+1)/n
        V = [P(a, r, x+d) for r in (.55, .44) for a, d in ((a0, -.065), (a1, -.065), (a1, .065), (a0, .065))]
        iron.append(Solid.mesh(V, [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (2, 3, 7, 6), (1, 2, 6, 5), (3, 0, 4, 7)], 'Brass' if x == 0 else 'Iron'))
lock = [disc((0, -.6, .78), .2, .07, 'Shine', n=8, face='Brass'), disc((0, -.63, .78), .1, .03, 'glow rune', n=6)]
rune = []
for i in range(8):
    a = i*math.tau/8+.2
    x, y = math.cos(a)*1.1, math.sin(a)*.82
    rune.append(Solid.box((.16, .1, .03), 'glow rune', (0, 0, 0)).turned(Matrix.Rotation(a, 4, 'Z')).moved(x*.93, y*.93, .1))
pillar = []
for s in (-1, 1):
    pillar.append(lump(R, (.36, .34, 1.5), 12).painted(shade(R, ('Dark', 'Stone', 'Lit'))).moved(s*1.02, .62, .62))
    pillar.append(Solid.loft([[vec(s*1.02, .62, 1.42)], [vec(s*1.02+math.cos(k*math.tau/5)*.11, .62+math.sin(k*math.tau/5)*.11, 1.62) for k in range(5)], [vec(s*1.02, .62, 1.92)]], 'glow rune'))
t.add('full/base', base); t.add('full/body', body); t.add('full/lid', lid); t.add('full/ends', ends); t.add('full/iron', iron)
t.add('full/lock', lock); t.add('full/rune', rune); t.add('full/pillar', pillar)
t.save()
