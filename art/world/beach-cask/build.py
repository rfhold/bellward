"""Tarred hoops and a bung on a small salt barrel."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

t = Thing('beach-cask', {
    'Stave': (145, 96, 60), 'Oak': (112, 73, 49), 'Split': (172, 125, 88),
    'Head': (92, 61, 42), 'Hoop': (66, 70, 67)})
staves = ('Oak', 'Stave', 'Stave', 'Split', 'Stave', 'Oak', 'Stave')*2


def barrel(rows, color):
    return Solid.loft([[ring(i*math.tau/14, r, z) for i in range(14)]
                       for z, r in rows], color, 'Head')


parts = [barrel([(-.09, .314), (.18, .374), (.48, .39), (.83, .32)],
                lambda i, k: staves[k])]
for z, r, s in ((.045, .365, .378), (.29, .395, .4), (.65, .372, .36), (.784, .344, .33)):
    parts.append(barrel([(z, r), (z+.057, s)], 'Hoop'))
for i in range(-2, 3):
    x = i*.112
    d = math.sqrt(.308**2 - (abs(x)+.044)**2)
    parts.append(Solid.box((.105, 2*d, .04), 'Stave' if i%2 else 'Split', (x, 0, .802)))
parts.append(tube([(.12, .088, .82), (.12, .088, .88)], [.054, .061], 'Oak', 7))
t.add('full/barrel', parts)
t.save()
