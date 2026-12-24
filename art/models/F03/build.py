"""F03 amethyst wand: six-sided amethyst point, brass ring, broadly grooved grip."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/staves'))
from wand import *
it = Item('F03', 511.2, 754, .451 / 920)
W, L, B, P = 'Amethyst', 'Amethyst light', 'Wand brass', 'Amethyst pommel'
# front flat with ridges at the sides, as in the side views; shoulder corners are nicked like the icon
it.lathe('carved point', [(52, 0, L), (194, 62, W, 53.4, [4, -2, 3, 4, -2, 3, 4, -2]), (262, 52, W, 46.6), (342, 43.8, W, 39.4), (440, 42.6, W, 39.6), (600, 44, W, 42)], flat=True, turn=0, cap=W)
it.lathe('ring', [(591, 46, B, 44.5), (600, 55.8, B, 54), (641, 55.8, B, 54), (652.5, 46, B, 44.5)], cap=B)
it.lathe('bound grip', wrap(648, 868, 47, [672, 706, 740, 773, 807, 839], ('Amethyst wrap', 'Amethyst seam', ''), gap=9, cut=2.2, seed=9, depth=45, tilt=.012), cap='Amethyst wrap')
it.lathe('pommel', [(864.5, 48, P, 46.5), (877, 57, P, 55.4), (930, 57, P, 55.4), (950, 49, P, 47.5), (972, 28.5, P, 28)], cap=P)
it.save()
