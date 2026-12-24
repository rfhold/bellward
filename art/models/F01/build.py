"""F01 rowan wand: faceted wooden bud, brass-toned ring, spiral-bound grip."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/staves'))
from wand import *
it = Item('F01', 511.5, 748, .46 / 920)
W, WL = 'Rowan', 'Rowan light'
dip = [13, 5, 0, 5, 13, 5, 0, 5]     # carved shoulder drops at the front and back ridges
it.lathe('carved head', [(52.5, 5, W, 5), (180, 58.6, W, 50.5, dip), (258, 48.5, W, 43.5, [4, 1, 0, 1] * 2), (342, 37.6, W, 33.6), (420, 38, W, 34.6), (500, 39.4, W, 36.6), (590, 41.5, W, 38.5)], flat=False, cap=W)
it.lathe('ring', [(573.5, 45, WL, 43), (582, 53, WL, 51), (621, 53, WL, 51), (632.5, 45, WL, 43)], cap=WL)
helix(it, 'bound grip', 44.6, 43.4, 574.5, 5, 58, 'Rowan seam', 'Rowan wrap', 2.2)
P = 'Rowan pommel'
it.lathe('pommel', [(863, 47, WL, 46), (878, 53.2, P, 51.2), (936, 53.2, P, 51.2), (957, 41, P, 40), (972, 27, P, 26.5)], cap=P)
it.save()
