"""Wind-worn ledges following a dipping bed of red sandstone."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

R = random.Random(203)
t = Thing('sun-rock', {
    'Iron': (156, 77, 55), 'Clay': (182, 98, 66), 'Ochre': (204, 126, 82),
    'Sand': (219, 156, 102), 'Crust': (229, 175, 121), 'Shale': (119, 65, 54)})


def ledge(x, y, w, d, h, angle, count, shelf):
    outline = []
    for k in range(count):
        a = math.tau*(k + R.uniform(-.29, .29))/count
        v = ring(a, R.uniform(.8, 1.11))
        outline.append(Quaternion(UP, angle) @ vec(v.x*w, v.y*d, 0))
    rows, colors = [], []
    for height, scale, material in shelf:
        row = []
        for v in outline:
            p = vec(x + height*.13, y, 0) + v*scale*R.uniform(.94, 1.055)
            p.z = -.16 if not height else height*h + .093*p.x - .067*p.y + R.uniform(-.02, .02)
            row.append(p)
        rows.append(row)
        colors.append(material)
    return Solid.loft(rows, lambda i, k: colors[i], 'Shale', colors[-1])


high = [(0, 1, 'Iron'), (.26, .89, 'Ochre'), (.31, .84, 'Clay'), (.55, .72, 'Shale'),
        (.62, .95, 'Iron'), (.69, .96, 'Sand'), (.78, .88, 'Ochre'), (.91, .91, 'Sand'),
        (1, .73, 'Crust')]
low = [(0, 1, 'Clay'), (.38, .89, 'Iron'), (.54, .77, 'Shale'), (.66, .94, 'Ochre'),
       (.85, .91, 'Sand'), (1, .71, 'Sand')]
t.add('full/beds', [ledge(-.59, .31, 1.94, 1.38, 3.23, -.23, 13, high),
                    ledge(1.13, .33, 1.42, 1.15, 2.11, .42, 10, low),
                    ledge(-1.17, -.84, 1.12, .69, 1.23, -.41, 9, low),
                    ledge(.46, -1.04, 1, .63, .65, .24, 8, low)])
chips = []
for x, y, w in ((1.75, -.82, .94), (2.11, -1.18, .44), (-2.25, -.61, .6), (-.57, -1.6, .42)):
    chips.append(lump(R, (w, .73*w, .51*w), 9).painted(shade(R, ('Iron', 'Clay', 'Ochre'))).moved(x, y, .085))
t.add('full/chips', chips)
t.save()
