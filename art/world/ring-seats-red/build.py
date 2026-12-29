"""Seats of the Oath Ring under red cloth."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "ring-parts"))
from ring import *

t = Thing('ring-seats-red', colors)
seats(t); cover(t, ('Red', 'Cream', 'Red', 'Red', 'Blue'))
t.save()
