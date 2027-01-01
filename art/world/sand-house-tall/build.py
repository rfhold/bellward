"""A clay house with a second storey and a roof garden."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sand-parts"))
from sand import *

t = Thing('sand-house-tall', colors)
terrace(t, 7., 6.6, -3.3)
t.add('full/walls', [s.moved(0, .75, 0) for s in house(6.2, 4.4, .88, 2.6, 'Clay2')])
t.add('full/upper', [s.moved(-1.1, 1.05, 0) for s in house(3.7, 3.4, 3.4, 2.4, 'Clay')])
t.add('full/openings', door(1.5, -1.47, .88, 'Red')+window(-1.7, -1.46, 1.75, .6)+window(-.1, -1.46, 1.75, .4, light=False)+window(-1.9, -.66, 4.2, light=False)+shutters(-1.9, -.66, 4.2, m='Red')+window(-.4, -.66, 4.2)+bare(-2.55, -1.5, 2.9)+bare(-1.1, -.68, 3.8, .8, 2))
t.add('full/beams', poles(5.8, -1.38, 3.12, 6)+[s.moved(-1.1, 0, 0) for s in poles(3.4, -.6, 5.45, 4)])
t.add('full/cloth', [s.moved(2., .5, 3.48) for s in awning(1.9, -.9, 1.2, 1.6, 1.85, ('Teal', 'Cream', 'Teal', 'Cream', 'Teal'), n=5, drop=.14)]+[post(x, y, 3.48+h, .04, 3.4) for x in (1.15, 2.8) for y, h in ((-.35, 1.58), (1.65, 1.82))])
pots = jar(-2.7, -2.6, .88, .9)+jar(2.75, -2.5, .88, 1., 'Dark')+jar(1.3, -.6, 3.5, .6)
t.add('full/pots', pots); t.add('full/upper', carpet(-1.5, 1.3, 5.8, 1.5, 1., 'Red')+[lump(R, (.42, .32, .24), 10, m).moved(x, 1.6, 5.93) for x, m in ((-1.9, 'Teal'), (-1.2, 'Ochre'))]+jar(-.1, 2.1, 5.8, .6)+jar(.12, 1.7, 5.8, .45, 'Dark'))
t.add('full/carpet', carpet(1.95, .75, 3.48, 1.5, 1., 'Blue'))
green = [leaf((1.3, -.6, 3.95), vec(math.cos(a)*.8, math.sin(a)*.8, .7).normalized(), vec(0, 0, 1), .62, .2, 'Palm') for a in (i*math.tau/6 for i in range(6))]
green += [leaf((-2.7, -2.6, 1.55), vec(math.cos(a)*.7, math.sin(a)*.7, .8).normalized(), vec(0, 0, 1), .7, .2, 'Palm') for a in (i*math.tau/6+.3 for i in range(6))]
t.add('full/green', green)
t.save()
