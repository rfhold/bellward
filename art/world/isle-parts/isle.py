"""Shared pieces of the island in the sky: pale warm stone, turf, gold and little lanterns. The front looks toward -Y."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, P0=(122, 104, 100), P1=(156, 136, 122), P2=(188, 168, 146), P3=(214, 196, 170), Bark0=(82, 62, 52), Bark1=(116, 90, 68), Bark2=(148, 120, 88),
              Turf0=(66, 96, 54), Turf1=(96, 130, 62), Turf2=(132, 162, 78), Leaf0=(74, 104, 62), Leaf1=(108, 140, 70), Leaf2=(146, 172, 84), Leaf3=(186, 200, 112), Bloom=(240, 214, 206),
              Gold0=(142, 90, 40), Gold1=(186, 126, 52), Gold2=(218, 164, 74), Gold3=(238, 200, 118), Deep=(66, 42, 34), Rope=(168, 136, 92), Red=(166, 66, 54),
              **{'glow lamp': (255, 208, 120), 'glow deep': (206, 78, 30), 'glow mark': (255, 226, 150)})
pale = lit('P0', 'P1', 'P2', 'P3', rough=.12); gold = lit('Gold0', 'Gold1', 'Gold2', 'Gold3', rough=.07); turf = lit('Turf0', 'Turf1', 'Turf2', rough=.14); bark = lit('Bark0', 'Bark1', 'Bark2', rough=.1)
leaf = lit('Leaf0', 'Leaf1', 'Leaf1', 'Leaf2', 'Leaf3', rough=.16)


def rib(points, sizes, twist=0.):
    """A curved stone rib of blocks with narrow joints. `sizes` are half widths from foot to top."""
    line = curve(points, 3); n = len(line); out = []
    def frame(i):
        way = (line[min(i+1, n-1)]-line[max(i-1, 0)]).normalized(); out_ = Vector((points[0][0], points[0][1], 0)).normalized()
        side = way.cross(out_).normalized(); return side, side.cross(way).normalized()
    for i in range(n-1):
        rows = []
        for j, t in ((i, .03), (i+1, -.03)):
            s, u = frame(j); k = j/(n-1)*(len(sizes)-1); a = min(int(k), len(sizes)-2); r = sizes[a]+(sizes[a+1]-sizes[a])*(k-a); r *= 1.06 if i % 2 else .97
            p = line[j]+(line[min(j+1, n-1)]-line[max(j-1, 0)]).normalized()*t
            rows.append([p+s*x*r+u*y*r for x, y in ((-1, -.72), (-.72, -1), (.72, -1), (1, -.72), (1, .72), (.72, 1), (-.72, 1), (-1, .72))][::-1])
        out.append(Solid.loft(rows, 'rock', cap0='rock', cap1='rock').painted(pale))
    return out


def bells(x, y, z, r, n=12):
    """A bell whose mouth is at z."""
    prof = ((1., 0), (1.06, .10), (.90, .34), (.74, .80), (.67, 1.36), (.54, 1.78), (.30, 2.04), (.12, 2.12))
    return [Solid.loft([ring(x, y, z+h*r, r*k, n) for k, h in prof], 'rock', cap0='Deep', cap1='rock').painted(lambda P, m: 'Deep' if m == 'Deep' else gold(P, m))]


def lantern(x, y, z, k=1.):
    return [Solid.loft([ring(x, y, z+a*k, r*k, 6) for a, r in ((0, .17), (.05, .20), (.09, .17))], 'Gold0', cap0='Gold0', cap1='Gold0'),
            Solid.loft([ring(x, y, z+a*k, r*k, 6) for a, r in ((.09, .11), (.26, .16), (.44, .10))], 'glow lamp'),
            Solid.loft([ring(x, y, z+a*k, r*k, 6) for a, r in ((.44, .22), (.50, .20), (.66, .04))], 'Gold0', cap0='Gold0', cap1='Gold0')]


def tuft(x, y, z, k=1., n=6):
    return [beam((x, y, z), (x+math.cos(q)*.22*k, y+math.sin(q)*.22*k, z+R.uniform(.28, .5)*k), .05*k, .02, R.choice(['Turf1', 'Turf2'])) for q in (i*math.tau/n+R.random() for i in range(n))]
