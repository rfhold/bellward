"""A low goblin tent of patched hides."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'wild-parts'))
from wild import *

t = Thing('wild-tent', colors)
hide = []
for s in (-1, 1):
    for i, (a, b) in enumerate(((-1.25, -.4), (-.38, .46), (.48, 1.3))):
        lift = (.05, 0, .09)[i]
        top = 1.86 - .06*abs(i-1)
        P = [vec(s*1.22, a, -.05), vec(s*1.22, b, -.05), vec(s*.62, b, top*.56+lift), vec(s*.05, b, top), vec(s*.05, a, top), vec(s*.62, a, top*.56+lift)]
        n = vec(s*.06, 0, .04)
        F = [(0, 1, 2, 5), (5, 2, 3, 4)]
        V = P + [p - n for p in P]
        faces = [((0, 1, 2, 5), 'm'), ((5, 2, 3, 4), 'n'), ((11, 8, 7, 6), 'd'), ((10, 9, 8, 11), 'd'),
                 ((1, 0, 6, 7), 'd'), ((2, 1, 7, 8), 'd'), ((3, 2, 8, 9), 'd'), ((4, 3, 9, 10), 'd'), ((5, 4, 10, 11), 'd'), ((0, 5, 11, 6), 'd')]
        look = {'m': ('Hide', 'Pelt', 'Rust')[(i + (s > 0)) % 3], 'n': ('Hide', 'Hide', 'Ochre')[(i*2 + (s > 0)) % 3], 'd': 'Hollow'}
        hide.append(Solid.mesh(V, [(f, look[k]) for f, k in faces]))
poles = []
for y in (-1.3, 1.34):
    poles += [limb((-1.3, y, -.15), (.2, y+.03, 2.22), .055), limb((1.3, y+.12, -.15), (-.2, y+.12, 2.18), .055)]
poles.append(limb((0, -1.62, 1.92), (0, 1.62, 1.9), .06))
floor = [Solid.box((2.2, 2.4, .06), 'Hollow', (0, 0, -.04)), lump(R, (.9, 1.5, .24), 12, 'Pelt').moved(.1, .2, .1)]
t.add('full/hide', hide)
t.add('full/poles', poles)
t.add('full/floor', floor)
t.save()
