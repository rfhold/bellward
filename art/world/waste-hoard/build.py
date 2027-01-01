"""The dragon's hoard: one great slope of coins with two lesser arms round a hollow where it sleeps.
A few large things stick out of it, and coins run out at its foot."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'road-parts'))
from road import *

colors = dict(colors, Gold=(250, 158, 40), Coin=(255, 200, 92), Dull=(220, 118, 30), Deep2=(136, 60, 26), Shade=(84, 38, 22), Silver=(196, 176, 150), Tarnish=(136, 116, 100), Gem=(168, 36, 44), Leaf=(255, 184, 62))
t = Thing('waste-hoard', colors)
# Middle, half widths and height: one great heap and two arms.
HEAPS = ((-.3, 1.5, 4.2, 3.1, 3.5), (-3.9, -.7, 2.5, 2.5, 1.75), (3.6, .1, 2.6, 2.2, 1.5))
FOOT = -.14


def one(h, x, y):
    a, b, w, d, high = h
    r = math.hypot((x-a)/w, (y-b)/d)
    # Loose coins lie at one angle, a little hollow at the foot.
    return high*(1-r)*(.80+.20*(1-r)) if r < 1 else 0.


def high(x, y): return max(one(h, x, y) for h in HEAPS)


# Where the light comes from once the heap stands in its place.
SUN = vec(.29, -.96, 0)


def slope(h, turn, n=22):
    """Loose coins: one broad light side, one dark side, and a ragged ridge between them."""
    a, b, w, d, top = h
    wave = [1+.07*math.sin(k*1.45+turn)+.045*math.sin(k*2.9+turn*2) for k in range(n)]
    rows = []
    for j, r in enumerate((1.05, .86, .66, .46, .26, .09)):
        rows.append([vec(a+math.cos((k+j*.5)*math.tau/n+turn)*w*r*wave[k]*R.uniform(.975, 1.025), b+math.sin((k+j*.5)*math.tau/n+turn)*d*r*wave[k]*R.uniform(.975, 1.025), max(top*(1-r)*(.80+.20*(1-r))*R.uniform(.96, 1.04), 0)+(FOOT if r > 1 else 0)) for k in range(n)])
    rows.append([vec(a, b, top*.95)])

    def tone(i, k):
        q = (k+.5+i*.5)*math.tau/n+turn
        lit = math.cos(q)*SUN.x+math.sin(q)*SUN.y+.16*math.sin(i*2.1+turn)
        if lit > .12: return R.choice((('Dull', 'Gold'), ('Gold', 'Gold', 'Dull'), ('Gold', 'Gold', 'Leaf'), ('Gold', 'Leaf'), ('Leaf',), ('Leaf',))[min(i, 5)])
        if lit > -.22: return ('Deep2', 'Dull', 'Dull', 'Dull', 'Gold', 'Gold')[min(i, 5)]
        return ('Shade', 'Deep2', 'Deep2', 'Deep2', 'Dull', 'Dull')[min(i, 5)]
    return Solid.loft(rows, tone)


for i, h in enumerate(HEAPS): t.add(f'full/heap{i}', [slope(h, .4+i*1.3)])


def normal(x, y):
    e = .12
    return vec(high(x-e, y)-high(x+e, y), high(x, y-e)-high(x, y+e), 2*e).normalized()


def coin(x, y, z, r, up, m):
    q = Matrix.Translation(vec(x, y, z)) @ UP.rotation_difference(up).to_matrix().to_4x4()
    a = R.random()*6
    low, top = ([ring(a+k*math.tau/6, r*s, h) for k in range(6)] for s, h in ((1, -.03), (.94, .05)))
    return Solid.loft([low, top], m if m != 'Coin' else 'Gold', cap0='Dull', cap1=m).turned(q)


# A few drifts of coins at the foot of the light sides; the rest of the slope is quiet.
coins = []
for a, b, way, far, wide, many in ((-.3, 1.5, -1.15, .80, 1.15, 34), (-.3, 1.5, 2.75, 1.0, .8, 14), (-3.9, -.7, -1.9, .92, 1.05, 30), (3.6, .1, -.95, .95, 1.0, 26)):
    w, d = next((h[2], h[3]) for h in HEAPS if h[0] == a)
    for i in range(many):
        # Thick in the middle, thin at the edge.
        out, q = wide*(i/many)**.7, i*2.4
        x, y = a+math.cos(way)*w*far+math.cos(q)*out*1.35, b+math.sin(way)*d*far+math.sin(q)*out
        z = high(x, y)
        n = (normal(x, y) if z > .05 else UP.copy())+vec(R.uniform(-.2, .2), R.uniform(-.2, .2), 0)
        coins.append(coin(x, y, max(z, .0)+.04, R.uniform(.22, .32), n.normalized(), R.choice(('Coin', 'Coin', 'Leaf'))))
# One slide runs down from each crest to its drift.
for a, b, way, start, end, wide, many in ((-.3, 1.5, -1.15, .22, .72, .42, 26), (-3.9, -.7, -1.9, .2, .75, .34, 14), (3.6, .1, -.95, .2, .75, .34, 14)):
    w, d = next((h[2], h[3]) for h in HEAPS if h[0] == a)
    for i in range(many):
        far = start+(end-start)*(i+.5)/many
        q = way+R.uniform(-wide, wide)*(.4+far)
        x, y = a+math.cos(q)*w*far, b+math.sin(q)*d*far
        coins.append(coin(x, y, high(x, y)+.03, R.uniform(.20, .28), (normal(x, y)+vec(R.uniform(-.12, .12), R.uniform(-.12, .12), 0)).normalized(), R.choice(('Coin', 'Leaf', 'Leaf'))))
t.add('full/coins', coins)


def at(x, y, sink, turn, lean, tilt=0.): return Matrix.Translation(vec(x, y, high(x, y)-sink)) @ Matrix.Rotation(turn, 4, 'Z') @ Matrix.Rotation(lean, 4, 'Y') @ Matrix.Rotation(tilt, 4, 'X')


# The crown lies on the crest, large enough for the one who took it.
q = at(-.3, 1.3, .30, .3, .10, .48)
n = 10
out = [[vec(*ring(k*math.tau/n, r, z)) for k in range(n)] for r, z in ((.70, 0), (.80, .5))]
inn = [[vec(*ring(k*math.tau/n, r, z)) for k in range(n)] for r, z in ((.70, .5), (.62, .34))]
crown = [Solid.loft(out+inn, lambda i, k: ('Leaf', 'Coin', 'Deep2')[i], cap0='Dull', cap1='Dull').turned(q)]
for k in range(5):
    a = (k+.5)*math.tau/5
    c = ring(a, .75)
    crown.append(Solid.loft([[c+ring(a+math.pi/2, .24, .44)+ring(a, s*.05) for s in (-1, 1)]+[c-ring(a+math.pi/2, .24, -.44)+ring(a, s*.05) for s in (1, -1)], [c+ring(a, .13, 1.4)]], 'Coin').turned(q))
    crown.append(lump(R, (.26, .26, .26), 8, 'Gem').moved(*(ring(a, .90, 1.42))).turned(q))
t.add('full/crown', crown)


def chest(x, y, turn, lean, size):
    q = at(x, y, .42, turn, lean) @ Matrix.Scale(size, 4)
    lid = q @ Matrix.Translation(vec(0, .5, .84)) @ Matrix.Rotation(-1.05, 4, 'X')
    box = [Solid.box((1.7, 1.0, .84), 'Oak', (0, 0, 0)).turned(q), Solid.box((1.7, .2, .9), 'Oak', (0, 0, 0)).turned(lid), lump(R, (1.45, .8, .56), 12, 'Coin').moved(0, 0, .86).turned(q)]
    return box+[Solid.box((.18, 1.08, .88), 'Iron', (x, 0, -.02)).turned(q) for x in (-.6, .6)]+[Solid.box((.18, .27, .93), 'Iron', (x, 0, -.02)).turned(lid) for x in (-.6, .6)]


t.add('full/chest', chest(-1.9, -.35, .3, .1, 1.25))

# A cup as high as a child, tipped over.
prof = ((.50, 0), (.46, .12), (.14, .26), (.12, .72), (.34, .88), (.62, 1.16), (.68, 1.72))
q = at(2.7, -.25, .2, -.7, .62)
n = 10
wall = [[ring(k*math.tau/n, r, z) for k in range(n)] for r, z in prof+((.58, 1.72), (.46, 1.22))]
t.add('full/cup', [Solid.loft(wall, lambda i, k: ('Tarnish', 'Silver', 'Tarnish', 'Silver', 'Silver', 'Silver', 'Silver', 'Tarnish')[i], cap0='Tarnish', cap1='Shade').turned(q)])


def sword(x, y, lean, turn, long, hilt):
    m = at(x, y, .5, turn, lean)
    return [Solid.box((.24, .08, long), 'Bright', (0, 0, 0)).turned(m), Solid.box((.92, .17, .16), 'Brass', (0, 0, long)).turned(m), Solid.box((.15, .15, .5), hilt, (0, 0, long+.16)).turned(m), lump(R, (.28, .28, .28), 8, 'Brass').moved(0, 0, long+.76).turned(m)]


t.add('full/swords', sword(1.0, 1.0, .34, .2, 2.3, 'Red')+sword(-4.2, -.3, -.30, .5, 1.9, 'Blue'))
q = at(.55, -.95, -.02, .15, 0., .72)
t.add('full/shield', [disc((0, 0, 0), .82, .11, 'Brass', 'Z', 12).turned(q), disc((0, 0, .08), .66, .08, 'Blue', 'Z', 12).turned(q), lump(R, (.36, .36, .26), 9, 'Bright').moved(0, 0, .18).turned(q)])
t.save()
