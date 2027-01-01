"""Shared pieces of Lantern Watch: limestone, iron and many small lights. The front looks toward -Y."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'haunted-parts'))
from masonry import *

# Darker than the ruins, for lamps stand close to every wall.
colors = dict(colors, Ash=(88, 94, 104), Flint=(72, 78, 91), Lime=(118, 118, 113), Mist=(100, 106, 112), Chip=(106, 107, 106), Blue=(52, 78, 128), Sky=(82, 112, 160), Wax=(226, 214, 184), Board=(104, 74, 58), Plank=(128, 92, 66),
              **{'glow fire': (255, 176, 76), 'glow window': (255, 190, 104)})


def ring(x, y, z, r, n=8, turn=0.): return [vec(x+math.cos((q+turn)*math.tau/n)*r, y+math.sin((q+turn)*math.tau/n)*r, z) for q in range(n)]


def rows(x0, x1, z0, z1, y=0., deep=.6, high=.4, long=.95):
    """Courses of dressed blocks."""
    out, n = [], max(1, round((z1-z0)/high))
    for r in range(n):
        k = max(1, round((x1-x0)/long))
        cuts = [x0]+[x0+(x1-x0)*(i+(.5 if r % 2 else 0)+R.uniform(-.06, .06))/k for i in range(0 if r % 2 else 1, k)]+[x1]
        for a, b in zip(cuts, cuts[1:]):
            if b-a > .12:
                out.append(stone((a+b)/2, y+R.uniform(-.02, .02), z0+(z1-z0)*r/n, b-a-.02, deep*R.uniform(.95, 1.04), (z1-z0)/n-.015, 'Moss' if r == 0 and R.random() < .3 else None))
    return out


def lantern(x, y, z, k=1.):
    """An iron lantern that stands on z."""
    out = [Solid.loft([ring(x, y, z+a*k, r*k, 6) for a, r in ((0, .24), (.07, .24))], 'Iron', cap0='Iron', cap1='Iron'),
           Solid.loft([ring(x, y, z+a*k, r*k, 6) for a, r in ((.07, .14), (.3, .19), (.54, .14))], 'glow fire'),
           Solid.loft([ring(x, y, z+a*k, r*k, 6) for a, r in ((.54, .28), (.6, .27), (.82, .05))], 'Iron', cap0='Iron', cap1='Iron')]
    return out+[beam(p, q, .03*k, .03*k, 'Iron') for p, q in zip(ring(x, y, z+.07*k, .22*k, 6), ring(x, y, z+.55*k, .22*k, 6))]


def candle(x, y, z, h=.22):
    return [Solid.loft([ring(x, y, z, .045, 6), ring(x, y, z+h, .04, 6)], 'Wax', cap1='Wax'), Solid.loft([ring(x, y, z+h, .02, 5), ring(x, y, z+h+.05, .035, 5), ring(x, y, z+h+.14, .004, 5)], 'glow fire')]


def flag(x, y, top, w, h):
    """A blue cloth with a lantern on it."""
    if WORN:
        at = lambda rows, m: Solid.loft([[vec(x+a*w, y-.1+d, top-h*.62+b*w) for a, b in rows] for d in (.05, 0)], m)
        return H.drape(R, x, y-.02, top, w, h, 'Blue', 'Gold', rod='Iron')+[at([(-.12, 0), (.12, 0), (.18, .22), (.12, .42), (-.12, .42), (-.18, .22)], 'Gold'), at([(-.2, .45), (.2, .45), (.05, .66), (-.05, .66)], 'Bronze'), at([(-.16, -.09), (.16, -.09), (.16, -.03), (-.16, -.03)], 'Bronze')]
    P = [vec(x-w/2, y, top), vec(x-w/2, y, top-h*.86), vec(x, y, top-h), vec(x+w/2, y, top-h*.86), vec(x+w/2, y, top)]; k = len(P)
    V = P+[p+vec(0, .04, 0) for p in P]
    return [Solid.mesh(V, [tuple(range(k)), tuple(range(2*k-1, k-1, -1))]+[(j, i, k+i, k+j) for i in range(k) for j in ((i+1) % k,)], 'Blue'),
            Solid.box((w*.3, .04, h*.3), 'Gold', (x, y-.03, top-h*.62)), Solid.box((w*.44, .05, h*.05), 'Gold', (x, y-.03, top-h*.3)), Solid.box((w*.1, .04, h*.1), 'Gold', (x, y-.03, top-h*.25))]
