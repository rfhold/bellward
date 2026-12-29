"""An ogre cage of whole trunks."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'wild-parts'))
from wild import *

t = Thing('wild-cage', colors)
frame, bars = [], []
for x in (-1, 1):
    for y in (-.85, .85):
        frame.append(tube([(x, y, -.2), (x*1.02, y, 1.1), (x, y, 2.15)], [.15, .13, .11], 'Bark', 7, cap='Sap'))
for z in (.22, 1.85):
    frame += [limb((-1.25, y, z+.02*k), (1.25, y, z+.05), .085) for k, y in enumerate((-.88, .88))]
    frame += [limb((x, -1.1, z+.13), (x, 1.1, z+.15), .08) for x in (-1.02, 1.02)]
for i in range(6):
    x = -.75 + i*.3
    if i != 3:
        bars.append(limb((x, -.86, .0), (x+R.uniform(-.05, .05), -.86, 1.98), .045, 'Pale', 'Sap', sides=5))
    bars.append(limb((x, .86, .0), (x+R.uniform(-.05, .05), .86, 1.98), .045, 'Pale', 'Sap', sides=5))
for i in range(5):
    y = -.55 + i*.28
    for x in (-1.0, 1.0):
        bars.append(limb((x, y, .0), (x, y+R.uniform(-.04, .04), 2.0), .045, 'Pale', 'Sap', sides=5))
for i in range(5):
    x = -.8 + i*.4
    bars.append(limb((x, -1.0, 2.08), (x+.03, 1.0, 2.1), .06, 'Bark', 'Sap', sides=6))
bars.append(limb((.16, -.9, .02), (.55, -1.35, .06), .045, 'Pale', 'Raw', sides=5))
t.add('full/frame', frame)
t.add('full/bars', bars)
t.add('full/within', skull((-.3, .1, .16), 1., .6) + shank((.2, .3, .05), (.6, .0, .06)) + shank((.1, -.3, .05), (-.4, -.4, .06)))
t.save()
