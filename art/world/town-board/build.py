"""The notice board: work, bounties and news."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "town-parts"))
from town import *

t = Thing('town-board', colors)
frame = [post(s*1.02, 0, 2.35, .1) for s in (-1, 1)] + [beam((-1.2, 0, 2.3), (1.2, 0, 2.3), .14, .14, 'Beam')]
board = [Solid.box((1.9, .08, .24), ('Oak', 'Plank')[i % 2], (0, 0, .85+i*.245)) for i in range(5)]
roof = []
for s in (-1, 1):
    a, b = vec(s*1.45, s*.5, 2.26), vec(-s*1.45, s*.5, 2.26); c, d = vec(a.x, 0, 2.7), vec(b.x, 0, 2.7)
    roof += planks(R, (a, b, c, d), 'Oak', .7, .04, (0, s*.6, .8))+shingles(R, tuple(p+vec(0, s*.03, .05) for p in (a, b, c, d)), 'Red', 3, .3, .05)
roof.append(beam((-1.5, 0, 2.82), (1.5, 0, 2.82), .13, .12, 'Beam', end='End'))
frame += [beam((s*1.02, 0, 1.75), (s*.62, 0, 2.24), .08, .08, 'Oak', up=(0, 1, 0)) for s in (-1, 1)]+[lump(R, (.46, .4, .3), 9, 'Stone').moved(s*1.04, .03, .02) for s in (-1, 1)]
paper = []
for i, (x, z, w, h, m) in enumerate(((-.62, 1.5, .4, .48, 'Paper'), (-.12, 1.62, .34, .36, 'Cream'), (.38, 1.42, .44, .56, 'Paper'), (-.55, 1., .36, .38, 'Cream'), (-.08, .98, .42, .5, 'Paper'), (.55, .96, .34, .34, 'Straw'))):
    tilt = Matrix.Rotation(R.uniform(-.09, .09), 4, 'Y')
    curl = R.uniform(.03, .07)
    paper.append(sheet(lambda u, v: vec((u-.5)*w, -curl*v**3, h*(1-v)), 1, 3, lambda i, j: tone(m, (.96, 1.02, 1.1)[j]), .015).turned(tilt).moved(x, -.06, z))
    for k in range(3): paper.append(Solid.box((w*.68, .012, .025), 'Ink').turned(tilt).moved(x, -.082, z+h*(.22+.2*k)))
    paper.append(Solid.box((.05, .04, .05), 'Red', (x, -.09, z+h-.07)))
t.add('full/turf', tufts(R, [(-1.2, -.1), (1.15, .1), (.3, .1)])); t.add('full/frame', frame); t.add('full/board', board); t.add('full/roof', roof); t.add('full/paper', paper)
t.save()
