"""The left hand of a stone king, finished and set up on its sledge. The rest of him never came."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, K0=(120, 112, 100), K1=(154, 146, 130), K2=(188, 180, 162), K3=(216, 208, 190), Oak0=(78, 56, 42), Oak1=(112, 80, 56), Rope=(176, 148, 104), Bronze=(150, 112, 62), Bright=(190, 148, 86))
t = Thing('kings-hand', colors); st = lit('K0', 'K1', 'K2', 'K3', rough=.12)
def oval(x, y, z, w, d, n=10, tip=(0, 0)): return [vec(x+math.cos(a)*w+tip[0]*math.cos(a), y+math.sin(a)*d, z) for a in [q*math.tau/n for q in range(n)]]
# The cut wrist with a bronze band, the palm that looks forward, four fingers and the thumb.
t.add('full/wrist', [Solid.loft([oval(0, 0, .55, .92, .66), oval(0, 0, 1.45, .84, .60)], 'rock', cap0='rock', cap1='rock').painted(st), Solid.loft([oval(0, 0, .95, 1.0, .74), oval(0, 0, 1.30, .98, .72)], 'rock', cap0='rock', cap1='rock').painted(lit('Bronze', 'Bronze', 'Bright'))])
t.add('full/palm', [Solid.loft([oval(0, 0, 1.40, .86, .56), oval(.04, -.04, 1.9, 1.18, .56), oval(.02, 0, 2.6, 1.32, .52), oval(-.02, .05, 3.15, 1.26, .42), oval(-.02, .07, 3.3, 1.1, .32)], 'rock', cap0='rock', cap1='rock').painted(st), lump(R, (.95, .5, 1.1), 10).painted(st).moved(.62, -.50, 1.65), lump(R, (.75, .4, .9), 10).painted(st).moved(-.68, -.44, 1.75)])
def finger(P, r):
    line = curve(P, 3); rows = []
    for i, p in enumerate(line):
        k = i/(len(line)-1); w = r*(1.0-.22*k)*(1.10 if i in (3, 6) else 1.)*(1. if i < len(line)-1 else .55)
        way = (line[min(i+1, len(line)-1)]-line[max(i-1, 0)]).normalized(); s = Vector((0, 1, 0)); s = (s-way*s.dot(way)).normalized(); u = way.cross(s)
        rows.append([p+u*math.cos(a)*w+s*math.sin(a)*w*.92 for a in [q*math.tau/8 for q in range(8)]])
    return Solid.loft(rows, 'rock', cap0='rock', cap1='rock').painted(st)
t.add('full/fingers', [finger([(x, .05, 3.0), (x*1.12, .12, 3.7), (x*1.2, .02, 3.7+h*.55), (x*1.24, -.22-c, 3.7+h)], r) for x, h, r, c in ((-.93, .95, .27, .1), (-.32, 1.5, .31, 0), (.31, 1.62, .32, .02), (.92, 1.3, .30, .05))]+[finger([(1.0, -.25, 1.95), (1.72, -.42, 2.45), (2.05, -.55, 3.05), (2.0, -.72, 3.65)], .36)])
t.add('full/lines', [beam((-.95, -.50, 2.75), (.85, -.52, 2.95), .06, .10, 'K0'), beam((-.85, -.55, 2.35), (.55, -.60, 2.5), .06, .10, 'K0')])
t.add('full/sledge', [beam((x, -1.75, .18), (x, 1.75, .18), .30, .32, 'Oak0') for x in (-.95, .95)]+[beam((x, -1.75, .20), (x, -2.2, .52), .30, .26, 'Oak0') for x in (-.95, .95)]+[beam((-1.35, y, .46), (1.35, y, .46), .30, .22, 'Oak1') for y in (-1.25, -.45, .45, 1.25)])
t.add('full/ropes', [tube([(s*1.2, -1.2, .55), (s*.85, -.45, 1.42), (s*.85, .45, 1.42), (s*1.2, 1.2, .55)], [.05]*4, 'Rope', 5) for s in (-1, 1)]+[tube([(-.9, -2.2, .5), (-.6, -2.9, .05), (.2, -3.2, .04), (.9, -2.2, .5)], [.05]*4, 'Rope', 5)])
t.add('full/chips', [rock(.4, .35, .25, ('K1', 'K2', 'K3'), 7).moved(x, y, -.04) for x, y in ((1.6, -1.3), (-1.7, .9), (1.7, 1.4), (-1.6, -1.6))])
t.save()
