"""A wave-cut opening braced with salvaged timbers."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

R = random.Random(436)
t = Thing('beach-cave', {
    'Chalk': (211, 193, 159), 'Lime': (180, 162, 137), 'Wet': (117, 111, 101),
    'Ash': (149, 139, 126), 'Sand': (193, 175, 146), 'Marl': (138, 119, 100),
    'Deep': (22, 22, 28), 'Shade': (52, 49, 49), 'Silt': (91, 81, 73),
    'Oak': (106, 68, 47), 'End': (166, 114, 72), 'Iron': (62, 65, 62),
    'Twine': (187, 146, 89)})
stone, tunnel, posts = [], [], []


def shelf(x, y, z, w, d, h, pale=False):
    s = lump(R, (w, d, h), 16, worn=(.89, 1.07))
    colors = ('Marl', 'Sand', 'Chalk') if pale else ('Wet', 'Ash', 'Lime')
    stone.append(s.painted(shade(R, colors)).moved(x, y, z))


for side in (-1, 1):
    for x, y, w, d, h in ((3.85, .85, 3.35, 4.9, 3.98), (5.8, 1.24, 3.28, 4.65, 2.8),
                          (7.37, .61, 2.73, 3.51, 1.56), (4.7, -1.14, 2.58, 2.48, 1.44)):
        h *= R.uniform(.84, 1.12)
        shelf(side*x, y, h*.46-.12, w, d, h)
        shelf(side*x, y+.16, h*.88, w*.94, d*.93, h*.39, True)
    for i, m in enumerate(('Silt', 'Shade', 'Deep')):
        tunnel.append(Solid.box((1.41, 1.12, 3.85), m, (side*2.55, .27+i*1.12, -.14)))
    posts.append(beam((side*2.12, -1.16, -.14), (side*1.9, -.94, 3.65),
                      .32, .32, 'Oak', up=(1, 0, 0), end='End'))
    for z in (.46, 2.78, 3.01):
        p = vec(side*(2.11-z*.06), -1.15+z*.06, z)
        posts.append(tube([p, p+UP*.16], [.245]*2, 'Iron', 8))
tunnel.append(Solid.box((5.2, 1.72, 4.35), 'Deep', (0, 3.36, -.16)))
tunnel.append(Solid.box((4.32, 3.6, .63), 'Shade', (0, 1.19, 3.45)))
for i, m in enumerate(('Silt', 'Shade', 'Deep')):
    tunnel.append(Solid.box((3.74, .98, .19-i*.025), m, (0, .05+i*.98, -.12)))
shelf(.15, 4.5, 1.95, 10.3, 3.7, 4.65)
shelf(-.53, 1.42, 4.51, 8.92, 4.63, 2.13, True)
shelf(-1.75, 2.46, 5.52, 5.51, 3.52, 1.31)
shelf(2.87, 2.65, 4.62, 4.84, 3.5, 1.77, True)
posts.append(beam((-2.76, -1, 3.42), (2.62, -1, 3.37), .46, .38, 'Oak', end='End'))
for x in (-1.98, 1.95):
    for i in range(4):
        p = vec(x+i*.085, -1, 3.4)
        posts.append(tube([p, p+vec(.073, 0, 0)], [.33]*2, 'Twine', 8))
t.add('full/limestone', stone)
t.add('full/throat', tunnel)
t.add('full/shoring', posts)
t.save()
