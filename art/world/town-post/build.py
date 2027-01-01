"""Where a guard stands: a striped shelter with a spear rack and a lamp."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "town-parts"))
from town import *

t = Thing('town-post', colors)
wall = [sheet(lambda u, v: vec(-.7+1.4*u, .62+.045*math.sin(u*5*math.tau), 2.3*(1-v)+.02*math.sin(u*31)*v), 10, 2, lambda i, j: tone(('Blue', 'Cream')[i//2 % 2], (1.06, .9)[i % 2]), .04)]
for s in (-1, 1):
    wall.append(sheet(lambda u, v: vec(s*.75+.04*math.sin(u*4*math.tau), .52-1.05*u, 2.3*(1-v)), 8, 2, lambda i, j: tone(('Cream', 'Blue')[i//2 % 2], (1.06, .9)[i % 2]), .04, (1, 0, 0)))
frame = [post(s*.8, y, 2.45, .08) for s in (-1, 1) for y in (-.62, .68)]
def at(k, t):
    """The roof of cloth: hangs in between its four edges."""
    a, b = [((-1, -1), (1, -1), (1, 1), (-1, 1))[(k//2+q) % 4] for q in (0, 1)]; f = (k % 2)/2
    x, y = a[0]+(b[0]-a[0])*f, a[1]+(b[1]-a[1])*f; w = (1-t)*(1-.35*math.sin(math.pi*t)*(1 if k % 2 == 0 else 1.25))*(.96 if k % 2 else 1)
    return vec(x*1.08*w, y*.96*w+.03, 2.42+t*.92-(.05 if k % 2 and t == 0 else 0))
rows = [[at(k, t) for k in range(8)] for t in (0, .25, .55, .82)]
roof = [Solid.loft([[p-vec(0, 0, .06) for p in rows[0]]]+rows+[[vec(0, .03, 3.36)]], lambda i, k: tone(('Blue', 'Cream')[k % 2], (.7, .94, 1., 1.06, 1.1)[i]), cap0='Dark')]
for s in range(4):
    turn = Matrix.Rotation(s*math.pi/2, 4, 'Z')
    for i in range(4):
        half, off = (1.04, .97) if s % 2 == 0 else (.92, 1.09); w = half/2; x = -half+w*(i+.5)
        roof.append(sheet(lambda u, v: vec(x+(u-.5)*w*.97, -off, 2.4-v*.24*(.45+.55*math.sin(math.pi*u))), 4, 1, tone(('Cream', 'Blue')[i % 2], .94), .03).turned(turn).moved(0, .03, 0))
roof += [tube([(0, .03, 3.2), (0, .03, 3.75)], [.045, .03], 'Brass', 5), lump(R, (.14, .14, .14), 8, 'Shine').moved(0, .03, 3.78),
         sheet(lambda u, v: vec(.03+.62*u, .03+.07*math.sin(u*5), 3.7-.05*u-(.1*u+.32*(1-u*.75))*v), 5, 1, lambda i, j: tone('Red', (1., 1.15, .95, 1.1, 1.)[i]), .025)]
rack = [post(1.35, .3, 1.2, .05), post(2.15, .3, 1.2, .05), beam((1.25, .3, 1.1), (2.25, .3, 1.1), .08, .1, 'Oak')]
for i in range(3):
    x = 1.5+i*.25
    rack += [tube([(x, .02, 0), (x, .24, 2.15)], [.03, .028], 'End', 5), tube([(x, .24, 2.12), (x, .27, 2.5)], [.07, 0], 'Bright', 4)]
lamp = [beam((-.8, -.62, 2.1), (-1.35, -.62, 2.1), .06, .06, 'Iron')] + lantern(-1.28, -.62, 1.62, .9)
floor = [Solid.box((.56, .5, .1), R.choice(('Stone', 'Lit', 'Stone', 'Dark')), (-.6+.6*i, -.54+.54*k, -.04)) for i in range(3) for k in range(3)]
t.add('full/wall', wall); t.add('full/frame', frame); t.add('full/roof', roof); t.add('full/rack', rack); t.add('full/lamp', lamp); t.add('full/floor', floor)
t.save()
