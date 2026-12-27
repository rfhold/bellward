"""A pair of woven eel pots drying beside the water."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

t = Thing('swamp-weir', {'Cane': (157,113,64), 'Split': (186,144,83),
                        'Bind': (84,62,42), 'Shade': (43,38,30)})
pots = []
for x,y,k in ((-.34,.1,1),(.34,-.09,.77)):
    def hoop(z,r):
        return [vec(x,y,z*k)+ring(i*math.tau/10,k*r) for i in range(10)]
    pots.append(Solid.loft([hoop(z,r) for z,r in [(-.08,.27),(.31,.38),(.78,.31),(.95,.21),(.96,.155),(.68,.071)]],
                           lambda i,j: 'Shade' if i==4 else ('Split','Cane')[j%2],cap1='Shade'))
    for z,r in ((.04,.33),(.34,.4),(.71,.35),(.91,.25)):
        pots.append(Solid.loft([hoop(z,r),hoop(z+.051,r-.006)],'Bind'))
t.add('full/traps',pots)
t.save()
