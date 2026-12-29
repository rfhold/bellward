"""Shared pieces of the wooden forts: pointed logs, hides, torches and red cloth. The front looks toward -Y."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'hills-parts'))
from woods import *

R = random.Random(911)
colors = dict(colors, Red=(150, 44, 38), Wine=(108, 32, 34), Plank=(134, 94, 62), Board=(108, 74, 52), Thatch=(150, 122, 78), Straw=(182, 150, 94),
              Iron=(66, 68, 76), Brass=(206, 154, 66), Shine=(240, 200, 104), **{'glow fire': (255, 164, 66), 'glow window': (255, 180, 92)})


def bark(i, k): return 'Knot' if k in (1, 4) else 'Bark'


def stake(x, y, h, r=.2, lean=(0, 0), z=-.2):
    """A log in the ground with a hewn point."""
    a, b = lean
    return tube([(x, y, z), (x+a*.7, y+b*.7, h-.46), (x+a, y+b, h)], [r, r*.93, .03], lambda i, k: 'Sap' if i else bark(i, k), 7, turn=R.uniform(0, .8))


def rail(a, b, r=.1): return tube([a, b], [r, r*.9], bark, 6, cap='Sap')


def bank(x0, x1, y, wide=.72, high=.34):
    """Earth thrown up against the foot of the logs."""
    n = max(2, round((x1-x0)/1.1))
    rows = []
    for i in range(n+1):
        x, w, h = x0+(x1-x0)*i/n, wide*R.uniform(.8, 1.1), high*R.uniform(.7, 1.15)
        rows.append([vec(x, y-w, -.12), vec(x, y-w*.5, h*.8), vec(x, y+w*.4, h), vec(x, y+w, -.12)])
    return Solid.loft(rows, lambda i, k: ('Peat', 'Moss', 'Peat', 'Peat')[k % 4], cap0='Peat', cap1='Peat')


def fence(x0, x1, low=2.45, high=3.05, y=0., step=.4):
    """Logs side by side, two rails on the inner side and the bank."""
    n = max(1, round((x1-x0)/step))
    out = [stake(x0+(i+.5)*(x1-x0)/n, y+R.uniform(-.03, .03), R.uniform(low, high), R.uniform(.185, .22), (R.uniform(-.05, .05), R.uniform(-.04, .04))) for i in range(n)]
    out += [rail((x0+.02, y+.26, z), (x1-.02, y+.26, z+R.uniform(-.06, .06)), .095) for z in (.85, 1.95)]
    return out


def ties(x0, x1, y=0., z=1.95, every=1.5):
    n = max(1, round((x1-x0)/every))
    return [Solid.box((.09, .68, .24), 'Binding', (x0+(i+.5)*(x1-x0)/n, y+.06, z-.12)) for i in range(n)]


def torch(x, y, z, k=1.):
    """A bowl of fire on a short arm."""
    return [tube([(x, y+.3*k, z-.32*k), (x, y, z)], [.05*k, .05*k], 'Knot', 5), Solid.loft([[vec(x+math.cos(q*math.tau/6)*r, y+math.sin(q*math.tau/6)*r, z+h) for q in range(6)] for r, h in ((.09*k, 0), (.17*k, .16*k))], 'Iron'),
            Solid.loft([[vec(x+math.cos(q*math.tau/5)*r, y+math.sin(q*math.tau/5)*r, z+h) for q in range(5)] for r, h in ((.12*k, .15*k), (.15*k, .3*k), (.02*k, .62*k))], 'glow fire')]


def cloth(x, y, top, w, h, m='Red', sign=True):
    """A torn banner that hangs down. It looks toward -Y."""
    n, out = 4, []
    P = [(-w/2, top)]+[(-w/2+w*i/n, top-h*(1 if i % 2 else .86)*R.uniform(.92, 1.)) for i in range(n+1)]+[(w/2, top)]
    P = [vec(x+a, y, z) for a, z in P]
    V = P+[p+vec(0, .04, 0) for p in P]; k = len(P)
    out.append(Solid.mesh(V, [tuple(range(k)), tuple(range(2*k-1, k-1, -1))]+[(j, i, k+i, k+j) for i in range(k) for j in ((i+1) % k,)], m))
    if sign:   # A coin with a stroke through it: the road costs.
        z = top-h*.42
        out.append(Solid.loft([[vec(x+math.cos(q*math.tau/9)*w*.27, y+d, z+math.sin(q*math.tau/9)*w*.27) for q in range(9)] for d in (.0, -.035)], 'Bone'))
        out.append(Solid.box((w*.13, .05, w*.34), 'Wine', (x, y-.05, z-w*.17)))
    return out


def skull(x, y, z, k=1.):
    return [lump(R, (.34*k, .36*k, .34*k), 7, 'Bone').moved(x, y, z), Solid.box((.17*k, .16*k, .16*k), 'Bone', (x, y-.14*k, z-.26*k))]+[Solid.box((.08*k, .06*k, .08*k), 'Depth', (x+s*.08*k, y-.185*k, z-.04*k)) for s in (-1, 1)]+[
        tube([(x+s*.13*k, y, z+.08*k), (x+s*.38*k, y, z+.14*k), (x+s*.5*k, y-.05*k, z+.42*k)], [.06*k, .05*k, .012*k], 'Sap', 5) for s in (-1, 1)]
