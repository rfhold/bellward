"""Vault with a slate roof, flanking pinnacles and a recessed mouth."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "haunted-parts"))
from masonry import *

t = Thing('haunted-crypt', colors)
vault, porch, passage = [], [], []
for i, m in enumerate(['Slate', 'Iron', 'Shade', 'Pit']):
    y = -.3 + .8*i
    passage.append(Solid.box((3.6, .8, .18-i*.013), m, (0, y, -.12)))
    for s in (-1, 1):
        passage.append(Solid.box((.65, .8, 4.7), m, (s*2.125, y, -.12)))
passage.append(Solid.box((3.65, .64, 5), 'Pit', (0, 2.82, -.12)))
for s in (-1, 1):
    for i in range(8):
        for y in (.16, 2.15):
            vault.append(stone(s*3.1, y, -.12+i*.58, 2.08, 1.99, .58))
    for i in range(5):
        porch.append(stone(s*2.095, -1, -.12+i*.6, .59, .83, .6, 'Mist'))
    porch.append(stone(s*2.12, -1, 2.88, .8, 1, .26, 'Lime'))
    for i in range(7):
        porch.append(stone(s*3.59, -.94, -.12+i*.69, 1.23, 1.29, .69, 'Ash'))
    for h in (-.12, 3.65, 4.71):
        porch.append(stone(s*3.59, -.94, h, 1.51, 1.53, .34, 'Lime'))
    q4 = lambda r, h: [vec(s*3.59+a*r, -.94+b*r, h) for a, b in [(-1,-1),(1,-1),(1,1),(-1,1)]]
    porch.append(Solid.loft([q4(.68, 5.05), q4(.1, 6.64)], 'Iron'))
    porch += H.hip(R, q4(.76, 5.06), q4(.12, 6.68), 'Slate', 4, .5, .05, 'Iron')
    porch.append(tube([(s*3.59,-.94,6.65),(s*3.59,-.94,6.97)], [.17,.08], 'Gold'))
    porch.extend(ivy(s*3.6, -1.65, 3.9, 14 if s > 0 else 8))
porch.extend(arch(0, -1, 3.14, 1.8, .58, 1.28, .93, 13))
vault.append(stone(0, 1.17, 4.52, 8.58, 4.44, .34, 'Mist'))
q4 = lambda w, d, h: [vec(a*w, 1.19+b*d, h) for a, b in [(-1,-1),(1,-1),(1,1),(-1,1)]]
vault.append(Solid.loft([q4(4.3, 2.33, 4.84), q4(2.6, 1.5, 5.78), q4(.95, .55, 6.26)], 'Iron', cap1='Slate'))
vault += H.hip(R, q4(4.38, 2.4, 4.88), q4(2.65, 1.55, 5.82), 'Slate', 3, .78, .07, 'Iron')+H.hip(R, q4(2.65, 1.55, 5.82), q4(.95, .3, 6.3), 'Slate', 2, .74, .07, 'Iron')
vault += [stone(0, 1.19, 6.24, 2.2, .5, .16, 'Lime')]+H.moss(R, [(-2.6, -.6, 5.5, .7), (3., 1.6, 5.4, .8), (1.2, -.7, 5.62, .5)])
t.add('full/porch', porch)
t.add('full/vault', vault)
t.add('full/passage', passage)
t.add('full/turf', H.tufts(R, [(-4.4, -1.4), (-2.5, -1.7), (2.6, -1.6), (4.5, -.8), (4.3, 2.), (-4.3, 1.6), (-1.9, -1.6)])); 
t.save()
