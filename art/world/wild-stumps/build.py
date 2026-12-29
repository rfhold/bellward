"""Stumps with mushrooms in a half ring."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'wild-parts'))
from wild import *

t = Thing('wild-stumps', colors)
wood = []
for x, y, r, h in ((-.6, .3, .42, .62), (.62, .5, .33, .44), (.25, -.62, .27, .8)):
    wood.append(tube([(x, y, -.15), (x, y, .12), (x+.02, y, h)], [r*1.35, r*1.02, r*.9], lambda i, k: 'Moss' if k == 2 and not i else 'Bark', 9, cap='Sap'))
    wood.append(tube([(x+.02, y, h-.01), (x+.02, y, h+.012)], [r*.45, r*.42], 'Raw', 8))
caps = []
for i in range(11):
    a = 2.6 + i*.36
    x, y = math.cos(a)*1.25, math.sin(a)*1.05
    h, r = R.uniform(.12, .3), R.uniform(.075, .15)
    caps.append(tube([(x, y, -.05), (x+.01, y, h)], [r*.34, r*.26], 'Bone', 5))
    caps.append(tube([(x+.01, y, h-.01), (x+.01, y, h+r*.3), (x+.01, y, h+r*.85)], [r, r*.85, 0], 'Fungus' if i % 3 else 'Rust', 7))
t.add('full/stumps', wood)
t.add('full/mushrooms', caps)
t.save()
