"""Shared pieces of the wooden forts: pointed logs, hides, torches and red cloth. The front looks toward -Y."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'hills-parts'))
from woods import *
from hand import *

R = random.Random(911)
colors = dict(colors, Red=(150, 44, 38), Wine=(108, 32, 34), Plank=(134, 94, 62), Board=(108, 74, 52), Thatch=(150, 112, 64), Straw=(180, 138, 80),
              Iron=(66, 68, 76), Brass=(206, 154, 66), Shine=(240, 200, 104), **{'glow fire': (255, 164, 66), 'glow core': (255, 226, 140), 'leaf turf': (104, 122, 70), 'glow window': (255, 180, 92)})


def bark(i, k): return tone('Bark', (1., .8, 1.12, .9, .76, 1.06, .94)[k % 7])


def stake(x, y, h, r=.2, lean=(0, 0), z=-.2):
    """A log in the ground: dark at the foot, a little bent, its point hewn with an axe."""
    a, b = lean; bx, by = R.uniform(-.03, .03), R.uniform(-.03, .03); cut = R.uniform(.4, .56) if r > .15 else r*2.6
    q, bare = R.uniform(.86, 1.12), R.randrange(12)
    def name(i, k):
        if i > 2: return tone('Sap', (.8, 1.06, .92, 1.14, .84, 1., .9)[k])
        if i == 0: return tone('Knot', (.9, .75, 1)[k % 3])
        return tone('Split', q) if (i, k) == (2, bare) else tone(bark(i, k), q)
    return tube([(x, y, z), (x+a*.1, y+b*.1, z+min(.5, (h-z)*.2)), (x+a*.45+bx, y+b*.45+by, z+(h-z)*.55), (x+a*.8, y+b*.8, h-cut), (x+a*.85, y+b*.85, h-cut+.03), (x+a, y+b, h)],
                [r*1.06, r*1.03, r*.98, r*.95, r*.84, .022], name, 7, turn=R.uniform(0, .8))


def rail(a, b, r=.1):
    a, b = Vector(a), Vector(b); m = a.lerp(b, .5)+vec(0, R.uniform(-.2, .2)*r, R.uniform(-.35, .1)*r)
    return tube([a, m, b], [r, r*1.03, r*.88], bark, 6, cap=tone('Sap', R.uniform(.85, 1.1)))


def bank(x0, x1, y, wide=.72, high=.34):
    """Earth thrown up against the foot of the logs."""
    n = max(2, round((x1-x0)/.75))
    rows = []
    for i in range(n+1):
        x, w, h = x0+(x1-x0)*i/n, wide*R.uniform(.72, 1.1), high*R.uniform(.6, 1.2)
        rows.append([vec(x, y-w, -.12), vec(x, y-w*.72, h*.45), vec(x, y-w*.3, h*.95), vec(x, y+w*.4, h), vec(x, y+w, -.12)])
    q = [[R.uniform(.88, 1.12) for _ in range(5)] for _ in range(n)]
    return Solid.loft(rows, lambda i, k: tone(('Peat', 'Peat', 'Moss', 'Moss', 'Peat')[k], q[min(i, n-1)][k]*(1, 1.14, .92, 1, 1)[k]), cap0='Peat', cap1='Peat')


def foot(x0, x1, y, wide=.72):
    """Stones and grass that lie along a bank."""
    n = max(2, round((x1-x0)*.8))
    out = [lump(R, (R.uniform(.2, .42), R.uniform(.2, .34), R.uniform(.16, .28)), 8, R.choice(('Slate', 'Shale', 'Ash'))).moved(R.uniform(x0+.2, x1-.2), y-wide*R.uniform(.8, 1.), .03) for _ in range(n)]
    return out+tufts(R, [(R.uniform(x0+.1, x1-.1), y+R.choice((-1, -1, 1))*wide*R.uniform(.75, 1.)) for _ in range(n*2)])


def fence(x0, x1, low=2.45, high=3.05, y=0., step=.4):
    """Logs side by side, two rails on the inner side. No two reach the same height, and one here and there broke."""
    n = max(1, round((x1-x0)/step)); out = []
    for i in range(n):
        x, wave = x0+(i+.5)*(x1-x0)/n, .5+.5*math.sin(i*1.9+x0*2.1)
        h = low+(high-low)*(wave*.6+R.uniform(0, .4))
        out.append(stake(x, y+R.uniform(-.05, .05), h, R.uniform(.175, .225), (R.uniform(-.07, .07), R.uniform(-.05, .05))))
    return out+[rail((x0+.02, y+.27, z), (x1-.02, y+.27, z+R.uniform(-.06, .06)), .095) for z in (.85, 1.95)]


def ties(x0, x1, y=0., z=1.95, every=1.5):
    """A rope that winds along the logs and holds them to the rail."""
    n = max(2, round((x1-x0)/.4)); out = []
    for d in (0, .075):
        P = []
        for i in range(n+1):
            x = x0+.03+(x1-x0-.06)*i/n; P.append(vec(x, y-.12, z+d+R.uniform(-.02, .02)-.02))
            if i < n: P.append(vec(x+(x1-x0)/n*.5, y-.245, z+d+R.uniform(-.02, .02)))
        out.append(rope(P, .034))
    for i in range(max(1, round((x1-x0)/every))):   # Knots with loose ends.
        x = x0+(i+.5)*(x1-x0)/max(1, round((x1-x0)/every))
        out.append(lump(R, (.17, .13, .18), 7, 'Binding').moved(x, y-.27, z+.03))
        out.append(rope([(x+.02, y-.28, z), (x+.05, y-.31, z-.16), (x+.02, y-.27, z-.34)], .022))
    return out


def torch(x, y, z, k=1.):
    """A basket of iron with a fire on a short arm."""
    out = [tube([(x, y+.3*k, z-.32*k), (x, y+.04*k, z-.1*k), (x, y, z)], [.05*k, .055*k, .06*k], 'Knot', 5)]
    out += wound((x, y+.02*k, z-.1*k), (x, y, z-.01*k), .062*k, 'Iron', 1, .06*k)
    out.append(Solid.loft([[vec(x+math.cos(q*math.tau/6)*r, y+math.sin(q*math.tau/6)*r, z+h) for q in range(6)] for r, h in ((.08*k, 0), (.16*k, .1*k), (.19*k, .19*k), (.15*k, .19*k))], lambda i, q: tone('Iron', 1.35 if i == 2 else 1)))
    return out+flame(x, y, z+.17*k, k)


def cloth(x, y, top, w, h, m='Red', sign=True):
    """A torn banner that hangs from a rod in folds. It looks toward -Y."""
    n, out = 8, [tube([(x-w*.62, y+.02, top+.03), (x+w*.62, y+.02, top+.03)], [.035, .035], 'Knot', 5, cap='Sap')]
    long = [h*(.80 if i in (2, 5) else .92 if i % 2 else 1.)*R.uniform(.95, 1.) for i in range(n+1)]
    def at(i, t):
        fold = math.sin(i*2.3+x*3)*.05*(.4+t); pull = 1-.10*math.sin(math.pi*t)
        return vec(x+(-w/2+w*i/n)*pull, y+fold, top-long[i]*t)
    steps = (0, .06, .5, .9, 1)
    q = [.84+.32*((math.sin(i*2.3+x*3+1.2)+1)/2) for i in range(n)]
    rows = [[at(i, t) for t in steps]+[at(i, t)+vec(0, .035, 0) for t in steps[::-1]] for i in range(n+1)]
    out.append(Solid.loft(rows, lambda i, k: tone(m if k not in (0, 3) else 'Wine' if m == 'Red' else m, q[min(i, n-1)]*(1 if k < 4 else .7)), tone(m, .7)))
    if sign:   # A coin with a stroke through it: the road costs.
        z = top-h*.44
        out.append(Solid.loft([[vec(x+math.cos(q*math.tau/10)*w*r, y+d, z+math.sin(q*math.tau/10)*w*r) for q in range(10)] for r, d in ((.29, .0), (.29, -.07), (.24, -.09))], lambda i, k: tone('Bone', 1.08 if i else .8)))
        out.append(Solid.cube((w*.12, .05, w*.36), 'Wine', (x, y-.115, z-w*.18)))
    return out


def skull(x, y, z, k=1.):
    return [lump(R, (.34*k, .36*k, .34*k), 7, 'Bone').moved(x, y, z), Solid.box((.17*k, .16*k, .16*k), 'Bone', (x, y-.14*k, z-.26*k))]+[Solid.box((.08*k, .06*k, .08*k), 'Depth', (x+s*.08*k, y-.185*k, z-.04*k)) for s in (-1, 1)]+[
        tube([(x+s*.13*k, y, z+.08*k), (x+s*.38*k, y, z+.14*k), (x+s*.5*k, y-.05*k, z+.42*k)], [.06*k, .05*k, .012*k], 'Sap', 5) for s in (-1, 1)]
