"""The skull of the old dragon. It looks toward -y, over the edge, with its jaw hanging open."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'waste-parts'))
from cinder import *
import random

R = random.Random(41)
colors = dict(colors, Bone=(246, 216, 160), Old=(212, 172, 118), Worn=(150, 110, 78), Burnt=(40, 28, 32))
t = Thing('waste-skull', colors)
pale = shade(R, ('Worn', 'Old', 'Bone'))


def slab(rows, m='rock'):
    """Six corners a row: (y, half width at the bottom, at the cheek, at the top, z0, z1, z2)."""
    return Solid.loft([[vec(-a, y, z0), vec(a, y, z0), vec(b, y, z1), vec(c, y, z2), vec(-c, y, z2), vec(-b, y, z1)] for y, a, b, c, z0, z1, z2 in rows], m, cap0=m, cap1=m)


head = slab([(1.5, .55, .8, .45, .5, 1.1, 1.65), (.9, .95, 1.35, .75, .45, 1.2, 2.05), (-.3, 1.0, 1.45, .8, .5, 1.25, 2.1), (-1.2, .8, 1.0, .5, .55, 1.15, 1.6), (-2.9, .62, .74, .36, .55, 1.0, 1.3), (-3.9, .5, .62, .3, .5, .95, 1.35), (-4.35, .25, .34, .16, .55, .85, 1.1)])
t.add('full/head', [head.painted(pale)])
brow = [tube([(s*.72, -1.35, 1.62), (s*1.18, -.5, 2.05), (s*1.22, .5, 2.0)], [.12, .3, .2], 'Bone', 6) for s in (-1, 1)]
t.add('full/brow', brow)
eyes = [lump(R, (.5, .95, .62), 10, 'Burnt').moved(s*1.24, -.55, 1.42) for s in (-1, 1)]
nose = [lump(R, (.22, .5, .3), 8, 'Burnt').moved(s*.42, -3.75, 1.2) for s in (-1, 1)]
t.add('full/eyes', eyes+nose)
horns = [tube([(s*.7, .9, 1.7), (s*1.35, 1.9, 2.35), (s*1.95, 3.2, 2.5), (s*2.1, 4.5, 1.95), (s*1.8, 5.5, 1.1)], [.42, .38, .30, .18, 0], 'rock', 7).painted(shade(R, ('Burnt', 'Worn', 'Old'))) for s in (-1, 1)]
low = [tube([(s*1.2, .9, .9), (s*1.9, 1.7, .85), (s*2.35, 2.6, .5)], [.26, .2, 0], 'Old', 6) for s in (-1, 1)]
t.add('full/horns', horns+low)
teeth = []
for s in (-1, 1):
    for i, y in enumerate((-1.5, -2.05, -2.6, -3.15, -3.75)):
        x = .72-.05*i
        teeth.append(tube([(s*x, y, .7), (s*(x+.04), y-.04, .1-(.22 if i in (0, 4) else 0))], [.13, 0], 'Bone', 5))
t.add('full/teeth', teeth)
jaw = [tube([(s*1.05, .75, .75), (s*1.0, -.6, .1), (s*.72, -2.2, -.55), (s*.3, -3.5, -.95)], [.26, .30, .24, .16], 'rock', 6).painted(shade(R, ('Worn', 'Worn', 'Old'))) for s in (-1, 1)]
t.add('full/jaw', jaw+[lump(R, (.85, .7, .4), 10, 'Old').moved(0, -3.5, -.98)])
t.add('full/fangs', [tube([(s*(.92-.13*i), -1.2-.72*i, -.05-.27*i), (s*(.96-.13*i), -1.3-.72*i, .5-.27*i)], [.12, 0], 'Bone', 5) for s in (-1, 1) for i in range(3)])
t.save()
