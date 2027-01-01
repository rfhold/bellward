"""A beetle of blue stone holds up the golden sun: the guard of the first room of the kings."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, L0=(24, 52, 92), L1=(38, 82, 134), L2=(62, 122, 172), L3=(124, 176, 202), G0=(150, 100, 38), G1=(204, 150, 58), G2=(244, 204, 104), S0=(108, 80, 52), S1=(138, 106, 70), S2=(166, 134, 92), Red=(168, 64, 48))
t = Thing('tomb-beetle', colors); blue = lit('L0', 'L1', 'L1', 'L2', 'L3', rough=.12); gold = lit('G0', 'G1', 'G2'); sand = lit('S0', 'S1', 'S2')
box = lambda w, d, z: [vec(-w, -d, z), vec(w, -d, z), vec(w, d, z), vec(-w, d, z)]
t.add('full/base', [Solid.loft([box(1.75, 1.35, -.1), box(1.75, 1.35, .35), box(1.55, 1.15, .42), box(1.45, 1.05, 1.05), box(1.62, 1.22, 1.18), box(1.62, 1.22, 1.32)], 'rock', cap0='rock', cap1='rock').painted(sand)]+[Solid.box((.30, .05, .34), ('L1', 'Red', 'G1')[k % 3], (-1.2+.4*k, -1.12, .56)) for k in range(7)]+[Solid.box((.30, .05, .34), ('L1', 'Red', 'G1')[k % 3], (-1.2+.4*k, 1.12, .56)) for k in range(7)])
# It stands upright, back to the wall and belly to the front, with parted wing cases.
def egg(x, y, z, w, d, h, paint, n=12, k=7): return Solid.loft([[vec(x+math.cos(a)*w*math.sin(math.pi*(i+.25)/(k+.5)), y+math.sin(a)*d*math.sin(math.pi*(i+.25)/(k+.5)), z+h*(1-math.cos(math.pi*(i+.25)/(k+.5)))/2) for a in [q*math.tau/n for q in range(n)]] for i in range(k+1)], 'rock', cap0='rock', cap1='rock').painted(paint)
t.add('full/body', [egg(0, .1, 1.25, 1.05, .72, 1.95, blue), egg(0, .0, 2.85, .86, .62, .78, blue, 12, 5), egg(0, -.08, 3.42, .52, .46, .52, blue, 10, 4)]+[beam((0, .80, 1.6), (0, .72, 2.95), .10, .10, 'G1'), beam((-.82, .1, 2.98), (.82, .1, 2.98), .12, 1.36, 'G1')]+[beam((s*x, -.62, 1.62+z), (s*(x+.4), -.52, 1.70+z), .10, .06, 'G1') for s in (-1, 1) for x, z in ((.06, 0), (.08, .35), (.08, .7))])
for s in (-1, 1):
    # Wings of gold and blue open to both sides.
    for k in range(5):
        a = rad(4+17*k); L = 2.55-.22*k; r0 = vec(s*.75, .28+.03*k, 2.55); r1 = r0+vec(s*math.cos(a)*L, .1, math.sin(a)*L)
        t.add('full/wings', [beam(r0, r1, .13, .40, ('L1', 'G1', 'L2', 'Red', 'L1')[k], up=(0, 1, 0)) if False else beam(r0, r1, .40, .13, ('L1', 'G1', 'L2', 'Red', 'L1')[k], up=(0, 1, 0)), beam(r1-(r1-r0).normalized()*.34, r1+(r1-r0).normalized()*.03, .44, .17, 'G2', up=(0, 1, 0))])
    t.add('full/legs', [tube([(s*.7, -.2, 3.1), (s*1.12, -.35, 3.6), (s*.95, -.3, 4.3), (s*.72, -.25, 4.62)], [.15, .13, .11, .07], 'L2', 7), tube([(s*.8, -.35, 2.3), (s*1.3, -.7, 2.0), (s*1.15, -.85, 1.35)], [.13, .11, .06], 'L2', 6), tube([(s*.7, -.35, 1.75), (s*1.05, -.75, 1.55), (s*.75, -.95, 1.32)], [.12, .10, .06], 'L2', 6), tube([(s*.2, -.35, 3.78), (s*.42, -.5, 4.02)], [.10, .03], 'L3', 5)])
# The sun is a thick disc with a rim.
D = lambda y, r: [vec(math.cos(a)*r, y, 5.0+math.sin(a)*r) for a in [q*math.tau/16 for q in range(16)]]
t.add('full/sun', [Solid.loft([D(-.42, .70), D(-.34, .84), D(-.06, .84), D(.02, .70)], 'rock', cap0='rock', cap1='rock').painted(gold), Solid.loft([D(-.48, .48), D(.08, .48)], 'Red', cap0='Red', cap1='Red')])
t.save()
