"""Piled stones with a pair of ibex horns."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'wild-parts'))
from wild import *

t = Thing('wild-cairn', colors)
rock, z = [], -.12
for i, (w, h) in enumerate(((1.35, .42), (1.1, .4), (.9, .36), (.66, .34), (.46, .3))):
    rock.append(stone((w, w*.86, h*1.08), (R.uniform(-.06, .06), R.uniform(-.05, .05), z+h*.5)))
    z += h*.93
for a, d, s in ((.4, .95, .42), (2.2, .9, .36), (3.9, 1.0, .5), (5.2, .88, .3)):
    rock.append(stone((s, s, s*.7), (math.cos(a)*d, math.sin(a)*d, s*.2)))
horn = []
for s in (-1, 1):
    horn.append(tube([(s*.07, 0, z-.06), (s*.2, .02, z+.36), (s*.42, .16, z+.62), (s*.6, .4, z+.6), (s*.64, .56, z+.42)], [.08, .075, .06, .04, 0], lambda i, k: 'Old' if i % 2 else 'Pelt', 6))
t.add('full/stones', rock)
t.add('full/horns', horn)
t.save()
