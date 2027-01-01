"""Shared pieces of North Watch: grey stone below, timber and red shingles above. The front looks toward -Y."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'watch-parts'))
from watch import *

colors = dict(colors, Ash=(118, 119, 122), Flint=(96, 98, 106), Lime=(152, 148, 138), Mist=(130, 131, 133), Chip=(140, 138, 134),
              Beam=(88, 62, 45), Oak=(122, 86, 58), Plank=(146, 106, 70), Board=(112, 80, 56), Brick=(118, 66, 56), Rust=(130, 76, 62), Clay=(104, 60, 54), Straw=(206, 172, 98), Wool=(196, 186, 164))
SHINGLE = ('Brick', 'Rust', 'Clay', 'Brick')


def planks(x0, x1, z0, z1, y, wide=.3, thick=.1):
    """An upright wall of boards that looks toward -Y."""
    n = max(1, round((x1-x0)/wide)); w = (x1-x0)/n
    return [Solid.box((w-.02, thick, z1-z0+R.uniform(-.03, .03)), R.choice(('Oak', 'Plank', 'Board')), (x0+(i+.5)*w, y+R.uniform(-.012, .012), z0)) for i in range(n)]


def slope(x0, x1, y0, z0, y1, z1, rows=5, long=.8):
    """Shingles from the eaves at y0, z0 up to y1, z1."""
    C = [vec(x, y, z) for y, z in ((y0, z0), (y1, z1)) for x in (x0, x1)]
    return H.planks(R, C, 'Board', .9, .05, (0, y0-y1, abs(y1-y0)))+H.shingles(R, [p+UP*.05 for p in C], SHINGLE, rows, .56, .06)


def gable(w, d, z, high, over=.35, rows=5):
    """A roof whose ridge runs along X."""
    out = [p for s in (-1, 1) for p in slope(-w/2-over, w/2+over, s*(d/2+over), z, 0, z+high, rows)]
    out.append(beam((-w/2-over-.05, 0, z+high+.06), (w/2+over+.05, 0, z+high+.06), .24, .16, 'Beam'))
    for s in (-1, 1):
        for t in (-1, 1): out.append(beam((s*(w/2+over), t*(d/2+over), z-.04), (s*(w/2+over), 0, z+high-.02), .1, .18, 'Beam'))
        x = s*w/2
        T = [vec(x-.05, -d/2, z), vec(x-.05, d/2, z), vec(x-.05, 0, z+high-.08)]; V = T+[p+vec(.1, 0, 0) for p in T]
        out.append(Solid.mesh(V, [(0, 2, 1), (3, 4, 5), (0, 1, 4, 3), (1, 2, 5, 4), (2, 0, 3, 5)], 'Board'))
    return out


def window(x, y, z, w=.5, h=.62):
    return [Solid.box((w, .08, h), 'glow window', (x, y, z)), Solid.box((w+.18, .14, .09), 'Beam', (x, y-.02, z-.09)), Solid.box((w+.18, .14, .09), 'Beam', (x, y-.02, z+h)),
            Solid.box((.09, .14, h), 'Beam', (x-w/2-.045, y-.02, z)), Solid.box((.09, .14, h), 'Beam', (x+w/2+.045, y-.02, z)), Solid.box((.05, .12, h), 'Beam', (x, y-.02, z))]
