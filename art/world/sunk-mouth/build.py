"""The house over the stairs of the Sunken Fort. The stairs themselves belong to the game."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sunk-parts"))
from sunk import *

t = Thing('sunk-mouth', colors)
def slab4(x, y, w, d, z0, z1, k, m, top='Lit'):
    def r(q, z): return [vec(x+a*w/2*q, y+b*d/2*q, z) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    return Solid.loft([r(1, z0), r(k, z1)], m, cap0='Dark', cap1=top)
sides = []
for s in (-1, 1):
    for i in range(6): sides.append(slab4(s*(3.42+.02*i), .85, 3.05-.06*i, 4.2-.06*i, -.2+i*.55, -.2+(i+1)*.55-.03, .985, ('Stone', 'Lit', 'Dark')[(i+(s > 0)) % 3]))
t.add('full/sides', sides)
t.add('full/back', [slab4(0, 4.35, 9.7-.08*i, 2.9-.05*i, -.2+i*.6, -.2+(i+1)*.6-.03, .985, ('Dark', 'Stone', 'Lit')[i % 3]) for i in range(6)])
t.add('full/roof', [slab4(0, 2.2, 10.1, 6.9, 3.1, 3.42, .99, 'Lit'), slab4(0, 2.5, 8.2, 5.6, 3.42, 3.95, .95, 'Stone'), slab4(.2, 2.8, 5.8, 4., 3.95, 4.5, .93, 'Dark', 'Stone')])
# The shadow of the house lies over the open stairs. These flags hide it, darker the deeper they are.
t.add('full/murk', [Solid.box((3.84, w, .17), m, (0, y, -.12)) for y, w, m in ((-.42, 1.04, 'Murk'), (.75, 1.3, 'Murk2'), (2.15, 1.5, 'Murk3'))])
# The lintel with the winged sun of the old kings.
t.add('full/lintel', [Solid.box((4.2, .7, .55), 'Stone', (0, -1.2, 2.58))])
wings = [disc(vec(0, -1.6, 2.86), .3, .12, 'Gilt')]
for s in (-1, 1):
    for i in range(4): wings.append(Solid.box((.42, .08, .34-.06*i), 'Ochre' if i % 2 else 'Teal', (s*(.5+.4*i), -1.58, 2.72+.03*i)))
t.add('full/sun', wings)
cols = []
for s in (-1, 1):
    rows = ((.46, -.2), (.46, .2), (.33, .3), (.3, 2.1), (.46, 2.5), (.46, 2.62))
    cols.append(Solid.loft([[vec(s*2.6+math.cos(i*math.tau/8)*r, -1.9+math.sin(i*math.tau/8)*r, z) for i in range(8)] for r, z in rows], lambda i, k: ('Dark', 'Stone', 'Lit', 'Ochre', 'Lit')[i], cap0='Dark', cap1='Lit'))
t.add('full/columns', cols)
t.add('full/lamps', [q for s in (-1, 1) for q in lantern(s*1.72, -1.62, 1.75, .8)])
t.add('full/dune', [dune(2.9, 5., -3., -1.2, 1.), dune(-5., -3.1, -2.7, -1.2, .7)])
t.add('full/blocks', fallen([(-3.7, -2.95, .6), (4.4, -3.25, .5)]))
t.save()
