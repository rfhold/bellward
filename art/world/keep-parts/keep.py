"""Shared pieces of Frost Keep: old blocks of stone, patched with logs, all under snow. The front looks toward -Y."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'fort-parts'))
from fort import *

colors = dict(colors, Powder=(228, 237, 241), Drift=(196, 214, 227), Block=(104, 108, 122), Lit=(128, 132, 143), Worn=(86, 90, 106), Dim=(62, 66, 82), Antler=(214, 204, 184))
STONE = ('Block', 'Block', 'Lit', 'Worn')


def snow(x, y, z, w, d, h=.2):
    """A cap of snow whose middle lies at x, y on a top at z."""
    ring = lambda k, up: [vec(x+a*w/2*k, y+b*d/2*k, z+up) for a, b in ((-1, -.7), (-.8, -1), (.8, -1), (1, -.7), (1, .7), (.8, 1), (-.8, 1), (-1, .7))]
    return Solid.loft([ring(1., -.03), ring(1.03, h*.5), ring(.72, h)], lambda i, k: 'Powder' if i else 'Drift', cap1='Powder')


def courses(x0, x1, top, y=0., deep=.76, high=.46, long=.98, white=True):
    """Blocks in rows as high as `top(x)`. Bare tops carry snow."""
    out, tall = [], {}
    for row in range(12):
        z, x = row*high-.08, x0
        first = True
        while x < x1-.05:
            w = long*(R.uniform(.45, .6) if first and row % 2 else R.uniform(.85, 1.15))
            w = x1-x if x1-x-w < .35 else w
            first, mid = False, x+w/2
            if z+high*.7 < top(mid):
                d = deep*R.uniform(.94, 1.05)
                out.append(Solid.box((w-.025, d, high-.02), 'Dim' if row == 0 else R.choice(STONE), (mid, y+R.uniform(-.02, .02), z)))
                tall[(row, round(mid, 2))] = (mid, w, z+high-.02)
            x += w
    if white:
        for (row, _), (mid, w, z) in tall.items():
            over = [m for (r, _), (m, v, _) in tall.items() if r == row+1 and abs(m-mid) < (v+w)/2-.2]
            if not over:
                out.append(snow(mid, y, z, w*1.04, deep*1.08, R.uniform(.13, .24)))
    return out


def rubble(spots):
    out = []
    for x, y, k in spots:
        b = Solid.box((.8*k, .6*k, .5*k), R.choice(STONE), (0, 0, -.1)).turned(Matrix.Rotation(R.uniform(0, 3), 4, 'Z') @ Matrix.Rotation(R.uniform(-.35, .35), 4, 'X'))
        out += [b.moved(x, y, 0), snow(x, y, .36*k, .62*k, .5*k, .14)]
    return out


def capped(x0, x1, low, high, y=0., step=.42):
    """Logs side by side with snow on their points."""
    n = max(1, round((x1-x0)/step))
    out = []
    for i in range(n):
        x, h = x0+(i+.5)*(x1-x0)/n, R.uniform(low, high)
        out.append(stake(x, y, h, R.uniform(.19, .22)))
        out.append(tube([(x, y, h-.27), (x, y, h+.07)], [.15, .02], 'Powder', 6))
    return out


def drift(x0, x1, y, wide=.8, high=.34):
    """Snow blown against the foot of a wall."""
    n, rows = max(2, round((x1-x0)/1.2)), []
    for i in range(n+1):
        x, w, h = x0+(x1-x0)*i/n, wide*R.uniform(.75, 1.15), high*R.uniform(.6, 1.2)
        rows.append([vec(x, y-w, -.1), vec(x, y-w*.45, h*.75), vec(x, y+w*.4, h), vec(x, y+w, -.1)])
    return Solid.loft(rows, lambda i, k: ('Drift', 'Powder', 'Drift', 'Drift')[k % 4], cap0='Drift', cap1='Drift')


def antlers(x, y, z, k=1.):
    """The skull of a stag."""
    out = [lump(R, (.32*k, .34*k, .36*k), 7, 'Bone').moved(x, y, z), Solid.box((.17*k, .2*k, .34*k), 'Bone', (x, y-.12*k, z-.42*k))]
    out += [Solid.box((.08*k, .06*k, .09*k), 'Depth' if 'Depth' in colors else 'Gloom', (x+s*.09*k, y-.17*k, z-.05*k)) for s in (-1, 1)]
    for s in (-1, 1):
        out.append(tube([(x+s*.1*k, y, z+.12*k), (x+s*.42*k, y, z+.34*k), (x+s*.6*k, y-.04*k, z+.72*k), (x+s*.5*k, y-.06*k, z+1.08*k)], [.055*k, .05*k, .04*k, .01*k], 'Antler', 5))
        for a, b, c, d in ((.42, .34, .62, .42), (.56, .6, .84, .8), (.3, .26, .26, .6)):
            out.append(tube([(x+s*a*k, y, z+b*k), (x+s*c*k, y-.05*k, z+d*k)], [.04*k, .01*k], 'Antler', 5))
    return out


def lamp(x, y, z):
    """A small lantern that hangs from z."""
    return [Solid.box((.04, .04, .22), 'Iron', (x, y, z-.22)), Solid.box((.24, .24, .06), 'Iron', (x, y, z-.28)), Solid.box((.17, .17, .26), 'glow window', (x, y, z-.54)), Solid.box((.22, .22, .05), 'Iron', (x, y, z-.59))]


def brazier(x, y, k=1.):
    """A fire in an iron basket on a block."""
    ring = lambda r, h, n=8: [vec(x+math.cos(q*math.tau/n)*r*k, y+math.sin(q*math.tau/n)*r*k, h*k) for q in range(n)]
    return [Solid.box((.62*k, .62*k, .62*k), 'Worn', (x, y, -.08)), Solid.loft([ring(.16, .5), ring(.34, .78), ring(.36, .98), ring(.28, .9)], 'Iron', cap0='Iron', cap1='glow fire')]+[
        Solid.loft([ring(.2, .86, 5), ring(.24, 1.1, 5), ring(.03, 1.55, 5)], 'glow fire')]
