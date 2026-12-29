"""The smugglers' boat: a tarred hull and a dark sail with a patch."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cove-parts'))
from cove import *

t = Thing('cove-cutter', colors)
D = -.55
t.add('full/hull', [p.moved(0, 0, D) for p in hull(8., 2.7, 1.35)])
t.add('full/deck', [Solid.box((.3, 1.9*max(.25, 1-abs(-3+i*.32)**2.6/38), .07), ('Hull', 'Oak', 'Grey')[i % 3], (-3+i*.32, 0, .28)) for i in range(20)])
t.add('full/mast', [tube([(.5, 0, D+.2), (.5, 0, 6.6)], [.13, .07], 'Beam', 7, cap='Oak'), beam((.45, 0, 1.75), (-3.3, .5, 1.95), .11, .11, 'Beam'), beam((3.6, 0, 1.15), (5.1, 0, 1.6), .1, .1, 'Beam')])
rows_ = [((.38, 0, 1.95), (-3.1, .5, 2.15)), ((.4, .28, 3.3), (-2.35, .75, 3.35)), ((.42, .25, 4.7), (-1.5, .6, 4.8)), ((.45, 0, 6.3), (-.5, .15, 6.1))]
sail = []
for i in range(3):
    for k in range(3):
        P = lambda a, b: vec(*rows_[a][0]).lerp(vec(*rows_[a][1]), b)+vec(0, .22*math.sin(math.pi*b), 0)
        q = [P(i, k/3), P(i, (k+1)/3), P(i+1, (k+1)/3), P(i+1, k/3)]
        sail.append(Solid.mesh(q+[p+vec(0, .05, 0) for p in q], [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)], 'Plum' if (i, k) == (1, 1) else ('Night', 'Tar')[(i+k) % 2]))
t.add('full/sail', sail)
t.add('full/jib', [Solid.mesh([vec(.62, 0, 5.6), vec(4.95, 0, 1.62), vec(1.1, .35, 1.75), vec(.62, .05, 5.6), vec(4.95, .05, 1.62), vec(1.1, .4, 1.75)], [(0, 2, 1), (3, 4, 5), (0, 1, 4, 3), (1, 2, 5, 4), (2, 0, 3, 5)], 'Night')])
t.add('full/lines', [tube([(.5, 0, 6.4), p], [.02, .02], 'Rope', 4) for p in ((5.05, 0, 1.6), (.2, -1.3, .85), (.2, 1.3, .85))])
t.add('full/load', cask(-1.6, -.45, .34, .8)+cask(-2.2, .3, .34, .75, 'Oak')+crate(-1.1, .4, .34, .6, .5, .4)+shaded(-3.2, 0, 1.3, .8)+[Solid.box((.1, .1, .95), 'Beam', (-3.2, 0, .35))])
t.save()
