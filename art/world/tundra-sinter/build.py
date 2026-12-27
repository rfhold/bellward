"""Rust and pale sulphur deposits around the spring."""
import pathlib, sys
root = pathlib.Path(__file__).resolve().parents[1]
sys.path[:0] = [str(root / d) for d in ('_kit', 'tundra-parts')]
from frost import *

t = Thing('tundra-sinter', colors | {'Rust': (180, 103, 57), 'Chalk': (214, 190, 146)})
stones = []
for x, y, w, h in [(-.44, .12, 1.48, 1.08), (.63, .07, 1.22, .72),
                   (-.79, -.51, .74, .39), (.05, -.55, .93, .45)]:
    body = lump(R, (w, w*.85, h), 11).painted(shade(R, ('Coal', 'Slate', 'Gneiss')))
    body = body.score((.06, .16, 1), -.14*h, lambda m: 'Rust')
    body = body.score((.06, .16, 1), .02*h, lambda m: 'Chalk')
    stones.append(body.score((.06, .16, 1), .13*h, lambda m: 'Gneiss').moved(x, y, h*.5-.13))
t.add('full/mineral', stones)
t.save()
