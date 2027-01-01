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
def belly(u, v):
    i = min(int(v*3), 2); f = v*3-i; P = lambda a: vec(*rows_[a][0]).lerp(vec(*rows_[a][1]), u)
    return P(i).lerp(P(i+1), f)+vec(0, .34*math.sin(math.pi*u)*(.5+.5*math.sin(math.pi*v)), 0)
def cloth(j): return (1.3, 1.12, 1.36, 1.16, 1.3, 1.1)[j % 6]
def patch(u0, u1, v0, v1, m): return sheet(lambda u, v: belly(u0+(u1-u0)*u, v0+(v1-v0)*v)-vec(0, .04, 0), 2, 2, lambda i, j: tone(m, 1.15), .13)
t.add('full/sail', [sheet(belly, 5, 6, lambda i, j: tone('Night', cloth(j)*(1, 1.05, 1.02, .96, .92)[i]), .05), patch(.38, .66, .36, .56, 'Plum'), patch(.16, .32, .7, .8, 'Grey')])
t.add('full/ties', [tube([belly(u, v)-vec(0, .06, 0), belly(u, v)-vec(0, .1, .26)], [.02, .012], 'Rope', 4) for v in (.17,) for u in (.1, .26, .42, .58, .74, .9)]+[w for z in (2.4, 3.2, 4., 4.8, 5.6) for w in wound((.5, 0, z), (.5, 0, z+.1), .125, 'Rope', 1, .07)])
t.add('full/jib', [sheet(lambda u, v: vec(1.1, .35, 1.75).lerp(vec(4.95, 0, 1.62), u).lerp(vec(.62, 0, 5.6), v*.985)+vec(0, .3*math.sin(math.pi*u)*math.sin(math.pi*min(1, v*1.1+.05)), 0), 4, 5, lambda i, j: tone('Night', cloth(j+1)*(.94, 1, 1.05, 1.)[i]), .05)])
t.add('full/lines', [tube([(.5, 0, 6.4), p], [.02, .02], 'Rope', 4) for p in ((5.05, 0, 1.6), (.2, -1.3, .85), (.2, 1.3, .85))])
t.add('full/load', cask(-1.6, -.45, .34, .8)+cask(-2.2, .3, .34, .75, 'Oak')+crate(-1.1, .4, .34, .6, .5, .4)+shaded(-3.2, 0, 1.3, .8)+[Solid.box((.1, .1, .95), 'Beam', (-3.2, 0, .35))])
t.save()
