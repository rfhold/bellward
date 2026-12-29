"""A leaning corner tower of the Sunken Fort."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sunk-parts"))
from sunk import *

t = Thing('sunk-tower', colors)
def ring4(k, z): return [vec(a*k, b*k, z) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
tilt = Matrix.Rotation(.085, 4, 'Y') @ Matrix.Rotation(.05, 4, 'X')
parts = [Solid.loft([ring4(1.6-.04*i, -.7+i*.6), ring4(1.59-.04*i, -.7+(i+1)*.6-.03)], ('Stone', 'Dark', 'Stone', 'Lit')[i % 4], cap0='Dark', cap1='Lit') for i in range(7)]
parts += [Solid.box((3.1, 3.1, .18), 'Lit', (0, 0, 3.5))]+crown(-1.5, .4, -1.32, 3.68, .4, 2)+crown(-1.5, 1.5, 1.32, 3.68, .4, 3)
t.add('full/body', [p.turned(tilt) for p in parts])
t.add('full/window', [p.turned(tilt) for p in [Solid.box((.75, .1, 1.), 'Dark', (0, -1.42, 2.)), Solid.box((.48, .08, .75), 'Gloom', (0, -1.48, 2.1))]])
t.add('full/dune', [dune(-2.2, 2.2, -3.1, -1.3, lambda x: 1.25-.18*abs(x)), dune(-2.1, 2.1, 2.5, 1.3, .6)])
t.add('full/blocks', fallen([(2.3, -1.6, .6), (-2.2, .9, .5)]))
t.save()
