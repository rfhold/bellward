"""Broken shelf of bleached limestone with a darker tide line."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

R = random.Random(582)
t = Thing('beach-rock', {
    'Chalk': (215, 199, 165), 'Lime': (190, 174, 146), 'Wet': (121, 120, 110),
    'Ash': (145, 142, 133), 'Shade': (163, 145, 127)})
rocks = []
for x, y, w, d, h in ((0, 0, 2.44, 1.69, 1.12), (1.1, -.34, 1.2, .99, .61),
                      (-1.16, .21, .98, 1.21, .49), (.43, -.86, .69, .6, .37),
                      (-.27, -.96, .44, .33, .23), (-1.73, -.18, .42, .52, .21)):
    rock = lump(R, (w, d, h), 13).moved(x, y, .45*h-.08)
    rock = rock.painted(shade(R, ('Wet', 'Wet', 'Ash')))
    rocks.append(rock.score((-.07, .13, 1), .29, lambda m: {
        'Wet': R.choice(('Shade', 'Lime')), 'Ash': 'Chalk'}[m]))
t.add('full/shelf', rocks)
t.save()
