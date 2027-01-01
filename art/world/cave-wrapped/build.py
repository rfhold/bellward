"""What the queen caught: big and small things in silk, leaning on each other, and a few eggs between them."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, Silk1=(108, 96, 106), Silk2=(140, 126, 134), Silk3=(172, 158, 160), Silk4=(204, 192, 190), **{'glow egg': (212, 122, 42), 'glow egg pale': (250, 194, 108), 'glow egg deep': (150, 70, 26)})
t = Thing('cave-wrapped', colors); pale = shade(R, ('Silk2', 'Silk3', 'Silk4')); grey = shade(R, ('Silk1', 'Silk2', 'Silk3'))


def body(x, y, h, r, lean, turn):
    m = Matrix.Translation((x, y, -.05)) @ Matrix.Rotation(rad(turn), 4, 'Z') @ Matrix.Rotation(rad(lean), 4, 'X')
    row = ((0, .5), (.10, .82), (.26, 1), (.46, .98), (.66, .80), (.84, .56), (.95, .36), (1, .12))
    s = [tube([(R.uniform(-.04, .04), 0, h*z) for z, _ in row], [r*k for _, k in row], 'rock', 9, ragged=lambda i, k: R.uniform(.93, 1.06)).painted(pale)]
    # Threads wound round it, never level.
    for z, k in ((.20, .97), (.38, 1.03), (.58, .92)):
        q = tube([(0, 0, -.035), (0, 0, .035)], [r*k*1.03]*2, 'Silk2', 9, turn=.3)
        s.append(q.turned(Matrix.Translation((0, 0, h*z)) @ Matrix.Rotation(rad(R.uniform(-16, 16)), 4, 'Y')))
    return [q.turned(m) for q in s]


for a in ((0, .35, 2.1, .46, -9, 10), (-.95, .2, 1.65, .38, -14, 55), (.95, .1, 1.45, .40, 12, 30), (.35, -.75, .95, .28, 16, -30), (-.55, -.9, 1.5, .33, 82, 65)): t.add('full/caught', body(*a))
t.add('full/foot', [lump(R, (2.7, 1.9, .3), 15).painted(grey).moved(0, 0, .02)])
t.add('full/eggs', [lump(R, (r*1.7, r*1.7, r*2.2), 16).painted(glowing(R)).moved(x, y, r*.8) for x, y, r in ((-1.25, -.65, .24), (1.25, -.6, .27), (.85, -1.0, .17))])
t.save()
