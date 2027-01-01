"""The great bell of the island in the sky. It hangs high between ribs of stone at the corners, so that nobody who stands under it is hidden from any side. One rib is broken, and its blocks still float where they were."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'isle-parts'))
from isle import *

t = Thing('isle-bell', colors); D = [rad(a) for a in (45, 135, 315)]; F = rad(225); at = lambda a, r, z: (math.cos(a)*r, math.sin(a)*r, z)
t.add('full/plate', [Solid.loft([ring(0, 0, -.2, r, 12), ring(0, 0, z, r*.985, 12)], 'P1', cap1=m) for r, z, m in ((2.35, .06, 'P2'), (1.55, .10, 'P3'))]
      +[Solid.box((.16, .34, .03), 'glow mark').turned(Matrix.Rotation(a, 4, 'Z')).moved(math.cos(a)*1.95, math.sin(a)*1.95, .055) for a in (i*math.tau/9 for i in range(9))])
P = []
for i, a in enumerate(D):
    P += rib([at(a, 3.9, -.3), at(a, 4.25, 2.2), at(a, 3.9, 5.2), at(a, 2.75, 8.2), at(a, .95, 10.3)], [.62, .50, .43, .36, .28])
    P += [lump(R, (1.7, 1.6, .9), 11).painted(pale).moved(*at(a, 4.0, .18)), lump(R, (.9, .8, .5), 9).painted(pale).moved(*at(a+.28, 4.3, .08))]
P += rib([at(F, 3.9, -.3), at(F, 4.25, 1.2), at(F, 4.3, 2.3)], [.62, .54, .50])+[lump(R, (1.7, 1.6, .9), 11).painted(pale).moved(*at(F, 4.0, .18)), lump(R, (.9, .7, .5), 9).painted(pale).moved(*at(F+.3, 5.0, .1)), lump(R, (.6, .5, .4), 9).painted(pale).moved(*at(F-.3, 4.9, .1))]
for r, z, s, q in ((4.45, 3.55, .84, .15), (4.05, 5.0, .74, -.25), (3.3, 6.6, .66, .3), (2.2, 8.1, .52, -.2)):
    P.append(Solid.box((s, s*.95, s*1.05), 'rock').clip(vec(.5, .3, 1), s*.42, 'rock').clip(vec(-.4, -.6, -1), s*.44, 'rock').painted(pale).turned(Matrix.Rotation(F+q, 4, 'Z')@Matrix.Rotation(q*1.4, 4, 'Y')).moved(*at(F+q*.12, r, z)))
t.add('full/ribs', P)
t.add('full/crown', [Solid.loft([ring(0, 0, z, r, 9) for z, r in ((9.75, .85), (10.05, 1.12), (10.55, 1.05), (10.8, .72))], 'rock', cap0='rock', cap1='rock').painted(pale),
      Solid.loft([ring(0, 0, z, r, 7) for z, r in ((10.75, .34), (11.1, .20), (11.35, .40), (11.8, .30), (12.7, .02))], 'rock', cap0='rock').painted(gold)])
t.add('full/hang', [tube([(0, 0, 8.85), (0, 0, 9.9)], [.16, .16], 'Gold0', 7)]+[tube([at(a, .85, 10.0), at(a, .45, 8.75)], [.07, .07], 'Gold0', 5) for a in (i*math.tau/6 for i in range(6))])
t.add('full/bell', bells(0, 0, 4.9, 1.86, 18)+[Solid.loft([ring(0, 0, z, r, 18) for z, r in ((z0, r0), (z0+.10, r0+.07), (z0+.20, r0-.02))], 'rock').painted(gold) for z0, r0 in ((5.55, 1.70), (7.30, 1.29))]
      +[Solid.box((.34, .07, .46), 'glow mark').turned(Matrix.Rotation(a+math.pi/2, 4, 'Z')).moved(math.cos(a)*1.42, math.sin(a)*1.42, 6.45) for a in ()]
      +[lump(R, (.30, .30, .30), 8).painted(gold).moved(math.cos(a)*1.47, math.sin(a)*1.47, 6.3) for a in (i*math.tau/12 for i in range(12))])
t.add('full/rope', [tube([(0, 0, 5.4), (0, 0, 4.55)], [.13, .11], 'Gold0', 6), lump(R, (.62, .62, .58), 12).painted(gold).moved(0, 0, 4.3), tube([(0, 0, 4.1), (.06, -.04, 2.9), (-.02, 0, 1.5)], [.035, .035, .035], 'Rope', 5), lump(R, (.17, .17, .34), 8, 'Red').moved(-.02, 0, 1.34)])
t.add('full/vines', [gnarl([at(D[i], r0, z0), at(D[i]+d, r0+.1, z0-.8), at(D[i], r0-.05, z0-l)], [.06, .05, .02], leaf, 5, 2, .2, .5, 3) for i, d, r0, z0, l in ((0, .10, 4.35, 4.6, 2.2), (1, -.08, 4.6, 2.6, 1.6), (2, .09, 3.6, 6.4, 2.4), (1, .09, 3.3, 7.4, 2.0))]
      +[lump(R, (.5, .45, .34), 8).painted(leaf).moved(*at(D[i]+d, r, z)) for i, d, r, z in ((0, .06, 4.4, 4.5), (0, .02, 4.6, 2.4), (1, -.05, 4.7, 2.5), (2, .06, 3.7, 6.3), (1, .06, 3.4, 7.3), (2, -.05, 4.6, 1.2))])
t.add('full/foot', [p for a, r in ((.1, 3.2), (1.5, 4.7), (2.2, 3.6), (3.6, 4.6), (4.3, 3.4), (5.7, 4.4)) for p in tuft(*at(a, r, 0), 1.)])
t.save()
