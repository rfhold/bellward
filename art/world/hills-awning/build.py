"""A windbreak of stitched hides propped up on stripped trunks."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'hills-parts'))
from woods import *

t = Thing('hills-awning', colors)
frame = [log((-3.24, -1.28, 3.11), (3.22, -1.28, 3.11), .164)]
for s in (-1, 1):
    x = s*2.46
    frame.append(log((x, -1.28, -.14), (x, -1.28, 3.63), .17))
    frame += lash(x, -1.28, 2.96, .195)
    frame.append(log((x, 1.88, -.065), (x, -1.54, 3.4), .138))
    frame.append(log((x, -.93, -.045), (x, 1.21, .69), .127))

skins = []
for i in range(6):
    x = i-3
    sag = R.uniform(.12, .29)
    hem = R.uniform(.32, .67)
    for a, b, mat in [(0, .54, 'Pelt' if i in (0, 3, 4) else 'Hide'),
                      (.54, .61, 'Ochre'), (.61, 1, 'Hide' if i%2 else 'Pelt')]:
        def edge(f):
            y = 1.88 - f*3.26
            h = 3.33*f - sag*math.sin(f*math.pi)
            return [vec(x+u, y, h+.018*(i%2)+v) for u, v in
                    ((0, 0), (.41, -.071), (1.03, 0), (1.03, -.082), (.41, -.153), (0, -.082))]

        skins.append(Solid.loft([edge(a), edge(b)], mat))
    skins.append(Solid.loft([[vec(x+u, y, h+.018*(i%2)) for u, h in
                              ((0, 3.33), (1.03, 3.33), (.85, 3.1), (.32, 3.33-hem), (.05, 3.22))]
                             for y in (-1.36, -1.46)], 'Pelt' if i%2 else 'Hide'))
    for u in (.16, .47, .8):
        skins.append(tube([(x+u, -.16, 2.11-sag), (x+u-.09, .21, 1.73-sag)],
                          [.035, .035], 'Binding', 5))

for i in range(3):
    y = .52 + i*.39
    frame.append(log((-1.96, y, .18), (1.69, y, .18), .215))
t.add('full/frame', frame)
t.add('full/pelts', skins)
t.save()
