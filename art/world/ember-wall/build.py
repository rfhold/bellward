"""Six metres of Ember Fort: basalt columns, mended with scrap iron and spikes."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'ember-parts'))
from ember import *

t = Thing('ember-wall', colors)
t.add('full/basalt', basalt(-3., 3., lambda x: 2.35+.3*math.sin(x*1.7+.6)))
t.add('full/plates', plate(-1.7, -.52, 1.15, 1.25, 1.35, .06, 'Rust')+plate(-.6, -.56, .95, 1.05, 1.15, -.09, 'Plate')+plate(1.75, -.52, 1.25, 1.4, 1.05, -.04, 'Dull'))
t.add('full/rail', [beam((-3., -.36, 2.05), (3., -.36, 2.15), .14, .16, 'Iron')])
t.add('full/spikes', [spike(x, -.4, 2.1, .75, (R.uniform(-.08, .08), -.35)) for x in (-2.6, -1.75, -.9, 0, .85, 1.7, 2.55)])
t.add('full/slag', [spoil(R, x, -.62+R.uniform(-.1, .1), R.uniform(.35, .6)) for x in (-2.7, -.1, .8, 2.6)])
t.save()
