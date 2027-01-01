"""A low clay house on a terrace, with an awning and jars before its door."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sand-parts"))
from sand import *

t = Thing('sand-house', colors)
terrace(t, 7., 6.6, -3.3)
t.add('full/walls', [s.moved(0, .75, 0) for s in house(6.2, 4.4, .88, 2.7)])
t.add('full/openings', door(0, -1.47, .88)+window(-1.9, -1.46, 1.75)+window(1.9, -1.46, 1.75, light=False)+shutters(1.9, -1.46, 1.75)+bare(-2.5, -1.52, 1.1)+bare(.98, -1.46, 3., .6, 2))
t.add('full/beams', poles(5.8, -1.38, 3.25, 6))
t.add('full/cloth', [s.moved(0, -1.45, .88) for s in awning(2.6, -1.25, .05, 1.95, 2.28, ('Ochre', 'Cream', 'Ochre', 'Cream', 'Ochre'), n=5, drop=.16)]+[post(s*1.2, -2.66, 2.85, .05, .85) for s in (-1, 1)])
t.add('full/jars', jar(-2.7, -2.5, .88)+jar(-2.15, -2.85, .88, .75, 'Dark')+jar(2.7, -2.6, .88, .9, 'Teal'))
t.add('full/roof', carpet(-1.4, 1.1, 3.6, 1.9, 1.3, 'Red')+[lump(R, (.5, .36, .26), 10, m).moved(x, 1.45, 3.76) for x, m in ((-1.9, 'Teal'), (-1.3, 'Ochre'), (-.8, 'Blue'))]+jar(1.9, 1.7, 3.6, .8)+crate(.9, 1.6, 3.6, .7, .5, .3))
t.save()
