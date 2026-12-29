"""Shared pieces of the caves: Deepgate's masonry, mushrooms, crystals and ice. The front looks toward -Y."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'watch-parts'))
from watch import *

# Paler than above ground, for the caves have no sky.
colors = dict(colors, Ash=(142, 141, 146), Flint=(118, 119, 130), Lime=(166, 158, 146), Mist=(150, 150, 152), Chip=(168, 164, 158), Moss=(88, 116, 92),
              Rock=(104, 104, 122), Cliff=(88, 90, 108), Ledge=(122, 122, 138), Red=(136, 52, 56), Rust=(112, 70, 54), Rail=(120, 118, 124),
              Stem=(196, 206, 206), Cap=(142, 108, 176), Hood=(118, 86, 156), Brim=(170, 138, 198), Sand=(196, 158, 104), Dune=(172, 134, 88),
              **{'glow gill': (66, 226, 190), 'glow gem': (112, 138, 232), 'glow gem pale': (164, 186, 250), 'glow gem deep': (76, 92, 186),
                 'glow ice': (112, 170, 206), 'glow ice pale': (176, 222, 240), 'glow ice deep': (72, 126, 170), 'glow water': (74, 176, 190)})


def rock(w, d, h, mats=('Rock', 'Cliff', 'Ledge'), cuts=13):
    return lump(R, (w, d, h), cuts, 'rock').painted(shade(R, mats))


def prism(x, y, r, h, lean, mats, n=6, z=-.05):
    """A crystal that stands on the ground and leans toward `lean`."""
    lx, ly = lean
    rows = [ring(x+lx*t, y+ly*t, z+h*t, r*k, n, R.random()*.2) for t, k in ((0, .8), (.72, 1.), (1., .06))]
    body = Solid.loft(rows, mats[0], cap1=mats[1])
    i = [0]
    def tone(P, m):
        i[0] += 1
        return mats[i[0] % len(mats)]
    return body.painted(tone)


def mushroom(x, y, r, h, n=11):
    lean = R.uniform(-.12, .12)*h
    at = lambda z: x+lean*(z/h)**2
    stem = Solid.loft([ring(at(z*h), y, z*h-.05, r*k, 7) for z, k in ((0, .27), (.25, .17), (.7, .15), (.95, .22))], 'Stem')
    gill = Solid.loft([ring(at(h), y, h*.9, r*.18, n), ring(at(h), y, h*.98, r*.93, n)], 'glow gill')
    cap = Solid.loft([ring(at(h), y, h*.98+r*z, r*k, n) for z, k in ((0, .95), (.1, 1.), (.3, .84), (.48, .5), (.56, .1))], 'Cap', cap1='Cap').painted(shade(R, ('Cap', 'Hood', 'Brim')))
    return [stem, gill, cap]
