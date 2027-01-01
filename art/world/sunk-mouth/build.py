"""The house over the stairs of the Sunken Fort. The stairs themselves belong to the game."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sunk-parts"))
from sunk import *

t = Thing('sunk-mouth', colors)
def slab4(x, y, w, d, z0, z1, k, m, top='Lit'):
    def r(q, z): return [vec(x+a*w/2*q, y+b*d/2*q, z) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    return Solid.loft([r(1, z0), r(k, z1)], m, cap0='Dark', cap1=top)
for s in (-1, 1): t.add('full/sides', tower(R, (s*3.44, .85), (1.5, 2.07), -.2, 7, .47, 1., ('Stone', 'Lit', 'Dark', 'Stone'), .008, .42, .05))
t.add('full/back', tower(R, (0, 4.35), (4.85, 1.45), -.2, 7, .514, 1.15, ('Dark', 'Stone', 'Lit', 'Stone'), .008, .42, .05))
t.add('full/roof', flags(R, 0, 2.2, 3.12, 10.1, 6.9, 8, 5, .3, ('Lit', 'Stone', 'Lit'))+tower(R, (0, 2.5), (4.1, 2.8), 3.4, 1, .52, 1., ('Stone', 'Lit'), 0., .8)+flags(R, 0, 2.5, 3.84, 8.24, 5.64, 7, 5, .14, ('Stone', 'Dark', 'Stone')))
t.add('full/top', tower(R, (.2, 2.8), (2.8, 1.95), 3.92, 1, .55, .95, ('Dark', 'Stone'), 0., .7)+flags(R, .2, 2.8, 4.4, 5.64, 3.94, 5, 3, .12, ('Lit', 'Stone')))
# The shadow of the house lies over the open stairs. These flags hide it, darker the deeper they are.
t.add('full/murk', [Solid.box((3.84, w, .17), m, (0, y, -.12)) for y, w, m in ((-.42, 1.04, 'Murk'), (.75, 1.3, 'Murk2'), (2.15, 1.5, 'Murk3'))])
# The lintel with the winged sun of the old kings.
t.add('full/lintel', [Solid.box((.82, .7+(.1 if i == 2 else 0), .52), tone(('Stone', 'Lit')[i % 2], R.uniform(.95, 1.05)), ((i-2)*.84, -1.2, 2.58)) for i in range(5)])
wings = [disc(vec(0, -1.6, 2.86), .3, .12, 'Gilt')]
for s in (-1, 1):
    # Three layers of broad feathers, the longest behind.
    for row, (long, m) in enumerate(((1.72, 'Teal'), (1.28, 'Ochre'), (.82, 'Red'))):
        for i in range(4):
            x0, x1 = .26+(long-.26)*i/4, .26+(long-.26)*(i+1)/4-.02; y = -1.575-.045*row; up = 3.14-.02*i; low = 2.62+.08*row+.03*i
            P = [(x0, up), (x1, up-.02), (x1, low+.06), (x0*.4+x1*.6, low-.03), (x0, low+.06)]
            wings.append(Solid.loft([[vec(s*x, y+d, z) for x, z in P] for d in (.03, -.03)], tone(m, (1.1, .94)[i % 2])))
t.add('full/sun', wings)
cols = []
for s in (-1, 1):
    rows = ((.46, -.2), (.46, .2), (.33, .3), (.33, .9), (.32, 1.05), (.3, 2.), (.34, 2.1), (.5, 2.44), (.5, 2.62))
    cols.append(Solid.loft([[vec(s*2.6+math.cos(i*math.tau/12)*r, -1.9+math.sin(i*math.tau/12)*r, z) for i in range(12)] for r, z in rows], lambda i, k: tone(('Dark', 'Stone', 'Lit', 'Teal', 'Lit', 'Ochre', 'Teal' if k % 2 else 'Lit', 'Lit')[i], (1.08, .94)[k % 2]), cap0='Dark', cap1='Lit'))
t.add('full/columns', cols)
t.add('full/lamps', [q for s in (-1, 1) for q in lantern(s*1.72, -1.62, 1.75, .8)])
t.add('full/dune', [dune(2.9, 5., -3., -1.2, 1.), dune(-5., -3.1, -2.7, -1.2, .7)])
t.add('full/blocks', fallen([(-3.7, -2.95, .6), (4.4, -3.25, .5)]))
t.save()
