"""The fire in the yard of Frost Keep: stones, logs and four seats around it."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'keep-parts'))
from keep import *

t = Thing('keep-fire', colors)
t.add('full/stones', [lump(R, (.42, .38, .34), 7, R.choice(STONE)).moved(math.cos(a*math.tau/11)*.92, math.sin(a*math.tau/11)*.92, .06) for a in range(11)])
t.add('full/wood', [tube([(math.cos(a)*.75, math.sin(a)*.75, .06), (-math.cos(a)*.1, -math.sin(a)*.1, .72)], [.11, .07], bark, 6, cap='Sap') for a in (.3, 1.5, 2.8, 4.0, 5.2)])
ring = lambda r, h, n=7: [vec(math.cos(q*math.tau/n)*r, math.sin(q*math.tau/n)*r, h) for q in range(n)]
t.add('full/fire', [Solid.loft([ring(.6, .02), ring(.5, .2)], 'glow fire', cap1='glow fire'), Solid.loft([ring(.34, .2), ring(.38, .6), ring(.16, 1.05), ring(.02, 1.5)], 'glow fire')])
seats = []
for a in (30, 118, 205, 300):
    c, s = math.cos(rad(a)), math.sin(rad(a))
    p, q = (c*2.2-s*.8, s*2.2+c*.8), (c*2.2+s*.8, s*2.2-c*.8)
    seats.append(tube([(*p, .2), (*q, .2)], [.24, .22], bark, 8, cap='Sap'))
t.add('full/seats', seats)
t.save()
