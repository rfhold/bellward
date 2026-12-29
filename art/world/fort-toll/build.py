"""Where the toll is paid: a table with coins and a box, and a board that says what the road costs."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'fort-parts'))
from fort import *

t = Thing('fort-toll', colors)
t.add('full/table', [Solid.box((1.8, .27, .08), ('Plank', 'Board')[i % 2], (0, -.28+.28*i, .8)) for i in range(3)]+[tube([(s*.74, y, -.1), (s*.68, y*.9, .8)], [.09, .08], bark, 6) for s in (-1, 1) for y in (-.3, .3)]+[rail((-.7, 0, .3), (.7, 0, .32), .06)])
def coins(x, y, n): return [Solid.loft([[vec(x+math.cos(q*math.tau/8)*.075+.012*(i % 2), y+math.sin(q*math.tau/8)*.075, .885+i*.034+d) for q in range(8)] for d in (0, .028)], 'Brass', cap1='Shine') for i in range(n)]
t.add('full/coins', coins(-.12, -.2, 5)+coins(.1, -.27, 3)+coins(.04, -.02, 7)+coins(-.34, -.3, 1))
t.add('full/box', [Solid.box((.52, .36, .26), 'Board', (.58, .02, .88)), Solid.box((.56, .4, .07), 'Iron', (.58, .02, .96)), Solid.loft([[vec(.58+a*.27, .19+b, 1.14+z) for a, b, z in ((-1, 0, 0), (1, 0, 0), (1, .14, .3), (-1, .14, .3))], [vec(.58+a*.27, .26+b, 1.14+z) for a, b, z in ((-1, 0, 0), (1, 0, 0), (1, .14, .3), (-1, .14, .3))]], 'Knot')])
board = [stake(-1.5, .1, 2.6, .11), stake(-.7, .1, 2.35, .1)]+[Solid.box((1.3, .08, .3), ('Plank', 'Board', 'Plank')[i], (-1.1, -.03, 1.32+.32*i)) for i in range(3)]
t.add('full/board', board)
def round_(x, y, z, r, m): return Solid.loft([[vec(x+math.cos(q*math.tau/10)*r, y+d, z+math.sin(q*math.tau/10)*r) for q in range(10)] for d in (0, -.04)], m)
t.add('full/marks', [round_(-1.36, -.075, 1.8, .19, 'Shine'), round_(-.86, -.075, 1.8, .19, 'Shine')]+[Solid.box((.76, .03, .06), 'Red', (-1.1, -.085, 1.42))])
t.add('full/lamp', torch(-1.5, -.1, 2.72, .7))
t.save()
