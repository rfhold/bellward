"""A lamp on three legs that masons carry to the stone they work on."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

t = Thing('cave-work', dict(colors, Pole=(104, 76, 54)))
t.add('full/legs', [beam((math.cos(rad(a))*.75, math.sin(rad(a))*.75, -.05), (math.cos(rad(a+180))*.1, math.sin(rad(a+180))*.1, 2.35), .10, .10, 'Pole') for a in (90, 210, 330)]+[beam((0, 0, 2.2), (0, -.62, 2.35), .08, .08, 'Pole')])
t.add('full/lamp', [tube([(0, -.58, 2.32), (0, -.58, 2.12)], [.02, .02], 'Iron', 4)]+lantern(0, -.58, 1.45, .82))
t.add('full/tools', [rock(.4, .3, .22, ('Lime', 'Chip', 'Lime'), 7).moved(.5, .4, .0), beam((-.55, .3, .03), (-.2, .75, .06), .06, .06, 'Pole')])
t.save()
