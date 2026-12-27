"""The last frame of a winding drum. The hoist rope has parted."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'waste-parts'))
from cinder import *

t = Thing('waste-winch', colors)
frame, axle = [], []
for s in (-1, 1):
    x = s*.96
    frame.append(timber((x, 0, -.14), (x, 0, 2.54 if s == -1 else 1.67), .3))
    frame.append(beam((x, -.54, .01), (x, .99, .01), .36, .3, 'Char'))
    frame.append(timber((x, .78, .12), (x, 0, 1.02), .17, 'Heart'))
    for h in (.18, 1.38):
        frame.append(Solid.box((.35, .35, .14), 'Iron', (x, 0, h)))
    axle.append(tube([(.6*s, 0, 1.12), (.74*s, 0, 1.12)], [.47, .47], 'Rust', 10))
axle.append(tube([(-1.21, 0, 1.12), (1.35, 0, 1.12)], [.13, .13], 'Iron'))
for i in range(6):
    a = -.6+i*.2
    axle.append(tube([(a, 0, 1.12), (a+.2, 0, 1.12)], [.33, .32],
                     'Ochre' if i%2 else 'Heart', 8))
axle.append(tube([(.29, -.28, 1.14), (.29, -.39, .54), (.22, -.35, .31)],
                 [.058, .055, .035], 'Heart'))
axle.extend([timber((1.28, 0, 1.16), (1.28, -.26, .53), .13, 'Rust'),
             tube([(1.24, -.26, .57), (1.68, -.26, .57)], [.083, .071], 'Iron')])
t.add('full/uprights', frame)
t.add('full/drum', axle)
t.save()
