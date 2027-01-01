"""A wagon on its side with a broken wheel and its load in the grass."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "town-parts"))
from town import *

t = Thing('road-wreck', colors)


def wheel(at, r, tip, gone=()):
    """Spokes, rim pieces and hub. It lies flat and is then tipped about X."""
    turn, out = Matrix.Rotation(math.radians(tip), 4, 'X'), []
    for k in range(12):
        if k in gone: continue
        a, b = k*math.tau/12, (k+1)*math.tau/12
        out.append(Solid.loft([[vec(math.cos(c)*q, math.sin(c)*q, z) for q, z in ((r-.13, -.05), (r, -.05), (r, .05), (r-.13, .05))] for c in (a, b)], 'Oak', cap0='End', cap1='End'))
        if k % 2 == 0: out.append(beam((0, 0, 0), (math.cos(a)*(r-.1), math.sin(a)*(r-.1), 0), .06, .06, 'Plank'))
    out.append(tube([(0, 0, -.13), (0, 0, .13)], [.13, .13], 'Iron', 8))
    return [s.turned(turn).moved(at) for s in out]


# The bed stands on its long side and shows its floor to the back.
bed = [Solid.box((3., .09, .3), ('Oak', 'Plank')[i % 2], (0, .42, .04+i*.31)) for i in range(5)]
bed += [Solid.box((3.05, .8, .1), 'Plank', (0, 0, 0)), Solid.box((1.7, .8, .1), 'Oak', (-.68, 0, 1.55))]
bed += [Solid.box((.1, .8, 1.5), 'Oak', (-1.5, 0, .06)), beam((1.5, .1, .1), (1.62, -.7, .95), .1, .3, 'Oak', end='End')]
t.add('full/bed', bed)
t.add('full/axle', [beam((s*.95, .5, .12), (s*.95, .5, 1.5), .14, .14, 'Beam') for s in (-1, 1)] + [beam((1.4, .5, .75), (2.9, .35, .12), .12, .12, 'Beam', end='End')])
t.add('full/wheels', wheel((-.95, .66, 1.66), .58, 12)+wheel((1.75, -1.15, .09), .58, 6, (3, 4, 5)))
hoops = [tube([(x, .4, 1.5), (x, -.35, 1.5), (x, -.95, 1.1), (x, -1.02, .5)], [.035]*4, 'Beam', 5) for x in (-1.1, -.2)]
t.add('full/hoops', hoops)
cloth = [[vec(x, y, z+dz) for y, z in ((-.3, 1.54), (-.98, 1.14), (-1.08, .5), (-1.5, .1))]+[vec(x, y+.05, z-.05+dz) for y, z in ((-1.5, .1), (-1.08, .5), (-.98, 1.14), (-.3, 1.54))] for x, dz in ((-1.3, 0), (-.8, -.08), (-.35, 0), (-.05, -.12))]
t.add('full/sheet', [Solid.loft(cloth, lambda i, k: tone('Cream', (1.05, .92, 1.1)[i]), cap0='Cream', cap1='Cream')])
load = crate(.75, -.75, .03, .62, .5, .4)+heap(.75, -.75, .1, .4, .3, .17, 'Apple', 9)
load += [lump(R, (.17, .17, .16), 8, 'Apple').moved(x, y, .07) for x, y in ((.2, -1.3), (.55, -1.6), (1.1, -1.75))]
load += [lump(R, (.62, .46, .4), 10, 'Straw').moved(-1.75, -.85, .17), lump(R, (.5, .4, .34), 10, 'Rope').moved(-2.05, -.35, .14)]
load += [tube([(-.75, -1.95, .24), (-.3, -1.85, .26), (.1, -1.76, .24)], [.2, .26, .2], 'Oak', 9, cap='End')]
t.add('full/turf', tufts(R, [(-1.7, .4), (1.5, .3), (-.3, -1.2), (2.3, -1.), (.9, .9), (-1.2, .9)]))
t.add('full/load', load)
t.save()
