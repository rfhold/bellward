"""Shared pieces of what one finds beside the roads."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'town-parts'))
from town import *

colors = dict(colors, Moss=(94, 116, 66), Fern=(70, 98, 60), Bark=(92, 68, 52), Knot=(62, 47, 40), Bone=(222, 207, 172), Old=(186, 166, 128), Soil=(92, 70, 52), Leaf=(150, 96, 44), Leaf2=(122, 72, 40), Leaf3=(106, 96, 50),
              Water=(74, 134, 156), Foam=(168, 208, 214), Rust=(134, 78, 54), Ash=(72, 66, 66), **{'glow ember': (255, 120, 44)})
S = shade(R, ('Dark', 'Stone', 'Lit'))


def rocks(places):
    return [lump(R, (s, s*.88, s*.72), 9).painted(S).moved(x, y, .06*s) for x, y, s in places]


def course(x0, x1, y, high, deep=.6, step=.42, z=-.15):
    """Old masonry up to the height `high(x)`."""
    out, i = [], 0
    while z < max(high(x0+(x1-x0)*k/12) for k in range(13)):
        x, first = x0, True
        while x < x1-.01:
            w = R.uniform(.55, .9)*(.55 if first and i % 2 else 1.)
            if x1-x-w < .35: w = x1-x
            if z+step*.5 < high(x+w/2): out.append(Solid.box((w-.025, deep+R.uniform(-.05, .05), step-.02), R.choice(('Stone', 'Stone', 'Lit', 'Dark')), (x+w/2, y, z)))
            x += w; first = False
        z += step; i += 1
    return out


def tuft(x, y, s=.3, m='Fern'):
    return [Solid.loft([[vec(x+math.cos(a+q)*.05*s, y+math.sin(a+q)*.05*s, 0) for q in (0, 2.1, 4.2)], [vec(x+math.cos(a)*s*.6, y+math.sin(a)*s*.6, s*R.uniform(.7, 1.1))]], m) for a in [k*math.tau/6+R.uniform(-.3, .3) for k in range(6)]]
