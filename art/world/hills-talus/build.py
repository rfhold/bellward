"""Shattered slabs below a cliff."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'hills-parts'))
from woods import *

t = Thing('hills-talus', colors)
rocks = crag(-.38, .24, 2.47, 1.68, 1.17, green=False)
rocks += crag(.99, -.15, 1.32, 1.68, .72)
rocks += crag(-.51, -.65, 1.73, .73, .47, green=False)
t.add('full/talus', rocks)
t.save()
