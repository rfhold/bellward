"""Four metres of track along X."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

t = Thing('mine-rails', colors)
t.add('full/ties', [beam((x, -.72, .03), (x+R.uniform(-.06, .06), .72, .03), .2, .08, R.choice(['Oak', 'Board'])) for x in (-1.75, -1.17, -.58, 0, .58, 1.17, 1.75)])
t.add('full/rails', [beam((-2.02, s*.45, .12), (2.02, s*.45, .12), .07, .1, 'Rail') for s in (-1, 1)])
t.save()
