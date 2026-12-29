"""What the dragon has carried together: gold, arms, a chest and who came for it."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'road-parts'))
from road import *

colors = dict(colors, Gold=(226, 172, 62), Coin=(246, 204, 98), Dull=(168, 118, 46), Char=(52, 42, 46), **{'glow gold': (236, 178, 84)})
t = Thing('waste-hoard', colors)
G = shade(R, ('Dull', 'Gold', 'Coin'))


def high(x, y): return max(0, 1.05*(1-((x/2.3)**2+(y/1.75)**2)))


def mound(n=16, rows=6):
    out = []
    for i in range(rows):
        k = 1-i/rows
        out.append([vec(math.cos(a)*2.3*k*R.uniform(.93, 1.06), math.sin(a)*1.75*k*R.uniform(.93, 1.06), 0) for a in [q*math.tau/n for q in range(n)]])
    return [[vec(p.x, p.y, high(p.x*.97, p.y*.97)-(.12 if not i else 0)) for p in row] for i, row in enumerate(out)]


t.add('full/mound', [Solid.loft(mound(), lambda i, k: R.choice(('Gold', 'Gold', 'Coin', 'Dull')), cap1='Coin')])
coins = []
for _ in range(64):
    a, r = R.uniform(0, math.tau), R.uniform(.25, 1.22)**.8
    x, y = math.cos(a)*2.3*r, math.sin(a)*1.75*r
    coins.append(disc((0, 0, 0), R.uniform(.07, .12), .035, R.choice(('Coin', 'Coin', 'Gold', 'glow gold' if R.random() < .2 else 'Coin')), 'Z', 7).turned(Matrix.Rotation(R.uniform(-.7, .7), 4, 'X') @ Matrix.Rotation(R.uniform(-.7, .7), 4, 'Y')).moved(x, y, high(x, y)+.03))
t.add('full/coins', coins)


def sword(x, y, lean, turn, long=1.15, hilt='Red'):
    m = Matrix.Translation(vec(x, y, high(x, y)-.25)) @ Matrix.Rotation(turn, 4, 'Z') @ Matrix.Rotation(lean, 4, 'Y')
    return [Solid.box((.1, .035, long), 'Bright', (0, 0, 0)).turned(m), Solid.box((.42, .08, .07), 'Brass', (0, 0, long)).turned(m), Solid.box((.07, .07, .24), hilt, (0, 0, long+.07)).turned(m), lump(R, (.12, .12, .12), 8, 'Brass').moved(0, 0, long+.36).turned(m)]


t.add('full/swords', sword(-.5, .3, .22, .3)+sword(.75, .1, -.3, -.5, 1.0, 'Blue')+sword(1.35, -.6, .5, 2.4, .9, 'Oak')+sword(-1.5, -.2, -.42, .7, .95, 'Purple'))
sh = []
for x, y, tilt, turn, m in ((-1.15, -.95, 1.0, -.3, 'Red'), (.95, -1.05, .9, .4, 'Blue')):
    q = Matrix.Translation(vec(x, y, high(x, y)+.3)) @ Matrix.Rotation(turn, 4, 'Z') @ Matrix.Rotation(tilt, 4, 'X')
    sh += [disc((0, 0, 0), .5, .07, 'Brass', 'Z', 12).turned(q), disc((0, 0, .05), .42, .05, m, 'Z', 12).turned(q), lump(R, (.2, .2, .14), 9, 'Bright').moved(0, 0, .13).turned(q)]
t.add('full/shields', sh)
q = Matrix.Translation(vec(.1, -.75, high(.1, -.75)-.06)) @ Matrix.Rotation(-.18, 4, 'Z') @ Matrix.Rotation(.12, 4, 'Y')
lid = q @ Matrix.Translation(vec(0, .27, .5)) @ Matrix.Rotation(-.9, 4, 'X')
t.add('full/chest', [Solid.box((.95, .56, .5), 'Oak', (0, 0, 0)).turned(q)]+[Solid.box((.09, .6, .52), 'Brass', (x, 0, -.01)).turned(q) for x in (-.36, .36)]+[lump(R, (.82, .46, .26), 12, 'Coin').moved(0, 0, .52).turned(q), Solid.box((.95, .07, .5), 'Oak', (0, 0, 0)).turned(lid)]+[Solid.box((.09, .1, .52), 'Brass', (x, 0, -.01)).turned(lid) for x in (-.36, .36)])
crown = [Solid.box((.09, .035, .24), 'glow gold', (0, -.19, 0)).turned(Matrix.Rotation(k*math.tau/8, 4, 'Z')) for k in range(8)]+[disc((0, 0, .04), .2, .08, 'Gold', 'Z', 8)]
t.add('full/crown', [s.moved(-.15, .25, high(-.15, .25)+.06) for s in crown])
who = [lump(R, (.3, .34, .3), 12, 'Bone').moved(-2.35, -1.0, .16), Solid.box((.18, .05, .06), 'Char', (-2.35, -1.17, .16)), tube([(-2.0, -1.25, .06), (-1.6, -1.45, .06)], [.05, .05], 'Old', 6), tube([(-2.3, -1.5, .05), (-1.85, -1.62, .05)], [.05, .04], 'Bone', 6), lump(R, (.6, .4, .3), 10, 'Char').moved(2.35, -1.1, .1), lump(R, (.34, .34, .34), 10, 'Iron').moved(2.05, -1.5, .15)]
t.add('full/who', who)
t.save()
