"""The ogres' rock shelter."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'hills-parts'))
from woods import *

t = Thing('hills-den', colors)
t.add('full/den', mouth(False))
t.save()
