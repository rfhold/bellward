"""Three graves beside the road. Somebody still brings flowers."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "road-parts"))
from road import *

t = Thing('road-graves', colors)
out = []
for x, y, a in ((-1.1, .1, .05), (.05, .25, -.04), (1.2, .05, .08)):
    m = Matrix.Translation((x, y, 0)) @ Matrix.Rotation(a, 4, 'Z')
    out.append(Solid.loft([oct4(w+R.uniform(-.02, .02), d, z, 0, -.3, .5) for w, d, z in ((.4, .86, -.08), (.37, .82, .08), (.28, .7, .2), (.12, .48, .26))], lambda i, k: tone(('Soil', 'Moss', 'Moss')[i], (1., 1.1, .92, 1.05)[k % 4]), cap1=tone('Moss', 1.08)).turned(m))
    out += [lump(R, (.2, .17, .16), 7, R.choice(('Stone', 'Dark', 'Lit'))).moved(math.cos(k)*.4, math.sin(k)*.88-.3, .02).turned(m) for k in (i*math.tau/9+R.uniform(-.2, .2) for i in range(9))]
    out += moss(R, [(.1, -.1, .24, .34), (-.08, -.6, .22, .3)]) and [q.turned(m) for q in moss(R, [(.08, -.1, .22, .34), (-.08, -.6, .2, .3)])]
t.add('full/mounds', out); t.add('full/turf', tufts(R, [(-1.6, -.6), (-.5, .8), (.6, -.9), (1.7, -.4), (.7, .9), (-1.6, .9)])); t.add('full/bound', wound((-1.075, .77, .68), (-1.072, .77, .84), .085, 'Rope', 3, .06)+wound((1.255, .71, .5), (1.262, .71, .66), .085, 'Rope', 3, .06))
t.add('full/crosses', [beam((-1.1, .78, -.1), (-1.06, .78, 1.05), .11, .08, 'Beam'), beam((-1.4, .74, .72), (-.76, .74, .78), .1, .07, 'Oak'), beam((1.2, .72, -.1), (1.3, .72, .9), .11, .08, 'Beam'), beam((.95, .68, .6), (1.56, .68, .54), .1, .07, 'Oak')])
t.add('full/sword', [Solid.box((.09, .03, .85), 'Bright', (.05, .9, .1)), Solid.box((.4, .07, .06), 'Rust', (.05, .9, .93)), Solid.box((.06, .06, .24), 'Oak', (.05, .9, .98)), lump(R, (.36, .4, .3), 11, 'Iron').moved(.05, .2, .36)])
fl = []
for x, y in ((-1.2, -.75), (-1.0, -.82), (-.95, -.68), (1.25, -.85), (1.4, -.75)):
    fl += [Solid.box((.02, .02, .2), 'Fern', (x, y, 0)), lump(R, (.12, .12, .1), 8, R.choice(('Red', 'Cream', 'Purple'))).moved(x, y, .24)]
t.add('full/flowers', fl)
t.add('full/candle', [tube([(.05, -.95, 0), (.05, -.95, .16)], [.07, .06], 'Cream', 6), Solid.box((.04, .04, .08), 'glow lamp', (.05, -.95, .17))])
t.add('full/rocks', rocks([(-1.75, .5, .3), (1.8, .3, .34)]))
t.save()
