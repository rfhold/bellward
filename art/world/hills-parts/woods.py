"""Fractured schist, turf and rough camp timbers."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_kit'))
from shape import *

R = random.Random(567)
colors = {
    'Fault': (67, 65, 70), 'Slate': (97, 98, 106), 'Ash': (125, 124, 125),
    'Edge': (153, 148, 140), 'Shale': (109, 105, 103), 'Lichen': (126, 134, 83),
    'Peat': (85, 84, 62), 'Moss': (96, 111, 65), 'Gloom': (36, 32, 34),
    'Depth': (14, 13, 20), 'Bark': (85, 55, 40), 'Knot': (57, 41, 36),
    'Sap': (185, 135, 81), 'Split': (139, 88, 56), 'Binding': (182, 150, 106),
    'Ochre': (156, 57, 36), 'Bone': (216, 192, 146), 'Hide': (165, 103, 60),
    'Pelt': (128, 77, 50), 'Smoke': (48, 43, 43), 'Coal': (197, 65, 27),
    'Ember': (255, 150, 48)}


def crag(x, y, w, d, h, base=-.16, green=True):
    outline = [(-.49, -.21), (-.32, -.48), (.24, -.5), (.48, -.3),
               (.5, .22), (.28, .48), (-.27, .5), (-.5, .32)]
    dx, dy = R.uniform(-.13, .13), R.uniform(-.09, .09)
    pts = [(a * R.uniform(.76, 1.07), b * R.uniform(.77, 1.06)) for a, b in outline]

    def row(z, radius):
        return [vec(x + w * (a * radius + z * dx), y + d * (b * radius + z * dy),
                    base + (h-base) * z * (.95 + a*tilt + b*.12)) for a, b in pts]

    tilt = R.uniform(-.35, .35)
    split = R.uniform(.31, .66)
    layers = (0, split, .91, 1) if green else (0, split, 1)
    result = []
    for i, (a, b) in enumerate(zip(layers, layers[1:])):
        grass = i == 2
        r = 1 - .11*a
        names = ['Peat', 'Moss'] if grass else ['Fault', R.choice(('Slate', 'Shale')), 'Ash']
        crown = R.choice(('Moss', 'Lichen')) if grass else R.choice(('Ash', 'Edge'))
        result.append(Solid.loft([row(max(a-.025, 0), r*.91), row(a+(b-a)*.67, r),
                                  row(b, r*.86)], lambda j, k: names[j + int(k in (0, 3) and not grass)],
                                 names[0], crown))
    return result


def log(a, b, r):
    return tube([a, b], [r, r*.84], lambda i, k: 'Knot' if k in (1, 5) else 'Bark',
                8, turn=.15, cap='Sap')


def lash(x, y, z, r):
    return [tube([(x, y, z+h), (x, y, z+h+.067)], [r, r], 'Binding', 8)
            for h in (-.085, 0, .085)]


def mouth(goblin):
    rock, tunnel, timber = [], [], []
    for s in (-1, 1):
        rock += crag(s*3.18, .95, 2.5, 4.16, 4.18 if s < 0 else 3.79)
        rock += crag(s*4.64, .53, 2.22, 2.91, 2.53 if s < 0 else 2.06)
        rock += crag(s*3.94, -1.13, 2.17, 1.89, 1.39, green=False)
        rock += crag(s*2.83, -1.58, 1.32, 1.46, .66)
        for i, mat in enumerate(('Fault', 'Gloom', 'Depth')):
            tunnel.append(Solid.box((.68, 1.2, 3.91), mat, (s*2.29, -.5+i*1.2, -.14)))
        if goblin:
            x = s*1.97
            timber += [log((x, -1.22, -.16), (x, -1.22, 3.96), .24),
                       log((x, -1.28, 2.31), (s*3.09, -1.26, 3.62), .14)]
            timber += lash(x, -1.22, 2.64, .243)
            timber += lash(x, -1.22, .52, .266)
        else:
            rock += crag(s*2.95, -.79, 2.16, 1.63, 3.68, green=False)
    tunnel += [Solid.box((4.4, .5, 4), 'Depth', (0, 2.75, -.13)),
               Solid.box((3.96, 4.1, .17), 'Depth', (0, .45, -.12))]
    rock += [slab.clip((0, -1, 0), -2.54, 'Depth')
             for slab in crag(.17, 3, 6.1, 1.83, 4.31)]
    rock += crag(.24, .9, 7.2, 4.5, 4.95, 3.31)
    if goblin:
        rock += crag(.76, 1.38, 4.37, 2.72, 5.57, 4.4)
    else:
        rock += crag(-1.48, .73, 4.53, 3.28, 6.49, 4.05, False)
        rock += crag(-2.37, .52, 2.48, 2.36, 7.11, 5.45)
        rock += crag(1.77, 1.62, 2.93, 2.98, 5.47, 4.21)
    if goblin:
        timber.append(log((-3.46, -1.33, 3.45), (3.2, -1.28, 3.54), .27))
        for i in range(9):
            x = (i-4)*.57
            bottom = 3.12 + R.uniform(0, .22)
            timber.append(Solid.loft([[vec(x+u, y, z) for u, z in
                                       ((-.21, 3.76), (.2, 3.73), (.06, bottom))]
                                      for y in (-1.42, -1.65)], 'Ochre' if i%2 else 'Bone'))
    else:
        rock += crag(-.33, -.87, 5.32, 1.65, 4.26, 3.14, False)
    return rock + tunnel + timber
