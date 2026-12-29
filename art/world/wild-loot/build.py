"""What goblins carried home: crates, sacks, a keg and one torn banner."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'wild-parts'))
from wild import *

t = Thing('wild-loot', colors)
def crate(x, y, z, s, a):
    parts = [Solid.box((s*.92, s*.92, s*.9), 'Hide', (0, 0, .02))]
    for u in (-1, 1):
        for v in (-1, 1):
            parts.append(Solid.box((.09, .09, s), 'Sap', (u*s*.46, v*s*.46, 0)))
        parts += [Solid.box((s, .05, .1), 'Raw', (0, u*s*.48, s*.44)), Solid.box((.05, s, .1), 'Raw', (u*s*.48, 0, s*.44))]
    m = Matrix.Translation(vec(x, y, z)) @ Matrix.Rotation(a, 4, 'Z')
    return [p.turned(m) for p in parts]
t.add('full/crates', crate(-.55, .3, -.04, .82, .2) + crate(.42, .5, -.04, .66, -.35) + crate(-.45, .32, .84, .5, .7))
keg = [tube([(.95, -.35, -.04), (.95, -.35, .2), (.95, -.35, .44), (.95, -.35, .7)], [.22, .29, .29, .22], lambda i, k: 'Iron' if i == 1 and k % 2 else 'Bark', 9, cap='Sap')]
sacks = [lump(R, s, 13).painted(shade(R, ('Pelt', 'Rope', 'Cap'))).moved(*p)
         for s, p in (((.62, .5, .5), (.2, -.55, .2)), ((.54, .46, .42), (-.4, -.62, .17)), ((.46, .42, .5), (-.02, -.38, .55)))]
gold = [tube([(x, y, z), (x+.01, y, z+.022)], [.055, .055], 'Gold', 7) for x, y, z in
        ((.55, -.95, .0), (.66, -.86, .0), (.6, -.9, .025), (.4, -1.0, .0), (.78, -1.0, .0))]
flag = [limb((-1.05, .1, -.15), (-1.3, .3, 1.9), .045, 'Bark', 'Sap'),
        Solid.loft([[vec(-1.25+u, .24+y, z) for z in (1.75, 1.2)] + [vec(-1.25+u, .27+y, z) for z in (1.2, 1.75)] for u, y in ((.02, 0), (.38, -.09), (.72, .02))], 'Woad')]
t.add('full/keg', keg)
t.add('full/sacks', sacks)
t.add('full/gold', gold)
t.add('full/flag', flag)
t.save()
