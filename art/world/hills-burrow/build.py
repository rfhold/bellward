"""A low brow of stakes and painted teeth."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'hills-parts'))
from woods import *

t = Thing('hills-burrow', colors)
t.add('full/burrow', mouth(True))
t.save()
