"""A great hollow trunk under snow. Fur, bones and honeycomb lie at its mouth, and claws have torn the bark."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, Bark0=(58, 44, 38), Bark1=(88, 66, 52), Bark2=(122, 92, 70), In=(34, 26, 28), Wood=(176, 134, 92), S0=(136, 156, 174), S1=(194, 210, 220), S2=(236, 242, 244), Bone=(222, 210, 184), Fur=(98, 68, 48), Fur2=(128, 92, 64), Honey=(236, 168, 60), Fish=(150, 168, 180))
t = Thing('bear-log', colors); bark = lit('Bark0', 'Bark1', 'Bark2', rough=.04); snow = lit('S0', 'S1', 'S2', 'S2', rough=.1)
N = 14
def hoop(x, r, y=0., z=1.25, jag=0.): return [vec(x+(jag*(1 if q % 2 else -.4)), y+math.cos(a)*r*(1+.07*math.cos(5*a+x)), z+math.sin(a)*r*(1+.07*math.cos(5*a+x))) for q, a in enumerate([k*math.tau/N for k in range(N)])]
# The mouth of the hollow trunk is at the left.
t.add('full/log', [Solid.loft([hoop(3.3, 1.02, .35, 1.0, .25), hoop(2.0, 1.12, .2, 1.05), hoop(.4, 1.28, .05, 1.15), hoop(-1.4, 1.42, 0, 1.25), hoop(-2.7, 1.62, 0, 1.4), hoop(-3.2, 1.75, 0, 1.5, -.3), hoop(-3.05, 1.35, 0, 1.45, -.2), hoop(-2.0, 1.15, 0, 1.3)], 'rock', cap0='Wood', cap1='In').painted(lambda P, m: m if m != 'rock' else ('In' if all((p-vec(p.x, 0, 1.4)).length < 1.5 for p in P) and min(p.x for p in P) < -1.9 else bark(P, m)))])
t.add('full/stubs', [gnarl([(.6, .0, 2.2), (.7, -.4, 3.2), (.3, -.7, 4.0)], [.34, .24, .08], bark, 7, 2, .12, .5, 3), gnarl([(2.2, .4, 1.9), (2.6, .7, 2.7), (3.2, .8, 3.1)], [.26, .18, .06], bark, 7, 2, .12, .5, 3), gnarl([(-.6, 1.2, 1.6), (-.6, 2.0, 1.9), (-.2, 2.4, 2.5)], [.26, .18, .06], bark, 7, 2, .12, .5, 3)]
      +[gnarl([(-3.0, y, z), (-3.7, y*1.5, z*1.2), (-4.2, y*1.9, z*1.1)], [.30, .20, .05], bark, 6, 2, .1, .5, 3) for y, z in ((-1.4, .8), (1.45, 1.2))])
t.add('full/snow', [lump(R, (w, d, h), 12).painted(snow).moved(x, y, z) for x, y, z, w, d, h in ((-1.75, .35, 2.62, 2.5, 1.9, .62), (-.5, .45, 2.48, 2.6, 1.9, .60), (.7, .5, 2.28, 2.4, 1.8, .60), (1.9, .55, 2.08, 2.2, 1.6, .56), (2.8, .6, 1.95, 1.3, 1.2, .45), (1.0, 1.3, -.15, 3.2, 1.6, .8), (2.4, -1.0, -.15, 2.4, 1.2, .6), (-.4, -1.35, -.15, 2.6, 1.0, .45))])
# Five claws went down the bark.
t.add('full/claws', [beam((-1.2+.17*k, -1.36+.03*k, 1.85), (-1.45+.17*k, -1.36+.03*k, .95), .05, .10, 'Wood') for k in range(5)])
t.add('full/bed', [lump(R, (1.7, 1.5, .4), 11).painted(shade(R, ('Fur', 'Fur2', 'Fur'))).moved(-3.7, 0, -.08), beam((-4.4, -.8, .08), (-3.9, -1.2, .10), .10, .10, 'Bone'), beam((-4.7, .5, .08), (-4.3, .9, .10), .09, .09, 'Bone'), lump(R, (.42, .36, .34), 8).painted(lit('Bone', 'Bone')).moved(-4.6, -.3, .02)]
      +[Solid.loft([ring(-3.3+x, -1.5+y, .0, .16, 6), ring(-3.3+x, -1.5+y, .22+.1*(k % 2), .16, 6)], 'Honey', cap0='Honey', cap1='Honey') for k, (x, y) in enumerate(((0, 0), (.28, .02), (.14, .24), (-.14, .23)))])
t.save()
