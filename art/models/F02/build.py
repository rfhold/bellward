"""F02 ivory wand: long carved point, narrow waist, evenly bound grip."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/staves'))
from wand import *
it = Item('F02', 512.5, 761, .473 / 920)
W, S, B = 'Ivory', 'Ivory shade', 'Wand brass'
dip = [7, 3, 0, 3, 7, 3, 0, 3]
it.lathe('carved head', [(52, 0, W), (212, 60.8, W, 41.4, dip), (258, 54, W, 38.6, [3, 1, 0, 1] * 2), (310, 46.6, W, 34.4), (400, 38, W, 30.6), (500, 38.7, W, 33.6), (600, 41.4, W, 37.6)], flat=False, cap=W)
it.lathe('ring', [(591, 43, B, 40), (604, 52.3, B, 50), (633, 52.3, B, 50), (646, 43, B, 41)], cap=B)
it.lathe('bound grip', wrap(640, 880, 41, [677, 703, 730, 758, 787, 815, 844], ('Wand leather', 'Wand leather seam', ''), gap=5, cut=2.6, seed=4, depth=39.4, tilt=.02), cap='Wand leather')
it.lathe('pommel', [(875, 43.5, W, 41.5), (888, 49.4, W, 47.4), (912, 49, W, 46.8), (940, 46.6, S, 44.4), (958, 35, S, 33.6), (972, 25, S, 24.5)], cap=S)
it.save()
