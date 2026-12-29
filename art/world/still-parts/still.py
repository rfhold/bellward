"""Shared pieces of the town on stilts: wet timber, mossy boards, rope and lamps. The front looks toward -Y."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_kit'))
from shape import *

R = random.Random(417)
colors = {'Peat': (57, 49, 43), 'Oak': (86, 70, 56), 'Ash': (106, 88, 70), 'Cedar': (96, 78, 62), 'Sap': (140, 116, 84), 'Rope': (176, 146, 98),
          'Moss': (92, 112, 58), 'Fern': (116, 134, 66), 'Damp': (70, 86, 56), 'Slime': (84, 102, 58), 'Iron': (66, 68, 76), 'Brass': (176, 134, 62), 'Shine': (214, 176, 92), 'Deep': (74, 58, 40),
          'glow window': (255, 180, 92)}


def post(a, b, r=.16): return tube([a, b], [r, r*.86], 'Oak', 7, cap='Sap')


def bind(x, y, z, r=.2): return [tube([(x, y, z+i*.1), (x, y, z+i*.1+.085)], [r, r], 'Rope', 8) for i in range(3)]


def boards(x0, x1, y0, y1, z, wide=.27, thick=.1):
    """Boards across, laid along X."""
    n = round((x1-x0)/wide)
    return [beam((x0+(i+.5)*(x1-x0)/n, y0+R.uniform(-.06, .06), z), (x0+(i+.5)*(x1-x0)/n, y1+R.uniform(-.06, .06), z), (x1-x0)/n-.02, thick, R.choice(('Oak', 'Ash', 'Cedar', 'Ash'))) for i in range(n)]


def lamp(x, y, z):
    """Hangs from its point."""
    return [Solid.box((.04, .04, .24), 'Iron', (x, y, z-.24)), Solid.box((.26, .26, .06), 'Iron', (x, y, z-.3)), Solid.box((.18, .18, .26), 'glow window', (x, y, z-.56)), Solid.box((.24, .24, .05), 'Iron', (x, y, z-.61))]


def beard(x, y, z, n=3, long=.6):
    """Moss that hangs down."""
    return [tube([(x+R.uniform(-.14, .14), y+R.uniform(-.04, .04), z), (x+R.uniform(-.14, .14), y, z-long*R.uniform(.6, 1.1))], [.055, .012], R.choice(('Moss', 'Fern', 'Damp')), 4) for _ in range(n)]
