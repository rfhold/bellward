"""Wind-scoured gneiss, drifts and cave mouths."""
from shape import *

R = random.Random(413)
colors = {
    'Powder': (228, 237, 241), 'Drift': (196, 214, 227), 'Crust': (161, 187, 205),
    'Slate': (83, 92, 109), 'Gneiss': (109, 117, 132), 'Feldspar': (143, 147, 152),
    'Coal': (52, 59, 73), 'Dry': (133, 100, 75), 'Bark': (81, 60, 55),
    'Pine': (162, 117, 76), 'Cut': (201, 157, 104), 'Iron': (52, 56, 63),
    'Wool': (157, 62, 43), 'Flax': (221, 185, 126), 'Leather': (103, 67, 49),
    'Depth': (15, 19, 31), 'Dusk': (32, 40, 53), 'Shade': (63, 71, 85),
    'Ice': (109, 169, 191), 'Frost': (164, 209, 221), 'Blue': (68, 119, 151),
}


def slab(x, y, z, w, d, h, material='Slate', snow=.16, lean=0):
    outline = [(-.98, -.44), (-.66, -1), (.42, -.94), (1, -.56),
               (.95, .5), (.48, 1), (-.52, .93), (-1, .52)]
    outline = [(u + R.uniform(-.07, .07), v + R.uniform(-.09, .09)) for u, v in outline]
    tilt = R.uniform(-.11, .11)
    rings = []
    for t, scale in [(0, .95), (.72, 1), (1, .82)]:
        rings.append([vec(x + u*w*scale/2 + t*lean, y + v*d*scale/2,
                          z + h*t*(1 + tilt*u + R.uniform(-.048, .048)))
                      for u, v in outline])
    stone = Solid.loft(rings, lambda i, k: material if not i else 'Gneiss', cap1='Feldspar')
    if not snow:
        return [stone]
    cap = [[p + vec(u*w*f, v*d*f, snow*t) for p, (u, v) in zip(rings[-1], outline)]
           for t, f in [(-.45, .01), (.44, .05), (1, -.05)]]
    return [stone, Solid.loft(cap, lambda i, k: ('Crust', 'Drift')[i], cap1='Powder')]


def mouth(troll):
    t = Thing('tundra-troll' if troll else 'tundra-den', colors)
    rocks, detail, tunnel = [], [], []
    for i, mat in enumerate(('Shade', 'Dusk', 'Depth')):
        y = .5 + i*.81
        tunnel.append(Solid.box((3.86, .81, .17), mat, (0, y, -.11-i*.012)))
        for s in (-1, 1):
            tunnel.append(Solid.box((.56, .81, 3.84), mat, (s*2.16, y, -.12)))
    tunnel.append(Solid.box((4.91, 2.1, 4), 'Depth', (0, 3.55, -.13)))
    for s in (-1, 1):
        rocks += slab(s*3.43, 1, -.16, 3.05, 5.75, 4.28, 'Coal', .24, -s*.21)
        rocks += slab(s*5.26, 1.85, -.14, 3.19, 5.3, 3.35 if troll else 2.48, 'Slate', .34)
        rocks += slab(s*4.86, -1, -.16, 2.98, 2.35, 1.68, 'Gneiss', .22)
        rocks += slab(s*3.15, -1.66, -.13, 1.76, 1.88, 1.07, 'Slate', .17)
        rocks += slab(s*2.56, 3.75, -.15, 4.92, 3.14, 4.43, 'Slate', .33)
        if troll:
            for j, h in enumerate((4.2, 6.2, 5.35, 3.48)):
                x, y = s*(2.3+j*.64), -1.96+j*.068
                detail.append(tube([(x, y, .3), (x+s*.32, y, h*.81), (x+s*.56, y+.16, h)],
                                   [.45, .41, .24], lambda i, k: ('Ice', 'Blue', 'Ice', 'Frost', 'Ice')[k],
                                   5, j*.38, 'Powder'))
    rocks += slab(0, 1.2, 3.56, 7.9, 4.2, 1.33, 'Coal', .35, -.36)
    if troll:
        for x, h in [(-2.3, 2.37), (.8, 3.43), (3.6, 1.94)]:
            rocks += slab(x, 2.42, 4.12, 3.81, 4.4, h, 'Slate', .38, -.77)
        for i in range(12):
            x = -1.6+i*.28
            detail.append(tube([(x, -.82, 4.25), (x, -1.01, R.uniform(3.07, 3.58))],
                               [R.uniform(.08, .16), 0], 'Frost', 5))
    else:
        detail.append(tube([(-5, -1.2, 2.78), (-3, -1.39, 3.67), (.4, -1.12, 4.23),
                            (3.49, -.92, 4.95)], [.31, .29, .24, .18], 'Bark', 8, cap='Dry'))
        for x in (-2.9, -.87, 1.5):
            z = 4.18 + x*.19
            detail.append(tube([(x, -1.18, z), (x-.47, -1.43, z+.62),
                                (x-.69, -1.44, z+1.21)], [.13, .08, .037], 'Dry', 6))
            detail.append(tube([(x-.39, -1.4, z+.55), (x-.19, -1.64, z+.91)],
                               [.074, .028], 'Bark', 5))
    t.add('full/passage', tunnel)
    t.add('full/gneiss', rocks)
    t.add('full/ice' if troll else 'full/deadfall', detail)
    t.save()
