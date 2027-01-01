"""Weathered limestone and bronze fittings."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *
import hand as H

R = random.Random(413)
colors = {
    'Ash': (121, 128, 137), 'Flint': (99, 107, 121), 'Lime': (170, 171, 164),
    'Mist': (139, 148, 153), 'Chip': (148, 149, 146), 'Moss': (80, 95, 81),
    'Slate': (61, 68, 86), 'Iron': (45, 48, 60), 'Shade': (31, 32, 44),
    'Pit': (14, 14, 23), 'Gold': (192, 146, 83), 'Bronze': (122, 85, 57),
    'Ivy': (50, 74, 63), 'Fern': (82, 107, 80), 'Clay': (83, 66, 63),
    'Soil': (63, 53, 55), 'Oak': (91, 47, 47), 'Wine': (114, 54, 48), 'leaf turf': (92, 118, 78),
}


def stone(x, y, z, w, d, h, mat=None):
    s = Solid.box((w, d, h), mat or R.choice(['Ash', 'Mist', 'Flint', 'Ash']))
    for n in (vec(0, -1, 1), vec(R.choice([-1, 1]), -1, 1), vec(1, 1, 1)):
        size = R.uniform(.05, .15) if not n.x else R.uniform(.17, .53)
        s = s.clip(n, s.reach(n) - size*min(w, d, h), 'Chip')
    return s.moved(x, y, z)


def arch(x, y, z, r, thickness, rise, depth, count):
    def point(i, outer):
        a = i * math.pi / count
        return x + (r + outer*thickness)*math.cos(a), z + (rise + outer*thickness)*math.sin(a)
    for i in range(count):
        key = i == count//2
        edge = [point(i, 0), point(i, 1+.26*key), point(i+1, 1+.26*key), point(i+1, 0)]
        yield Solid.loft([[vec(u, y+v, h) for u, h in edge]
                          for v in (-depth/2-.09*key, depth/2)], 'Lime' if i%2 else 'Mist')


def ivy(x, y, z, length):
    for i in range(length):
        x += R.uniform(-.105, .105)
        for side in [-1, 1]:
            yield blade((x, y, z-.144*i), (side*.65, -.28, -1), (0, -1, 0),
                        R.uniform(.29, .43), .3, R.choice(['Fern', 'Ivy', 'Ivy']))
