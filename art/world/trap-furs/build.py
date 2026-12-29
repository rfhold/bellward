"""Three hides on frames and a beam to scrape them on."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'trap-parts'))
from trap import *

t = Thing('trap-furs', colors)
t.add('full/bear', moved(frame(1.75, 2.25, 'Bear', 'Hide'), -1.35, .25, 0, Matrix.Rotation(rad(9), 4, 'Z')))
t.add('full/fox', moved(frame(1.2, 1.75, 'Fox', 'Flesh'), .35, -.05, 0, Matrix.Rotation(rad(-5), 4, 'Z')))
t.add('full/wolf', moved(frame(1.35, 1.95, 'Wolf', 'Hare'), 1.8, .2, 0, Matrix.Rotation(rad(-14), 4, 'Z')))
t.add('full/beam', [tube([(.35, -1.1, .85), (1.35, -1.3, .12)], [.2, .18], 'Sap', 8, cap='Cut' if 'Cut' in colors else 'Sap'), rail((.35, -1.35, 0), (.5, -1.12, .75), .06), rail((.4, -.85, 0), (.5, -1.08, .75), .06)]+moved(pelt(.62, .8, 'Hare', 'Hide'), 0, 0, 0, Matrix.Translation((.85, -1.26, .72)) @ Matrix.Rotation(rad(-62), 4, 'X') @ Matrix.Rotation(rad(-90), 4, 'Y')))
t.save()
