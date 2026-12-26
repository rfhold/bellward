"""S91. Geometry is in _groups/magic/lamp.py."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/magic'))
from lamp import lantern
lantern('S91')
