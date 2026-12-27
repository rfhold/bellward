"""Jointed lava columns breaking out of the crater rim."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'waste-parts'))
from cinder import *

t = Thing('waste-crag', colors)
R = random.Random(23)
t.add('full/columns', [column(R, *p, lean=-.14) for p in [
    (-2.4, .15, .68, 1.6), (-1.46, .33, .79, 2.8), (-.42, .16, .83, 4.3),
    (.71, .48, .79, 3.65), (1.82, .25, .75, 1.95), (2.55, -.2, .58, .93),
    (-1.06, -.66, .58, 1.6), (.05, -.81, .66, 2.3), (.98, -.54, .58, .97)]])
t.add('full/talus', [spoil(R, *p) for p in [
    (-2.18, -.63, 1.13), (-1.68, -1, .53), (.47, -1.4, .47),
    (1.51, -.97, .73), (2, -.65, .71)]])
t.save()
