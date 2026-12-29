"""Stilltown: the flat ferry at the jetty."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'still-parts'))
from still import *

t = Thing('still-ferry', colors)
hull = [Solid.box((5.1, .34, .42), 'Peat', (0, s*1.55, -.3)) for s in (-1, 1)]+[Solid.box((.3, 3.2, .4), 'Peat', (s*2.4, 0, -.28)) for s in (-1, 1)]
deck = boards(-2.55, 2.55, -1.62, 1.62, .1)
rails = []
for s in (-1, 1):
    rails.append(beam((-2.5, s*1.62, .3), (2.5, s*1.62, .3), .2, .34, 'Oak'))
    for x in (-2.35, 0, 2.35): rails.append(post((x, s*1.62, -.2), (x, s*1.62, 1.05), .1))
    rails.append(tube([(-2.35, s*1.62, .95), (-1.2, s*1.62, .78), (0, s*1.62, .95), (1.2, s*1.62, .78), (2.35, s*1.62, .95)], [.035]*5, 'Rope', 5))
mast = [post((-2.2, 1.4, 0), (-2.2, 1.4, 2.7), .11), beam((-2.2, 1.45, 2.55), (-2.2, .6, 2.62), .09, .1, 'Oak')]+lamp(-2.2, .68, 2.58)
load = [Solid.box((.62, .56, .5), 'Ash', (1.8, 1.05, .14)), Solid.box((.5, .46, .4), 'Cedar', (1.2, 1.12, .14)), tube([(1.95, .4, .14), (1.95, .4, .42), (1.95, .4, .72)], [.2, .25, .2], 'Oak', 9, cap='Sap')]
pole = [tube([(-1.6, -1.35, .22), (2.2, -1.2, .26)], [.045, .035], 'Sap', 5)]
moss = [lump(R, (.5, .16, .14), 8, 'Moss').moved(x, s*1.7, -.02) for x, s in ((-1.4, -1), (.8, -1), (1.7, 1), (-.4, 1))]
for n, parts in (('hull', hull), ('deck', deck), ('rails', rails), ('mast', mast), ('load', load), ('pole', pole), ('moss', moss)): t.add('full/'+n, parts)
t.save()
