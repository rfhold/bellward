"""Three metres of the wall of Sandgate."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sand-parts"))
from sand import *

t = Thing('sand-wall-short', colors)
wall(t, 3.)
t.save()
