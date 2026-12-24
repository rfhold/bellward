"""N01: rebuild GLB and blend. Shape in _groups/boots/items.py, builder in _groups/boots/gloves.py."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/boots'))
from gloves import glove
from items import GLOVES
glove('N01', GLOVES['N01'])
