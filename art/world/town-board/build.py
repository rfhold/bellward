"""The notice board: work, bounties and news."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "town-parts"))
from town import *

t = Thing('town-board', colors)
frame = [post(s*1.02, 0, 2.35, .1) for s in (-1, 1)] + [beam((-1.2, 0, 2.3), (1.2, 0, 2.3), .14, .14, 'Beam')]
board = [Solid.box((1.9, .08, .24), ('Oak', 'Plank')[i % 2], (0, 0, .85+i*.245)) for i in range(5)]
roof = []
for s in (-1, 1):
    P = [vec(-1.45, s*.48, 2.28), vec(1.45, s*.48, 2.28), vec(1.45, 0, 2.72), vec(-1.45, 0, 2.72)]
    V = P+[p+vec(0, s*.03, .09) for p in P]
    F = [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]
    roof.append(Solid.mesh(V, F if s < 0 else [f[::-1] for f in F], 'Red'))
paper = []
for i, (x, z, w, h, m) in enumerate(((-.62, 1.5, .4, .48, 'Paper'), (-.12, 1.62, .34, .36, 'Cream'), (.38, 1.42, .44, .56, 'Paper'), (-.55, 1., .36, .38, 'Cream'), (-.08, .98, .42, .5, 'Paper'), (.55, .96, .34, .34, 'Straw'))):
    tilt = Matrix.Rotation(R.uniform(-.09, .09), 4, 'Y')
    paper.append(Solid.box((w, .02, h), m).turned(tilt).moved(x, -.065, z))
    for k in range(3): paper.append(Solid.box((w*.68, .012, .025), 'Ink').turned(tilt).moved(x, -.082, z+h*(.22+.2*k)))
    paper.append(Solid.box((.05, .04, .05), 'Red', (x, -.09, z+h-.07)))
t.add('full/frame', frame); t.add('full/board', board); t.add('full/roof', roof); t.add('full/paper', paper)
t.save()
