"""A split cone with an incandescent throat."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'waste-parts'))
from cinder import *

R = random.Random(198)
t = Thing('waste-vent', colors)
stone = []
for k in range(11):
    a = k*math.tau/11
    h = R.uniform(.45, .91) + .22*math.sin(a)
    r = R.uniform(1.12, 1.59)
    profile = [(r, -.15), (r*.86, h*.37), (.75, h), (.52, h*.88), (.42, .16), (.36, -.15)]
    stone.append(Solid.loft([[ring(a+b, d, z) for d, z in profile] for b in (-.29, .29)],
                            lambda i, j: ('Coal','Flint','Oxide','Crust','Heat','Coal')[j], 'Scoria'))
t.add('full/fissure', stone + [band(0, 0, -.14, .53, .37, 'Heat'),
                                band(0, 0, .21, .31, .04, 'Hot', 8)])
t.add('full/spatter', [spoil(R, *p) for p in [
    (1.22, .25, .61), (-1.17, .7, .46), (-1.32, -.14, .77), (.4, -1.1, .44)]])
t.save()
