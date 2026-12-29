"""Seats of the Oath Ring under blue cloth."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "ring-parts"))
from ring import *

t = Thing('ring-seats-blue', colors)
seats(t); cover(t, ('Blue', 'Cream', 'Blue', 'Blue', 'Cream'))
t.save()
