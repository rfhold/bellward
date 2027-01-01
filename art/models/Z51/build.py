"""Z51. Rim and sigil are in _groups/magic/shapes.py, geometry in _groups/magic/magic.py."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/magic'))
from magic import stone
stone('Z51')
