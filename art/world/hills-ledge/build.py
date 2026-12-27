"""A long split shelf with a narrow lower bench."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'hills-parts'))
from woods import *

t = Thing('hills-ledge', colors)
rocks = crag(-1.35, .29, 5.65, 3.63, 3.44) + crag(2.32, .64, 3.47, 2.83, 2.76)
rocks += crag(1.91, -1, 4.87, 2.02, 1.39, green=False)
rocks += crag(-2.21, -1.28, 2.94, 1.62, .92, green=False)
rocks += crag(-4.12, .19, 1.89, 2.47, 1.63)
t.add('full/shelf', rocks)
t.save()
