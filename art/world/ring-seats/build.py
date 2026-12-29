"""Three rows of stone seats with stairs: one side of the Oath Ring."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "ring-parts"))
from ring import *

t = Thing('ring-seats', colors)
seats(t, stairs=True)
t.save()
