"""A bowl of fire on a block of sandstone."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "ring-parts"))
from ring import *

t = Thing('ring-fire', colors)
t.add('full/block', [Solid.box((1.15, 1.15, .22), 'Dark', (0, 0, -.1)), Solid.box((.9, .9, .72), 'Stone', (0, 0, .12)), Solid.box((1.04, 1.04, .13), 'Lit', (0, 0, .84))])
bowl, flames = fire(0, 0, .97)
t.add('full/bowl', bowl); t.add('full/fire', flames)
t.save()
