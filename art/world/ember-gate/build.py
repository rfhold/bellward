"""The gate of Ember Fort. The way through is 4.2 m wide."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'ember-parts'))
from ember import *

t = Thing('ember-gate', colors)
for s in (-1, 1):
    core = H.tower(R, (s*2.62, 0), (.52, .67), -.1, 8, .5, .42, ('Brick', 'Scoria', 'Mortar', 'Brick', 'Fireclay'), .028, .3, .02, 'Mortar')
    t.add(f'full/pier{s}', core+[Solid.box((1.14-.05*i, 1.44-.07*i, .13), 'Iron', (s*2.62, 0, -.1+.5*i-.06)) for i in (1, 4, 7)]+[Solid.box((.9, 1.1, .16), 'Iron', (s*2.62, 0, 3.86))])
    t.add(f'full/heat{s}', [Solid.box((.34, .06, .5), 'glow ember', (s*2.62, -.66, .62)), Solid.box((.24, .06, .36), 'glow ember', (s*2.62, -.6, 1.95))]+[Solid.box((.05, .1, .62), 'Iron', (s*2.62+d, -.68, .56)) for d in (-.12, .12)])
    t.add(f'full/horn{s}', [tube([(s*2.62, 0, 3.95), (s*2.9, -.1, 4.6), (s*2.55, -.25, 5.25)], [.17, .12, .02], 'Bone', 6)]+[spike(s*2.62+d, -.45, 3.95, .55, (d*.5, -.2)) for d in (-.3, .3)])
t.add('full/lintel', [beam((-2.5, y, 3.42), (2.5, y, 3.42), .2, .3, 'Iron') for y in (-.32, .32)]+[beam((x, -.45, 3.62), (x, .45, 3.62), .13, .1, 'Rust') for x in (-1.6, -.55, .55, 1.6)])
t.add('full/sign', sign(0, -.5, 3.5, 1.25)+plate(0, -.44, 3.42, 1.5, .9, 0, 'Dull'))
t.add('full/chains', chain((-2.2, -.5, 3.4), (-.75, -.5, 3.4), .5)+chain((.75, -.5, 3.4), (2.2, -.5, 3.4), .5))
t.add('full/bowls', bowl(-2.62, -1.4)+bowl(2.62, -1.4))
t.save()
